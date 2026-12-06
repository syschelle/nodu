use crate::{config::Language, icons};
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, io, io::Write, path::{Path, PathBuf}};

const DEMO_TODAY: &str = "2026-12-04";
const DEMO_YESTERDAY: &str = "2026-12-03";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
enum Field { Modality, Date, Accession, Service, Physician, Location, Patient, PatientId, Description, Birth, Sex }
impl Field {
    const ALL: [Self; 11] = [Self::Modality, Self::Date, Self::Accession, Self::Service, Self::Physician, Self::Location, Self::Patient, Self::PatientId, Self::Description, Self::Birth, Self::Sex];
    fn label(self, l: Language) -> &'static str {
        match self {
            Self::Modality => l.text("Modalität", "Modality"),
            Self::Date => l.text("Zeitraum", "Date"),
            Self::Accession => "Accession Number",
            Self::Service => "Requesting Service",
            Self::Physician => "Requesting Physician",
            Self::Location => "Current Patient Location",
            Self::Patient => l.text("Patientenname", "Patient name"),
            Self::PatientId => l.text("Patienten-ID", "Patient ID"),
            Self::Description => l.text("Beschreibung", "Description"),
            Self::Birth => l.text("Geburtsdatum", "Birth date"),
            Self::Sex => l.text("Geschlecht", "Sex"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
enum Op { Equal, Contains, NotEqual, StartsWith }
impl Op {
    const ALL: [Self; 4] = [Self::Equal, Self::Contains, Self::NotEqual, Self::StartsWith];
    fn label(self, l: Language) -> &'static str {
        match self { Self::Equal => "=", Self::Contains => l.text("enthält", "contains"), Self::NotEqual => "≠", Self::StartsWith => l.text("beginnt mit", "starts with") }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
struct Criterion { field: Field, op: Op, value: String }
impl Criterion {
    fn new(field: Field, value: &str) -> Self { Self { field, op: Op::Equal, value: value.into() } }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq, Eq)]
struct Filter {
    name: String,
    criteria: Vec<Criterion>,
    any: bool,
    query: String,
    favorite: bool,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
struct Group { name: String, filters: Vec<Filter> }
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
struct Library { groups: Vec<Group>, dark: Option<bool>, language: Option<Language>, columns: ColumnLayout }

fn preset(name: &str, criteria: Vec<Criterion>, favorite: bool) -> Filter {
    Filter { name: name.into(), criteria, favorite, ..Filter::default() }
}
impl Default for Library {
    fn default() -> Self {
        let c = Criterion::new;
        Self { dark: None, language: None, columns: ColumnLayout::default(), groups: vec![
            Group { name: "Radiologie".into(), filters: vec![
                preset("CT heute", vec![c(Field::Modality,"CT"), c(Field::Date,"today"), c(Field::Accession,""), c(Field::Service,""), c(Field::Physician,""), c(Field::Location,"")], false),
                preset("CR heute", vec![c(Field::Modality,"CR"), c(Field::Date,"today")], false),
                preset("MR heute", vec![c(Field::Modality,"MR"), c(Field::Date,"today")], false),
            ]},
            Group { name: "Notaufnahme".into(), filters: vec![
                preset("Alle Notfälle", vec![c(Field::Service,"Notaufnahme")], false),
                preset("CT Notaufnahme", vec![c(Field::Modality,"CT"),c(Field::Service,"Notaufnahme")], true),
            ]},
            Group { name: "Stationen".into(), filters: vec![
                preset("Station B2", vec![c(Field::Location,"Station B2")], false),
                preset("Station C3", vec![c(Field::Location,"Station C3")], false),
            ]},
        ] }
    }
}
fn load_library(path: &Path) -> io::Result<Library> {
    match fs::read(path) {
        Ok(bytes) => {
            let mut library: Library = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
            library.columns.validate();
            Ok(library)
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Library::default()),
        Err(e) => Err(e),
    }
}
fn save_library(path: &Path, library: &Library) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No parent directory"))?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(tmp.as_file_mut(), library).map_err(io::Error::other)?;
    tmp.write_all(b"\n")?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[derive(Clone)]
struct Study {
    patient: String, id: String, modality: &'static str, date: &'static str,
    time: &'static str, accession: String, description: &'static str,
    service: &'static str, physician: &'static str, location: &'static str,
    birth: String, sex: &'static str, status: usize,
}
impl Study {
    fn value(&self, field: Field) -> &str {
        match field {
            Field::Patient => &self.patient, Field::PatientId => &self.id, Field::Modality => self.modality,
            Field::Date => self.date, Field::Accession => &self.accession, Field::Service => self.service,
            Field::Physician => self.physician, Field::Location => self.location, Field::Description => self.description,
            Field::Birth => &self.birth, Field::Sex => self.sex,
        }
    }
    fn matches(&self, c: &Criterion) -> bool {
        let a = self.value(c.field).to_lowercase();
        let raw = c.value.trim().to_lowercase();
        let b = if c.field == Field::Date {
            match raw.as_str() { "today" | "heute" => DEMO_TODAY, "yesterday" | "gestern" => DEMO_YESTERDAY, _ => raw.as_str() }
        } else { raw.as_str() };
        match c.op { Op::Equal => a == b, Op::Contains => a.contains(b), Op::NotEqual => a != b, Op::StartsWith => a.starts_with(b) }
    }
    fn accepts(&self, f: &Filter) -> bool {
        let mut active = f.criteria.iter().filter(|c| !c.value.trim().is_empty()).peekable();
        let ok = active.peek().is_none() || if f.any { active.any(|c| self.matches(c)) } else { active.all(|c| self.matches(c)) };
        let q = f.query.trim().to_lowercase();
        ok && (q.is_empty() || Field::ALL.iter().any(|field| self.value(*field).to_lowercase().contains(&q)))
    }
}
fn demo_studies() -> Vec<Study> {
    [
        ("CT",DEMO_TODAY,"08:14","CT Thorax","Notaufnahme","Dr. Demo A","Schockraum 2"),
        ("CT",DEMO_TODAY,"08:27","CT Abdomen","Chirurgie","Dr. Demo B","Station C3"),
        ("MR",DEMO_TODAY,"08:35","MR Schädel","Neurologie","Dr. Demo C","Station N1"),
        ("CT",DEMO_TODAY,"09:02","CT Schädel","Notaufnahme","Dr. Demo A","Schockraum 1"),
        ("CR",DEMO_TODAY,"09:10","CR Thorax","Innere Medizin","Dr. Demo D","Station B2"),
        ("CT",DEMO_TODAY,"09:18","CT Becken","Traumatologie","Dr. Demo B","Station T4"),
        ("CT",DEMO_TODAY,"09:26","CT Abdomen","Innere Medizin","Dr. Demo D","Station B2"),
        ("MR",DEMO_TODAY,"09:34","MR Knie","Chirurgie","Dr. Demo B","Station C3"),
        ("CT",DEMO_TODAY,"09:41","CT Thorax","Notaufnahme","Dr. Demo A","Schockraum 2"),
        ("CR",DEMO_TODAY,"09:49","CR Hand","Notaufnahme","Dr. Demo A","Aufnahme 1"),
        ("CT",DEMO_YESTERDAY,"14:06","CT Lunge","Onkologie","Dr. Demo E","Station O2"),
        ("MR",DEMO_YESTERDAY,"15:22","MR Wirbelsäule","Neurologie","Dr. Demo C","Station N1"),
    ].into_iter().enumerate().map(|(i,(modality,date,time,description,service,physician,location))| Study {
        patient: format!("Demo, Patient {:02}",i+1), id: format!("TEST-{:02}",i+1),
        modality,date,time,accession:format!("ACC-TEST-{:02}",i+1),description,service,physician,location,
        birth:format!("1980-03-{:02}",i+10),sex:if i == 3 {"d"} else if i.is_multiple_of(2) {"w"} else {"m"},status:i%3
    }).collect()
}

fn parse_date(value: &str) -> Option<(u32, u32, u32)> {
    let (year, rest) = value.split_once('-')?;
    let (month, day) = rest.split_once('-')?;
    if year.len() != 4 || month.len() != 2 || day.len() != 2 { return None; }
    let y: u32 = year.parse().ok()?;
    let m: u32 = month.parse().ok()?;
    let d: u32 = day.parse().ok()?;
    let max_day = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if y.is_multiple_of(400) || (y.is_multiple_of(4) && !y.is_multiple_of(100)) => 29,
        2 => 28,
        _ => return None,
    };
    if y == 0 || d == 0 || d > max_day { return None; }
    Some((y, m, d))
}

fn age_on(birth: &str, reference: &str) -> Option<u32> {
    let (by, bm, bd) = parse_date(birth)?;
    let (ry, rm, rd) = parse_date(reference)?;
    if (by, bm, bd) > (ry, rm, rd) { return None; }
    Some(ry - by - u32::from((rm, rd) < (bm, bd)))
}

fn display_birth(value: &str) -> String {
    parse_date(value).map_or_else(|| "—".into(), |(y,m,d)| format!("{d:02}.{m:02}.{y:04}"))
}

fn filter_summary(f: &Filter, l: Language) -> String {
    let parts: Vec<_> = f.criteria.iter().filter(|c| !c.value.trim().is_empty()).map(|c| {
        let value = if c.field == Field::Date {
            match c.value.trim().to_lowercase().as_str() {
                "today" | "heute" => l.text("heute", "today").to_owned(),
                "yesterday" | "gestern" => l.text("gestern", "yesterday").to_owned(),
                _ => c.value.trim().to_owned(),
            }
        } else { c.value.trim().to_owned() };
        format!("{} {} {}", c.field.label(l), c.op.label(l), value)
    }).collect();
    let mut result = parts.join(if f.any { l.text(" ODER ", " OR ") } else { l.text(" UND ", " AND ") });
    if !f.query.trim().is_empty() {
        if !result.is_empty() { result.push_str(" · "); }
        result.push_str(&format!("{}: {}", l.text("Freitext", "Free text"), f.query.trim()));
    }
    if result.is_empty() { result = l.text("Keine Suchkriterien", "No search criteria").into(); }
    result
}

// Stable logical column identifiers: zero is the pinned checkbox; data columns are 0..11.
const DEFAULT_ORDER: [usize; 11] = [0,1,2,3,4,5,6,7,8,9,10];
const MIN_COLUMN_WIDTHS: [f32; 12] = [26.0, 166.0, 92.0, 58.0, 87.0, 60.0, 100.0, 112.0, 108.0, 105.0, 96.0, 138.0];
const COLUMN_WEIGHTS: [f32; 12] = [0.0, 2.4, 0.6, 0.0, 0.2, 0.0, 0.6, 1.8, 1.5, 1.2, 1.5, 0.7];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct ColumnLayout {
    order: [usize; 11],
    widths: [Option<f32>; 11],
}
impl Default for ColumnLayout {
    fn default() -> Self { Self { order: DEFAULT_ORDER, widths: [None; 11] } }
}
impl ColumnLayout {
    fn validate(&mut self) {
        let mut sorted = self.order;
        sorted.sort_unstable();
        if sorted != DEFAULT_ORDER { self.order = DEFAULT_ORDER; }
        for (i, width) in self.widths.iter_mut().enumerate() {
            if let Some(value) = width {
                if value.is_finite() {
                    *value = value.clamp(MIN_COLUMN_WIDTHS[i + 1], 900.0);
                } else { *width = None; }
            }
        }
    }
    fn move_column(&mut self, source: usize, target: usize) {
        let Some(from) = self.order.iter().position(|&id| id == source) else { return; };
        let Some(to) = self.order.iter().position(|&id| id == target) else { return; };
        if from < to { self.order[from..=to].rotate_left(1); }
        else if from > to { self.order[to..=from].rotate_right(1); }
    }
}
#[derive(Clone, Copy, Debug)]
enum ColumnGesture {
    Resize { width: f32 },
    Reorder,
}

// A gesture is evaluated against its initial geometry, not the previous preview.
// This prevents cumulative resize errors and column order oscillation.
#[derive(Clone, Debug)]
struct ColumnDrag {
    source: usize,
    gesture: ColumnGesture,
    origin_x: f32,
    last_x: f32,
    original: ColumnLayout,
    centers: Vec<(usize, f32)>,
}
impl ColumnDrag {
    fn preview(&self, x: f32) -> ColumnLayout {
        let mut layout = self.original.clone();
        let delta = x - self.origin_x;
        match self.gesture {
            ColumnGesture::Resize { width } => {
                if delta != 0.0 {
                    layout.widths[self.source] = Some((width + delta)
                        .clamp(MIN_COLUMN_WIDTHS[self.source + 1], 900.0));
                }
            }
            ColumnGesture::Reorder => {
                if let Some((_, start_center)) = self.centers.iter().find(|(id, _)| *id == self.source) {
                    let center = start_center + delta;
                    let target = if delta > 0.0 {
                        self.centers.iter().rev().find(|(_, cx)| *cx <= center)
                    } else {
                        self.centers.iter().find(|(_, cx)| *cx >= center)
                    };
                    if let Some((id, _)) = target {
                        layout.move_column(self.source, *id);
                    }
                }
            }
        }
        layout
    }
    fn cursor(&self) -> egui::CursorIcon {
        match self.gesture {
            ColumnGesture::Resize { .. } => egui::CursorIcon::ResizeHorizontal,
            ColumnGesture::Reorder => egui::CursorIcon::Grabbing,
        }
    }
}

fn table_colors(dark: bool) -> (egui::Color32, egui::Color32) {
    if dark {
        (egui::Color32::from_rgb(43, 43, 46), egui::Color32::from_rgb(58, 61, 66))
    } else {
        (egui::Color32::from_rgb(226, 232, 240), egui::Color32::from_rgb(176, 187, 200))
    }
}

// A single segment spans the header and actual visible result rows, including row gaps.
fn grid_segment(boundary: f32, top: f32, viewport: egui::Rect) -> Option<[egui::Pos2; 2]> {
    let x = boundary - 0.5;
    if x < viewport.left() || x > viewport.right() || viewport.bottom() <= top {
        return None;
    }
    Some([egui::pos2(x, top), egui::pos2(x, viewport.bottom())])
}

fn paint_column_grid(painter: &egui::Painter, top: f32, body: egui::Rect,
    edges: &[(f32, egui::Color32)]) {
    // Keep the grid out of the scrollbar, footer and neighboring panels, including
    // when the outer horizontal ScrollArea translates the entire table.
    let viewport = egui::Rect::from_min_max(egui::pos2(body.left(), top), body.max)
        .intersect(painter.clip_rect());
    if !viewport.is_positive() { return; }
    let painter = painter.with_clip_rect(viewport);
    for &(boundary, color) in edges {
        if let Some(points) = grid_segment(boundary, viewport.top(), viewport) {
            painter.line_segment(points, egui::Stroke::new(1.0, color));
        }
    }
}

fn column_widths(layout: &ColumnLayout, available: f32, spacing: f32) -> [f32; 12] {
    let base: [f32; 12] = std::array::from_fn(|i| {
        if i == 0 { MIN_COLUMN_WIDTHS[0] } else { layout.widths[i-1].unwrap_or(MIN_COLUMN_WIDTHS[i]) }
    });
    let spare = (available - spacing * 11.0 - base.iter().sum::<f32>()).max(0.0);
    let total: f32 = (1..12).filter(|&i| layout.widths[i-1].is_none()).map(|i| COLUMN_WEIGHTS[i]).sum();
    if total > 0.0 {
        std::array::from_fn(|i| {
            if i == 0 || layout.widths[i-1].is_some() { base[i] }
            else { base[i] + spare * COLUMN_WEIGHTS[i] / total }
        })
    } else {
        // Keep the stored widths; if no weighted column is available, the rightmost
        // displayed column absorbs only the unused space for this render.
        let mut widths = base;
        widths[layout.order[10] + 1] += spare;
        widths
    }
}
fn usable_table_width(width: f32, scrollbar_width: f32) -> f32 {
    (width - scrollbar_width).max(0.0)
}

fn counted_label(name: &str, count: usize) -> String {
    format!("{name} [{count}]")
}

fn is_demo_study(s: &Study) -> bool {
    matches!(s.id.as_str(), "TEST-01" | "TEST-04" | "TEST-09")
}

// egui_extras expands striped and selected cell backgrounds by half of item_spacing.
// A gapless table must allocate the old inter-column space inside real cells instead.
fn gapless_widths(mut widths: [f32; 12], order: &[usize; 11], spacing: f32) -> [f32; 12] {
    widths[0] += spacing * 0.5;
    for &id in order {
        widths[id + 1] += if id == order[10] { spacing * 0.5 } else { spacing };
    }
    widths
}

fn table_extent(widths: &[f32;12], spacing: f32) -> f32 {
    widths.iter().sum::<f32>() + spacing * 11.0
}
fn needs_horizontal_scroll(widths: &[f32;12], spacing: f32, available: f32) -> bool {
    table_extent(widths, spacing) > available + 0.5
}

const TABLE_HEADER_HEIGHT: f32 = 29.0;

// egui_extras rows have spacing between rows, but no additional trailing row.
fn result_body_height(count: usize, row_height: f32, row_spacing: f32) -> f32 {
    count as f32 * row_height + count.saturating_sub(1) as f32 * row_spacing
}

fn result_view_height(content_height: f32, available_height: f32) -> f32 {
    content_height.min(available_height.max(0.0))
}

fn result_grid_body(body: egui::Rect, header_top: f32, content_height: f32,
    visible_height: f32) -> egui::Rect {
    let bottom = if content_height == 0.0 {
        header_top + TABLE_HEADER_HEIGHT
    } else {
        body.top() + result_view_height(content_height, visible_height.min(body.height()))
    };
    egui::Rect::from_min_max(body.min, egui::pos2(body.right(), bottom))
}

// Two text lines plus the interline gap and vertical breathing room.
fn study_row_height(body_height: f32, detail_height: f32) -> f32 {
    (body_height + detail_height.max(12.0) + 2.0 + 8.0).ceil().max(40.0)
}

fn cell_text(ui: &mut egui::Ui, value: &str) {
    ui.add(egui::Label::new(value).truncate()).on_hover_text(value);
}

fn primary_button(ui: &mut egui::Ui, text: &str, width: f32) -> egui::Response {
    ui.add_sized([width, 30.0], egui::Button::new(egui::RichText::new(text).strong().color(egui::Color32::WHITE))
        .fill(icons::ACTION_BLUE))
}

struct SaveDialog { group_only: bool, name: String, group: Option<usize>, new_group: String, favorite: bool, error: String }

pub struct Worklist {
    library: Library, path: Option<PathBuf>, load_error: bool, notice: String,
    draft: Filter, applied: Filter, active: Option<(usize,usize)>, demo: bool,
    rows: Vec<Study>, selected: BTreeSet<String>, sort: usize, ascending: bool,
    collapsed: bool, criteria_open: bool, dialog: Option<SaveDialog>,
    column_drag: Option<ColumnDrag>,
}
impl Worklist {
    pub fn new(path: Option<PathBuf>) -> Self {
        let (library,load_error,notice) = match path.as_deref().map(load_library) {
            Some(Ok(l)) => (l,false,String::new()),
            Some(Err(e)) => (Library::default(),true,format!("worklists.json: {e}")),
            None => (Library::default(),true,"No user configuration directory".into()),
        };
        let active = library.groups.iter().enumerate().find_map(|(i,g)| (!g.filters.is_empty()).then_some((i,0)));
        let draft = active.map(|(i,j)|library.groups[i].filters[j].clone()).unwrap_or_default();
        Self { library,path,load_error,notice,applied:draft.clone(),draft,active,demo:false,rows:demo_studies(),
            selected:BTreeSet::new(),sort:4,ascending:true,collapsed:false,criteria_open:active.is_none(),dialog:None,column_drag:None }
    }
    pub fn preferences(&self) -> (Option<bool>, Option<Language>) { (self.library.dark,self.library.language) }
    pub fn set_preferences(&mut self, dark: bool, language: Language) {
        let mut library = self.library.clone();
        library.dark=Some(dark); library.language=Some(language);
        if let Err(e)=self.commit(library) {self.notice=e;}
    }
    fn commit(&mut self, library: Library) -> Result<(), String> {
        if self.load_error {return Err("worklists.json: persistence unavailable; original file preserved".into());}
        let path=self.path.as_deref().ok_or("Missing worklist path")?;
        save_library(path,&library).map_err(|e|e.to_string())?;
        self.library=library;
        Ok(())
    }
    fn count(&self,f:&Filter)->usize { self.rows.iter().filter(|r|r.accepts(f)).count() }
    fn matching_rows(&self) -> impl Iterator<Item = &Study> {
        self.rows.iter().filter(|r| r.accepts(&self.applied) && (!self.demo || is_demo_study(r)))
    }
    fn demo_count(&self) -> usize {
        self.rows.iter().filter(|r| is_demo_study(r)).count()
    }
    fn open_filter(&mut self, index:(usize,usize)) {
        self.draft=self.library.groups[index.0].filters[index.1].clone();
        self.active=Some(index); self.demo=false; self.criteria_open=false; self.search();
    }
    fn search(&mut self) {self.applied=self.draft.clone();self.selected.clear();}
    fn blank(&mut self,demo:bool) {
        self.active=None; self.demo=demo; self.criteria_open = !demo; self.draft=Filter::default(); self.search();
    }
    fn begin_save(&mut self,group_only:bool) {
        self.dialog=Some(SaveDialog{group_only,name:if group_only {String::new()}else{self.draft.name.clone()},
            group:if group_only{None}else{self.active.map(|x|x.0).or((!self.library.groups.is_empty()).then_some(0))},
            new_group:String::new(),favorite:self.draft.favorite,error:String::new()});
    }
    fn sidebar(&mut self,ui:&mut egui::Ui,l:Language) {
        if ui.button(if self.collapsed {"»"}else{"«"}).on_hover_text(l.text("Seitenleiste umschalten","Toggle sidebar")).clicked(){self.collapsed= !self.collapsed;}
        if self.collapsed {return;}
        egui::ScrollArea::vertical().show(ui,|ui|{
            if ui.selectable_label(!self.demo && self.active.is_some(),"▤  Worklist").clicked(){
                if let Some((i,j))=self.library.groups.iter().enumerate().find_map(|(i,g)| (!g.filters.is_empty()).then_some((i,0))){self.open_filter((i,j));}
            }
            if ui.button(counted_label(l.text("▱  Alle Studien","▱  All studies"), self.rows.len())).clicked(){self.blank(false);self.draft.name=l.text("Alle Studien","All studies").into();self.criteria_open=false;self.search();}
            if ui.button(l.text("⌕  Neue Suche","⌕  New search")).clicked(){self.blank(false);}
            ui.separator();
            ui.horizontal(|ui|{
                ui.strong(l.text("Arbeitslisten","Worklists"));
                if ui.small_button("+").on_hover_text(l.text("Neue Gruppe","New group")).clicked(){self.begin_save(true);}
            });
            let mut choice=None;
            for (i,g) in self.library.groups.iter().enumerate(){
                egui::CollapsingHeader::new(&g.name).id_salt(("group",i)).default_open(true).show(ui,|ui|{
                    for (j,f) in g.filters.iter().enumerate(){
                        let text=counted_label(&f.name, self.count(f));
                        if ui.selectable_label(self.active==Some((i,j)),text).on_hover_text(&f.name).clicked(){choice=Some((i,j));}
                    }
                    if g.filters.is_empty(){ui.small(l.text("Keine Filter","No filters"));}
                });
            }
            ui.separator();
            ui.strong(l.text("Demolisten","Demo lists"));
            if ui.selectable_label(self.demo,counted_label(l.text("Fallbesprechung","Case review"), self.demo_count())).clicked(){self.blank(true);}
            ui.separator();
            ui.strong(l.text("Favoriten","Favorites"));
            for (i,g) in self.library.groups.iter().enumerate(){
                for (j,f) in g.filters.iter().enumerate().filter(|(_,f)|f.favorite){
                    ui.horizontal(|ui| {
                        icons::favorite_star(ui);
                        if ui.selectable_label(self.active==Some((i,j)),counted_label(&f.name, self.count(f))).clicked(){choice=Some((i,j));}
                    });
                }
            }
            if let Some(index)=choice{self.open_filter(index);}
        });
    }
    fn criterion_ui(ui:&mut egui::Ui,i:usize,c:&mut Criterion,l:Language)->bool{
        let mut remove=false;
        ui.push_id(i,|ui|{
            ui.horizontal(|ui|{
                let width=ui.available_width();
                let before=c.field;
                egui::ComboBox::from_id_salt("field").width((width*0.34).max(85.0)).selected_text(c.field.label(l)).show_ui(ui,|ui|{
                    for field in Field::ALL {ui.selectable_value(&mut c.field,field,field.label(l));}
                });
                if before!=c.field{c.value.clear();}
                egui::ComboBox::from_id_salt("operator").width(66.0).selected_text(c.op.label(l)).show_ui(ui,|ui|{
                    for op in Op::ALL {ui.selectable_value(&mut c.op,op,op.label(l));}
                });
                ui.add(egui::TextEdit::singleline(&mut c.value).desired_width((ui.available_width()-30.0).max(60.0)).hint_text(l.text("Wert","Value")));
                remove=ui.small_button("×").on_hover_text(l.text("Kriterium entfernen","Remove criterion")).clicked();
            });
        });
        remove
    }
    fn criteria(&mut self, ui: &mut egui::Ui, l: Language) {
        let summary = filter_summary(&self.applied, l);
        let pending = self.draft != self.applied;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let hint = if self.criteria_open { l.text("Suchkriterien ausblenden", "Hide criteria") }
                    else { l.text("Suchkriterien anzeigen", "Show criteria") };
                if icons::chevron_button(ui, self.criteria_open).on_hover_text(hint).clicked() { self.criteria_open = !self.criteria_open; }
                if !self.criteria_open {
                    if pending { ui.colored_label(ui.visuals().warn_fg_color, l.text("Nicht angewendet", "Not applied")); }
                    ui.add(egui::Label::new(egui::RichText::new(&summary).color(ui.visuals().hyperlink_color)).truncate())
                        .on_hover_text(&summary);
                } else {
                    ui.strong(l.text("Suchkriterien", "Search criteria"));
                    ui.label(l.text("Verknüpfung:", "Match:"));
                    ui.selectable_value(&mut self.draft.any, false, l.text("UND", "AND"));
                    ui.selectable_value(&mut self.draft.any, true, l.text("ODER", "OR"));
                }
            });
            if self.criteria_open {
                let mut remove = Vec::new();
                // Constrain the expanded editor so a long criteria list cannot consume the table.
                egui::ScrollArea::vertical().id_salt("criteria_editor").max_height((ui.available_height() * 0.34).clamp(90.0, 220.0)).show(ui, |ui| {
                    if ui.available_width() >= 850.0 {
                        ui.columns(2, |columns| {
                            let split = self.draft.criteria.len().div_ceil(2);
                            for (i, c) in self.draft.criteria.iter_mut().enumerate() {
                                if Self::criterion_ui(&mut columns[usize::from(i >= split)], i, c, l) { remove.push(i); }
                            }
                        });
                    } else {
                        for (i, c) in self.draft.criteria.iter_mut().enumerate() {
                            if Self::criterion_ui(ui, i, c, l) { remove.push(i); }
                        }
                    }
                });
                for i in remove.into_iter().rev() { self.draft.criteria.remove(i); }
                if ui.link(l.text("+ Kriterium hinzufügen", "+ Add criterion")).clicked() {
                    self.draft.criteria.push(Criterion::new(Field::Patient, ""));
                }
                ui.small(l.text("Demo: heute = 04.12.2026; Datum auch als JJJJ-MM-TT.", "Demo: today = 2026-12-04; dates also as YYYY-MM-DD."));
            }
        });
    }

    fn table(&mut self, ui: &mut egui::Ui, l: Language) {
        let mut rows: Vec<_> = self.matching_rows().cloned().collect();
        let key = |s: &Study, col: usize| -> String {
            match col {
                0 => s.patient.clone(), 1 => s.id.clone(), 2 => s.modality.into(), 3 => s.date.into(),
                4 => s.time.into(), 5 => s.accession.clone(), 6 => s.description.into(), 7 => s.service.into(),
                8 => s.physician.into(), 9 => s.location.into(), _ => s.status.to_string()
            }
        };
        rows.sort_by(|a, b| {
            let order = key(a, self.sort).cmp(&key(b, self.sort));
            if self.ascending { order } else { order.reverse() }
        });
        let headers = [l.text("Patient", "Patient"), l.text("Patienten-ID", "Patient ID"),
            l.text("Mod.", "Mod."), l.text("Datum", "Date"), l.text("Zeit", "Time"), "Accession",
            l.text("Beschreibung", "Description"), l.text("Anf. Stelle", "Requesting service"),
            l.text("Anf. Arzt", "Requesting physician"), l.text("Ort", "Location"), l.text("Status", "Status")];

        // Reserve the footer before laying out the table; never let a scroll area overlap it.
        egui::Panel::bottom("worklist_footer").exact_size(48.0).resizable(false).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(format!("{} {} · {} {}", rows.len(), l.text("Studien", "studies"), self.selected.len(), l.text("ausgewählt", "selected")));
                    if ui.button(l.text("Aktualisieren", "Refresh")).clicked() { self.search(); }
                    if self.draft != self.applied {
                        ui.colored_label(ui.visuals().warn_fg_color, l.text("Nicht angewendet", "Not applied"));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.small(l.text("Synthetische Daten", "Synthetic data"));
                    });
                });
            });
        });
        let height = (ui.available_height() - 12.0).max(55.0);
        // Render the live preview from the gesture baseline before building either header or body.
        // Persist only after the mouse is released, or when resetting the layout.
        let (pointer_down, pointer, press_origin, cancel) = ui.input(|input| (
            input.pointer.primary_down(), input.pointer.interact_pos(), input.pointer.press_origin(),
            input.key_pressed(egui::Key::Escape)));
        let mut layout = self.library.columns.clone();
        let mut finish_layout = false;
        if let Some(mut drag) = self.column_drag.take() {
            if !cancel {
                if let Some(pos) = pointer { drag.last_x = pos.x; }
                layout = drag.preview(drag.last_x);
                if pointer_down {
                    ui.ctx().set_cursor_icon(drag.cursor());
                    self.column_drag = Some(drag);
                } else {
                    finish_layout = true;
                }
            }
        }
        let order = layout.order;
        let active_column = self.column_drag.as_ref().map(|drag| drag.source);
        let mut started = None;
        let mut header_centers = Vec::new();
        let mut reset_layout = false;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            // Match egui_extras 0.37 TableBuilder::available_width exactly.
            // Floating scrollbars allocate zero width; solid ones reserve their actual width.
            let row_height = study_row_height(ui.text_style_height(&egui::TextStyle::Body),
                ui.text_style_height(&egui::TextStyle::Small));
            let max_body_height = (height - 44.0).max(55.0);
            let content_height = result_body_height(rows.len(), row_height, ui.spacing().item_spacing.y);
            let body_height = result_view_height(content_height, max_body_height);
            let vertical_scroll = content_height > max_body_height;
            let scrollbar_width = if vertical_scroll { ui.spacing().scroll.allocated_width() } else { 0.0 };
            let available = usable_table_width(ui.available_rect_before_wrap().width(), scrollbar_width);
            let spacing = ui.spacing().item_spacing.x;
            let logical_widths = column_widths(&layout, available, spacing);
            let widths = gapless_widths(logical_widths, &order, spacing);
            let overflow = needs_horizontal_scroll(&widths, 0.0, available);
            let mut render_table = |ui: &mut egui::Ui| {
                    // Only the table uses zero horizontal cell spacing; the rest of the UI is unchanged.
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let (header_fill, divider) = table_colors(ui.visuals().dark_mode);
                    let header_painter = ui.painter().clone();
                    let mut grid_top = None;
                    let mut grid_edges = Vec::with_capacity(12);
                    let interaction_id = ui.scope_id().with("worklist_columns");
                    let mut builder = TableBuilder::new(ui).id_salt("study_table").striped(true)
                        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                        .auto_shrink([false, true]).min_scrolled_height(0.0)
                        .vscroll(vertical_scroll)
                        .max_scroll_height(body_height);
                    builder = builder.column(Column::exact(widths[0]).clip(true));
                    for i in order {
                        builder = builder.column(Column::exact(widths[i+1]).clip(true));
                    }
                    let body_output = builder.header(TABLE_HEADER_HEIGHT, |mut header| {
                        header.col(|ui| {
                            let cell = ui.max_rect();
                            // Paint one continuous, square-corner band before any header text.
                            // The parent painter spans the inter-cell spacing as well.
                            let band = egui::Rect::from_min_max(cell.min,
                                egui::pos2(cell.left() + table_extent(&widths, 0.0), cell.bottom()));
                            header_painter.rect_filled(band, 0.0, header_fill);
                            grid_top = Some(cell.top());
                            grid_edges.push((cell.right(), divider));
                            let mut all = !rows.is_empty() && rows.iter().all(|s| self.selected.contains(&s.id));
                            if ui.checkbox(&mut all, "").on_hover_text(l.text("Alle auswählen", "Select all")).changed() {
                                for s in &rows {
                                    if all { self.selected.insert(s.id.clone()); } else { self.selected.remove(&s.id); }
                                }
                            }
                        });
                        for i in order {
                            let title = headers[i];
                            header.col(|ui| {
                                let cell = ui.max_rect();
                                header_centers.push((i, cell.center().x));
                                let label = format!("{title}{}", if self.sort == i { if self.ascending { " ▲" } else { " ▼" } } else { "" });
                                // Flat header: full-cell text centered in both axes; no per-title button background.
                                let title_rect = cell.shrink2(egui::vec2(6.0, 0.0));
                                let response = ui.interact(title_rect, interaction_id.with(("title", i)),
                                    egui::Sense::click_and_drag())
                                    .on_hover_text(format!("{title} · {}", l.text("Klicken: sortieren; Ziehen: verschieben", "Click: sort; drag: reorder")));
                                ui.painter().with_clip_rect(title_rect).text(cell.center(),
                                    egui::Align2::CENTER_CENTER, label,
                                    egui::TextStyle::Button.resolve(ui.style()), ui.visuals().text_color());
                                if response.clicked() {
                                    if self.sort == i { self.ascending = !self.ascending; } else { self.sort = i; self.ascending = true; }
                                }
                                if response.drag_started() && active_column.is_none() {
                                    started = Some((i, ColumnGesture::Reorder));
                                }
                                response.context_menu(|ui| {
                                    if ui.button(l.text("Spalten zurücksetzen", "Reset columns")).clicked() {
                                        reset_layout = true;
                                    }
                                });
                                let grip = egui::Rect::from_min_max(
                                    egui::pos2(cell.right() - 6.0, cell.top()),
                                    egui::pos2(cell.right(), cell.bottom()));
                                let handle = ui.interact(grip, interaction_id.with(("resize", i)), egui::Sense::drag());
                                if handle.hovered() && active_column.is_none() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                }
                                if handle.drag_started() && active_column.is_none() {
                                    started = Some((i, ColumnGesture::Resize { width: logical_widths[i+1] }));
                                }
                                let line_color = if active_column == Some(i) || handle.hovered() {
                                    icons::ACTION_BLUE
                                } else { divider };
                                if i != order[10] || active_column == Some(i) || handle.hovered() {
                                    grid_edges.push((cell.right(), line_color));
                                }
                            });
                        }
                    }).body(|body| {
                        body.rows(row_height, rows.len(), |mut row| {
                            let s = &rows[row.index()];
                            row.set_selected(self.selected.contains(&s.id));
                            row.col(|ui| {
                                let mut selected = self.selected.contains(&s.id);
                                if ui.checkbox(&mut selected, "").changed() {
                                    if selected { self.selected.insert(s.id.clone()); } else { self.selected.remove(&s.id); }
                                }
                            });
                            for i in order {
                                row.col(|ui| {
                                let cell = ui.max_rect();
                                // Internal text inset replaces the old gap between data cells.
                                ui.add_space(spacing * 0.5);
                                ui.spacing_mut().item_spacing.x = spacing;
                                match i {
                                0 => {
                                    icons::sex_watermark(ui, cell, s.sex);
                                    ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.spacing_mut().interact_size.y = 12.0;
                                    ui.add(egui::Label::new(egui::RichText::new(&s.patient).strong()).truncate()).on_hover_text(format!("{} · {}", s.patient, match s.sex {
                                        "w" | "f" | "F" => l.text("Weiblich", "Female"),
                                        "m" | "M" => l.text("Männlich", "Male"),
                                        "d" | "D" => l.text("Divers (Demodaten)", "Diverse (demo data)"),
                                        _ => l.text("Unbekannt", "Unknown"),
                                    }));
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        let age = age_on(&s.birth, DEMO_TODAY).map_or_else(
                                            || "—".to_owned(), |age| format!("{age} {}", l.text("J.", "yr")));
                                        let birth = if l == Language::German {
                                            display_birth(&s.birth)
                                        } else { s.birth.clone() };
                                        ui.add(egui::Label::new(egui::RichText::new(format!("*{birth} · {age}")).small()).truncate());

                                    });
                                }); }
                                10 => {
                                let (status, color) = match s.status {
                                    0 => (l.text("✓ Befundet", "✓ Reported"), if ui.visuals().dark_mode { egui::Color32::from_rgb(73,190,115) } else { egui::Color32::from_rgb(15,100,50) }),
                                    1 => (l.text("◯ In Bearbeitung", "◯ In progress"), ui.visuals().hyperlink_color),
                                    _ => (l.text("◷ Ausstehend", "◷ Pending"), if ui.visuals().dark_mode { egui::Color32::from_rgb(185,190,198) } else { egui::Color32::from_rgb(64,72,84) }),
                                };
                                ui.add(egui::Label::new(egui::RichText::new(status).color(color)).truncate()).on_hover_text(status);
                                }
                                _ => cell_text(ui, &key(s, i)),
                                }
                                });
                            }
                        });
                    });
                    // ScrollAreaOutput.inner_rect may describe the pre-shrink viewport.
                    // Explicitly cap the divider extent to the actual results, not the window.
                    if let Some(top) = grid_top {
                        let body = result_grid_body(body_output.inner_rect, top,
                            content_height, body_height);
                        paint_column_grid(&header_painter, top, body, &grid_edges);
                    }
                    if rows.is_empty() {
                        ui.label(l.text("Keine passenden Demo-Studien", "No matching demo studies"));
                    }
            };
            if overflow {
                egui::ScrollArea::horizontal().id_salt("study_horizontal").auto_shrink([false, true])
                    .max_height(height).show(ui, |ui| {
                        ui.set_min_width(table_extent(&widths, 0.0) + scrollbar_width);
                        render_table(ui);
                    });
            } else {
                ui.scope(|ui| render_table(ui));
            }
        });
        if let Some((source, gesture)) = started {
            if let Some(pos) = pointer {
                if pointer_down {
                    self.column_drag = Some(ColumnDrag {
                        source, gesture,
                        origin_x: press_origin.unwrap_or(pos).x,
                        last_x: pos.x,
                        original: layout.clone(),
                        centers: header_centers,
                    });
                    ui.ctx().request_repaint();
                }
            }
        }
        if reset_layout {
            self.column_drag = None;
            layout = ColumnLayout::default();
            finish_layout = true;
        }
        if finish_layout && layout != self.library.columns {
            let mut library = self.library.clone();
            library.columns = layout.clone();
            if let Err(error) = self.commit(library) {
                self.library.columns = layout;
                self.notice = error;
            }
            ui.ctx().request_repaint();
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, l: Language) {
        let width = if self.collapsed { 42.0 } else { (ui.available_width() * 0.14).clamp(170.0, 210.0) };
        egui::Panel::left("worklists").exact_size(width).resizable(false).show(ui, |ui| self.sidebar(ui, l));
        egui::CentralPanel::default().show(ui, |ui| {
            let title = if self.demo { l.text("Fallbesprechung", "Case review") }
                else if self.draft.name.is_empty() { l.text("Neue Suche", "New search") } else { &self.draft.name };
            ui.heading(counted_label(&format!("Worklist – {title}"), self.matching_rows().count()));
            self.criteria(ui, l);
            ui.horizontal(|ui| {
                let buttons = 105.0 + 145.0 + 115.0 + ui.spacing().item_spacing.x * 3.0;
                let width = (ui.available_width() - buttons).max(100.0);
                let response = ui.add_sized([width, 30.0], egui::TextEdit::singleline(&mut self.draft.query)
                    .hint_text(l.text("Patient, ID, Accession …", "Patient, ID, accession …")));
                let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if primary_button(ui, l.text("Suchen", "Search"), 105.0).clicked() || enter { self.search(); }
                if ui.add_sized([145.0, 30.0], egui::Button::new(l.text("Filter speichern", "Save filter"))).clicked() { self.begin_save(false); }
                if ui.add_sized([115.0, 30.0], egui::Button::new(l.text("Zurücksetzen", "Reset"))).clicked() { self.blank(false); }
            });
            if !self.notice.is_empty() { ui.small(&self.notice); }
            self.table(ui, l);
        });
        self.save_window(ui.ctx(), l);
    }
    fn save_window(&mut self,ctx:&egui::Context,l:Language){
        let Some(mut d)=self.dialog.take()else{return;};
        let mut open=true;let mut save=false;let mut cancel=false;
        egui::Window::new(if d.group_only{l.text("Neue Filtergruppe","New filter group")}else{l.text("Filter speichern","Save filter")})
            .id(egui::Id::unique("save_filter")).open(&mut open).collapsible(false).resizable(false).show(ctx,|ui|{
                ui.set_min_width(340.0);
                if !d.group_only{ui.label(l.text("Filtername","Filter name"));ui.text_edit_singleline(&mut d.name);
                    ui.label(l.text("Gruppe","Group"));
                    let label=d.group.and_then(|i|self.library.groups.get(i)).map(|g|g.name.as_str()).unwrap_or(l.text("Neue Gruppe","New group"));
                    egui::ComboBox::from_id_salt("save_group").selected_text(label).show_ui(ui,|ui|{
                        for (i,g) in self.library.groups.iter().enumerate(){ui.selectable_value(&mut d.group,Some(i),&g.name);}
                        ui.selectable_value(&mut d.group,None,l.text("+ Neue Gruppe","+ New group"));
                    });
                    ui.checkbox(&mut d.favorite,l.text("Als Favorit anzeigen","Show as favorite"));
                }
                if d.group.is_none(){ui.label(l.text("Gruppenname","Group name"));ui.text_edit_singleline(&mut d.new_group);}
                ui.small(l.text("Nur synthetische Testdaten eingeben. Lokale Speicherung.","Enter synthetic test data only. Stored locally."));
                if !d.error.is_empty(){ui.colored_label(ui.visuals().error_fg_color,&d.error);}
                ui.horizontal(|ui|{save=ui.button(l.text("Speichern","Save")).clicked();cancel=ui.button(l.text("Abbrechen","Cancel")).clicked();});
            });
        if cancel||!open{return;}
        if save{
            match self.save_dialog(&d,l){
                Ok(())=>return,
                Err(e)=>d.error=e,
            }
        }
        self.dialog=Some(d);
    }
    fn save_dialog(&mut self,d:&SaveDialog,l:Language)->Result<(),String>{
        let name=d.name.trim();let new_group=d.new_group.trim();
        if (!d.group_only&&name.is_empty())||(d.group.is_none()&&new_group.is_empty()){
            return Err(l.text("Bitte einen Namen eingeben.","Please enter a name.").into());
        }
        let mut library=self.library.clone();
        let i=if let Some(i)=d.group{i}else{
            if library.groups.iter().any(|g|g.name.eq_ignore_ascii_case(new_group)){return Err(l.text("Gruppe existiert bereits.","Group already exists.").into());}
            library.groups.push(Group{name:new_group.into(),filters:Vec::new()});library.groups.len()-1
        };
        if d.group_only{self.commit(library)?;self.notice=l.text("Gruppe gespeichert","Group saved").into();return Ok(());}
        let group=&mut library.groups[i];
        let existing=group.filters.iter().position(|f|f.name.eq_ignore_ascii_case(name));
        if existing.is_some_and(|j|self.active!=Some((i,j))){return Err(l.text("Filtername in dieser Gruppe bereits vorhanden.","Filter name already exists in this group.").into());}
        let mut filter=self.draft.clone();filter.name=name.into();filter.favorite=d.favorite;
        let j=if let Some(j)=existing{group.filters[j]=filter;j}else{group.filters.push(filter);group.filters.len()-1};
        self.commit(library)?;
        self.open_filter((i,j));self.notice=l.text("Filter lokal gespeichert","Filter saved locally").into();Ok(())
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn summary_uses_applied_values_only() {
        let mut f = Library::default().groups[0].filters[0].clone();
        let text = filter_summary(&f, Language::German);
        assert_eq!(text, "Modalität = CT UND Zeitraum = heute");
        assert!(!text.contains("Accession Number"));
        f.any = true;
        f.query = "TEST-04".into();
        let text = filter_summary(&f, Language::English);
        assert!(text.contains("Modality = CT OR Date = today"));
        assert!(text.contains("Free text: TEST-04"));
    }

    #[test]
    fn age_respects_birthdays_and_invalid_dates() {
        assert_eq!(age_on("1980-12-05", DEMO_TODAY), Some(45));
        assert_eq!(age_on("1980-12-04", DEMO_TODAY), Some(46));
        assert_eq!(age_on("2026-12-04", DEMO_TODAY), Some(0));
        assert_eq!(age_on("2026-12-05", DEMO_TODAY), None);
        assert_eq!(age_on("1900-02-29", DEMO_TODAY), None);
        assert_eq!(age_on("2000-02-29", "2026-02-28"), Some(25));
        assert_eq!(age_on("2000-02-29", "2026-03-01"), Some(26));
        assert_eq!(display_birth("1980-03-10"), "10.03.1980");
    }

    #[test]
    fn empty_and_free_text_only_summary() {
        let mut f = Filter::default();
        assert_eq!(filter_summary(&f, Language::German), "Keine Suchkriterien");
        f.query = "TEST-04".into();
        assert_eq!(filter_summary(&f, Language::English), "Free text: TEST-04");
    }

    #[test]
    fn widths_distribute_space_without_squeezing_columns() {
        let layout = ColumnLayout::default();
        let small = column_widths(&layout, 600.0, 7.0);
        assert_eq!(small, MIN_COLUMN_WIDTHS);
        let large = column_widths(&layout, 1900.0, 7.0);
        assert!((large.iter().sum::<f32>() + 77.0 - 1900.0).abs() < 0.1);
        assert!(large[1] > small[1]);
        assert_eq!(large[0], small[0]);
    }

    #[test]
    fn result_height_follows_rows_without_trailing_spacing() {
        assert_eq!(result_body_height(0, 40.0, 4.0), 0.0);
        assert_eq!(result_body_height(1, 40.0, 4.0), 40.0);
        let six = result_body_height(6, 40.0, 4.0);
        assert_eq!(six, 260.0);
        assert_eq!(result_view_height(six, 750.0), six);
        assert_eq!(result_view_height(result_body_height(1000, 40.0, 4.0), 750.0), 750.0);
        assert_eq!(result_view_height(40.0, -10.0), 0.0);
    }

    #[test]
    fn column_grid_ends_at_last_row_or_viewport_limit() {
        let body = egui::Rect::from_min_max(egui::pos2(10.0, 53.0), egui::pos2(600.0, 800.0));
        let short = result_grid_body(body, 20.0, 260.0, 260.0);
        assert_eq!(short.bottom(), 313.0);
        let long = result_grid_body(body, 20.0, 44000.0, 700.0);
        assert_eq!(long.bottom(), 753.0);
        let empty = result_grid_body(body, 20.0, 0.0, 0.0);
        assert_eq!(empty.bottom(), 49.0);
        let viewport_limited = result_grid_body(body, 20.0, 44000.0, 900.0);
        assert_eq!(viewport_limited.bottom(), 800.0);
    }

    #[test]
    fn grid_segments_are_continuous_and_exclude_offscreen_boundaries() {
        let viewport = egui::Rect::from_min_max(egui::pos2(10.0, 20.0), egui::pos2(600.0, 800.0));
        assert_eq!(grid_segment(200.0, 20.0, viewport),
            Some([egui::pos2(199.5, 20.0), egui::pos2(199.5, 800.0)]));
        assert_eq!(grid_segment(-30.0, 20.0, viewport), None);
        assert_eq!(grid_segment(700.0, 20.0, viewport), None);
        assert_eq!(grid_segment(200.0, 800.0, viewport), None);
    }

    #[test]
    fn gapless_cells_preserve_width_and_overflow_after_reordering() {
        let mut layout = ColumnLayout::default();
        for available in [600.0, 1700.0] {
            layout.move_column(0, 10);
            let original = column_widths(&layout, available, 7.0);
            let drawn = gapless_widths(original, &layout.order, 7.0);
            assert!((table_extent(&original, 7.0) - table_extent(&drawn, 0.0)).abs() < 0.1);
            assert_eq!(needs_horizontal_scroll(&original, 7.0, available),
                needs_horizontal_scroll(&drawn, 0.0, available));
            let last = layout.order[10] + 1;
            assert_eq!(drawn[last], original[last] + 3.5);
        }
    }

    #[test]
    fn fills_actual_available_width_with_and_without_scrollbar() {
        let layout = ColumnLayout::default();
        for scrollbar in [0.0, 16.0] {
            let available = usable_table_width(1600.0, scrollbar);
            let widths = column_widths(&layout, available, 7.0);
            assert!((table_extent(&widths, 7.0) - available).abs() < 0.1);
            assert!(!needs_horizontal_scroll(&widths, 7.0, available));
            assert_eq!(widths[5], 60.0);
        }
    }

    #[test]
    fn fixed_columns_fill_right_edge_without_overwriting_preferences() {
        let mut layout = ColumnLayout::default();
        for i in 0..11 { layout.widths[i] = Some(MIN_COLUMN_WIDTHS[i+1]); }
        layout.move_column(0, 10);
        let widths = column_widths(&layout, 1700.0, 7.0);
        assert!((table_extent(&widths, 7.0) - 1700.0).abs() < 0.1);
        assert!(widths[1] > MIN_COLUMN_WIDTHS[1]);
        assert_eq!(layout.widths[0], Some(MIN_COLUMN_WIDTHS[1]));
        let narrow = column_widths(&layout, 600.0, 7.0);
        assert_eq!(narrow, MIN_COLUMN_WIDTHS);
        assert!(needs_horizontal_scroll(&narrow, 7.0, 600.0));
    }

    #[test]
    fn counts_follow_applied_filters_and_demo_scope() {
        let mut state = Worklist::new(None);
        assert_eq!(counted_label("Worklist – CT heute", state.matching_rows().count()), "Worklist – CT heute [6]");
        let saved = state.library.groups[0].filters[0].clone();
        assert_eq!(counted_label(&saved.name, state.count(&saved)), "CT heute [6]");
        state.draft.query = "TEST-04".into();
        assert_eq!(state.matching_rows().count(), 6);
        state.search();
        assert_eq!(state.matching_rows().count(), 1);
        assert_eq!(state.count(&saved), 6);
        state.draft.query = "NO-MATCH".into();
        state.search();
        assert_eq!(counted_label("CT heute", state.matching_rows().count()), "CT heute [0]");
        state.blank(true);
        assert_eq!(state.demo_count(), 3);
        assert_eq!(state.matching_rows().count(), state.demo_count());
    }

    #[test]
    fn patient_row_height_reserves_both_lines() {
        assert_eq!(study_row_height(14.0, 12.0), 40.0);
        assert!(study_row_height(20.0, 16.0) >= 46.0);
        assert!(study_row_height(14.0, 8.0) >= 36.0);
    }

    #[test]
    fn full_hd_default_fits_without_horizontal_scroll() {
        let layout = ColumnLayout::default();
        for screen_width in [1920.0, 1536.0] {
            let available = usable_table_width(screen_width - 210.0 - 40.0, 16.0);
            let widths = column_widths(&layout, available, 7.0);
            assert!(!needs_horizontal_scroll(&widths, 7.0, available));
        }
        let widths = column_widths(&layout, 600.0, 7.0);
        assert!(needs_horizontal_scroll(&widths, 7.0, 600.0));
    }

    #[test]
    fn live_resize_is_relative_to_original_width_and_clamped() {
        let drag = ColumnDrag {
            source: 2, gesture: ColumnGesture::Resize { width: 80.0 },
            origin_x: 100.0, last_x: 100.0,
            original: ColumnLayout::default(), centers: vec![],
        };
        assert_eq!(drag.preview(120.0).widths[2], Some(100.0));
        assert_eq!(drag.preview(140.0).widths[2], Some(120.0));
        assert_eq!(drag.preview(100.0).widths[2], None);
        assert_eq!(drag.preview(0.0).widths[2], Some(MIN_COLUMN_WIDTHS[3]));
        assert_eq!(drag.preview(2000.0).widths[2], Some(900.0));
        assert_eq!(drag.original, ColumnLayout::default());
    }

    #[test]
    fn live_reorder_crosses_centers_and_can_return_to_original_order() {
        let drag = ColumnDrag {
            source: 1, gesture: ColumnGesture::Reorder,
            origin_x: 150.0, last_x: 150.0,
            original: ColumnLayout::default(),
            centers: vec![(0,50.0),(1,150.0),(2,250.0),(3,350.0)],
        };
        assert_eq!(&drag.preview(249.0).order[..4], &[0,1,2,3]);
        assert_eq!(&drag.preview(251.0).order[..4], &[0,2,1,3]);
        assert_eq!(&drag.preview(351.0).order[..4], &[0,2,3,1]);
        assert_eq!(&drag.preview(49.0).order[..4], &[1,0,2,3]);
        assert_eq!(drag.preview(150.0), drag.original);
    }

    #[test]
    fn column_order_width_and_migration() {
        let mut layout = ColumnLayout::default();
        layout.move_column(0, 3);
        assert_eq!(&layout.order[..4], &[1,2,3,0]);
        layout.move_column(0, 1);
        assert_eq!(layout.order, DEFAULT_ORDER);
        layout.widths[2] = Some(120.0);
        assert_eq!(column_widths(&layout, 1600.0, 7.0)[3], 120.0);
        let mut invalid = layout.clone();
        invalid.order[0] = 999;
        invalid.widths[2] = Some(1.0);
        invalid.validate();
        assert_eq!(invalid.order, DEFAULT_ORDER);
        assert_eq!(invalid.widths[2], Some(MIN_COLUMN_WIDTHS[3]));
        let old: Library = serde_json::from_str(r#"{"groups":[],"dark":true}"#).unwrap();
        assert_eq!(old.columns, ColumnLayout::default());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worklists.json");
        let library = Library { columns: layout.clone(), ..Library::default() };
        save_library(&path, &library).unwrap();
        assert_eq!(load_library(&path).unwrap().columns, layout);
    }

    #[test]
    fn saved_lists_collapse_and_new_search_opens() {
        let mut state = Worklist::new(None);
        assert!(!state.criteria_open);
        state.blank(false);
        assert!(state.criteria_open);
        state.open_filter((0, 0));
        assert!(!state.criteria_open);
    }

    #[test]
    fn demo_filters_and_logic(){
        let rows=demo_studies();let mut f=Library::default().groups[0].filters[0].clone();
        assert_eq!(rows.iter().filter(|r|r.accepts(&f)).count(),6);
        f.criteria=vec![Criterion::new(Field::Modality,"CT"),Criterion::new(Field::Service,"Notaufnahme")];
        assert_eq!(rows.iter().filter(|r|r.accepts(&f)).count(),3);
        f.any=true;assert_eq!(rows.iter().filter(|r|r.accepts(&f)).count(),8);
        f.query="TEST-04".into();assert_eq!(rows.iter().filter(|r|r.accepts(&f)).count(),1);
    }
    #[test]
    fn library_round_trip(){
        let dir=tempfile::tempdir().unwrap();let path=dir.path().join("worklists.json");
        let mut library=Library::default();library.groups.push(Group{name:"Custom".into(),filters:vec![preset("Example",vec![Criterion::new(Field::Modality,"MR")],true)]});
        library.dark=Some(false);save_library(&path,&library).unwrap();
        let loaded=load_library(&path).unwrap();assert_eq!(loaded.groups.last().unwrap().name,"Custom");assert!(loaded.groups.last().unwrap().filters[0].favorite);assert_eq!(loaded.dark,Some(false));
    }
    #[test]
    fn malformed_library_not_overwritten(){
        let dir=tempfile::tempdir().unwrap();let path=dir.path().join("worklists.json");
        fs::write(&path,b"invalid").unwrap();let mut state=Worklist::new(Some(path.clone()));
        state.set_preferences(false,Language::English);assert_eq!(fs::read(path).unwrap(),b"invalid");
    }
}
