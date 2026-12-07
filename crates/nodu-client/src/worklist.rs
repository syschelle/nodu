use crate::{config::Language, icons};
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet}, fs, io, io::Write, path::{Path, PathBuf}};

const DEMO_TODAY: &str = "2026-12-04";
const DEMO_YESTERDAY: &str = "2026-12-03";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
enum Field { Modality, Date, Accession, Service, Physician, Location, Patient, PatientId, Description, Birth, Sex, NameOrPid, Issuer, StudyUid, SourceAet, Archive, Status }
impl Field {
    const ALL: [Self; 17] = [Self::NameOrPid, Self::Issuer, Self::Birth, Self::Date, Self::Modality, Self::Accession, Self::StudyUid, Self::SourceAet, Self::Archive, Self::Status, Self::Service, Self::Physician, Self::Location, Self::Patient, Self::PatientId, Self::Description, Self::Sex];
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
            Self::NameOrPid => l.text("Name oder PID", "Name or PID"),
            Self::Issuer => l.text("Aussteller der PID", "Issuer of PID"),
            Self::StudyUid => l.text("Studien-UID", "Study UID"),
            Self::SourceAet => l.text("Quell-AET", "Source AET"),
            Self::Archive => l.text("Archiv", "Archive"),
            Self::Status => l.text("Studienstatus", "Study status"),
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
    #[serde(default)]
    description: String,
    criteria: Vec<Criterion>,
    any: bool,
    query: String,
    favorite: bool,
}
#[derive(Clone, Serialize, Deserialize, Debug)]
struct Group { name: String, filters: Vec<Filter> }
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
struct Library {
    groups: Vec<Group>, dark: Option<bool>, language: Option<Language>, columns: ColumnLayout,
    search_fields: Vec<Field>,
}

fn default_search_fields() -> Vec<Field> {
    vec![Field::NameOrPid, Field::Issuer, Field::Birth, Field::Date, Field::Modality,
        Field::Accession, Field::StudyUid, Field::SourceAet, Field::Archive, Field::Status]
}

fn normalize_search_fields(fields: &mut Vec<Field>) {
    let mut seen = Vec::new();
    fields.retain(|field| {
        if seen.contains(field) { false } else { seen.push(*field); true }
    });
    if fields.is_empty() { *fields = default_search_fields(); }
}

fn preset(name: &str, criteria: Vec<Criterion>, favorite: bool) -> Filter {
    Filter { name: name.into(), criteria, favorite, ..Filter::default() }
}
impl Default for Library {
    fn default() -> Self {
        let c = Criterion::new;
        Self { dark: None, language: None, columns: ColumnLayout::default(), search_fields: default_search_fields(), groups: vec![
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
            normalize_search_fields(&mut library.search_fields);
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
    patient: String, patient_id: String, id: String, modality: &'static str, date: &'static str,
    time: &'static str, accession: String, description: &'static str,
    service: &'static str, physician: &'static str, location: &'static str,
    birth: String, sex: &'static str, status: usize,
    series: u32, instances: u32,
    study_uid: String, issuer: &'static str, source_aet: &'static str, archive: &'static str,
}
impl Study {
    fn value(&self, field: Field) -> &str {
        match field {
            Field::Patient => &self.patient, Field::PatientId => &self.patient_id, Field::Modality => self.modality,
            Field::Date => self.date, Field::Accession => &self.accession, Field::Service => self.service,
            Field::Physician => self.physician, Field::Location => self.location, Field::Description => self.description,
            Field::Birth => &self.birth, Field::Sex => self.sex,
            Field::NameOrPid => &self.patient, Field::Issuer => self.issuer,
            Field::StudyUid => &self.study_uid, Field::SourceAet => self.source_aet,
            Field::Archive => self.archive, Field::Status => match self.status { 0 => "reported", 1 => "in_progress", _ => "pending" },
        }
    }
    fn matches(&self, c: &Criterion) -> bool {
        let raw = c.value.trim().to_lowercase();
        let normalized = if matches!(c.field, Field::Date | Field::Birth) {
            normalize_date_input(&raw)
        } else { raw.clone() };
        let b = if c.field == Field::Date {
            match normalized.as_str() { "today" | "heute" => DEMO_TODAY, "yesterday" | "gestern" => DEMO_YESTERDAY, _ => normalized.as_str() }
        } else { normalized.as_str() };
        let compare = |value: &str| {
            let a = value.to_lowercase();
            match c.op { Op::Equal => a == b, Op::Contains => a.contains(b), Op::NotEqual => a != b, Op::StartsWith => a.starts_with(b) }
        };
        if c.field == Field::NameOrPid {
            if c.op == Op::NotEqual { compare(&self.patient) && compare(&self.patient_id) }
            else { compare(&self.patient) || compare(&self.patient_id) }
        } else { compare(self.value(c.field)) }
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
        ("CT",DEMO_TODAY,"09:18","CT Halswirbelsäule mit multiplanarer Rekonstruktion","Traumatologie","Dr. Demo B","Station T4"),
        ("CT",DEMO_TODAY,"09:26","CT Abdomen","Innere Medizin","Dr. Demo D","Station B2"),
        ("MR",DEMO_TODAY,"09:34","MR Knie","Chirurgie","Dr. Demo B","Station C3"),
        ("CT",DEMO_TODAY,"09:41","CT Thorax","Notaufnahme","Dr. Demo A","Schockraum 2"),
        ("CR",DEMO_TODAY,"09:49","CR Hand","Notaufnahme","Dr. Demo A","Aufnahme 1"),
        ("CT",DEMO_YESTERDAY,"14:06","CT Lunge","Onkologie","Dr. Demo E","Station O2"),
        ("MR",DEMO_YESTERDAY,"15:22","MR Wirbelsäule","Neurologie","Dr. Demo C","Station N1"),
    ].into_iter().enumerate().map(|(i,(modality,date,time,description,service,physician,location))| {
        // Separate synthetic patient identity from the unique study key.
        let patient = if matches!(i, 5 | 10) { 3 } else { i };
        Study {
            patient: format!("Demo, Patient {:02}",patient+1), patient_id: format!("TEST-{:02}",patient+1),
            id: format!("STUDY-{:02}",i+1), modality,date,time,
            accession:format!("ACC-TEST-{:02}",i+1),description,service,physician,location,
            birth:format!("1980-03-{:02}",patient+10),
            sex:if patient == 3 {"d"} else if patient.is_multiple_of(2) {"w"} else {"m"},status:i%3,
            // Synthetic counters only, corresponding to the approved demo mockup.
            series: [5,6,4,4,2,8,5,4,6,2,5,3][i],
            instances: [143,210,126,98,2,256,120,112,67,3,155,90][i],
            study_uid: format!("2.25.1000000000000000000000000000000000{:02}", i + 1),
            issuer: "DEMO",
            source_aet: match modality { "CT" => "DEMO_CT", "MR" => "DEMO_MR", _ => "DEMO_CR" },
            archive: if date == DEMO_TODAY { "RAD Archiv" } else { "Demo Archiv" }
        }
    }).collect()
}

fn normalize_date_input(value: &str) -> String {
    // ISO is unambiguous. German dotted and US slash dates are also accepted.
    for pattern in ["%Y-%m-%d", "%d.%m.%Y", "%m/%d/%Y"] {
        if let Ok(date) = chrono::NaiveDate::parse_from_str(value.trim(), pattern) {
            return date.format("%Y-%m-%d").to_string();
        }
    }
    value.trim().to_owned()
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

fn date_locale(value: Option<&str>, language: Language) -> chrono::Locale {
    value.and_then(|s| {
        let normalized = s.split('.').next().unwrap_or(s).replace('-', "_");
        chrono::Locale::try_from(normalized.as_str()).ok()
    }).filter(|locale| *locale != chrono::Locale::POSIX)
      .unwrap_or(match language {
        Language::German => chrono::Locale::de_DE,
        Language::English => chrono::Locale::en_GB,
    })
}

fn display_date(value: &str, locale: chrono::Locale) -> String {
    parse_date(value).and_then(|(y,m,d)| chrono::NaiveDate::from_ymd_opt(y as i32,m,d))
        .map_or_else(String::new, |date| {
            if locale == chrono::Locale::de_DE { date.format("%d.%m.%Y").to_string() }
            else { date.format_localized("%x", locale).to_string() }
        })
}

struct PatientGroup<'a> {
    patient: &'a Study,
    studies: Vec<&'a Study>,
}

// Preserve the first occurrence of each patient in the already sorted result set.
fn group_patients(rows: &[Study]) -> Vec<PatientGroup<'_>> {
    let mut groups: Vec<PatientGroup<'_>> = Vec::new();
    let mut indices = BTreeMap::new();
    for study in rows {
        let index = *indices.entry(study.patient_id.as_str()).or_insert_with(|| {
            groups.push(PatientGroup { patient: study, studies: Vec::new() });
            groups.len() - 1
        });
        groups[index].studies.push(study);
    }
    groups
}

#[derive(Clone, Copy)]
enum VisibleRow<'a> { Patient(usize), Study(&'a Study) }

fn visible_rows<'a>(groups: &[PatientGroup<'a>], collapsed: &BTreeSet<String>) -> Vec<VisibleRow<'a>> {
    let mut result = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        result.push(VisibleRow::Patient(index));
        if !collapsed.contains(&group.patient.patient_id) {
            result.extend(group.studies.iter().map(|&s| VisibleRow::Study(s)));
        }
    }
    result
}

fn selection_state(studies: &[&Study], selected: &BTreeSet<String>) -> (bool, bool) {
    let count = studies.iter().filter(|s| selected.contains(&s.id)).count();
    (count != 0 && count == studies.len(), count != 0 && count < studies.len())
}

fn select_studies(studies: &[&Study], selected: &mut BTreeSet<String>, checked: bool) {
    for s in studies {
        if checked { selected.insert(s.id.clone()); } else { selected.remove(&s.id); }
    }
}

fn patient_color(dark: bool) -> egui::Color32 {
    if dark { egui::Color32::from_rgb(25, 50, 70) }
    else { egui::Color32::from_rgb(211, 228, 244) }
}

