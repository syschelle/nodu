//! Best-effort native startup placement and per-OS-user window preferences.
use crate::config::Language;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{fs, io, io::Write, path::{Path, PathBuf}, time::{Duration, Instant}};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Display {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    primary: bool,
}

fn select_display(displays: &[Display]) -> Option<usize> {
    let valid = || displays.iter().enumerate().filter(|(_, d)| d.width > 0 && d.height > 0);
    // Compare current physical pixels, not logical/DPI-adjusted dimensions.
    // The topmost display breaks ties when two screens share the same left edge.
    let key = |(i, d): &(usize, &Display)| (d.x, d.y, *i);
    valid()
        .filter(|(_, d)| d.width == 1920 && d.height == 1080)
        .min_by_key(key)
        .or_else(|| valid().filter(|(_, d)| d.primary).min_by_key(key))
        .or_else(|| valid().min_by_key(key))
        .map(|(i, _)| i)
}

fn centered_position(display: Display, outer_width: u32, outer_height: u32) -> (i32, i32) {
    // Stay on the target display even if the normal window is larger than it.
    let dx = (display.width.saturating_sub(outer_width) / 2) as i32;
    let dy = (display.height.saturating_sub(outer_height) / 2) as i32;
    (display.x.saturating_add(dx), display.y.saturating_add(dy))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StartMonitor {
    #[default]
    LeftmostFullHd,
    Primary,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WindowMode {
    #[default]
    Normal,
    Maximized,
    Fullscreen,
    Last,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    monitor: StartMonitor,
    remember_monitor: bool,
    mode: WindowMode,
    remember_geometry: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self { monitor: StartMonitor::LeftmostFullHd, remember_monitor: true,
            mode: WindowMode::Normal, remember_geometry: true }
    }
}

impl Preferences {
    pub(crate) fn show(&mut self, ui: &mut egui::Ui, l: Language) {
        ui.heading(l.text("Monitor & Fenster", "Monitor & window"));
        ui.add_space(8.0);
        ui.strong(l.text("Startmonitor", "Startup monitor"));
        egui::ComboBox::from_id_salt("start_monitor").width(300.0)
            .selected_text(match self.monitor {
                StartMonitor::LeftmostFullHd => l.text("Automatisch (linkester 1920 × 1080)", "Automatic (leftmost 1920 × 1080)"),
                StartMonitor::Primary => l.text("Hauptmonitor", "Primary monitor"),
            }).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.monitor, StartMonitor::LeftmostFullHd,
                    l.text("Automatisch (linkester 1920 × 1080)", "Automatic (leftmost 1920 × 1080)"));
                ui.selectable_value(&mut self.monitor, StartMonitor::Primary, l.text("Hauptmonitor", "Primary monitor"));
            });
        ui.checkbox(&mut self.remember_monitor, l.text("Letzten Monitor merken und beim nächsten Start verwenden", "Remember last monitor and use it at next startup"));
        ui.add_space(12.0);
        ui.separator();
        ui.strong(l.text("Fensterverhalten", "Window mode at startup"));
        ui.radio_value(&mut self.mode, WindowMode::Normal, l.text("Normales Fenster", "Normal window"));
        ui.radio_value(&mut self.mode, WindowMode::Maximized, l.text("Maximiert", "Maximized"));
        ui.radio_value(&mut self.mode, WindowMode::Fullscreen, l.text("Vollbild (randlos)", "Fullscreen (borderless)"));
        ui.radio_value(&mut self.mode, WindowMode::Last, l.text("Letzten Fenstermodus verwenden", "Restore last window mode"));
        ui.checkbox(&mut self.remember_geometry, l.text("Fenstergröße und -position merken", "Remember window size and position"));
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct MonitorIdentity {
    name: Option<String>,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Geometry {
    offset_x: i32,
    offset_y: i32,
    inner_width: u32,
    inner_height: u32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    preferences: Preferences,
    monitor: Option<MonitorIdentity>,
    geometry: Option<Geometry>,
    last_mode: WindowMode,
}

fn matching_monitor(saved: &MonitorIdentity, monitors: &[MonitorIdentity]) -> Option<usize> {
    if let Some(i) = monitors.iter().position(|m| m == saved) { return Some(i); }
    // A unique OS name can survive a rearrangement or resolution change.
    let name = saved.name.as_ref().filter(|n| !n.is_empty())?;
    let mut matches = monitors.iter().enumerate().filter(|(_, m)| m.name.as_ref() == Some(name));
    let (i, _) = matches.next()?;
    if matches.next().is_none() { Some(i) } else { None }
}

fn choose_display(stored: &Stored, displays: &[Display], identities: &[MonitorIdentity]) -> Option<usize> {
    if stored.preferences.remember_monitor {
        if let Some(i) = stored.monitor.as_ref().and_then(|m| matching_monitor(m, identities)) {
            if displays.get(i).is_some_and(|d| d.width > 0 && d.height > 0) { return Some(i); }
        }
    }
    if stored.preferences.monitor == StartMonitor::Primary {
        if let Some(i) = displays.iter().position(|d| d.primary && d.width > 0 && d.height > 0) { return Some(i); }
    }
    select_display(displays)
}

fn restore_position(display: Display, size: (u32,u32), geometry: Option<Geometry>) -> (i32,i32) {
    if let Some(g) = geometry {
        let max_x = display.width.saturating_sub(size.0).min(i32::MAX as u32) as i32;
        let max_y = display.height.saturating_sub(size.1).min(i32::MAX as u32) as i32;
        (display.x.saturating_add(g.offset_x.clamp(0, max_x)), display.y.saturating_add(g.offset_y.clamp(0, max_y)))
    } else { centered_position(display, size.0, size.1) }
}

fn load(path: &Path) -> io::Result<Stored> {
    match fs::read(path) {
        Ok(data) => serde_json::from_slice(&data).map_err(io::Error::other),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Stored::default()),
        Err(e) => Err(e),
    }
}
fn save(path: &Path, value: &Stored) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Missing parent"))?;
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(file.as_file_mut(), value).map_err(io::Error::other)?;
    file.write_all(b"\n")?;
    file.as_file_mut().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}

