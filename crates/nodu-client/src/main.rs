#![forbid(unsafe_code)]
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]
mod config;
mod worklist;
mod icons;
mod startup_monitor;

use config::{Language, Settings};
use eframe::egui;
use nodu_core::{Endpoint, Service};
use std::path::PathBuf;

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct NoduApp {
    settings: Settings,
    saved: Settings,
    path: Option<PathBuf>,
    load_failed: bool,
    confirm_replace: bool,
    status: Option<(bool, String)>,
    worklist: worklist::Worklist,
    settings_open: bool,
    settings_page: SettingsPage,
    window_preferences: startup_monitor::WindowPreferences,
    window_draft: startup_monitor::Preferences,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsPage { Monitor, Server }

impl NoduApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (path, settings, load_failed, status) = match config::config_path() {
            Ok(path) => match config::load(&path) {
                Ok(settings) => (Some(path), settings, false, None),
                Err(error) => (Some(path), Settings::default(), true, Some((false, error.to_string()))),
            },
            Err(error) => (None, Settings::default(), true, Some((false, error.to_string()))),
        };
        let worklist = worklist::Worklist::new(path.as_ref().map(|p| p.with_file_name("worklists.json")));
        let mut settings = settings;
        let (dark, language) = worklist.preferences();
        if let Some(dark) = dark { settings.dark = dark; }
        if let Some(language) = language { settings.language = language; }
        apply_theme(&cc.egui_ctx, settings.dark);
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(7.0, 5.0);
            style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
            style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
            style.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
            style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(21.0));
            style.spacing.interact_size.y = 25.0;
            style.spacing.button_padding = egui::vec2(9.0, 5.0);
        });
        let window_preferences = startup_monitor::WindowPreferences::new(path.as_ref().map(|p| p.with_file_name("window.json")));
        window_preferences.place(cc);
        let window_draft = window_preferences.preferences();
        Self { saved: settings.clone(), settings, path, load_failed, confirm_replace: false, status, worklist, settings_open: false,
            settings_page: SettingsPage::Monitor, window_preferences, window_draft }
    }

    fn save(&mut self) {
        let lang = self.settings.language;
        if let Some(path) = &self.path {
            match config::save(path, &self.settings) {
                Ok(()) => {
                    self.saved = self.settings.clone();
                    self.load_failed = false;
                    self.confirm_replace = false;
                    self.status = Some((true, lang.text("Konfiguration gespeichert.", "Configuration saved.").into()));
                }
                Err(error) => self.status = Some((false, error.to_string())),
            }
        }
    }
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    let theme = if dark { egui::Theme::Dark } else { egui::Theme::Light };
    let mut visuals = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    if dark {
        visuals.panel_fill = egui::Color32::from_rgb(16, 17, 19);
        visuals.faint_bg_color = egui::Color32::from_rgb(30, 34, 40);
        visuals.window_fill = egui::Color32::from_rgb(23, 24, 27);
        visuals.extreme_bg_color = egui::Color32::from_rgb(27, 29, 32);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(34, 36, 40);
        visuals.selection.bg_fill = egui::Color32::from_rgb(16, 62, 101);
        visuals.hyperlink_color = egui::Color32::from_rgb(57, 184, 234);
    } else {
        visuals.panel_fill = egui::Color32::from_rgb(247, 249, 252);
        visuals.faint_bg_color = egui::Color32::from_rgb(228, 234, 241);
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(20, 29, 42);
        visuals.widgets.noninteractive.bg_stroke.color = egui::Color32::from_rgb(153, 165, 181);
        visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(21, 33, 48);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(226, 232, 240);
        visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(232, 237, 244);
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(160, 174, 191));
        visuals.widgets.hovered.fg_stroke.color = egui::Color32::from_rgb(12, 34, 60);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(208, 228, 247);
        visuals.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(208, 228, 247);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 112, 172));
        visuals.widgets.active.fg_stroke.color = egui::Color32::from_rgb(12, 34, 60);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(187, 217, 245);
        visuals.selection.stroke.color = egui::Color32::from_rgb(14, 53, 91);
        visuals.warn_fg_color = egui::Color32::from_rgb(151, 66, 0);
        visuals.error_fg_color = egui::Color32::from_rgb(160, 24, 35);
        visuals.window_fill = egui::Color32::WHITE;
        visuals.extreme_bg_color = egui::Color32::WHITE;
        visuals.selection.bg_fill = egui::Color32::from_rgb(205, 229, 248);
        visuals.hyperlink_color = egui::Color32::from_rgb(8, 102, 160);
    }
    ctx.set_visuals_of(theme, visuals);
    ctx.set_theme(theme);
    ctx.request_repaint();
}