fn study_status(s: &Study, l: Language, dark: bool, link: egui::Color32) -> (&'static str, egui::Color32) {
    match s.status {
        0 => (l.text("✓ Befundet", "✓ Reported"), if dark { egui::Color32::from_rgb(73,190,115) } else { egui::Color32::from_rgb(15,100,50) }),
        1 => (l.text("◯ In Bearbeitung", "◯ In progress"), link),
        _ => (l.text("◷ Ausstehend", "◷ Pending"), if dark { egui::Color32::from_rgb(185,190,198) } else { egui::Color32::from_rgb(64,72,84) }),
    }
}

fn tooltip_widths(natural: [f32; 3], max_width: f32) -> [f32; 3] {
    [natural[0], natural[1].min((max_width - natural[0] - natural[2] - 16.0).max(40.0)), natural[2]]
}

// add_sized centers its contents by default. Reserve the measured column
// width in a left-aligned child so short and wrapped descriptions share
// the same text origin without moving the following status column.
fn tooltip_description(ui: &mut egui::Ui, width: f32, font: &egui::FontId,
    description: &str) -> egui::Response {
    ui.allocate_ui_with_layout(egui::vec2(width, font.size),
        egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(width);
            ui.add(egui::Label::new(egui::RichText::new(description).font(font.clone()))
                .halign(egui::Align::Min).wrap())
        }).inner
}

const PATIENT_HOVER_DELAY: f64 = 0.5;

struct PatientHover {
    patient_id: String,
    since: f64,
    anchor: egui::Pos2,
    popup: Option<egui::Rect>,
}

impl PatientHover {
    fn remaining(&self, now: f64) -> f64 {
        (PATIENT_HOVER_DELAY - (now - self.since)).max(0.0)
    }
    fn contains_popup(&self, pointer: egui::Pos2) -> bool {
        self.popup.is_some_and(|rect| rect.expand(5.0).contains(pointer))
    }
}

fn study_count_label(count: usize, l: Language) -> String {
    format!("{count} {}", if count == 1 { l.text("Studie", "study") } else { l.text("Studien", "studies") })
}

struct TooltipStyle {
    locale: chrono::Locale,
    font: egui::FontId,
    dark: bool,
    link: egui::Color32,
}

fn patient_tooltip(painter: &egui::Painter, id: egui::Id, anchor: egui::Pos2,
    studies: &[&Study], l: Language, style: &TooltipStyle) -> Option<egui::Rect> {
    let TooltipStyle { locale, font, dark, link } = style;
    let ctx = painter.ctx();
    let mut ordered = studies.to_vec();
    ordered.sort_by(|a, b| (a.date, a.time, &a.id).cmp(&(b.date, b.time, &b.id)));
    let entries: Vec<_> = ordered.iter().map(|s| {
        let (status, color) = study_status(s, l, *dark, *link);
        (format!("{}  {}", display_date(s.date, *locale), s.time), s.description, status, color)
    }).collect();
    let measure = |text: &str| ctx.fonts_mut(|fonts|
        fonts.layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE).size().x);
    let mut natural = [0.0_f32; 3];
    for (date, desc, status, _) in &entries {
        for (i, text) in [date.as_str(), *desc, *status].into_iter().enumerate() {
            natural[i] = natural[i].max(measure(text));
        }
    }
    let max = (ctx.content_rect().width() - 32.0).max(160.0);
    let widths = tooltip_widths(natural, max);
    let width = (widths.iter().sum::<f32>() + 16.0).max(measure(&study_count_label(studies.len(), l)));
    // A row consists of multiple independent widgets; do not use their union's
    // widget ID to decide hover eligibility. The caller owns hover and dwell.
    egui::Tooltip::always_open(ctx.clone(), painter.layer_id(), id, anchor)
        .gap(2.0).width(width).show(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 2.0);
        ui.spacing_mut().interact_size.y = 0.0;
        ui.set_max_width(width);
        ui.small(study_count_label(studies.len(), l));
        egui::ScrollArea::vertical().id_salt("patient_studies_tooltip")
            .max_height((8.0 * (font.size + 5.0)).min(ui.ctx().content_rect().height() * 0.6))
            .auto_shrink([true, true]).show(ui, |ui| {
                for (date, desc, status, color) in &entries {
                    ui.horizontal_top(|ui| {
                        ui.add_sized([widths[0], font.size], egui::Label::new(egui::RichText::new(date).font(font.clone()).weak()).wrap());
                        tooltip_description(ui, widths[1], font, desc);
                        ui.add_sized([widths[2], font.size], egui::Label::new(egui::RichText::new(*status).font(font.clone()).color(*color)).wrap());
                    });
                }
            });
    }).map(|output| output.response.rect)
}

fn status_option(value: &str, l: Language) -> &str {
    match value {
        "reported" => l.text("Befundet", "Reported"),
        "in_progress" => l.text("In Bearbeitung", "In progress"),
        "pending" => l.text("Ausstehend", "Pending"),
        "" => l.text("Alle Studien", "All studies"),
        _ => value,
    }
}

fn quick_value(filter: &Filter, field: Field) -> String {
    filter.criteria.iter().find(|c| c.field == field)
        .map_or_else(String::new, |c| c.value.clone())
}

fn set_quick_value(filter: &mut Filter, field: Field, value: String) {
    if let Some(criterion) = filter.criteria.iter_mut().find(|c| c.field == field) {
        criterion.value = value;
    } else if !value.is_empty() {
        let op = if field == Field::NameOrPid { Op::Contains } else { Op::Equal };
        filter.criteria.push(Criterion { field, op, value });
    }
}

fn quick_dropdown(ui: &mut egui::Ui, value: &mut String, options: &[&str], field: Field, l: Language) {
    let selected = if field == Field::Status { status_option(value, l) }
        else if value.is_empty() { l.text("Alle", "All") } else { value.as_str() };
    egui::ComboBox::from_id_salt("value").width((ui.available_width() - 18.0).max(60.0))
        .selected_text(selected.to_owned()).show_ui(ui, |ui| {
            for &option in options {
                let label = if field == Field::Status { status_option(option, l) }
                    else if option.is_empty() { l.text("Alle", "All") } else { option };
                ui.selectable_value(value, option.to_owned(), label);
            }
        });
}

fn date_control(ui: &mut egui::Ui, value: &mut String, field: Field, l: Language, locale: chrono::Locale) {
    use chrono::Datelike;
    ui.horizontal(|ui| {
        let width = (ui.available_width() - 52.0).max(45.0);
        ui.add(egui::TextEdit::singleline(value).desired_width(width)
            .hint_text(l.text("Datum (z. B. 04.12.2026)", "Date (YYYY-MM-DD)")));
        let response = ui.button(l.text("Kal.", "Cal.")).on_hover_text(l.text("Datum auswählen", "Choose date"));
        let id = response.id.with("month");
        let fallback = chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        let initial = chrono::NaiveDate::parse_from_str(&normalize_date_input(value), "%Y-%m-%d").unwrap_or(fallback);
        let mut month = ui.ctx().data(|data| data.get_temp::<(i32,u32)>(id)).unwrap_or((initial.year(), initial.month()));
        if response.clicked() { month = (initial.year(), initial.month()); }
        let mut chosen = None;
        egui::Popup::menu(&response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut month.0).range(1900..=2100).speed(1.0));
                egui::ComboBox::from_id_salt("month_select").selected_text(
                    chrono::NaiveDate::from_ymd_opt(month.0, month.1, 1).unwrap().format_localized("%B", locale).to_string()
                ).show_ui(ui, |ui| {
                    for m in 1..=12 {
                        let label = chrono::NaiveDate::from_ymd_opt(month.0, m, 1).unwrap().format_localized("%B", locale).to_string();
                        ui.selectable_value(&mut month.1, m, label);
                    }
                });
            });
            let first = chrono::NaiveDate::from_ymd_opt(month.0, month.1, 1).unwrap();
            let offset = first.weekday().num_days_from_monday() as usize;
            egui::Grid::new("days").spacing([3.0, 3.0]).show(ui, |ui| {
                for day in l.text("Mo Di Mi Do Fr Sa So", "Mo Tu We Th Fr Sa Su").split_whitespace() { ui.small(day); }
                ui.end_row();
                for slot in 0_usize..42 {
                    let date = slot.checked_sub(offset).and_then(|d| chrono::NaiveDate::from_ymd_opt(month.0, month.1, d as u32 + 1));
                    if let Some(date) = date {
                        if ui.selectable_label(date == initial, date.day().to_string()).clicked() {
                            chosen = Some(date.format("%Y-%m-%d").to_string());
                        }
                    } else { ui.label(""); }
                    if slot % 7 == 6 { ui.end_row(); }
                }
            });
            if field == Field::Date {
                ui.horizontal(|ui| {
                    if ui.button(l.text("Heute", "Today")).clicked() { chosen = Some("today".into()); }
                    if ui.button(l.text("Gestern", "Yesterday")).clicked() { chosen = Some("yesterday".into()); }
                });
            }
            if ui.button(l.text("Leeren", "Clear")).clicked() { chosen = Some(String::new()); }
        });
        ui.ctx().data_mut(|data| data.insert_temp(id, month));
        if let Some(date) = chosen {
            *value = date;
            egui::Popup::close_all(ui.ctx());
        }
    });
}

fn quick_field(ui: &mut egui::Ui, filter: &mut Filter, field: Field, l: Language, locale: chrono::Locale) -> bool {
    let mut value = quick_value(filter, field);
    let original = value.clone();
    let mut enter = false;
    ui.push_id(field.label(Language::English), |ui| {
        ui.small(if field == Field::Date { l.text("Studiendatum", "Study date") } else { field.label(l) });
        match field {
            Field::Modality => quick_dropdown(ui, &mut value, &["", "CT", "CR", "MR", "DX", "US", "MG", "NM", "PT", "XA"], field, l),
            Field::Archive => quick_dropdown(ui, &mut value, &["", "RAD Archiv", "Demo Archiv"], field, l),
            Field::SourceAet => quick_dropdown(ui, &mut value, &["", "DEMO_CT", "DEMO_MR", "DEMO_CR"], field, l),
            Field::Status => quick_dropdown(ui, &mut value, &["", "reported", "in_progress", "pending"], field, l),
            Field::Birth | Field::Date => date_control(ui, &mut value, field, l, locale),
            _ => {
                let response = ui.add(egui::TextEdit::singleline(&mut value).desired_width(f32::INFINITY).hint_text(field.label(l)));
                enter = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            }
        }
    });
    if value != original { set_quick_value(filter, field, value); }
    enter
}

