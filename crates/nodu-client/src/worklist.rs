use crate::config::Language;
use eframe::egui;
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
struct Library { groups: Vec<Group>, dark: Option<bool>, language: Option<Language> }

fn preset(name: &str, criteria: Vec<Criterion>, favorite: bool) -> Filter {
    Filter { name: name.into(), criteria, favorite, ..Filter::default() }
}
impl Default for Library {
    fn default() -> Self {
        let c = Criterion::new;
        Self { dark: None, language: None, groups: vec![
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
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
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
        birth:format!("1980-03-{:02}",i+10),sex:if i.is_multiple_of(2) {"w"} else {"m"},status:i%3
    }).collect()
}

struct SaveDialog { group_only: bool, name: String, group: Option<usize>, new_group: String, favorite: bool, error: String }

pub struct Worklist {
    library: Library, path: Option<PathBuf>, load_error: bool, notice: String,
    draft: Filter, applied: Filter, active: Option<(usize,usize)>, demo: bool,
    rows: Vec<Study>, selected: BTreeSet<String>, sort: usize, ascending: bool,
    collapsed: bool, criteria_open: bool, dialog: Option<SaveDialog>,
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
            selected:BTreeSet::new(),sort:4,ascending:true,collapsed:false,criteria_open:true,dialog:None }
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
    fn open_filter(&mut self, index:(usize,usize)) {
        self.draft=self.library.groups[index.0].filters[index.1].clone();
        self.active=Some(index); self.demo=false; self.search();
    }
    fn search(&mut self) {self.applied=self.draft.clone();self.selected.clear();}
    fn blank(&mut self,demo:bool) {
        self.active=None; self.demo=demo; self.draft=Filter::default(); self.search();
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
            if ui.button(l.text("▱  Alle Studien","▱  All studies")).clicked(){self.blank(false);self.draft.name=l.text("Alle Studien","All studies").into();self.search();}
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
                        let text=format!("{}  {}",f.name,self.count(f));
                        if ui.selectable_label(self.active==Some((i,j)),text).on_hover_text(&f.name).clicked(){choice=Some((i,j));}
                    }
                    if g.filters.is_empty(){ui.small(l.text("Keine Filter","No filters"));}
                });
            }
            ui.separator();
            ui.strong(l.text("Demolisten","Demo lists"));
            if ui.selectable_label(self.demo,l.text("Fallbesprechung  3","Case review  3")).clicked(){self.blank(true);}
            ui.separator();
            ui.strong(l.text("Favoriten","Favorites"));
            for (i,g) in self.library.groups.iter().enumerate(){
                for (j,f) in g.filters.iter().enumerate().filter(|(_,f)|f.favorite){
                    if ui.selectable_label(self.active==Some((i,j)),format!("★ {}  {}",f.name,self.count(f))).clicked(){choice=Some((i,j));}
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
    fn criteria(&mut self,ui:&mut egui::Ui,l:Language){
        egui::Frame::group(ui.style()).show(ui,|ui|{
            ui.horizontal_wrapped(|ui|{
                if ui.small_button(if self.criteria_open {"▾"}else{"▸"}).clicked(){self.criteria_open= !self.criteria_open;}
                ui.strong(l.text("Suchkriterien","Search criteria"));
                ui.label(l.text("Verknüpfung:","Match:"));
                ui.selectable_value(&mut self.draft.any,false,l.text("UND","AND"));
                ui.selectable_value(&mut self.draft.any,true,l.text("ODER","OR"));
            });
            if self.criteria_open{
                let mut remove=Vec::new();
                if ui.available_width()>=850.0 {
                    ui.columns(2,|columns|{
                        let split=self.draft.criteria.len().div_ceil(2);
                        for (i,c) in self.draft.criteria.iter_mut().enumerate(){
                            if Self::criterion_ui(&mut columns[usize::from(i>=split)],i,c,l){remove.push(i);}
                        }
                    });
                }else{
                    for (i,c) in self.draft.criteria.iter_mut().enumerate(){if Self::criterion_ui(ui,i,c,l){remove.push(i);}}
                }
                for i in remove.into_iter().rev(){self.draft.criteria.remove(i);}
                if ui.link(l.text("+ Kriterium hinzufügen","+ Add criterion")).clicked(){self.draft.criteria.push(Criterion::new(Field::Patient,""));}
                ui.small(l.text("Demo: heute = 04.12.2026; Datum auch als JJJJ-MM-TT.","Demo: today = 2026-12-04; dates also as YYYY-MM-DD."));
            }
        });
    }
    fn table(&mut self,ui:&mut egui::Ui,l:Language){
        let mut rows:Vec<_>=self.rows.iter().filter(|r|r.accepts(&self.applied)&&(!self.demo||matches!(r.id.as_str(),"TEST-01"|"TEST-04"|"TEST-09"))).cloned().collect();
        let key=|s:&Study,col:usize|->String{match col{0=>s.patient.clone(),1=>s.id.clone(),2=>s.modality.into(),3=>s.date.into(),4=>s.time.into(),5=>s.accession.clone(),6=>s.description.into(),7=>s.service.into(),8=>s.physician.into(),9=>s.location.into(),_=>s.status.to_string()}};
        rows.sort_by(|a,b|{let order=key(a,self.sort).cmp(&key(b,self.sort));if self.ascending{order}else{order.reverse()}});
        let headers=[l.text("Patient","Patient"),l.text("Patienten-ID","Patient ID"),l.text("Mod.","Mod."),l.text("Datum","Date"),l.text("Uhrzeit","Time"),"Accession",l.text("Beschreibung","Description"),l.text("Anf. Stelle","Requesting service"),l.text("Anf. Arzt","Requesting physician"),l.text("Ort","Location"),l.text("Status","Status")];
        let height=(ui.available_height()-32.0).max(110.0);
        egui::ScrollArea::both().max_height(height).show(ui,|ui|{
            egui::Grid::new("study_table").striped(true).min_col_width(36.0).spacing([12.0,6.0]).show(ui,|ui|{
                ui.label("");
                for (i,header) in headers.iter().enumerate(){
                    let label=format!("{header}{}",if self.sort==i{if self.ascending{" ▲"}else{" ▼"}}else{""});
                    if ui.small_button(label).clicked(){if self.sort==i{self.ascending= !self.ascending;}else{self.sort=i;self.ascending=true;}}
                }
                ui.end_row();
                for s in &rows{
                    let mut selected=self.selected.contains(&s.id);
                    if ui.checkbox(&mut selected,"").changed(){if selected{self.selected.insert(s.id.clone());}else{self.selected.remove(&s.id);}}
                    ui.vertical(|ui|{ui.strong(&s.patient);ui.small(format!("*{} | {}",s.birth,s.sex));});
                    for i in 1..10{ui.label(key(s,i));}
                    let (status,color)=match s.status{
                        0=>(l.text("✓ Befundet","✓ Reported"),if ui.visuals().dark_mode{egui::Color32::from_rgb(73,190,115)}else{egui::Color32::from_rgb(18,112,54)}),
                        1=>(l.text("◯ In Bearbeitung","◯ In progress"),ui.visuals().hyperlink_color),
                        _=>(l.text("◷ Ausstehend","◷ Pending"),egui::Color32::GRAY),
                    };
                    ui.colored_label(color,status);ui.end_row();
                }
            });
            if rows.is_empty(){ui.label(l.text("Keine passenden Demo-Studien","No matching demo studies"));}
        });
        ui.separator();
        ui.horizontal_wrapped(|ui|{
            ui.label(format!("{} {} · {} {}",rows.len(),l.text("Studien","studies"),self.selected.len(),l.text("ausgewählt","selected")));
            if ui.small_button(l.text("↻ Aktualisieren","↻ Refresh")).clicked(){self.search();}
            if self.draft!=self.applied{ui.small(l.text("Suchkriterien geändert","Search criteria changed"));}
            ui.small(l.text("Synthetische Daten · Offline","Synthetic data · Offline"));
        });
    }
    pub fn show(&mut self,ui:&mut egui::Ui,l:Language){
        let width=if self.collapsed{42.0}else{185.0};
        egui::Panel::left("worklists").exact_size(width).resizable(false).show(ui,|ui|self.sidebar(ui,l));
        egui::CentralPanel::default().show(ui,|ui|{
            let title=if self.demo{l.text("Fallbesprechung","Case review")}else if self.draft.name.is_empty(){l.text("Neue Suche","New search")}else{&self.draft.name};
            ui.heading(format!("Worklist – {title}"));
            self.criteria(ui,l);
            ui.horizontal_wrapped(|ui|{
                ui.add(egui::TextEdit::singleline(&mut self.draft.query).desired_width(260.0).hint_text(l.text("Patient, ID, Accession …","Patient, ID, accession …")));
                if ui.button(egui::RichText::new(l.text("Suchen","Search")).strong()).clicked(){self.search();}
                if ui.button(l.text("Filter speichern","Save filter")).clicked(){self.begin_save(false);}
                if ui.button(l.text("Zurücksetzen","Reset")).clicked(){self.blank(false);}
            });
            if !self.notice.is_empty(){ui.small(&self.notice);}
            self.table(ui,l);
        });
        self.save_window(ui.ctx(),l);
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