fn endpoint_field(ui: &mut egui::Ui, lang: Language, label: &str, value: &mut String, service: Service) {
    ui.label(egui::RichText::new(label).strong());
    ui.add(egui::TextEdit::singleline(value).desired_width(420.0)
        .hint_text(lang.text("IP-Adresse oder FQDN[:Port]", "IP address or FQDN[:port]")));
    if value.is_empty() {
        ui.small(lang.text("Noch nicht konfiguriert", "Not configured"));
    } else {
        match Endpoint::parse(value, service) {
            Ok(endpoint) => {
                ui.small(format!("{} {}", lang.text("Gültige Eingabe · Port", "Valid input · port"), endpoint.port));
            }
            Err(_) => {
                ui.colored_label(ui.visuals().error_fg_color, lang.text("Ungültige Adresse oder Port", "Invalid address or port"));
            }
        }
    }
    ui.add_space(8.0);
}

impl NoduApp {
    fn settings_content(&mut self, ui: &mut egui::Ui) {
        let lang = self.settings.language;
        ui.heading(lang.text("Serverkonfiguration", "Server configuration"));
        ui.label(lang.text("IP-Adresse oder FQDN mit optionalem Port. Keine URL.", "IP address or FQDN with optional port. No URL."));
        ui.small(lang.text("IPv6 mit Port: [2001:db8::1]:8443", "IPv6 with port: [2001:db8::1]:8443"));
        ui.add_space(12.0);
        endpoint_field(ui, lang, "nodu Server", &mut self.settings.nodu_host, Service::Nodu);
        endpoint_field(ui, lang, "DIMSE", &mut self.settings.dimse_host, Service::Dimse);
        endpoint_field(ui, lang, "Keycloak", &mut self.settings.keycloak_host, Service::Keycloak);
        if self.load_failed {
            ui.colored_label(ui.visuals().warn_fg_color, lang.text("Vorhandene Konfiguration konnte nicht geladen werden.", "Existing configuration could not be loaded."));
            ui.checkbox(&mut self.confirm_replace, lang.text("Konfiguration ausdrücklich ersetzen", "Explicitly replace configuration"));
        }
        let can_save = self.path.is_some() && self.settings.validate().is_ok() && (!self.load_failed || self.confirm_replace);
        ui.horizontal(|ui| {
            if ui.add_enabled(can_save, egui::Button::new(lang.text("Speichern", "Save"))).clicked() {
                self.save();
            }
            if ui.button(lang.text("Änderungen verwerfen", "Discard changes")).clicked() {
                let dark = self.settings.dark;
                let language = self.settings.language;
                self.settings = self.saved.clone();
                self.settings.dark = dark;
                self.settings.language = language;
                self.confirm_replace = false;
                self.status = None;
            }
        });
        if self.settings.nodu_host != self.saved.nodu_host || self.settings.dimse_host != self.saved.dimse_host || self.settings.keycloak_host != self.saved.keycloak_host {
            ui.small(lang.text("Ungespeicherte Änderungen", "Unsaved changes"));
        }
        if let Some((ok, message)) = &self.status {
            if *ok { ui.label(message); }
            else { ui.colored_label(ui.visuals().error_fg_color, message); }
        }
        ui.separator();
        ui.small(lang.text("Nur lokale Konfiguration. Keine Verbindung, Anmeldung oder DICOM-Bildanzeige implementiert.", "Local configuration only. No connection, authentication or DICOM image display implemented."));
    }
}