fn filter_summary(f: &Filter, l: Language) -> String {
    let parts: Vec<_> = f.criteria.iter().filter(|c| !c.value.trim().is_empty()).map(|c| {
        let value = if c.field == Field::Date {
            match c.value.trim().to_lowercase().as_str() {
                "today" | "heute" => l.text("heute", "today").to_owned(),
                "yesterday" | "gestern" => l.text("gestern", "yesterday").to_owned(),
                _ => c.value.trim().to_owned(),
            }
        } else if c.field == Field::Status { status_option(c.value.trim(), l).to_owned() }
            else { c.value.trim().to_owned() };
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

// Physical checkbox column is pinned. Logical data columns:
// name/description, modality/patient ID, date+time, accession, service,
// physician, location, status, series/instances.
const COLUMN_COUNT: usize = 9;
const DEFAULT_ORDER: [usize; COLUMN_COUNT] = [0,1,2,3,4,5,6,7,8];
const MIN_COLUMN_WIDTHS: [f32; COLUMN_COUNT + 1] = [46.0,310.0,88.0,124.0,100.0,100.0,96.0,88.0,128.0,112.0];
const COLUMN_WEIGHTS: [f32; COLUMN_COUNT + 1] = [0.0,3.8,0.0,0.4,0.6,1.3,1.0,1.0,0.5,0.4];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "StoredColumnLayout")]
struct ColumnLayout {
    order: [usize; COLUMN_COUNT],
    widths: [Option<f32>; COLUMN_COUNT],
}

// Accept older saved 11-column layouts without invalidating the whole worklist
// library. Only the obsolete column layout is reset; filters/preferences survive.
#[derive(Deserialize, Default)]
#[serde(default)]
struct StoredColumnLayout {
    order: Vec<usize>,
    widths: Vec<Option<f32>>,
}
impl From<StoredColumnLayout> for ColumnLayout {
    fn from(stored: StoredColumnLayout) -> Self {
        match (stored.order.try_into(), stored.widths.try_into()) {
            (Ok(order), Ok(widths)) => Self { order, widths },
            _ => Self::default(),
        }
    }
}

impl Default for ColumnLayout {
    fn default() -> Self { Self { order: DEFAULT_ORDER, widths: [None; COLUMN_COUNT] } }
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
    edges: &[(f32, egui::Color32)], patient_bands: &[(f32, f32)]) {
    // Keep the grid out of the scrollbar, footer and neighboring panels, including
    // when the outer horizontal ScrollArea translates the entire table.
    let viewport = egui::Rect::from_min_max(egui::pos2(body.left(), top), body.max)
        .intersect(painter.clip_rect());
    if !viewport.is_positive() { return; }
    let painter = painter.with_clip_rect(viewport);
    for &(boundary, color) in edges {
        if let Some(points) = grid_segment(boundary, viewport.top(), viewport) {
            let mut start = points[0].y;
            let x = points[0].x;
            for &(band_top, band_bottom) in patient_bands {
                let end = band_top.min(points[1].y);
                if end > start {
                    painter.line_segment([egui::pos2(x, start), egui::pos2(x, end)], egui::Stroke::new(1.0, color));
                }
                start = start.max(band_bottom);
            }
            if points[1].y > start {
                painter.line_segment([egui::pos2(x, start), points[1]], egui::Stroke::new(1.0, color));
            }
        }
    }
}

fn column_widths(layout: &ColumnLayout, available: f32, spacing: f32) -> [f32; COLUMN_COUNT + 1] {
    let base: [f32; COLUMN_COUNT + 1] = std::array::from_fn(|i| {
        if i == 0 { MIN_COLUMN_WIDTHS[0] } else { layout.widths[i-1].unwrap_or(MIN_COLUMN_WIDTHS[i]) }
    });
    let spare = (available - spacing * COLUMN_COUNT as f32 - base.iter().sum::<f32>()).max(0.0);
    let total: f32 = (1..=COLUMN_COUNT).filter(|&i| layout.widths[i-1].is_none()).map(|i| COLUMN_WEIGHTS[i]).sum();
    if total > 0.0 {
        std::array::from_fn(|i| {
            if i == 0 || layout.widths[i-1].is_some() { base[i] }
            else { base[i] + spare * COLUMN_WEIGHTS[i] / total }
        })
    } else {
        // Keep the stored widths; if no weighted column is available, the rightmost
        // displayed column absorbs only the unused space for this render.
        let mut widths = base;
        widths[layout.order[COLUMN_COUNT - 1] + 1] += spare;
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
    matches!(s.id.as_str(), "STUDY-01" | "STUDY-04" | "STUDY-09")
}

// egui_extras expands striped and selected cell backgrounds by half of item_spacing.
// A gapless table must allocate the old inter-column space inside real cells instead.
fn gapless_widths(mut widths: [f32; COLUMN_COUNT + 1], order: &[usize; COLUMN_COUNT], spacing: f32) -> [f32; COLUMN_COUNT + 1] {
    widths[0] += spacing * 0.5;
    for &id in order {
        widths[id + 1] += if id == order[COLUMN_COUNT - 1] { spacing * 0.5 } else { spacing };
    }
    widths
}

fn table_extent(widths: &[f32; COLUMN_COUNT + 1], spacing: f32) -> f32 {
    widths.iter().sum::<f32>() + spacing * COLUMN_COUNT as f32
}
fn needs_horizontal_scroll(widths: &[f32; COLUMN_COUNT + 1], spacing: f32, available: f32) -> bool {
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

// Both levels use a compact single line, with enough space for controls.
fn study_row_height(body_height: f32, detail_height: f32) -> f32 {
    (body_height.max(detail_height) + 12.0).ceil().max(32.0)
}

fn study_counts(s: &Study) -> String {
    format!("{}/{}", s.series, s.instances)
}

fn study_date_time(s: &Study, locale: chrono::Locale) -> String {
    format!("{}, {}", display_date(s.date, locale), s.time)
}

fn study_sort_key(s: &Study, col: usize) -> String {
    match col {
        0 => s.patient.clone(),
        1 => s.modality.into(),
        2 => format!("{} {}", s.date, s.time),
        3 => s.accession.clone(),
        4 => s.service.into(),
        5 => s.physician.into(),
        6 => s.location.into(),
        7 => s.status.to_string(),
        _ => format!("{:010}/{:010}", s.series, s.instances),
    }
}

fn study_count_badge(ui: &mut egui::Ui, study: &Study, l: Language) {
    let count = study_counts(study);
    let response = egui::Frame::new()
        .fill(egui::Color32::from_rgb(35, 83, 119))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(count).small().color(egui::Color32::WHITE));
        }).response;
    response.on_hover_text(format!("{} {} / {} {}", study.series,
        l.text("Serien", "series"), study.instances, l.text("Instanzen", "instances")));
}

fn patient_name_cell(ui: &mut egui::Ui, s: &Study, locale: chrono::Locale, l: Language) {
    let symbol_size = 24.0;
    let (symbol, _) = ui.allocate_exact_size(egui::vec2(symbol_size, symbol_size), egui::Sense::hover());
    icons::sex_watermark(ui, symbol, s.sex);
    let age = age_on(&s.birth, DEMO_TODAY).map_or_else(String::new,
        |age| format!(" · {age} {}", l.text("J.", "yr")));
    let detail = format!("*{}{}", display_date(&s.birth, locale), age);
    let font = egui::TextStyle::Small.resolve(ui.style());
    let detail_width = ui.fonts_mut(|fonts| {
        fonts.layout_no_wrap(detail.clone(), font, egui::Color32::WHITE).size().x
    });
    let gap = ui.spacing().item_spacing.x;
    let name_width = (ui.available_width() - detail_width - gap - 4.0).max(0.0);
    ui.allocate_ui_with_layout(egui::vec2(name_width, 20.0),
        egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_width(name_width);
            ui.add(egui::Label::new(egui::RichText::new(&s.patient).strong()).truncate())
                .on_hover_text(&s.patient);
        });
    ui.add(egui::Label::new(egui::RichText::new(detail).small()).truncate());
}

fn cell_text(ui: &mut egui::Ui, value: &str) {
    ui.add(egui::Label::new(value).truncate()).on_hover_text(value);
}

fn primary_button(ui: &mut egui::Ui, text: &str, width: f32) -> egui::Response {
    ui.add_sized([width, 30.0], egui::Button::new(egui::RichText::new(text).strong().color(egui::Color32::WHITE))
        .fill(icons::ACTION_BLUE))
}