pub(crate) struct WindowPreferences {
    path: Option<PathBuf>,
    stored: Stored,
    persisted: Stored,
    changed_at: Instant,
    started_at: Instant,
    pending_geometry: bool,
    blocked: bool,
    pub(crate) error: Option<String>,
}
impl WindowPreferences {
    pub(crate) fn new(path: Option<PathBuf>) -> Self {
        let (stored, blocked, error) = match path.as_deref().map(load) {
            Some(Ok(s)) => (s, false, None),
            Some(Err(e)) => (Stored::default(), true, Some(format!("window.json: {e}"))),
            None => (Stored::default(), true, Some("Window configuration directory unavailable".into())),
        };
        Self { path, persisted: stored.clone(), stored, changed_at: Instant::now(),
            started_at: Instant::now(), pending_geometry: false, blocked, error }
    }
    pub(crate) fn preferences(&self) -> Preferences { self.stored.preferences.clone() }
    pub(crate) fn apply(&mut self, preferences: Preferences) -> bool {
        let mut next = self.stored.clone();
        next.preferences = preferences;
        if !next.preferences.remember_monitor { next.monitor = None; }
        if !next.preferences.remember_geometry { next.geometry = None; }
        match self.write(&next) {
            Ok(()) => { self.stored = next.clone(); self.persisted = next; self.error = None; true }
            Err(e) => { self.error = Some(e.to_string()); false }
        }
    }
    fn write(&self, value: &Stored) -> io::Result<()> {
        if self.blocked { return Err(io::Error::other("window.json: original file preserved; persistence unavailable")); }
        save(self.path.as_deref().ok_or_else(|| io::Error::other("Missing window path"))?, value)
    }
    pub(crate) fn place(&self, cc: &eframe::CreationContext<'_>) {
        let Some(window) = cc.winit_window() else { return; };
        let monitors: Vec<_> = window.available_monitors().collect();
        let primary = window.primary_monitor();
        let displays: Vec<_> = monitors.iter().map(|m| {
            let p = m.position(); let s = m.size();
            Display { x:p.x, y:p.y, width:s.width, height:s.height, primary:primary.as_ref()==Some(m) }
        }).collect();
        let identities: Vec<_> = monitors.iter().map(|m| {
            let p = m.position(); let s = m.size();
            MonitorIdentity { name:m.name(), x:p.x, y:p.y, width:s.width, height:s.height }
        }).collect();
        if let Some(i) = choose_display(&self.stored, &displays, &identities) {
            let d = displays[i];
            let mut size = window.inner_size();
            let restore = self.stored.preferences.remember_geometry.then_some(self.stored.geometry).flatten();
            if let Some(g) = restore {
                size.width = g.inner_width.clamp(1, d.width.saturating_sub(32).max(1));
                size.height = g.inner_height.clamp(1, d.height.saturating_sub(80).max(1));
                let _ = window.request_inner_size(size);
            }
            let outer = window.outer_size();
            let (x,y) = restore_position(d, (outer.width,outer.height), restore);
            let mut pos = monitors[i].position();
            pos.x=x; pos.y=y;
            window.set_outer_position(pos);
        }
        let mode = if self.stored.preferences.mode == WindowMode::Last { self.stored.last_mode }
            else { self.stored.preferences.mode };
        match mode {
            WindowMode::Maximized => window.set_maximized(true),
            WindowMode::Fullscreen => cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true)),
            WindowMode::Normal | WindowMode::Last => window.set_maximized(false),
        }
    }
    pub(crate) fn observe(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        if self.blocked { return; }
        let close = ctx.input(|i| i.viewport().close_requested());
        // Ignore transient geometry during initial OS placement, unless closing.
        if self.started_at.elapsed() < Duration::from_secs(1) && !close {
            ctx.request_repaint_after(Duration::from_secs(1));
            return;
        }
        let Some(window) = frame.winit_window() else { return; };
        if !window.is_minimized().unwrap_or(false) {
            if let Some(m) = window.current_monitor() {
                let p=m.position(); let s=m.size();
                let mut next=self.stored.clone();
                let id = MonitorIdentity {name:m.name(),x:p.x,y:p.y,width:s.width,height:s.height};
                let mode=if window.fullscreen().is_some() {WindowMode::Fullscreen}
                    else if window.is_maximized() {WindowMode::Maximized} else {WindowMode::Normal};
                if next.preferences.remember_monitor { next.monitor=Some(id); }
                next.last_mode=mode;
                if next.preferences.remember_geometry && mode == WindowMode::Normal {
                    if let Ok(pos)=window.outer_position() {
                        let size=window.inner_size();
                        if size.width>0 && size.height>0 {
                            next.geometry=Some(Geometry {offset_x:pos.x.saturating_sub(p.x),offset_y:pos.y.saturating_sub(p.y),
                                inner_width:size.width,inner_height:size.height});
                        }
                    }
                }
                if next!=self.stored {
                    self.stored=next;
                    self.changed_at=Instant::now();
                    self.pending_geometry=true;
                }
            }
        }
        if self.stored != self.persisted && (close || (self.pending_geometry && self.changed_at.elapsed()>=Duration::from_millis(750))) {
            match self.write(&self.stored) {
                Ok(()) => { self.persisted=self.stored.clone(); self.error=None; }
                Err(e) => self.error=Some(e.to_string()),
            }
            self.pending_geometry=false;
        } else if self.pending_geometry {
            ctx.request_repaint_after(Duration::from_millis(750));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(x: i32, y: i32, width: u32, height: u32, primary: bool) -> Display {
        Display { x, y, width, height, primary }
    }

    #[test]
    fn prefers_leftmost_full_hd_not_enumeration_or_primary_order() {
        let displays = [
            display(1920, 0, 1920, 1080, false),
            display(0, 0, 1920, 1080, true),
            display(-1920, 0, 1920, 1080, false),
            display(-4480, 0, 2560, 1440, false),
        ];
        assert_eq!(select_display(&displays), Some(2));
    }

    #[test]
    fn excludes_portrait_and_prefers_topmost_when_left_edges_match() {
        let displays = [
            display(-3000, 0, 1080, 1920, false),
            display(-1920, 1080, 1920, 1080, false),
            display(-1920, 0, 1920, 1080, false),
        ];
        assert_eq!(select_display(&displays), Some(2));
    }

    #[test]
    fn falls_back_to_primary_then_leftmost_valid() {
        let mut displays = [
            display(-1280, 0, 1280, 720, false),
            display(0, 0, 2560, 1440, true),
        ];
        assert_eq!(select_display(&displays), Some(1));
        displays[1].primary = false;
        assert_eq!(select_display(&displays), Some(0));
        assert_eq!(select_display(&[display(0, 0, 0, 1080, true)]), None);
        assert_eq!(select_display(&[]), None);
    }

    #[test]
    fn remembered_monitor_overrides_automatic_and_missing_falls_back() {
        let displays=[display(-1920,0,1920,1080,false),display(0,0,1920,1080,true)];
        let ids=[MonitorIdentity{name:Some("Left".into()),x:-1920,y:0,width:1920,height:1080},
            MonitorIdentity{name:Some("Right".into()),x:0,y:0,width:1920,height:1080}];
        let mut stored=Stored{monitor:Some(ids[1].clone()),..Stored::default()};
        assert_eq!(choose_display(&stored,&displays,&ids),Some(1));
        stored.monitor.as_mut().unwrap().x=3000;
        assert_eq!(choose_display(&stored,&displays,&ids),Some(1));
        stored.monitor.as_mut().unwrap().name=Some("Missing".into());
        assert_eq!(choose_display(&stored,&displays,&ids),Some(0));
        stored.preferences.remember_monitor=false;
        stored.preferences.monitor=StartMonitor::Primary;
        assert_eq!(choose_display(&stored,&displays,&ids),Some(1));
    }

    #[test]
    fn normal_geometry_is_clamped_and_preferences_round_trip() {
        let g=Geometry{offset_x:9999,offset_y:-300,inner_width:1000,inner_height:700};
        assert_eq!(restore_position(display(-1920,0,1920,1080,false),(1000,700),Some(g)),(-1000,0));
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join("window.json");
        let mut s=Stored{geometry:Some(g),..Stored::default()};
        assert_eq!(s.preferences.mode,WindowMode::Normal);
        s.preferences.mode=WindowMode::Last;
        save(&path,&s).unwrap();
        assert_eq!(load(&path).unwrap(),s);
        fs::write(&path,b"invalid").unwrap();
        let mut state=WindowPreferences::new(Some(path.clone()));
        assert!(!state.apply(Preferences::default()));
        assert_eq!(fs::read(path).unwrap(),b"invalid");
    }

    #[test]
    fn centers_in_physical_coordinates_and_handles_oversized_windows() {
        let d = display(-1920, -1080, 1920, 1080, false);
        assert_eq!(centered_position(d, 1000, 700), (-1460, -890));
        assert_eq!(centered_position(d, 2000, 1200), (-1920, -1080));
    }
}