impl eframe::App for NoduApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.window_preferences.observe(frame, &ctx);
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !self.settings_open
            && ctx.input(|i| i.viewport().fullscreen.unwrap_or(false)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        let before = (self.settings.dark, self.settings.language);
        egui::Panel::top("nodu_header").show(ui, |ui| {
            let l = self.settings.language;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("nodu").size(25.0).strong());
                ui.small(format!("v{VERSION}"));
                ui.separator();
                ui.colored_label(ui.visuals().warn_fg_color, l.text("VIEWING · Nicht für klinische Nutzung", "VIEWING · Not for clinical use"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icons::settings_button(ui).on_hover_text(l.text("Einstellungen", "Settings")).clicked() {
                        self.window_draft = self.window_preferences.preferences();
                        self.settings_open = true;
                    }
                    egui::ComboBox::from_id_salt("header_language").width(48.0)
                        .selected_text(self.settings.language.text("DE", "EN"))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.settings.language, Language::German, "DE");
                            ui.selectable_value(&mut self.settings.language, Language::English, "EN");
                        });
                    if ui.button(if self.settings.dark { l.text("Hell", "Light") } else { l.text("Dunkel", "Dark") }).clicked() {
                        self.settings.dark = !self.settings.dark;
                    }
                    ui.separator();
                    // No live connections in this prototype: all three services are disconnected.
                    for name in ["nodu Server", "Keycloak", "DICOM"] {
                        ui.horizontal(|ui| {
                            ui.label(name);
                            icons::connection_dot(ui, false, false)
                                .on_hover_text(l.text("Keine Verbindung – noch nicht implementiert", "Disconnected – not implemented yet"));
                        });
                    }
                });
            });
        });
        if before != (self.settings.dark, self.settings.language) {
            apply_theme(&ctx, self.settings.dark);
            self.worklist.set_preferences(self.settings.dark, self.settings.language);
        }
        self.worklist.show(ui, self.settings.language);
        if self.settings_open {
            let mut open = true;
            egui::Window::new(self.settings.language.text("Einstellungen", "Settings"))
                .id(egui::Id::unique("server_settings")).open(&mut open).collapsible(false).resizable(true).default_width(660.0)
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 60.0))
                .show(&ctx, |ui| {
                    let l = self.settings.language;
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(155.0);
                            ui.selectable_value(&mut self.settings_page, SettingsPage::Monitor, l.text("Monitor & Fenster", "Monitor & window"));
                            ui.selectable_value(&mut self.settings_page, SettingsPage::Server, l.text("Serverkonfiguration", "Server configuration"));
                        });
                        ui.separator();
                        ui.vertical(|ui| {
                            ui.set_min_width(420.0);
                            egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| match self.settings_page {
                                SettingsPage::Monitor => {
                                    self.window_draft.show(ui, l);
                                    if let Some(error) = &self.window_preferences.error {
                                        ui.colored_label(ui.visuals().error_fg_color, error);
                                    }
                                    ui.add_space(12.0);
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        if ui.button(l.text("Zurücksetzen", "Reset")).clicked() {
                                            self.window_draft = startup_monitor::Preferences::default();
                                        }
                                        if ui.button(l.text("Abbrechen", "Cancel")).clicked() {
                                            self.window_draft = self.window_preferences.preferences();
                                            self.settings_open = false;
                                        }
                                        if ui.button(l.text("Übernehmen", "Apply")).clicked()
                                            && self.window_preferences.apply(self.window_draft.clone()) {
                                            self.settings_open = false;
                                        }
                                    });
                                }
                                SettingsPage::Server => self.settings_content(ui),
                            });
                        });
                    });
                });
            self.settings_open = open && self.settings_open;
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            // Position the normal window before maximizing, so the OS chooses the intended monitor.
            .with_inner_size([1000.0, 700.0])
            .with_maximized(false)
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("nodu", options, Box::new(|cc| Ok(Box::new(NoduApp::new(cc)))))
}