struct SaveDialog {
    create_new: bool,
    edit_target: Option<(usize, usize)>,
    filter: Filter,
    group: Option<usize>,
    new_group: String,
    error: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ListAction { Favorite, Edit, Duplicate, Delete }

#[derive(Clone, Copy, PartialEq, Eq)]
struct ListKey { favorite_section: bool, index: (usize, usize) }

struct ListHover {
    key: ListKey,
    since: f64,
    popup: Option<egui::Rect>,
    dismissed: bool,
}

impl ListHover {
    fn contains_popup(&self, pos: egui::Pos2) -> bool {
        self.popup.is_some_and(|rect| rect.expand(5.0).contains(pos))
    }
}

fn list_menu(response: &egui::Response, key: ListKey, favorite: bool,
    hover: &mut Option<ListHover>, l: Language) -> Option<ListAction> {
    let (pointer, now, pressed, escape) = response.ctx.input(|input| (
        input.pointer.hover_pos(), input.time, input.pointer.any_down(), input.key_pressed(egui::Key::Escape)));
    let over_row = pointer.is_some_and(|pos| response.interact_rect.contains(pos))
        && response.hovered();
    // A popup belonging to another row must not trigger the menu beneath it.
    if hover.as_ref().is_some_and(|h| h.key != key
        && pointer.is_some_and(|pos| h.contains_popup(pos))) { return None; }
    let over_popup = hover.as_ref().is_some_and(|h| h.key == key
        && pointer.is_some_and(|pos| h.contains_popup(pos)));
    if !over_row && !over_popup {
        if hover.as_ref().is_some_and(|h| h.key == key) { *hover = None; }
        return None;
    }
    if hover.as_ref().is_none_or(|h| h.key != key) {
        *hover = Some(ListHover { key, since: now, popup: None, dismissed: false });
    }
    let state = hover.as_mut()?;
    if response.secondary_clicked() {
        state.since = now - PATIENT_HOVER_DELAY;
        state.dismissed = false;
    } else if response.clicked() || escape {
        state.dismissed = true;
        state.popup = None;
    }
    if state.dismissed { return None; }
    let remaining = (PATIENT_HOVER_DELAY - (now - state.since)).max(0.0);
    if remaining > 0.0 {
        if !pressed { response.ctx.request_repaint_after(std::time::Duration::from_secs_f64(remaining)); }
        return None;
    }
    if pressed && !over_popup { return None; }
    let mut action = None;
    // Open only for a saved sidebar worklist. Anchor to its right edge so
    // the pointer can move directly into the menu without crossing another row.
    let popup = egui::Popup::menu(response).open(true)
        .id(response.id.with("worklist_hover_menu"))
        .anchor(egui::Rect::from_min_max(response.rect.right_top(), response.rect.right_bottom()))
        .show(|ui| {
            ui.horizontal(|ui| {
                if icons::favorite_button(ui, favorite).clicked()
                    || ui.button(if favorite { l.text("Aus Favoriten entfernen", "Remove from favorites") }
                        else { l.text("Zu Favoriten hinzufügen", "Add to favorites") }).clicked() {
                    action = Some(ListAction::Favorite);
                }
            });
            ui.separator();
            if ui.button(l.text("Arbeitsliste bearbeiten", "Edit worklist")).clicked() { action = Some(ListAction::Edit); }
            if ui.button(l.text("Arbeitsliste duplizieren", "Duplicate worklist")).clicked() { action = Some(ListAction::Duplicate); }
            if ui.button(egui::RichText::new(l.text("Arbeitsliste löschen", "Delete worklist"))
                .color(ui.visuals().error_fg_color)).clicked() { action = Some(ListAction::Delete); }
        });
    state.popup = popup.map(|output| output.response.rect);
    if action.is_some() {
        state.dismissed = true;
        state.popup = None;
        response.ctx.request_repaint();
    }
    action
}

pub struct Worklist {
    library: Library, path: Option<PathBuf>, load_error: bool, notice: String,
    draft: Filter, applied: Filter, active: Option<(usize,usize)>, demo: bool,
    rows: Vec<Study>, selected: BTreeSet<String>, sort: usize, ascending: bool,
    collapsed: bool, criteria_open: bool, dialog: Option<SaveDialog>,
    column_drag: Option<ColumnDrag>,
    collapsed_patients: BTreeSet<String>,
    regional_locale: Option<String>,
    patient_hover: Option<PatientHover>,
    list_hover: Option<ListHover>,
    delete_target: Option<(usize, usize)>,
    delete_error: String,
    search_config: Option<Vec<Field>>,
    search_advanced: bool,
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
            selected:BTreeSet::new(),sort:2,ascending:true,collapsed:false,criteria_open:active.is_none(),dialog:None,column_drag:None,
            collapsed_patients:BTreeSet::new(), regional_locale:sys_locale::get_locale(), patient_hover:None, list_hover:None, delete_target:None, delete_error:String::new(), search_config:None, search_advanced:false }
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
    fn search(&mut self) {self.applied=self.draft.clone();self.selected.clear();self.patient_hover=None;}
    fn blank(&mut self,demo:bool) {
        self.active=None; self.demo=demo; self.criteria_open = !demo; self.draft=Filter::default(); self.search();
    }
    fn begin_save(&mut self, create_new: bool) {
        // Work on an independent copy: cancellation never changes active filters or groups.
        let mut filter = self.draft.clone();
        if create_new {
            filter.name.clear();
            filter.description.clear();
            filter.favorite = false;
            filter.criteria.retain(|criterion| !criterion.value.trim().is_empty());
        }
        self.patient_hover = None;
        self.dialog = Some(SaveDialog {
            create_new, filter, edit_target: None,
            group: self.active.map(|x| x.0).or((!self.library.groups.is_empty()).then_some(0)),
            new_group: String::new(), error: String::new(),
        });
    }
    fn filter_at(&self, index: (usize, usize)) -> Option<&Filter> {
        self.library.groups.get(index.0)?.filters.get(index.1)
    }

    fn toggle_favorite(&mut self, index: (usize, usize), l: Language) -> Result<(), String> {
        let mut library = self.library.clone();
        let filter = library.groups.get_mut(index.0).and_then(|g| g.filters.get_mut(index.1))
            .ok_or(l.text("Arbeitsliste nicht gefunden.", "Worklist not found."))?;
        filter.favorite = !filter.favorite;
        let favorite = filter.favorite;
        self.commit(library)?;
        if self.active == Some(index) {
            // Do not lose unsaved criteria or selection when toggling metadata.
            self.draft.favorite = favorite;
            self.applied.favorite = favorite;
        }
        Ok(())
    }

    fn start_list_action(&mut self, index: (usize, usize), action: ListAction, l: Language) {
        let Some(mut filter) = self.filter_at(index).cloned() else { return; };
        self.patient_hover = None;
        match action {
            ListAction::Favorite => {
                if let Err(e) = self.toggle_favorite(index, l) { self.notice = e; }
            }
            ListAction::Edit | ListAction::Duplicate => {
                let duplicate = action == ListAction::Duplicate;
                if duplicate {
                    let stem = format!("{} {}", filter.name, l.text("(Kopie)", "(copy)"));
                    let mut name = stem.clone();
                    let mut suffix = 2;
                    while self.library.groups[index.0].filters.iter().any(|f| f.name.to_lowercase() == name.to_lowercase()) {
                        name = format!("{stem} {suffix}");
                        suffix += 1;
                    }
                    filter.name = name;
                    filter.favorite = false;
                }
                self.dialog = Some(SaveDialog {
                    create_new: duplicate, edit_target: (!duplicate).then_some(index),
                    filter, group: Some(index.0), new_group: String::new(), error: String::new(),
                });
            }
            ListAction::Delete => {
                self.delete_target = Some(index);
                self.delete_error.clear();
            }
        }
    }

    fn delete_worklist(&mut self, index: (usize, usize), l: Language) -> Result<(), String> {
        let mut library = self.library.clone();
        let group = library.groups.get_mut(index.0)
            .ok_or(l.text("Arbeitsliste nicht gefunden.", "Worklist not found."))?;
        if index.1 >= group.filters.len() {
            return Err(l.text("Arbeitsliste nicht gefunden.", "Worklist not found.").into());
        }
        group.filters.remove(index.1);
        self.commit(library)?;
        if self.active == Some(index) {
            self.blank(false);
        } else if let Some((g, j)) = self.active {
            if g == index.0 && j > index.1 { self.active = Some((g, j - 1)); }
        }
        self.list_hover = None;
        self.notice = l.text("Arbeitsliste gelöscht", "Worklist deleted").into();
        Ok(())
    }

