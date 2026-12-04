#![forbid(unsafe_code)]
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]
mod config;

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
}

impl NoduApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (path, settings, load_failed, status) = match config::config_path() {
            Ok(path) => match config::load(&path) {
                Ok(settings) => (Some(path), settings, false, None),
                Err(error) => (Some(path), Settings::default(), true, Some((false, error.to_string()))),
            },
            Err(error) => (None, Settings::default(), true, Some((false, error.to_string()))),
        };
        apply_theme(&cc.egui_ctx, settings.dark);
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(12.0, 10.0);
            style.spacing.button_padding = egui::vec2(14.0, 8.0);
        });
        Self { saved: settings.clone(), settings, path, load_failed, confirm_replace: false, status }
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
    ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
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

impl eframe::App for NoduApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let lang = self.settings.language;
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("nodu").size(34.0).strong());
                    ui.label(format!("v{VERSION}"));
                });
                ui.label(lang.text("Native PACS-Client · Entwicklungsprototyp", "Native PACS client · development prototype"));
                ui.colored_label(ui.visuals().warn_fg_color, lang.text("VIEWING · Nicht für klinische Nutzung", "VIEWING · Not for clinical use"));
                ui.separator();
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.settings.language, Language::German, "DE");
                    ui.selectable_value(&mut self.settings.language, Language::English, "EN");
                    if ui.checkbox(&mut self.settings.dark, lang.text("Dark Mode", "Dark mode")).changed() {
                        apply_theme(&ctx, self.settings.dark);
                    }
                });
                let lang = self.settings.language;
                ui.add_space(12.0);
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
                        self.settings = self.saved.clone();
                        self.confirm_replace = false;
                        self.status = None;
                        apply_theme(&ctx, self.settings.dark);
                    }
                });
                if self.settings != self.saved {
                    ui.small(lang.text("Ungespeicherte Änderungen", "Unsaved changes"));
                }
                if let Some((ok, message)) = &self.status {
                    if *ok { ui.label(message); }
                    else { ui.colored_label(ui.visuals().error_fg_color, message); }
                }
                ui.separator();
                ui.small(lang.text("Nur lokale Konfiguration. Keine Verbindung, Anmeldung oder DICOM-Bildanzeige implementiert.", "Local configuration only. No connection, authentication or DICOM image display implemented."));
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([850.0, 680.0])
            .with_min_inner_size([520.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native("nodu", options, Box::new(|cc| Ok(Box::new(NoduApp::new(cc)))))
}