    fn delete_window(&mut self, ctx: &egui::Context, l: Language) {
        let Some(index) = self.delete_target else { return; };
        let Some(name) = self.filter_at(index).map(|f| f.name.clone()) else {
            self.delete_target = None;
            return;
        };
        let mut confirm = false;
        let mut cancel = false;
        let modal = egui::Modal::new(egui::Id::unique("delete_worklist")).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.heading(l.text("Arbeitsliste löschen", "Delete worklist"));
            ui.label(format!("{} „{name}“?", l.text("Arbeitsliste wirklich löschen:", "Delete worklist")));
            ui.small(l.text("Nur die Arbeitslistendefinition wird gelöscht, keine Patienten oder Studien.",
                "Only the worklist definition is deleted, not patients or studies."));
            if !self.delete_error.is_empty() { ui.colored_label(ui.visuals().error_fg_color, &self.delete_error); }
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                confirm = ui.button(egui::RichText::new(l.text("Löschen", "Delete")).color(ui.visuals().error_fg_color)).clicked();
                cancel = ui.button(l.text("Abbrechen", "Cancel")).clicked();
            });
        });
        if cancel || modal.should_close() { self.delete_target = None; }
        else if confirm {
            match self.delete_worklist(index, l) {
                Ok(()) => self.delete_target = None,
                Err(e) => self.delete_error = e,
            }
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, l: Language) {
        if ui.button(if self.collapsed {"»"}else{"«"}).on_hover_text(l.text("Seitenleiste umschalten","Toggle sidebar")).clicked() {
            self.collapsed = !self.collapsed;
            self.list_hover = None;
        }
        if self.collapsed { return; }
        let menu_enabled = self.dialog.is_none() && self.delete_target.is_none() && self.search_config.is_none();
        if !menu_enabled { self.list_hover = None; }
        // Keep hover state separate while iterating the immutable saved library.
        // Commit list actions only after rendering all list entries.
        let mut list_hover = self.list_hover.take();
        egui::ScrollArea::vertical().show(ui, |ui| {
            if primary_button(ui, l.text("⌕  Neue Suche", "⌕  New search"), ui.available_width()).clicked() {
                self.blank(false);
                list_hover = None;
            }
            ui.separator();
            let mut choice = None;
            let mut action = None;
            let favorite_count = self.library.groups.iter().flat_map(|g| &g.filters).filter(|f| f.favorite).count();
            egui::CollapsingHeader::new(format!("{} [{favorite_count}]", l.text("Favoriten", "Favorites")))
                .id_salt("favorite_worklists").default_open(true)
                .icon(|ui, openness, response| icons::paint_favorite(ui, response.rect, openness > 0.5))
                .show(ui, |ui| {
                if favorite_count == 0 { ui.small(l.text("Keine Favoriten", "No favorites")); }
                for (i, g) in self.library.groups.iter().enumerate() {
                    let count = g.filters.iter().filter(|f| f.favorite).count();
                    if count == 0 { continue; }
                    egui::CollapsingHeader::new(counted_label(&g.name, count))
                        .id_salt(("favorite_group", i)).default_open(true).show(ui, |ui| {
                            for (j, f) in g.filters.iter().enumerate().filter(|(_, f)| f.favorite) {
                                ui.push_id(("favorite", i, j), |ui| {
                                    ui.horizontal(|ui| {
                                        icons::favorite_star(ui);
                                        let response = ui.selectable_label(self.active == Some((i, j)), counted_label(&f.name, self.count(f)));
                                        if response.clicked() { choice = Some((i, j)); }
                                        if menu_enabled {
                                            if let Some(a) = list_menu(&response, ListKey { favorite_section: true, index: (i, j) }, f.favorite, &mut list_hover, l) {
                                                action = Some(((i, j), a));
                                            }
                                        }
                                    });
                                });
                            }
                        });
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.strong(l.text("Arbeitslisten", "Worklists"));
                if ui.small_button("+").on_hover_text(l.text("Neue Arbeitsliste", "New worklist")).clicked() {
                    self.begin_save(true);
                }
            });
            for (i, g) in self.library.groups.iter().enumerate() {
                egui::CollapsingHeader::new(&g.name).id_salt(("group", i)).default_open(true).show(ui, |ui| {
                    for (j, f) in g.filters.iter().enumerate() {
                        ui.push_id(("worklist", i, j), |ui| {
                            let response = ui.selectable_label(self.active == Some((i, j)), counted_label(&f.name, self.count(f)));
                            if response.clicked() { choice = Some((i, j)); }
                            if menu_enabled {
                                if let Some(a) = list_menu(&response, ListKey { favorite_section: false, index: (i, j) }, f.favorite, &mut list_hover, l) {
                                    action = Some(((i, j), a));
                                }
                            }
                        });
                    }
                    if g.filters.is_empty() { ui.small(l.text("Keine Filter", "No filters")); }
                });
            }
            ui.separator();
            ui.strong(l.text("Demolisten", "Demo lists"));
            if ui.selectable_label(self.demo, counted_label(l.text("Fallbesprechung", "Case review"), self.demo_count())).clicked() {
                self.blank(true);
            }
            self.list_hover = list_hover.take();
            if let Some(index) = choice { self.open_filter(index); }
            if let Some((index, action)) = action { self.start_list_action(index, action, l); }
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
        let locale = date_locale(self.regional_locale.as_deref(), l);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let hint = if self.criteria_open { l.text("Suchkriterien ausblenden", "Hide criteria") }
                    else { l.text("Suchkriterien anzeigen", "Show criteria") };
                if icons::chevron_button(ui, self.criteria_open).on_hover_text(hint).clicked() { self.criteria_open = !self.criteria_open; }
                if pending { ui.colored_label(ui.visuals().warn_fg_color, l.text("Nicht angewendet", "Not applied")); }
                if ui.button(l.text("Filter konfigurieren", "Configure filters")).clicked() {
                    self.search_config = Some(self.library.search_fields.clone());
                    self.patient_hover = None;
                    self.list_hover = None;
                }
                ui.add(egui::Label::new(egui::RichText::new(&summary).color(ui.visuals().hyperlink_color)).truncate())
                    .on_hover_text(&summary);
            });
            if self.criteria_open {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.search_advanced, false, l.text("Suchmaske", "Search form"));
                    ui.selectable_value(&mut self.search_advanced, true, l.text("Erweitert", "Advanced"));
                    if self.search_advanced {
                        ui.label(l.text("Verknüpfung:", "Match:"));
                        ui.selectable_value(&mut self.draft.any, false, l.text("UND", "AND"));
                        ui.selectable_value(&mut self.draft.any, true, l.text("ODER", "OR"));
                    } else if self.draft.any {
                        ui.small(l.text("ODER-Verknüpfung aktiv", "OR matching active"));
                    }
                });
                let mut enter = false;
                egui::ScrollArea::vertical().id_salt("criteria_editor")
                    .max_height((ui.available_height() * 0.45).clamp(100.0, 330.0)).show(ui, |ui| {
                    if self.search_advanced {
                        let mut remove = Vec::new();
                        for (i, criterion) in self.draft.criteria.iter_mut().enumerate() {
                            if Self::criterion_ui(ui, i, criterion, l) { remove.push(i); }
                        }
                        for i in remove.into_iter().rev() { self.draft.criteria.remove(i); }
                        if ui.link(l.text("+ Kriterium hinzufügen", "+ Add criterion")).clicked() {
                            self.draft.criteria.push(Criterion::new(Field::Patient, ""));
                        }
                    } else {
                        let columns = if ui.available_width() >= 900.0 { 3 }
                            else if ui.available_width() >= 520.0 { 2 } else { 1 };
                        let fields = self.library.search_fields.clone();
                        for chunk in fields.chunks(columns) {
                            ui.columns(columns, |uis| {
                                for (i, &field) in chunk.iter().enumerate() {
                                    enter |= quick_field(&mut uis[i], &mut self.draft, field, l, locale);
                                }
                            });
                        }
                        let hidden = self.draft.criteria.iter().filter(|c| !c.value.trim().is_empty()
                            && !fields.contains(&c.field)).count();
                        if hidden > 0 {
                            ui.small(format!("{}: {hidden}", l.text("Weitere aktive Kriterien (Erweitert)", "Additional active criteria (Advanced)")));
                        }
                    }
                    ui.small(l.text("Synthetische Daten: heute = 04.12.2026. Datum als ISO oder TT.MM.JJJJ.",
                        "Synthetic data: today = 2026-12-04. Enter ISO or MM/DD/YYYY dates."));
                });
                if enter { self.search(); }
            }
        });
    }

    fn search_config_window(&mut self, ctx: &egui::Context, l: Language) {
        let Some(mut fields) = self.search_config.take() else { return; };
        let mut save = false;
        let mut cancel = false;
        let modal = egui::Modal::new(egui::Id::unique("search_field_config")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 48.0).clamp(260.0, 460.0));
            ui.heading(l.text("Suchfelder konfigurieren", "Configure search fields"));
            ui.small(l.text("Felder einblenden und Reihenfolge festlegen. Aktive Filter bleiben erhalten.",
                "Choose visible fields and their order. Active filters are retained."));
            ui.separator();
            egui::ScrollArea::vertical().id_salt("search_field_options")
                .max_height((ctx.content_rect().height() - 180.0).clamp(100.0, 420.0)).show(ui, |ui| {
                let mut ordered = fields.clone();
                ordered.extend(Field::ALL.into_iter().filter(|f| !fields.contains(f)));
                for field in ordered {
                    ui.push_id(field.label(Language::English), |ui| {
                        ui.horizontal(|ui| {
                            let mut visible = fields.contains(&field);
                            if ui.checkbox(&mut visible, field.label(l)).changed() {
                                if visible { fields.push(field); } else { fields.retain(|f| *f != field); }
                            }
                            if let Some(i) = fields.iter().position(|f| *f == field) {
                                if ui.add_enabled(i > 0, egui::Button::new("↑")).clicked() { fields.swap(i, i - 1); }
                                if ui.add_enabled(i + 1 < fields.len(), egui::Button::new("↓")).clicked() { fields.swap(i, i + 1); }
                            }
                        });
                    });
                }
            });
            if ui.button(l.text("Standard wiederherstellen", "Restore defaults")).clicked() {
                fields = default_search_fields();
            }
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                save = ui.add_enabled(!fields.is_empty(), egui::Button::new(l.text("Speichern", "Save"))).clicked();
                cancel = ui.button(l.text("Abbrechen", "Cancel")).clicked();
            });
        });
        if cancel || modal.should_close() { return; }
        if save {
            let mut library = self.library.clone();
            library.search_fields = fields.clone();
            match self.commit(library) {
                Ok(()) => return,
                Err(e) => self.notice = e,
            }
        }
        self.search_config = Some(fields);
    }

    fn table(&mut self, ui: &mut egui::Ui, l: Language) {
        let mut rows: Vec<_> = self.matching_rows().cloned().collect();
        rows.sort_by(|a, b| {
            let order = study_sort_key(a, self.sort).cmp(&study_sort_key(b, self.sort));
            if self.ascending { order } else { order.reverse() }
        });
        let groups = group_patients(&rows);
        let visible = visible_rows(&groups, &self.collapsed_patients);
        let locale = date_locale(self.regional_locale.as_deref(), l);
        let headers = [l.text("Studienname", "Study name"), l.text("Modalität", "Modality"),
            l.text("Studiendatum", "Study date"), "Accession", l.text("Anf. Stelle", "Requesting service"),
            l.text("Anf. Arzt", "Requesting physician"), l.text("Ort", "Location"),
            l.text("Status", "Status"), l.text("Objekte", "Objects")];

        // Reserve the footer before laying out the table; never let a scroll area overlap it.
        egui::Panel::bottom("worklist_footer").exact_size(48.0).resizable(false).show(ui, |ui| {
            egui::Frame::new().inner_margin(egui::Margin::symmetric(8, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(format!("{} {} · {} {} · {} {}", groups.len(), l.text("Patienten", "patients"), rows.len(), l.text("Studien", "studies"), self.selected.len(), l.text("ausgewählt", "selected")));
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
            let content_height = result_body_height(visible.len(), row_height, ui.spacing().item_spacing.y);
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
                    let mut grid_edges = Vec::with_capacity(COLUMN_COUNT + 1);
                    let mut patient_bands = Vec::new();
                    let dark = ui.visuals().dark_mode;
                    let link = ui.visuals().hyperlink_color;
                    let small_font = egui::TextStyle::Small.resolve(ui.style());
                    let interaction_id = ui.scope_id().with("worklist_columns");
                    let mut hover_bands = Vec::new();
                    let mut builder = TableBuilder::new(ui).id_salt("study_table").striped(false)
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
                            ui.add_space(16.0);
                            let mut all = !rows.is_empty() && rows.iter().all(|s| self.selected.contains(&s.id));
                            let partial = !all && rows.iter().any(|s| self.selected.contains(&s.id));
                            if ui.add(egui::Checkbox::without_text(&mut all).indeterminate(partial))
                                .on_hover_text(l.text("Alle auswählen", "Select all")).changed() {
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
                                if i != order[COLUMN_COUNT - 1] || active_column == Some(i) || handle.hovered() {
                                    grid_edges.push((cell.right(), line_color));
                                }
                            });
                        }
                    }).body(|body| {
                        body.rows(row_height, visible.len(), |mut row| {
                            match visible[row.index()] {
                                VisibleRow::Patient(index) => {
                                    let group = &groups[index];
                                    let s = group.patient;
                                    let collapsed = self.collapsed_patients.contains(&s.patient_id);
                                    let (mut checked, partial) = selection_state(&group.studies, &self.selected);
                                    let fill = patient_color(dark);
                                    row.set_hovered(false);
                                    row.col(|ui| {
                                        let cell = ui.max_rect();
                                        let gap = ui.spacing().item_spacing.y * 0.5;
                                        patient_bands.push((cell.top() - gap, cell.bottom() + gap));
                                        if collapsed {
                                            // Use the entire patient band, clipped to both scroll axes.
                                            // The checkbox cell supplies the actual scrolled row position.
                                            let clip = ui.clip_rect();
                                            let band = egui::Rect::from_min_max(
                                                egui::pos2(cell.left(), cell.top().max(clip.top())),
                                                egui::pos2(cell.left() + table_extent(&widths, 0.0),
                                                    cell.bottom().min(clip.bottom())))
                                                .intersect(header_painter.clip_rect());
                                            hover_bands.push((index, band));
                                        }
                                        ui.painter().rect_filled(cell, 0.0, fill);
                                        let arrow = if collapsed { "▸" } else { "▾" };
                                        if ui.add_sized([16.0, 20.0],
                                            egui::Button::new(egui::RichText::new(arrow).color(link)).frame(false))
                                            .on_hover_text(if collapsed { l.text("Studien aufklappen", "Expand studies") }
                                                else { l.text("Studien zuklappen", "Collapse studies") }).clicked() {
                                            if collapsed { self.collapsed_patients.remove(&s.patient_id); }
                                            else { self.collapsed_patients.insert(s.patient_id.clone()); }
                                            ui.ctx().request_repaint();
                                        }
                                        if ui.add(egui::Checkbox::without_text(&mut checked).indeterminate(partial)).changed() {
                                            select_studies(&group.studies, &mut self.selected, checked);
                                        }
                                    });
                                    for i in order {
                                        row.col(|ui| {
                                            let cell = ui.max_rect();
                                            ui.painter().rect_filled(cell, 0.0, fill);
                                            ui.add_space(spacing * 0.5);
                                            match i {
                                                0 => patient_name_cell(ui, s, locale, l),
                                                1 => cell_text(ui, &format!("ID: {}", s.patient_id)),
                                                8 => {
                                                    ui.add(egui::Label::new(egui::RichText::new(study_count_label(group.studies.len(), l)).strong().small()).truncate());
                                                }
                                                _ => {}
                                            }
                                        });
                                    }
                                }
                                VisibleRow::Study(s) => {
                                    // All unselected study rows have the same background.
                                    // Keep the explicit selection highlight, not alternating stripes.
                                    row.set_hovered(false);
                                    row.set_selected(self.selected.contains(&s.id));
                                    row.col(|ui| {
                                        // Child checkboxes are visibly indented from the patient controls.
                                        ui.add_space(23.0);
                                        let mut selected = self.selected.contains(&s.id);
                                        if ui.add(egui::Checkbox::without_text(&mut selected)).changed() {
                                            if selected { self.selected.insert(s.id.clone()); } else { self.selected.remove(&s.id); }
                                        }
                                    });
                                    for i in order {
                                        row.col(|ui| {
                                            ui.add_space(spacing * 0.5);
                                            ui.spacing_mut().item_spacing.x = spacing;
                                            match i {
                                                0 => {
                                                    ui.add_space(8.0);
                                                    ui.label(egui::RichText::new("▤").color(link));
                                                    cell_text(ui, s.description);
                                                }
                                                1 => cell_text(ui, s.modality),
                                                2 => cell_text(ui, &study_date_time(s, locale)),
                                                3 => cell_text(ui, &s.accession),
                                                4 => cell_text(ui, s.service),
                                                5 => cell_text(ui, s.physician),
                                                6 => cell_text(ui, s.location),
                                                7 => {
                                                    let (status, color) = study_status(s, l, dark, link);
                                                    ui.add(egui::Label::new(egui::RichText::new(status).color(color)).truncate()).on_hover_text(status);
                                                }
                                                8 => study_count_badge(ui, s, l),
                                                _ => {}
                                            }
                                        });
                                    }
                                }
                            }
                        });
                    });
                    // ScrollAreaOutput.inner_rect may describe the pre-shrink viewport.
                    // Explicitly cap the divider extent to the actual results, not the window.
                    if let Some(top) = grid_top {
                        let body = result_grid_body(body_output.inner_rect, top,
                            content_height, body_height);
                        paint_column_grid(&header_painter, top, body, &grid_edges, &patient_bands);
                    }
                    // Evaluate hover after all cells are drawn. A stable patient ID and
                    // explicit repaint deadline make the tooltip work even when the mouse
                    // is stationary over a blank cell, the name or another child widget.
                    let (hover_pointer, now, pressed) = ui.input(|input| (
                        input.pointer.hover_pos(), input.time, input.pointer.any_down()));
                    let tooltip_style = TooltipStyle { locale, font: small_font, dark, link };
                    if let Some(pos) = hover_pointer.filter(|_| !pressed && self.dialog.is_none() && self.search_config.is_none() && self.delete_target.is_none() && self.column_drag.is_none()) {
                        let retained = self.patient_hover.as_ref().and_then(|hover| {
                            hover_bands.iter().find(|(i, _)| {
                                let patient_id = &groups[*i].patient.patient_id;
                                *patient_id == hover.patient_id
                                    && self.collapsed_patients.contains(patient_id)
                                    && hover.contains_popup(pos)
                            })
                        });
                        let target = retained.or_else(|| hover_bands.iter().find(|(i, rect)| {
                            rect.is_positive() && rect.contains(pos)
                                && self.collapsed_patients.contains(&groups[*i].patient.patient_id)
                        }));
                        if let Some(&(index, band)) = target {
                            let group = &groups[index];
                            let patient_id = &group.patient.patient_id;
                            if self.patient_hover.as_ref().is_none_or(|hover| hover.patient_id != *patient_id) {
                                self.patient_hover = Some(PatientHover {
                                    patient_id: patient_id.clone(), since: now,
                                    anchor: egui::pos2(pos.x, band.bottom()), popup: None,
                                });
                            }
                            if let Some(hover) = &mut self.patient_hover {
                                let remaining = hover.remaining(now);
                                if remaining > 0.0 {
                                    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(remaining));
                                } else {
                                    hover.popup = patient_tooltip(&header_painter,
                                        interaction_id.with(("patient_tooltip", patient_id)),
                                        hover.anchor, &group.studies, l, &tooltip_style);
                                }
                            }
                        } else {
                            self.patient_hover = None;
                        }
                    } else {
                        self.patient_hover = None;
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
            let heading = counted_label(&format!("Worklist – {title}"), self.matching_rows().count());
            ui.horizontal(|ui| {
                ui.heading(heading);
                if let Some(index) = self.active {
                    if let Some(favorite) = self.filter_at(index).map(|f| f.favorite) {
                        if icons::favorite_button(ui, favorite)                            .on_hover_text(if favorite { l.text("Aus Favoriten entfernen", "Remove from favorites") }
                                else { l.text("Zu Favoriten hinzufügen", "Add to favorites") }).clicked() {
                            if let Err(e) = self.toggle_favorite(index, l) { self.notice = e; }
                        }
                    }
                }
            });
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
        self.delete_window(ui.ctx(), l);
        self.search_config_window(ui.ctx(), l);
    }
    fn save_window(&mut self, ctx: &egui::Context, l: Language) {
        let Some(mut d) = self.dialog.take() else { return; };
        let mut save = false;
        let mut cancel = false;
        let title = if d.create_new { l.text("Neue Arbeitsliste", "New worklist") }
            else if d.edit_target.is_some() { l.text("Arbeitsliste bearbeiten", "Edit worklist") }
            else { l.text("Filter speichern", "Save filter") };
        let modal = egui::Modal::new(egui::Id::unique("save_worklist")).show(ctx, |ui| {
            let width = (ctx.content_rect().width() - 48.0).clamp(280.0, 620.0);
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.heading(title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    cancel = ui.button("×").on_hover_text(l.text("Schließen", "Close")).clicked();
                });
            });
            ui.label(l.text("Arbeitsliste anlegen und einer Gruppe zuordnen.",
                "Save a worklist and assign it to a group."));
            ui.separator();
            egui::ScrollArea::vertical().id_salt("worklist_dialog_fields")
                .max_height((ctx.content_rect().height() - 180.0).max(100.0))
                .auto_shrink([false, true]).show(ui, |ui| {
                ui.label(l.text("Gruppenzuordnung *", "Group *"));
                let label = d.group.and_then(|i| self.library.groups.get(i))
                    .map(|g| g.name.as_str()).unwrap_or(l.text("+ Neue Gruppe anlegen …", "+ Create new group …"));
                egui::ComboBox::from_id_salt("save_group").width((ui.available_width() - 24.0).max(100.0))
                    .selected_text(label).show_ui(ui, |ui| {
                        for (i, g) in self.library.groups.iter().enumerate() {
                            ui.selectable_value(&mut d.group, Some(i), &g.name);
                        }
                        ui.separator();
                        ui.selectable_value(&mut d.group, None, l.text("+ Neue Gruppe anlegen …", "+ Create new group …"));
                    });
                if d.group.is_none() {
                    ui.label(l.text("Gruppenname *", "Group name *"));
                    ui.add(egui::TextEdit::singleline(&mut d.new_group).desired_width(f32::INFINITY));
                }
                ui.label(l.text("Name der Arbeitsliste *", "Worklist name *"));
                ui.add(egui::TextEdit::singleline(&mut d.filter.name).desired_width(f32::INFINITY));
                ui.label(l.text("Beschreibung", "Description"));
                ui.add(egui::TextEdit::multiline(&mut d.filter.description)
                    .desired_rows(2).desired_width(f32::INFINITY));
                ui.checkbox(&mut d.filter.favorite, l.text("Als Favorit anzeigen", "Show as favorite"));
                ui.separator();
                ui.horizontal(|ui| {
                    ui.strong(l.text("Suchkriterien", "Search criteria"));
                    ui.selectable_value(&mut d.filter.any, false, l.text("UND", "AND"));
                    ui.selectable_value(&mut d.filter.any, true, l.text("ODER", "OR"));
                });
                let mut remove = Vec::new();
                for (i, criterion) in d.filter.criteria.iter_mut().enumerate() {
                    if Self::criterion_ui(ui, i, criterion, l) { remove.push(i); }
                }
                for i in remove.into_iter().rev() { d.filter.criteria.remove(i); }
                if ui.button(l.text("+ Filter hinzufügen", "+ Add filter")).clicked() {
                    d.filter.criteria.push(Criterion::new(Field::Patient, ""));
                }
                ui.label(l.text("Freitextsuche", "Free text search"));
                ui.add(egui::TextEdit::singleline(&mut d.filter.query)
                    .hint_text(l.text("Patient, ID, Accession …", "Patient, ID, accession …"))
                    .desired_width(f32::INFINITY));
                ui.small(l.text("Nur synthetische Testdaten eingeben. Lokale Speicherung.",
                    "Enter synthetic test data only. Stored locally."));
            });
            if !d.error.is_empty() {
                ui.colored_label(ui.visuals().error_fg_color, &d.error);
            }
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                save = primary_button(ui, if d.create_new { l.text("Erstellen", "Create") }
                    else { l.text("Speichern", "Save") }, 105.0).clicked();
                cancel |= ui.button(l.text("Abbrechen", "Cancel")).clicked();
            });
        });
        if cancel || modal.should_close() { return; }
        if save {
            match self.save_dialog(&d, l) {
                Ok(()) => return,
                Err(e) => d.error = e,
            }
        }
        self.dialog = Some(d);
    }

    fn save_dialog(&mut self, d: &SaveDialog, l: Language) -> Result<(), String> {
        let name = d.filter.name.trim();
        let new_group = d.new_group.trim();
        if name.is_empty() || (d.group.is_none() && new_group.is_empty()) {
            return Err(l.text("Bitte alle Pflichtfelder ausfüllen.", "Please complete all required fields.").into());
        }
        let mut library = self.library.clone();
        let i = if let Some(i) = d.group {
            if i >= library.groups.len() {
                return Err(l.text("Gruppe nicht gefunden.", "Group not found.").into());
            }
            i
        } else {
            if library.groups.iter().any(|g| g.name.to_lowercase() == new_group.to_lowercase()) {
                return Err(l.text("Gruppe existiert bereits.", "Group already exists.").into());
            }
            library.groups.push(Group { name: new_group.into(), filters: Vec::new() });
            library.groups.len() - 1
        };
        let existing = library.groups[i].filters.iter().position(|f| f.name.to_lowercase() == name.to_lowercase());
        let allowed_target = d.edit_target.or(if d.create_new { None } else { self.active });
        if existing.is_some_and(|j| allowed_target != Some((i, j))) {
            return Err(l.text("Arbeitslistenname in dieser Gruppe bereits vorhanden.",
                "Worklist name already exists in this group.").into());
        }
        let mut filter = d.filter.clone();
        filter.name = name.into();
        filter.description = filter.description.trim().to_owned();
        let j = if let Some((source_group, source_index)) = d.edit_target {
            if library.groups.get(source_group).and_then(|g| g.filters.get(source_index)).is_none() {
                return Err(l.text("Arbeitsliste nicht gefunden.", "Worklist not found.").into());
            }
            if source_group == i {
                library.groups[i].filters[source_index] = filter;
                source_index
            } else {
                library.groups[source_group].filters.remove(source_index);
                library.groups[i].filters.push(filter);
                library.groups[i].filters.len() - 1
            }
        } else if let Some(j) = existing {
            library.groups[i].filters[j] = filter;
            j
        } else {
            library.groups[i].filters.push(filter);
            library.groups[i].filters.len() - 1
        };
        // One atomic persistence operation for the group and worklist.
        self.commit(library)?;
        self.open_filter((i, j));
        self.list_hover = None;
        self.notice = l.text("Arbeitsliste lokal gespeichert", "Worklist saved locally").into();
        Ok(())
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
        assert_eq!(display_date("1980-03-10", chrono::Locale::de_DE), "10.03.1980");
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
        assert!((large.iter().sum::<f32>() + 7.0 * COLUMN_COUNT as f32 - 1900.0).abs() < 0.1);
        assert!(large[1] > small[1]);
        assert_eq!(large[0], small[0]);
    }

    #[test]
    fn demo_series_counts_and_combined_date_sorting() {
        let rows = demo_studies();
        assert_eq!(study_counts(&rows[0]), "5/143");
        assert_eq!(study_counts(&rows[5]), "8/256");
        assert!(rows.iter().all(|s| s.series > 0 && s.instances >= s.series));
        assert_eq!(study_date_time(&rows[0], chrono::Locale::de_DE), "04.12.2026, 08:14");
        assert!(study_sort_key(&rows[10], 2) < study_sort_key(&rows[0], 2));
        assert!(study_sort_key(&rows[0], 8) < study_sort_key(&rows[5], 8));
        assert_eq!(study_sort_key(&rows[5], 0), study_sort_key(&rows[3], 0));
    }

    #[test]
    fn patient_groups_keep_study_identity_and_filter_scope() {
        let rows = demo_studies();
        let groups = group_patients(&rows);
        let patient = groups.iter().find(|g| g.patient.patient_id == "TEST-04").unwrap();
        assert_eq!(patient.studies.len(), 3);
        assert_eq!(patient.studies.iter().map(|s| &s.id).collect::<BTreeSet<_>>().len(), 3);
        let mut selected = BTreeSet::new();
        selected.insert(patient.studies[0].id.clone());
        assert_eq!(selection_state(&patient.studies, &selected), (false, true));
        select_studies(&patient.studies, &mut selected, true);
        assert_eq!(selection_state(&patient.studies, &selected), (true, false));
        select_studies(&patient.studies, &mut selected, false);
        assert!(selected.is_empty());
        let collapsed = BTreeSet::from(["TEST-04".to_owned()]);
        assert_eq!(visible_rows(&groups, &collapsed).len(), groups.len() + rows.len() - 3);
        let filtered: Vec<_> = rows.into_iter().filter(|s| s.date == DEMO_TODAY).collect();
        let filtered_groups = group_patients(&filtered);
        assert_eq!(filtered_groups.iter().find(|g| g.patient.patient_id == "TEST-04").unwrap().studies.len(), 2);
    }

    #[test]
    fn patient_hover_delay_and_popup_retention() {
        let mut hover = PatientHover {
            patient_id: "TEST-04".into(), since: 10.0, anchor: egui::pos2(100.0, 100.0),
            popup: None,
        };
        assert_eq!(hover.remaining(10.0), 0.5);
        assert_eq!(hover.remaining(10.25), 0.25);
        assert_eq!(hover.remaining(10.5), 0.0);
        assert_eq!(hover.remaining(11.0), 0.0);
        assert!(!hover.contains_popup(egui::pos2(110.0, 110.0)));
        hover.popup = Some(egui::Rect::from_min_max(egui::pos2(100.0, 102.0), egui::pos2(400.0, 180.0)));
        assert!(hover.contains_popup(egui::pos2(110.0, 110.0)));
        assert!(hover.contains_popup(egui::pos2(100.0, 100.0)));
        assert!(!hover.contains_popup(egui::pos2(450.0, 180.0)));
        assert_eq!(study_count_label(1, Language::German), "1 Studie");
        assert_eq!(study_count_label(2, Language::German), "2 Studien");
        assert_eq!(study_count_label(1, Language::English), "1 study");
    }

    #[test]
    fn tooltip_descriptions_share_left_edge_and_preserve_status_position() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(Default::default(), |ui| {
            let font = egui::FontId::proportional(12.0);
            let mut geometry = Vec::new();
            for description in ["CT HWS", "CT Halswirbelsäule mit multiplanarer Rekonstruktion"] {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let origin = ui.cursor().left();
                    let label = tooltip_description(ui, 180.0, &font, description);
                    let status_start = ui.cursor().left();
                    assert!((label.rect.left() - origin).abs() < 1.0);
                    assert!((status_start - origin - 188.0).abs() < 1.0);
                    geometry.push((label.rect.left(), status_start, label.rect.height()));
                });
            }
            assert!((geometry[0].0 - geometry[1].0).abs() < 1.0);
            assert!((geometry[0].1 - geometry[1].1).abs() < 1.0);
            assert!(geometry[1].2 > geometry[0].2);
        });
        output.drop_without_applying_deltas();
    }

    #[test]
    fn regional_dates_and_tooltip_measurements() {
        assert_eq!(date_locale(Some("de-DE"), Language::English), chrono::Locale::de_DE);
        assert_eq!(date_locale(Some("en-US"), Language::German), chrono::Locale::en_US);
        assert_eq!(display_date("2026-12-04", chrono::Locale::de_DE), "04.12.2026");
        assert_eq!(display_date("2026-12-04", chrono::Locale::en_US), "12/04/2026");
        assert_eq!(display_date("bad", chrono::Locale::de_DE), "");
        assert_eq!(tooltip_widths([100.0, 50.0, 90.0], 600.0), [100.0, 50.0, 90.0]);
        assert_eq!(tooltip_widths([100.0, 300.0, 90.0], 600.0), [100.0, 300.0, 90.0]);
        assert_eq!(tooltip_widths([100.0, 900.0, 90.0], 600.0), [100.0, 394.0, 90.0]);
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
            layout.move_column(0, COLUMN_COUNT - 1);
            let original = column_widths(&layout, available, 7.0);
            let drawn = gapless_widths(original, &layout.order, 7.0);
            assert!((table_extent(&original, 7.0) - table_extent(&drawn, 0.0)).abs() < 0.1);
            assert_eq!(needs_horizontal_scroll(&original, 7.0, available),
                needs_horizontal_scroll(&drawn, 0.0, available));
            let last = layout.order[COLUMN_COUNT - 1] + 1;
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
            assert_eq!(widths[2], 88.0);
        }
    }

    #[test]
    fn fixed_columns_fill_right_edge_without_overwriting_preferences() {
        let mut layout = ColumnLayout::default();
        for i in 0..COLUMN_COUNT { layout.widths[i] = Some(MIN_COLUMN_WIDTHS[i+1]); }
        layout.move_column(0, COLUMN_COUNT - 1);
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
        assert_eq!(state.matching_rows().count(), 2);
        assert_eq!(state.count(&saved), 6);
        state.draft.query = "NO-MATCH".into();
        state.search();
        assert_eq!(counted_label("CT heute", state.matching_rows().count()), "CT heute [0]");
        state.blank(true);
        assert_eq!(state.demo_count(), 3);
        assert_eq!(state.matching_rows().count(), state.demo_count());
    }

    #[test]
    fn compact_row_height_reserves_controls_and_text() {
        assert_eq!(study_row_height(14.0, 12.0), 32.0);
        assert_eq!(study_row_height(20.0, 16.0), 32.0);
        assert_eq!(study_row_height(24.0, 16.0), 36.0);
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
            source: 2, gesture: ColumnGesture::Resize { width: 140.0 },
            origin_x: 100.0, last_x: 100.0,
            original: ColumnLayout::default(), centers: vec![],
        };
        assert_eq!(drag.preview(120.0).widths[2], Some(160.0));
        assert_eq!(drag.preview(140.0).widths[2], Some(180.0));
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
        layout.widths[2] = Some(145.0);
        assert_eq!(column_widths(&layout, 1600.0, 7.0)[3], 145.0);
        let mut invalid = layout.clone();
        invalid.order[0] = 999;
        invalid.widths[2] = Some(1.0);
        invalid.validate();
        assert_eq!(invalid.order, DEFAULT_ORDER);
        assert_eq!(invalid.widths[2], Some(MIN_COLUMN_WIDTHS[3]));
        let old: Library = serde_json::from_str(r#"{"groups":[],"dark":true}"#).unwrap();
        assert_eq!(old.columns, ColumnLayout::default());
        let legacy: Library = serde_json::from_str(r#"{"groups":[{"name":"Keep","filters":[]}],"dark":true,"columns":{"order":[0,1,2,3,4,5,6,7,8,9,10],"widths":[null,null,null,null,null,null,null,null,null,null,null]}}"#).unwrap();
        assert_eq!(legacy.columns, ColumnLayout::default());
        assert_eq!(legacy.groups[0].name, "Keep");
        assert_eq!(legacy.dark, Some(true));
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
        f.query="TEST-04".into();assert_eq!(rows.iter().filter(|r|r.accepts(&f)).count(),3);
    }
    #[test]
    fn new_worklist_dialog_creates_in_existing_or_new_group() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worklists.json");
        let mut state = Worklist::new(Some(path.clone()));
        let original = state.draft.clone();
        state.begin_save(true);
        let mut dialog = state.dialog.take().unwrap();
        assert_eq!(dialog.group, Some(0));
        assert!(dialog.filter.name.is_empty());
        assert_eq!(dialog.filter.criteria.len(), 2);
        // Dropping the dialog (cancel) never changes current filters or writes the library.
        assert_eq!(state.draft, original);
        assert!(!path.exists());
        dialog.filter.name = "CT Test".into();
        dialog.filter.description = "Synthetic example".into();
        dialog.filter.favorite = true;
        state.save_dialog(&dialog, Language::English).unwrap();
        assert_eq!(state.active, Some((0, 3)));
        assert_eq!(state.matching_rows().count(), 6);
        assert_eq!(state.library.groups[0].filters[3].description, "Synthetic example");
        assert!(state.library.groups[0].filters[3].favorite);
        assert!(state.save_dialog(&dialog, Language::English).is_err());
        dialog.group = None;
        dialog.new_group = "RADIOLOGIE".into();
        assert!(state.save_dialog(&dialog, Language::English).is_err());
        dialog.new_group = "New group".into();
        state.save_dialog(&dialog, Language::English).unwrap();
        let loaded = load_library(&path).unwrap();
        assert_eq!(loaded.groups.len(), 4);
        assert_eq!(loaded.groups[3].name, "New group");
        assert_eq!(loaded.groups[3].filters[0].name, "CT Test");
        assert_eq!(loaded.groups[3].filters[0].description, "Synthetic example");
        assert_eq!(state.active, Some((3, 0)));
    }

    #[test]
    fn worklist_dialog_validation_does_not_mutate_library() {
        let mut state = Worklist::new(None);
        state.begin_save(true);
        let mut dialog = state.dialog.take().unwrap();
        dialog.group = None;
        assert!(state.save_dialog(&dialog, Language::German).is_err());
        dialog.filter.name = "New worklist".into();
        dialog.new_group = "New group".into();
        assert!(state.save_dialog(&dialog, Language::German).is_err());
        assert_eq!(state.library.groups.len(), 3);
        assert_eq!(state.active, Some((0, 0)));
    }

    #[test]
    fn favorites_edit_duplicate_and_delete_keep_saved_filters_consistent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worklists.json");
        let mut state = Worklist::new(Some(path.clone()));
        state.draft.query = "unsaved".into();
        state.selected.insert("STUDY-01".into());
        state.toggle_favorite((0, 0), Language::English).unwrap();
        assert!(state.library.groups[0].filters[0].favorite);
        assert!(state.draft.favorite && state.applied.favorite);
        assert_eq!(state.draft.query, "unsaved");
        assert!(state.selected.contains("STUDY-01"));
        state.toggle_favorite((0, 0), Language::English).unwrap();
        assert!(!state.library.groups[0].filters[0].favorite);
        state.start_list_action((0, 1), ListAction::Duplicate, Language::English);
        let duplicate = state.dialog.take().unwrap();
        assert!(duplicate.create_new && duplicate.edit_target.is_none());
        assert_eq!(duplicate.filter.name, "CR heute (copy)");
        state.save_dialog(&duplicate, Language::English).unwrap();
        assert_eq!(state.library.groups[0].filters.len(), 4);
        state.start_list_action((0, 1), ListAction::Edit, Language::English);
        let mut edit = state.dialog.take().unwrap();
        edit.filter.name = "CR renamed".into();
        state.save_dialog(&edit, Language::English).unwrap();
        assert_eq!(state.library.groups[0].filters.len(), 4);
        assert_eq!(state.library.groups[0].filters[1].name, "CR renamed");
        state.start_list_action((0, 1), ListAction::Edit, Language::English);
        let mut move_dialog = state.dialog.take().unwrap();
        move_dialog.group = Some(2);
        state.save_dialog(&move_dialog, Language::English).unwrap();
        assert_eq!(state.library.groups[0].filters.len(), 3);
        assert_eq!(state.active, Some((2, 2)));
        state.delete_worklist((2, 0), Language::English).unwrap();
        assert_eq!(state.active, Some((2, 1)));
        state.delete_worklist((2, 1), Language::English).unwrap();
        assert!(state.active.is_none());
        let saved = load_library(&path).unwrap();
        assert_eq!(saved.groups[0].filters.len(), 3);
        assert_eq!(saved.groups[2].filters.len(), 1);
    }

    #[test]
    fn favorite_failure_does_not_change_live_state() {
        let mut state = Worklist::new(None);
        assert!(state.toggle_favorite((0, 0), Language::German).is_err());
        assert!(!state.library.groups[0].filters[0].favorite);
        assert!(!state.draft.favorite && !state.applied.favorite);
        assert!(state.delete_worklist((0, 0), Language::German).is_err());
        assert_eq!(state.library.groups[0].filters.len(), 3);
    }

    #[test]
    fn configurable_search_fields_and_synthetic_metadata() {
        let rows = demo_studies();
        let mut filter = Filter::default();
        set_quick_value(&mut filter, Field::NameOrPid, "TEST-04".into());
        assert_eq!(rows.iter().filter(|s| s.accepts(&filter)).count(), 3);
        set_quick_value(&mut filter, Field::Date, "04.12.2026".into());
        assert_eq!(rows.iter().filter(|s| s.accepts(&filter)).count(), 2);
        set_quick_value(&mut filter, Field::Archive, "RAD Archiv".into());
        set_quick_value(&mut filter, Field::SourceAet, "DEMO_CT".into());
        set_quick_value(&mut filter, Field::Issuer, "DEMO".into());
        assert_eq!(rows.iter().filter(|s| s.accepts(&filter)).count(), 2);
        set_quick_value(&mut filter, Field::StudyUid, rows[3].study_uid.clone());
        assert_eq!(rows.iter().filter(|s| s.accepts(&filter)).count(), 1);
        set_quick_value(&mut filter, Field::Status, "pending".into());
        assert_eq!(rows.iter().filter(|s| s.accepts(&filter)).count(), 0);
        assert_eq!(normalize_date_input("12/04/2026"), "2026-12-04");
        let mut fields = vec![Field::Archive, Field::NameOrPid, Field::Archive];
        normalize_search_fields(&mut fields);
        assert_eq!(fields, vec![Field::Archive, Field::NameOrPid]);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worklists.json");
        let mut state = Worklist::new(Some(path.clone()));
        let mut library = state.library.clone();
        library.search_fields = fields.clone();
        state.commit(library).unwrap();
        assert_eq!(load_library(&path).unwrap().search_fields, fields);
        assert_eq!(state.matching_rows().count(), 6);
        let old: Library = serde_json::from_str(r#"{"groups":[]}"#).unwrap();
        assert_eq!(old.search_fields, default_search_fields());
    }

    #[test]
    fn old_filter_without_description_loads() {
        let filter: Filter = serde_json::from_str(r#"{"name":"Old","criteria":[],"any":false,"query":"","favorite":false}"#).unwrap();
        assert!(filter.description.is_empty());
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
