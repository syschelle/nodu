# Drehbuch – nodu | Rust PACS Client für DICOM-Server

Konzeptversion 1.3 · 30.11.2026 · Anforderungsdefinition

## 1. Ziel und Architektur
Native Windows-Anwendung (x86_64, ab Windows 11) und macOS-Anwendung (ab macOS 26 Tahoe, aarch64, ausschließlich Apple Silicon) in Rust, ohne lokale Client-Datenbank. Zentraler nodu Profile Service in Kubernetes für Profile, Administration und Softwareverteilung; nicht im medizinischen Bildübertragungsweg. DICOM-Server bleibt führend. Geschwindigkeit, Mehrmonitorfähigkeit, konfigurierbares Corporate Design, DE/EN, Dark/Light und modulare Architektur sind Kernanforderungen. Temporäre Bilddaten im RAM; optionaler geschützter temporärer Dateicache nur nach Freigabe. Keine dauerhafte lokale Patientenbildhaltung.

## 2. Kommunikation
C-ECHO, C-FIND, C-MOVE/C-GET, Storage SCP und C-STORE soweit unterstützt; WADO für serverseitige Vorschaubilder und optional vollständige DICOM-Objekte. WADO-URI/RS, Authentifizierung, TLS, SOP Classes, Transfer Syntaxes und Suchattribute anhand des DICOM-Server Conformance Statements und realer Tests bestätigen. Verbindungen mit unabhängigen Host-Eingaben (IP oder FQDN, optionaler Port) gemäß Kapitel 28; Calling/Called AE, WADO-Pfad, Timeout und Parallelitätsgrenzen separat zentral konfigurieren. Zugangsdaten im OS-Schlüsselspeicher schützen.

## 3. Suche und Arbeitslisten
Freie Suchfelder und konfigurierbare Spalten, Reihenfolge, Breite, Sortierung, Gruppierung. Listen erstellen, duplizieren, löschen, manuell aktualisieren. Beispiele CT heute, CR heute, MR heute, ZNA. Individuelles Polling ab einer Minute, optional Hintergrundbetrieb, keine überlappenden Abfragen derselben Liste. Auswahl und Scrollposition erhalten, neue Studien markieren, letzten erfolgreichen Abgleich und veraltete Ergebnisse bei Fehlern anzeigen.

| Feld | DICOM-Tag |
|---|---|
| Patient Name | (0010,0010) |
| Patient ID | (0010,0020) |
| Accession Number | (0008,0050) |
| Study Date / Time | (0008,0020) / (0008,0030) |
| Study Description | (0008,1030) |
| Modalities in Study | (0008,0061) |
| Requesting Service | (0032,1033) |
| Requesting Physician | (0032,1032) |
| Current Patient Location | (0038,0300) |
| Study Instance UID | (0020,000D) |

Weitere Standard-Tags konfigurierbar; herstellerspezifische Erweiterungen und Private Tags zunächst nicht erforderlich. UND/ODER, Wildcards und Mehrfachwerte soweit unterstützt; gegebenenfalls mehrere Abfragen mit Deduplizierung. Nicht unterstützte Filter niemals stillschweigend ignorieren. DICOM-Server-Suchunterstützung insbesondere für Requesting Service, Physician und Location offen.

## 4. Geplante Arbeitslisten und Demolisten
Dynamische, manuelle und kombinierte Demolisten. Täglich, wöchentlich, zweiwöchentlich, monatlich nach Datum oder Wochentag, benutzerdefinierte Wochenintervalle. Mehrere Termine mit individuellen Uhrzeiten auch am selben Tag; Ankerdatum für mehrwöchige Zyklen. Kein Feiertagskalender. Zeitfilter heute, gestern, rollierende Zeiträume, freie Datumsbereiche und seit letzter abgeschlossener Besprechung.

Geplante Termine verändern den Abfragestichtag niemals. Beim Start einer Besprechung Abfrageendzeitpunkt fixieren; erst bei bewusstem Abschluss diesen als nächsten Startpunkt speichern. Ausfall, Unterbrechung, Schließen und Neustart dürfen ihn nicht verändern. Beispiel: Freitag 08:00 abgeschlossen, Montag ausgefallen, Dienstag 08:00 neuer Termin: gesamter Zeitraum seit Freitag. Zurückgestellte Fälle erneut anbieten. Erster Termin: Startzeitpunkt explizit festlegen. Verspätete DICOM-Server-Eingänge durch verifizierten Eingangs-/Änderungszeitfilter oder Überlappung berücksichtigen; letzteres garantiert keine lückenlose Erkennung beliebig verspäteter Studien. Persistierte manuelle Studienreferenzen sind personenbezogen zu schützen. Persönliche Listen und Besprechungsstichtage zentral synchronisieren; gemeinsame abteilungsübergreifende Bearbeitung bleibt im Detail zu klären.

## 5. Studienabruf und Fortschritt
Serien-/Instanzmanifest ermitteln, sichtbare WADO-Vorschauen lazy laden, ausgewählte Serie priorisieren, erste vollständige Bilder sofort anzeigen. Alle Instanzen der ausgewählten Studie im Hintergrund laden, sofern vollständiger Studienabruf gewählt ist (Vorschlag: Standard). Ladebalken pro Studie, zusätzlich Serienfortschritt; Anzeige auch beim Monitorwechsel. Zähler erwarteter, empfangener, geprüfter/verfügbarer und fehlgeschlagener Instanzen; Dubletten anhand SOP Instance UID nicht doppelt zählen. Multi-Frame separat behandeln. Unbekannte Gesamtzahl: unbestimmter Fortschritt, keine erfundene Prozentzahl. Empfang und Dekodierung getrennt ausweisen. Vollständig erst bei erfolgreicher Abdeckung des bekannten Manifests; keine Gleichsetzung mit abgeschlossener Akquisition im DICOM-Server. Bei Teilabruf, Fehler oder Abbruch niemals 100 % Vollständigkeit suggerieren. Fehlende Objekte gezielt erneut abrufen. Vollständigkeit mit Zeitstempel und bei neu eingehenden Instanzen neu bewerten.

## 6. Viewer und Mehrmonitor
Native Fenster in einem Prozess, gemeinsame Sitzungs- und Cacheverwaltung. Arbeitsliste, aktuelle Untersuchung, Voruntersuchung, Präsentation frei Monitoren zuordnen. Hoch-/Querformat, gemischte DPI, Vollbild, Monitorwechsel, Wiederherstellung von Layouts und Ausfallsicherheit bei abgezogenen Monitoren. Frei definierbare Hanging Protocols pro Modalität und Monitor; Drag & Drop, Layouts, synchronisierte geeignete Serien. Window/Level, Zoom, Pan, Rotation, Spiegelung, Cine, Messungen, Overlays, Tag Inspector, Voruntersuchungen, nach Fertigstellung des Grundclients verpflichtend MPR und Spine Labeling (Kapitel 20). WADO-Vorschau nur zur Navigation. Diagnostische Bilddarstellung mit vollständigen DICOM-Pixeldaten und korrekter Pixel-/VOI-/Geometrieverarbeitung.

## 7. Corporate Design
CI unabhängig von der Anwendungslogik über versionierte Theme-Dateien und lokale Assets. Farben, Typografie, Logo, Icons, Abstände, Tabellen, Toolbar, Auswahl-, Status- und Fortschrittsdarstellung, Fensterlayout, Dark/Light. Import/Export und Rückfall auf Standarddesign. Keine ausführbaren Theme-Skripte. Viewer-Bildwerte und sicherheitsrelevante Overlays dürfen nicht durch UI-Theme verändert werden. Alte Client-Screenshots, CI-Vorgaben, Originalassets und Nutzungsrechte noch erforderlich. Beispielkonfiguration ist keine Nachbildung des alten Clients.

## 8. Performance
Rust, Tokio, DICOM-rs, reqwest, wgpu; egui/eframe als Kandidat, durch Mehrmonitor-/DPI-/GPU-Prototyp validieren. Priorisierte Jobs, begrenzte parallele Verbindungen, HTTP-Pooling, lazy Thumbnails, asynchrone Dekodierung, virtualisierte Tabellen, RAM-/VRAM-Budgets, gemeinsame Bilddaten, Abbruch obsoleter Jobs und Backoff. Keine blockierenden Netzwerk-/Dekodieroperationen im UI-Thread. Zielwerte (nicht gemessen): 60 FPS bei geladenen Bildern, Serienwechsel aus Cache <100 ms, Start <2 s auf definierter Referenzhardware. Messung von First Image, vollständigem Abruf, Frame-Zeiten, RAM/VRAM, DICOM-Server-Last und mehreren Monitoren; p95 dokumentieren.

## 9. Sicherheit und Konfiguration
Zentral versionierte Profile gemäß Kapitel 21; geschützte lokale Konfigurationskopien und atomare Schreibvorgänge. Geheimnisse im OS-Schlüsselspeicher. TLS und Zertifikatsprüfung, keine Patientendaten in Standardlogs, Cache-Bereinigung, Zugriffs- und Datenschutzkonzept. Klinischer Einsatz erst nach erforderlicher Validierung, GSDF-/Monitorprüfung und regulatorischer Bewertung.

## 10. Keycloak – Authentifizierung und Autorisierung
Pflicht: zentrale Anmeldung über Keycloak, keine lokale Benutzerverwaltung und keine Speicherung von Benutzerpasswörtern. OIDC Authorization Code Flow mit PKCE (S256), Public Client ohne Client Secret, Systembrowser mit registriertem Loopback-Redirect, state und nonce, OIDC Discovery und TLS-Zertifikatsprüfung. Issuer, Realm, Client ID, Scopes, Redirect und Rollen-/Gruppenmapping konfigurierbar. Tokens nur im RAM als Standard; persistente Sitzung nur nach Freigabe mit OS-Schlüsselspeicher. Automatische Token-Erneuerung koordiniert über alle Fenster, ohne UI-Blockade; bei endgültigem Ablauf oder fehlender Berechtigung geschützte Zugriffe stoppen, Sitzung sperren und erneute Anmeldung verlangen. Abmeldung beendet Polling und Transfers, bereinigt geschützte Bilddaten und alle Viewer-Fenster; OIDC-Logout soweit unterstützt. Keine Tokens, Passwörter oder Patientendaten in Logs. Benutzerprofile anhand Issuer und Subject trennen.

Rollenmodell und serverseitige Berechtigungen müssen mit der bestehenden Keycloak-/DICOM-Server-Konfiguration abgestimmt werden. Clientseitige Rollen steuern die UI, ersetzen aber keine serverseitige Zugriffskontrolle. WADO/HTTP mit Bearer Access Token nur an dafür konfigurierte und autorisierte Endpunkte, sofern DICOM-Server dies unterstützt. Klassisches DIMSE unterstützt nicht automatisch OIDC-Bearer-Tokens: DICOM-Server-seitige Benutzerzuordnung, Zugriffskontrolle, TLS und Auditierung müssen verifiziert werden. AE Title allein ist keine Benutzer-Authentifizierung. Keine Umgehung durch ungeschützten DIMSE-Zugriff; falls DICOM-Server keine geeignete Autorisierung für DIMSE bereitstellt, geeignete vorhandene DICOM-Server-Schnittstellen bzw. Sicherheitsintegration klären, bevor produktive Nutzung erfolgt.

Abnahmetests: Login, SSO/MFA soweit konfiguriert, abgebrochene Anmeldung, ungültige Tokens, Tokenablauf während Polling/Transfer, Refresh, Logout über alle Monitore, Benutzerwechsel, Rollenentzug, unberechtigter direkter DICOM-Server-Zugriff, Schutz vor Token-Leaks. Keycloak-Integration bereits in v0.1 der Implementierung vor Zugriff auf Patientendaten.

## 11. Benutzerbezogene Standardarbeitslisten
Pflicht: Nach erfolgreicher Keycloak-Anmeldung wird ausschließlich das persönliche Arbeitslistenprofil des angemeldeten Benutzers geladen. Zuordnung über die validierte Kombination aus OIDC Issuer (`iss`) und Subject (`sub`), nicht über veränderbare Benutzernamen oder E-Mail-Adressen. Keine eigene Benutzerverwaltung oder lokale Client-Datenbank.

Benutzer können mehrere persönliche Standardarbeitslisten anlegen, bearbeiten, duplizieren, löschen und sortieren. Eine Liste kann als primäre Startliste ausgewählt werden; weitere Listen können für automatisches Öffnen bzw. Hintergrund-Polling markiert werden. Pro Liste werden Filter, Spaltenlayout, Sortierung, Pollingintervall (mindestens 60 Sekunden), Terminregeln und Sichtbarkeit gespeichert. Vorschlag: administrativ bereitgestellte Vorlagen können in persönliche, unabhängig bearbeitbare Listen übernommen werden. Änderungen eines Benutzers beeinflussen keine anderen Benutzer. Geplante persönliche Listen besitzen einen eigenen Besprechungsstichtag.

Profile enthalten standardmäßig nur Konfiguration und keine Suchergebnisse oder Bilddaten. Bei Benutzerwechsel laufende Abfragen abbrechen, verspätete Ergebnisse verwerfen, Cache und geschützte UI leeren, anschließend neues Profil laden. Profile zentral über den nodu Profile Service speichern; geschützte lokale Kopie als Ausfalloption. Keycloak dient der Identität, nicht als Profilablage. Keine gemeinsame ungeschützte JSON-Datei und keine eigenmächtige Speicherung in Keycloak-Attributen. Monitorzuordnung bleibt arbeitsplatzbezogen.

Abnahme: zwei Keycloak-Benutzer am gleichen Arbeitsplatz mit unterschiedlichen Startlisten, Filtern und Pollingintervallen; Neustart und erneute Anmeldung; Benutzerwechsel während Polling; Umbenennung des Benutzerkontos; fehlendes oder defektes Profil; keine Übernahme fremder Listen oder Patientenergebnisse. Arbeitsplatzübergreifender Test zwischen Windows und macOS ist Pflicht.

## 12. Entwicklungsphasen
1. v0.1: Kubernetes Profile Service und Helm-Grundgerüst, Logging- und Performance-Instrumentierung, Architektur, Keycloak/OIDC, CI-Theme, Mehrmonitor-/GPU-Prototyp, DICOM-Server-Verbindungen, C-ECHO.
2. v0.2: C-FIND, Studien-/Seriensuche, WADO-Vorschauen.
3. v0.3: Benutzerbezogene Standardarbeitslisten, zentrale persönliche Profile, Polling, konfigurierbare Tabellen, Arbeitsplatzverwaltung.
4. v0.4: Terminplanung, Demolisten, Ausfalllogik.
5. v0.5: Retrieve, Storage SCP, Fortschrittsmodell, Cache.
6. v0.6: Viewer, Window/Level, Navigation, Monitorprofile.
7. v0.7: Messungen, Cine und DICOM-Video, Voruntersuchungen, Hanging Protocols; KOS/SR/GSPS nach Schnittstellenvalidierung. Softwareverteilung vor Produktivfreigabe fertigstellen.
8. Nach Abnahme des Grundclients: MPR und Spine Labeling als verpflichtende Erweiterungen; konkrete Release-Zuordnung nach Aufwand und Risikobewertung. Optimierung, Interoperabilität und Sicherheit fortlaufend.
9. v1.0: Technisch stabiler Release; keine automatische diagnostische Freigabe.

## 13. Abnahmetests
Polling unter 60 s ablehnen; ausgefallene tägliche/wöchentliche/zweiwöchentliche/monatliche Termine; unterschiedliche Uhrzeiten; Neustart während Besprechung; Abfragefehler; verspätete Instanzen; Ladebalken bei unbekannter Gesamtzahl, Dubletten, Teilabruf, Fehler, Abbruch und Wiederaufnahme; vollständiger Abruf gegen Manifest; Monitor-Hotplug und gemischte DPI; Theme-Import und Fallback; große komprimierte Studien auf Windows/macOS. GitHub Actions mit Builds, Tests und Benchmarks; Windows 11 x64 und macOS Apple Silicon (ARM64). macOS Intel ist ausdrücklich ausgeschlossen; keine Intel-Builds, Universal-Binaries oder Intel-spezifischen Tests. README, ARCHITECTURE, TESTING, SECURITY und Release Notes pflegen.

## 14. Offene technische Nachweise und Detailentscheidungen
Alle elf Architekturfragen sind konzeptionell abgestimmt. Offen bleiben die tatsächliche DICOM-Server-Version und Schnittstellenvalidierung (Conformance Statement, Suchattribute, SOP Classes, WADO-URLs, Token-/DIMSE-Autorisierung, Transfer Syntaxes), Keycloak-Realm und konkretes Rollenmapping, CI-Assets und Nutzungsrechte, Geräte-Enrollment, gemeinsame Demolisten mit mehreren Bearbeitern, Referenzhardware und Performancegrenzen, genaue monatliche Regel bei Tagen 29–31, endgültige Codec-/GUI-Bibliotheken, Speicherformate der Annotationen, Installationsprivilegien sowie regulatorische Klassifizierung und Abgrenzung der Varianten. Vollständiger Studienabruf als Standard ist ein Vorschlag. Dieses Drehbuch ist eine Entwicklungsgrundlage, keine implementierte oder validierte Anwendung.

## 15. Medizinproduktefähigkeit und Datenschutz
Security, Privacy, Safety und Performance by Design sind Pflicht. Zweckbestimmung, Anwendergruppen, Einsatzumgebung und Abgrenzung diagnostischer Nutzung früh dokumentieren. MDR (EU) 2017/745, insbesondere Anhang I und Regel 11, sowie MDCG 2019-11 Rev. 1 und MDCG 2019-16 berücksichtigen. Risikoklasse erst nach formaler Bewertung festlegen. IEC 62304, ISO 14971, ISO 13485, IEC 62366-1, IEC 82304-1 und IEC 81001-5-1 auf Anwendbarkeit und aktuelle Fassungen prüfen. Keine diagnostische Freigabe allein durch technische Stabilität. Qualitätsmanagement, klinische Bewertung, Konformitätsbewertung, Überwachung nach dem Inverkehrbringen und dokumentierte Freigaben vorsehen, soweit erforderlich.

DSGVO: Datenminimierung, Zweckbindung, rollenbasierte serverseitige Zugriffskontrolle, TLS mit Zertifikatsprüfung, keine Telemetrie oder externen Crashuploads standardmäßig, keine Patientendaten oder Tokens in technischen Logs. Sicherheitsrelevante Zugriffe separat geschützt und nachvollziehbar auditieren, Aufbewahrung nach Betreiberkonzept. RAM-Cache bei Logout/Benutzerwechsel leeren; Swap, Crashdumps, GPU-Speicher und temporäre Dateien in Bedrohungsmodell berücksichtigen. Export und Zwischenablage kontrollieren. Keine echten Patientendaten in GitHub, CI oder Testfixtures. Rechtsgrundlage nach Art. 6 und 9, Verantwortlichkeiten, Löschkonzept und gegebenenfalls Datenschutz-Folgenabschätzung durch Betreiber und Datenschutzverantwortliche klären. Art. 25 und 32 als Designgrundlage. DSGVO-Konformität ist nicht allein durch Architektur gewährleistet.

## 16. Sichere Entwicklung und Lieferkette
Rust-first, keine Java/JVM-, PHP-, Electron-, Python- oder Node.js-Laufzeit für nodu. Externe Bestandsdienste DICOM-Server und Keycloak bleiben unberührt. Bevorzugt sichere Rust-Module; native Codec-/OS-/GPU-Abhängigkeiten nur nach dokumentierter Prüfung, keine pauschale Zusicherung vollständiger Speichersicherheit. Abhängigkeiten minimieren, Cargo.lock versionieren, Wartungsstatus, Lizenz, Herkunft und Risiken dokumentieren. Unsafe-Code im eigenen Projekt grundsätzlich untersagen, begründete Ausnahmen isolieren und reviewen. CI: cargo fmt, clippy, Tests, cargo audit, cargo deny, SBOM (CycloneDX oder SPDX), Fuzzing der DICOM-Parser und Decoder, plattformspezifische Integrationstests. Kritische Befunde blockieren Releases; dokumentierter Ausnahmeprozess. Signierte Windows-/macOS-Produktivartefakte, macOS-Notarisierung für Produktion (kontrollierte Testpakete dürfen unsigniert sein), nachvollziehbare Builds, geschützte Release-Pipeline und verifizierte Updates. Keine unkontrollierten Updates in klinischen Umgebungen. GitHub Actions mit minimalen Berechtigungen und festgelegten Abhängigkeiten. Sicherheitsmeldungen und Patchprozess definieren.

## 17. Patientensicherheit und Nachweisführung
Anforderungen mit stabilen IDs, Risikoanalyse, Architektur, Tests, Ergebnissen und Freigabeentscheidung verknüpfen. Gefährdungen: Patientenverwechslung, falsche Serienzuordnung, fehlende Bilder, veraltete Arbeitslisten, fehlerhafte Orientierung, falsche Messskala, falsche Grauwertdarstellung und Ausfälle. Korrekte DICOM-LUTs, Photometric Interpretation, Pixel Spacing, Orientierung, Multi-Frame und Kompression mit Referenzdaten prüfen. Diagnostische Anzeige einschließlich DICOM GSDF und geeigneter Monitorkalibrierung getrennt vom CI-Theme validieren. Fehlerzustände eindeutig kennzeichnen und keine stille Fallback-Darstellung fehlerhafter Bilder. Performanceziele mit Sicherheitsprüfungen gemeinsam abnehmen. Regressionstests und Rückverfolgbarkeit ab erster Version; Drittkomponenten/SOUP inventarisieren und bewerten. Dokumente: Zweckbestimmung, Softwareentwicklungsplan, Risikomanagementakte, Traceability-Matrix, Cybersecurity-Konzept, Datenschutzkonzept, SBOM und Testnachweise.

Quellen: https://eur-lex.europa.eu/eli/reg/2017/745/oj ; https://eur-lex.europa.eu/eli/reg/2016/679/oj ; https://health.ec.europa.eu/medical-devices-sector/new-regulations/guidance-mdcg-endorsed-documents-and-other-guidance_en


## Änderungshistorie v0.5
- macOS ausschließlich auf Apple Silicon (aarch64-apple-darwin); Intel-Macs werden nicht unterstützt. Build-, Test- und Release-Matrix entsprechend reduzieren. Windows x64 bleibt unverändert.

## Änderungshistorie v0.6
- Windows ausschließlich ab Windows 11 (x86_64-pc-windows-msvc). Windows 10 und ältere Versionen sind ausgeschlossen. Installer, Build-, Test- und Release-Matrix entsprechend ausrichten; nur unterstützte und sicherheitsgepflegte Betriebssystemversionen für den klinischen Einsatz freigeben. macOS weiterhin ausschließlich Apple Silicon.


## 18. Logging und technische Diagnose
LOG-001: INFO (Standard), DEBUG und TRACE als einzige auswählbare Stufen; Fehler und Warnungen bleiben als Ereignisklassen bereits bei INFO sichtbar; global und pro Modul zur Laufzeit konfigurierbar, ohne Neustart. Module: DIMSE, WADO, OIDC, Worklists, Scheduler, Transfer, Decoder, Cache, Renderer, Monitor und UI. DEBUG/TRACE optional zeitlich begrenzen; vorgeschlagener automatischer Rückfall nach 30 Minuten.
LOG-002: Strukturierte Ereignisse mit UTC-Zeitstempel, Level, Modul, Ereigniscode, zufälliger technischer Korrelations-ID, Dauer und Fehlerklasse. Asynchroner begrenzter Ausgabekanal, Logrotation nach Größe und Alter, Gesamtbudget; Vorschlag 50 MB pro Datei, 14 Tage, maximal 500 MB. Bei Überlast TRACE/DEBUG priorisiert verwerfen und Verluste zählen; UI und Bildverarbeitung nicht blockieren. Fehler im Logging sichtbar machen.
LOG-003: Integrierter Logviewer mit Suche, Level-/Modul-/Zeitfilter, Live-Ansicht und kontrolliertem Export. Keine Patientennamen, IDs, Accession Numbers, DICOM-Datasets, Suchwerte, Bilddaten, Tokens, Passwörter oder unbereinigten URLs/HTTP-Headern in technischen Logs, auch bei TRACE. Ausnahme für Study Instance UIDs ausschließlich gemäß LOG-004. Allowlist strukturierter Felder; keine unkontrollierten Bibliotheks-Dumps. Zufällige Korrelations-IDs ohne dauerhaftes Patientenmapping. Geschützte lokale Ablage, keine externe Telemetrie. Audit-Logging getrennt mit eigener Zugriffskontrolle, Aufbewahrung und nachvollziehbarer Integrität; nicht durch Log-Level deaktivierbar. Betreiberkonzept für Auditdaten erforderlich.

LOG-004: Study Instance UID (0020,000D) darf als explizit freigegebenes strukturiertes Feld ausschließlich bei DEBUG und TRACE protokolliert werden. UIDs sind potenziell personenbezogene Gesundheitsdaten und entsprechend zu schützen. Zugriff und unbereinigter Export nur für autorisierte Diagnoseberechtigte; bereinigter Export standardmäßig ohne UIDs. Keine UIDs in aggregierten Performance-Statistiken. Series Instance UID und SOP Instance UID als separat aktivierbare Diagnoseoption vorgeschlagen, noch nicht freigegeben. Keine vollständigen DICOM-Datensätze oder unbereinigten WADO-URLs protokollieren.

## 19. Performance- und DICOM-Server-Statistiken
PERF-001: Integriertes Dashboard für lokale Systemleistung, Netzwerk, DICOM-Server und Studienabruf, ohne externen Monitoringdienst oder Datenbank. Aktuelle Sitzung, rollierende Zeitfenster und optional begrenzte aggregierte lokale Historie ohne Patientenbezug. Technische Diagnose exportierbar als CSV/JSON; keine automatischen Uploads.
PERF-002: CPU-Prozesslast, RAM, Cache-Auslastung/Trefferquote, GPU-/VRAM-Auslastung soweit OS/API messbar, Frame-Zeiten pro Viewer/Monitor, FPS, Dekodierzeiten, Jobwarteschlangen, aktive Transfers und abgebrochene Jobs.
PERF-003: Pro DICOM-Server-Verbindung und Schnittstelle C-ECHO Roundtrip, Association-Aufbau, C-FIND bis erster Antwort und finalem Status, Anzahl Treffer, WADO Time-to-first-byte und Gesamtdauer, HTTP-/DIMSE-Fehler, Timeouts, Retry-Zähler, empfangene Bytes, MiB/s und Instanzen/s. C-MOVE/C-GET bis erste empfangene Instanz und letzter bestätigter Empfang. Arbeitslisten-Polling: Sollintervall, letzte erfolgreiche Abfrage, Dauer, Fehler und Verzögerung.
PERF-004: Studienabruf-Timeline ab Benutzeraktion: Metadaten/Manifest, erste Vorschau, erstes empfangenes DICOM-Objekt, erstes tatsächlich dargestelltes diagnostisches Bild, vollständiger Empfang gegen Manifest, vollständige Verfügbarkeit/Dekodierung soweit angefordert. Netzwerk, Warteschlange, Dekompression und GPU-Upload separat instrumentieren; parallele Phasen nicht als additive Gesamtdauer ausgeben. Cache-Hits und kalte/warmgeladene Studien separat auswerten. Monotone Zeitmessung, p50/p95/p99 und Stichprobenzahl; fehlende Werte als nicht verfügbar kennzeichnen. Clientseitige Messung enthält Netzwerk und Serverantwortzeit; reine DICOM-Server-interne CPU-, RAM-, Datenbank- und Verarbeitungszeiten nur über bestätigte autorisierte Server-Metrikschnittstelle, nicht schätzen.
PERF-005: Messung ressourcenschonend und unabhängig vom Log-Level; begrenzte Ringpuffer und aggregierte Histogramme, Sampling und Export asynchron. Keine zusätzlichen regelmäßigen Serverabfragen nur für Statistik als Standard; optionaler manueller C-ECHO-/WADO-Verbindungstest. Keine klinischen Lasttests ohne Freigabe. Referenzhardware, Netz, Modalität, Transfer Syntax, Instanzzahl und Datenvolumen für Benchmarks dokumentieren (synthetische/anonymisierte Testdaten). Zielwerte aus Kapitel 8 bleiben vorläufig.

### Abnahme Logging/Performance
- Levelwechsel während Übertragung, Modulfilter, Rotation, volles Dateisystem, Überlast, Logout und Export testen; keine unzulässigen sensiblen Inhalte auch bei TRACE oder Fehlerantworten; Study Instance UID ausschließlich bei DEBUG/TRACE, keine UID-Lecks in INFO oder bereinigten Exporten.
- Künstlich verzögerte DICOM-Server-Antworten, Netzwerkunterbrechung, langsame Dekodierung, GPU-Engpass, parallele Transfers und Mehrmonitorbetrieb getrennt messbar machen.
- Erste Bildanzeige und vollständigen Empfang unabhängig verifizieren; fehlende Instanzen dürfen keine Vollständigkeit melden.
- Statistik bei INFO und TRACE vergleichen; Messaufwand und Log-Overhead benchmarken; Release-Grenzwerte nach Referenzmessungen festlegen.
- Vorgeschlagene Rust-Bibliotheken: tracing, tracing-subscriber, tracing-appender sowie geeignete geprüfte Histogramm-/Systemmetriken-Module. Endgültige Auswahl nach Sicherheits-, Lizenz- und Plattformprüfung.

## Änderungshistorie v0.7
- Logging und Performance-Diagnostik als Pflichtmodule ab erster Implementierungsphase ergänzt. DICOM-Server-interne Metriken und konkrete Aufbewahrungs-/Performancegrenzen noch offen.

## Änderungshistorie v0.8
- Study Instance UID für DEBUG und TRACE ausdrücklich zugelassen; Zugriffsschutz, Exportbereinigung und Abnahmetests ergänzt. Alle übrigen Anforderungen bleiben erhalten.


## 20. Erweiterungen nach Fertigstellung des Grundclients: MPR und Spine Labeling
Beide Funktionen sind verbindliche Folgeanforderungen, nicht Voraussetzung für die erste Grundclient-Abnahme. Die Viewer-Architektur muss bereits jetzt die erforderliche räumliche DICOM-Geometrie, gemeinsame Volumendaten und getrennte Annotationsebenen vorsehen.

### MPR – multiplanare Rekonstruktion
- MPR-001: Axiale, koronare und sagittale Rekonstruktionen geeigneter CT-/MR-Volumina; frei angulierte Ebenen als vorgesehene Erweiterung.
- MPR-002: Synchronisierte Fadenkreuze und Navigation in Patientenkoordinaten, auch über mehrere Monitore; interaktive GPU-beschleunigte Rekonstruktion als Ziel.
- MPR-003: Geometrie anhand Image Position/Orientation Patient, Pixel Spacing und tatsächlicher Schichtabstände validieren; Frame of Reference, fehlende Schichten, inkonsistente Geometrie und Multi-Frame berücksichtigen. Keine unbemerkte Rekonstruktion ungeeigneter Serien.
- MPR-004: Window/Level und Messungen auf korrekt rekonstruierten Daten; Fortschritt und Einschränkungen bei unvollständigem Volumen sichtbar machen. Schichtdicke/Slab und MIP/MinIP als optionale Folgefunktionen prüfen.

### Spine Labeling – Wirbelkörperbeschriftung
- SPINE-001: Interaktive manuelle Beschriftung der Wirbelkörper (z. B. C1–C7, Th1–Th12, L1–L5, sakrale Segmente), korrigierbar und löschbar; anatomische Varianten und Übergangswirbel berücksichtigen, keine erzwungene Standardnummerierung.
- SPINE-002: Beschriftungen in Patientenkoordinaten verankern und in geometrisch geeigneten, räumlich referenzierten Ansichten inklusive MPR konsistent darstellen; keine ungeprüfte Übertragung zwischen unterschiedlichen Referenzsystemen oder Untersuchungen.
- SPINE-003: Halbautomatische Nummerierung als Vorschlag nach manuell bestätigtem Referenzwirbel prüfen; alle Vorschläge müssen kontrollierbar und korrigierbar sein. Vollautomatische Erkennung ist nicht festgelegt.
- SPINE-004: Persistenz im DICOM-Server über geeignete DICOM-Objekte (z. B. SR mit räumlichen Referenzen oder ansichtsspezifische GSPS) und erneutes Laden prüfen; DICOM-Server-Unterstützung und Interoperabilität vor Festlegung validieren. Keine eigene Datenbank; Originalbilder unverändert lassen.

### Abnahme und Sicherheit
Referenzvolumina mit bekannten räumlichen Koordinaten, anisotropen Voxeln, fehlenden Schichten und unterschiedlichen Orientierungen testen; Messgenauigkeit, Fadenkreuzkonsistenz, Mehrmonitorleistung und Speicherbudget prüfen. Spine Labeling mit anatomischen Varianten, Korrekturen und Wiederladen validieren. Risiken fehlerhafter Wirbelnummerierung und Rekonstruktion in Risikomanagement und Traceability aufnehmen. Keine klinische Freigabe ohne erforderliche Validierung.

## Änderungshistorie v0.9
- MPR und Spine Labeling als verbindliche Erweiterungen nach Fertigstellung des Grundclients aufgenommen. Detailfunktionen sind technische Vorschläge; automatische Nummerierung und DICOM-Server-seitige Persistenz bleiben zu klären. Alle bisherigen Anforderungen bleiben erhalten.


## 21. Konsolidierte Architekturentscheidungen (Stand v1.1)

### A01 – DICOM-Server und A02 – WADO
Standard-DICOM: C-ECHO, C-FIND, C-MOVE, C-GET, C-STORE SCU/SCP, Study Root und Patient Root, erweiterte Standard-Suchattribute, parallele Associations und TLS. Herstellerspezifische Erweiterungen zunächst zurückstellen. WADO-URI und WADO-RS für Vorschauen, Einzelbilder und vollständige DICOM-Objekte vorsehen. C-MOVE, C-GET und WADO unter vergleichbaren Bedingungen benchmarken; bevorzugten Abrufweg erst anhand der Ergebnisse bestimmen. Alle DICOM-Server-Fähigkeiten sind Zielanforderungen, keine bereits verifizierten Testergebnisse. Keine unsichere Ausweichverbindung bei Autorisierungsfehlern.

### A03 – Keycloak
DICOM-Server setzt Zugriff auf Patienten und Studien serverseitig durch. nodu wertet Keycloak-Rollen für Anwendungsfunktionen aus; der Profile Service prüft Tokens, Rollen, Issuer und Audience serverseitig. Funktionsbezogene Schreibrechte auch gegenüber DICOM-Server durchsetzen. Keine doppelte medizinische Berechtigungsverwaltung. DIMSE-Benutzerzuordnung und WADO-Tokenintegration vor Produktivbetrieb verifizieren.

### A04 – Profile Service und Kubernetes
Rust/Axum/Tokio, OCI-Container, Kubernetes Deployment, Service, Ingress/Gateway, Helm Chart und PVC. Zunächst eine Replik mit dateibasierter, atomarer, versionierter JSON-Profilablage ohne separate Datenbank; konkurrierende Schreibzugriffe und Versionskonflikte absichern. Mehrere Repliken erst nach validierter Konsistenzlösung. Non-root, read-only Root-Filesystem, minimale Rechte, Network Policies, Secrets, Ressourcenlimits/-requests, Startup-/Readiness-/Liveness-Probes, Graceful Shutdown, stdout/stderr-Logging, Prometheus-kompatible technische Metriken, Backup/Restore und signierte Produktivimages. Helm-Werte und interne Registry konfigurierbar.

Global: DICOM-Server/WADO, Keycloak, CI, Sicherheitsrichtlinien, Vorlagen. Benutzerbezogen: Arbeitslisten, Standardlisten, Demolisten und Besprechungsstichtage, persönliche Hanging Protocols, Window/Level-Presets, Tastatur-/Mausbelegung, Sprache, Theme, Tabellen und Layout. Globale und abteilungsbezogene Hanging-Protocol-Vorlagen mit persönlichen Anpassungen innerhalb administrativer Vorgaben. Arbeitsplatzbezogen: Monitore, Fensterpositionen, Cache, GPU, DICOM-Empfangsport, Parallelität und technische Logs. Geschützte lokale Profilkopie bei Ausfall nur unter gültiger Autorisierung verwenden; Konflikte und nicht synchronisierte Änderungen anzeigen, Besprechungsstichtage nie still überschreiben. Keine medizinischen Bilddaten im Profile Service; persistierte Studienreferenzen in manuellen Demolisten gesondert absichern.

### A05 – Transfer Syntaxes und Video
Pflichtumfang: Implicit/Explicit VR Little Endian, Deflated Explicit VR Little Endian, RLE Lossless, JPEG Baseline/Extended/Lossless, JPEG-LS Lossless/Near-Lossless, JPEG 2000 Lossless/Lossy, HTJ2K sowie DICOM-Video MPEG-2, H.264 und H.265; Explicit VR Big Endian als Lesekompatibilität. Exakte UID-/Profilmatrix und Codec-Lizenzen prüfen. Statische Bilder, Enhanced/Multi-Frame und Video; Wiedergabe/Pause/Stopp, Einzelbildnavigation, Geschwindigkeit, Schleife, Zeitstrahl, DICOM-Bildfrequenz und geeignete Synchronisation. Hardwaredekodierung soweit verfügbar und validiert. Keine zusätzliche verlustbehaftete Kompression; ursprüngliche verfügbare Bittiefe und Kennzeichnung verlustbehafteter Daten. Unsichere/fehlerhafte Dekodierung nicht still darstellen.

### A06 – Cache und Remote-Arbeitsplatzverwaltung
GPU-, RAM- und optional verschlüsselter temporärer SSD-Cache, letzterer standardmäßig aus. RAM-Limit automatisch, absolut in GB oder prozentual; keine separate konfigurierbare Speicherreserve. Limit ist Obergrenze, keine Reservierung. Dynamische Speicherüberwachung und begrenzte parallele Dekodierung; Apple Unified Memory berücksichtigen. SSD-Limit/Verzeichnis konfigurierbar, sitzungsbezogene Schlüssel, Bereinigung bei Logout/Ende/Absturz. Cache über alle Monitore gemeinsam nutzen, Trefferquote und Verbrauch messen. Verdrängung darf nicht fälschlich vollständige lokale Verfügbarkeit signalisieren.

Administratoren konfigurieren andere Arbeitsplätze aus nodu über den Profile Service, auch offline für den nächsten Start. Suche nach Hostname/AET, Inventar mit Geräte-ID, Version, OS, CPU/RAM/GPU, Monitoren, letztem Kontakt, Synchronisationsstatus und DICOM-Server-Status. Hostname (kurz, ohne Domain, Großschreibung) als Standard-Calling-AET; maximal 16 Zeichen, DICOM-konform, eindeutig; keine stille Kürzung, administrativ kontrollierte Ausnahme bei ungültigem Hostnamen. DICOM-Server muss C-MOVE-Ziele inklusive Empfangsport und Adresse kennen. Hostname/AET ist kein Authentifizierungsnachweis; abgesicherte Geräteidentität und Enrollment erforderlich. Änderungen versionieren, auditieren und Wiederherstellung ermöglichen; laufende Befundung/Transfers nicht unkontrolliert unterbrechen. Log-Level ausschließlich INFO, DEBUG, TRACE auch serverseitig konfigurierbar.

### A07 – Corporate Design
Produktname nodu ist fest und nicht umbenennbar. Zentral: Logo, Farben, Schriftarten, Icons, Symbolleisten, Tabellenlayout, Standard-Themes. Benutzerbezogen innerhalb administrativer Vorgaben: Dark/Light, Schriftgröße, Werkzeuganordnung, Tabellenspalten, individuelle Layouts. Zentraler Theme-Import ohne Neukompilierung, keine Änderung diagnostischer Bildwerte oder sicherheitsrelevanter Anzeigen. Alte CI-Assets noch benötigt.

### A08 – Medizinische Ergebnisse
KOS für Schlüsselbilder; KOS-Speicherung und Interoperabilität des jeweiligen DICOM-Servers testen. Messungen, ROI, Texte, Pfeile, Presentation States, Spine Labels und gespeicherte MPR-Ergebnisse ebenfalls funktionsbezogen berechtigen. Global je Funktion aktivierbar sowie automatische oder explizite Speicherung wählbar; temporäre Messungen ermöglichen. Keycloak-Rollen und serverseitige Schreibrechte, Auditierung, keine Änderung von Originalbildern. KOS/SR/GSPS oder geeignete abgeleitete DICOM-Objekte direkt in DICOM-Server, nicht im Profile Service. Unterstützung der konkreten Objektarten, Änderungs-/Löschsemantik und Fremdviewer-Kompatibilität validieren.

### A09 – Zielplattformen
Windows 11 x86_64 (DirectX 12), macOS ab 26 Tahoe ausschließlich Apple Silicon ARM64 (Metal). Nur sicherheitsgepflegte und getestete Versionen freigeben. Keine Intel-Macs, Windows 10 oder ältere Versionen. Keine zusätzliche Windows-ARM64-Zusage.

### A10 – VIEWING und DIAGNOSTIC
Gemeinsamer Rust-Code; zentraler arbeitsplatzbezogener Betriebsmodus VIEWING (Standard) oder DIAGNOSTIC. Kein selbstständiger Moduswechsel durch Anwender. VIEWING ist für nichtdiagnostische Betrachtung vorgesehen, DIAGNOSTIC als Medizinprodukt einschließlich Mammographie-Befundung. Regulatorische Einstufung anhand tatsächlicher Zweckbestimmung, Funktionen und Vermarktung bestätigen; Flag allein genügt nicht. Diagnostische Arbeitsplatzfreigabe separat von Moduszuweisung und regulatorischer Produktfreigabe. Klar sichtbarer Modus; gemeinsame sicherheitsrelevante Module in Bewertung einbeziehen. Ob getrennte signierte Pakete oder abgesicherte modulare Aktivierung erforderlich sind, bleibt regulatorisch offen.

Mammographie: MG, CC/MLO-Zuordnung, korrekte Orientierung, 1:1-Pixelansicht, kalibrierte geeignete hochauflösende Monitore, GSDF, Hanging Protocols und Vorvergleich. DBT und CAD-Unterstützung als ergänzende technische Vorschläge, separat validieren. MPR und Spine Labeling nach Grundclient. Inventar nach Modus, Freigabe, Standort/Abteilung, Version, OS und Online-Status filterbar; Mehrfachzuweisung, Gruppierung, CSV/JSON-Export und aggregierte Statistiken ohne Patientendaten.

### A11 – Integrierte Softwareverteilung
Der Profile Service stellt Client-Updates für den integrierten Updater selbst bereit. Alternativ kann die Klinik ihre bestehende Softwareverteilung nutzen und das MSI selbst paketieren. Für den integrierten Updater ist kein separates internes oder externes Software-Repository erforderlich; kein GitHub-Zugriff durch installierte Clients, kein Internetbedarf. GitHub Actions darf weiterhin als Entwicklungs-/Buildwerkzeug dienen, nicht als Verteilungsquelle für Clients. Administrativer Upload von MSI (Windows) bzw. PKG/DMG (macOS), Plattform/Architektur/Version/Prüfsumme und Produktionssignatur verifizieren, Paket persistent ablegen. Vorschlag: separater Software-PVC, unveränderliche Paketversionen und versionierte Freigabemetadaten. Upload allein ist keine Freigabe. Manuelle administrative Freigabe zwingend, getrennt für VIEWING/DIAGNOSTIC und Testgruppen; Testpakete dürfen unsigniert sein, niemals als Produktivpaket verteilen. Produktivpakete signiert, macOS notarisiert. Freigabe, Widerruf, Prüfnachweise, Hash, Verantwortliche und Installationsresultat auditieren. Downloads über authentifizierte HTTPS-API mit serverseitiger Prüfung von Geräteidentität, Zielgruppe, Modus und Freigabe; Paket vor Installation erneut prüfen. Keine Installation während laufender Untersuchung. Gestaffelte Verteilung, Pilotgruppen, begrenzte Downloadparallelität/Bandbreite, Versionsinventar, kompatibilitätsgeprüfter Rollback, keine erzwungene unsichere Rechteerhöhung. Konkrete privilegierte Installationsmechanismen auf beiden Plattformen noch testen. Administrative Freigabe ersetzt keine regulatorische Freigabe.

## 22. Zusätzliche Abnahme der Architekturentscheidungen
- DICOM-Server-Integration: Suchfelder, SOP-/Transfer-Syntax-Matrix, TLS, negative Autorisierungstests, WADO und Vergleich aller Abrufwege; DICOM-Videos und Multi-Frame mit Referenzdaten prüfen.
- Profile Service: Windows/macOS-Arbeitsplatzwechsel, Benutzertrennung, konkurrierende Änderungen, Offline-Konfiguration, Pod-Neustart, PVC-Backup/Restore, Versionskonflikte und Rollenentzug testen.
- Remote-Administration: Hostname-/AET-Kollisionen, ungültige Hostnamen, Geräteidentität, Konfigurationshistorie, sichere Übernahme während laufender Arbeit.
- Cache: RAM-/GPU-Grenzen, Speicherdruck, SSD-Verschlüsselung und Absturzbereinigung, mehrere Monitore und große Studien.
- CI: zentrale Vorgaben und persönliche Anpassung, unveränderlicher Produktname und unveränderte medizinische Darstellung.
- Annotationen: Rechte je Funktion, manuelle/automatische Speicherung, KOS-Roundtrip und validierte SR/GSPS-Unterstützung.
- Betriebsmodus: unberechtigter Wechsel abweisen, fehlende diagnostische Freigabe klar anzeigen, Mammographie separat validieren, Inventarstatistik korrekt nach Modus aufschlüsseln.
- Updates: unfreigegebene, manipulierte, falsche Architektur, falsche Zielgruppe und unsignierte Produktionspakete ablehnen; Testpakete isolieren; laufende Befundung schützen; Abbruch, Wiederaufnahme, Rollback und Lastverhalten prüfen.

## Änderungshistorie v1.0
- Elf Architekturfragen konsolidiert; zentrale Rust-Serverkomponente in Kubernetes ersetzt die ursprüngliche rein lokale Profilarchitektur. Arbeitsplatzverwaltung, feste Produktbezeichnung, drei Log-Level, DICOM-Video, macOS 26, VIEWING/DIAGNOSTIC einschließlich Mammographie und servereigene manuell freigegebene Softwareverteilung ergänzt. Offene Implementierungsdetails und Nachweise bleiben ausdrücklich dokumentiert. Konzeptversion unabhängig von Anwendungsversion.


## 23. Softwareverteilung über bestehende Klinik-IT (Ergänzung A11)
- DIST-001: Zwei gleichwertige Verteilungswege: integrierter nodu-Updater über den Profile Service oder bestehende Softwareverteilung der Klinik. Der integrierte Updater muss global deaktivierbar sein; keine konkurrierenden automatischen Installationen.
- DIST-002: Windows-MSI muss durch die Klinik-IT paketierbar sein; unbeaufsichtigte Installation, Deinstallation und Upgrade, standardisierte Rückgabecodes und Installationsprotokoll ohne Geheimnisse. macOS-Paketierung analog soweit plattformseitig möglich.
- DIST-003: Manuelle administrative Versionsfreigabe bleibt für beide Verteilungswege Pflicht, getrennt nach VIEWING und DIAGNOSTIC. Externe Verteilung muss organisatorisch an diese Freigaben gebunden werden; nodu kann externe Installationsvorgänge nicht eigenständig kontrollieren. Unfreigegebene oder inkompatible Versionen erkennen und entsprechend der Sicherheitsrichtlinie behandeln. Keine Updates während laufender Untersuchungen. Test-MSI darf unsigniert sein; Produktivpakete müssen signiert sein.
- DIST-004: Vorschlag für öffentliche MSI-Eigenschaften: NODU_HOST, DIMSE_HOST, KEYCLOAK_HOST, UPDATE_MODE, INSTALLDIR (siehe Kapitel 29). Keine Passwörter oder Tokens als Installerparameter. Beispiel: `msiexec /i nodu-x64.msi /qn /norestart`. Die endgültigen Parameternamen und Installationsrechte sind zu validieren.
- DIST-005: Installierte Version unabhängig vom Verteilungsweg an die Serverkomponente melden; Freigabestatus, Kompatibilität, Updatezustand und Abweichungen zentral auswerten. Kein Zugriff der Clients auf GitHub erforderlich.

## 24. Zentrale Arbeitsplatzinventarisierung und Heartbeat (Ergänzung A06)

### 24.1 Inventardaten
INV-001: Jeder registrierte Arbeitsplatz meldet ausschließlich die für Betrieb und Administration erforderlichen technischen Daten über eine authentifizierte HTTPS-API. Keine direkte Verbindung zwischen administrierendem Client und Zielarbeitsplatz erforderlich.

| Kategorie | Daten |
|---|---|
| Identifikation | Registrierte Geräte-ID, Hostname, Calling AE Title, IP-Adresse, Standort und Abteilung soweit zugeordnet |
| Betriebssystem | Name, Version, Build, Architektur |
| Software | nodu-Version, Betriebsmodus VIEWING/DIAGNOSTIC, diagnostischer Freigabestatus, Updatezustand, Konfigurationsrevision |
| CPU | Modell, physische Kerne und logische Prozessoren |
| RAM | Installierter und aktuell verfügbarer RAM, konfiguriertes RAM-Cache-Limit |
| GPU | Modell(e), dedizierter Speicher soweit vorhanden, Treiberversion soweit verfügbar; Apple Unified Memory separat kennzeichnen, nicht doppelt zählen |
| Datenträger | Gesamtkapazität und freier Speicher relevanter lokaler Volumes, insbesondere System- und Cache-Volume; keine Dateilisten |
| Monitore | Anzahl, Hersteller/Modell soweit verfügbar, Auflösung, Orientierung und DPI-Skalierung |
| Erreichbarkeit | First Seen, Last Seen, Online-/Offline-Status, letzter erfolgreicher Konfigurationsabgleich |
| DICOM-Server | Verbindungsstatus, technische Erreichbarkeit, keine Studieninformationen |

Unbekannte oder nicht vom Betriebssystem bereitgestellte Werte als unbekannt kennzeichnen, nicht als Null interpretieren. Hardwareinventar ist kein Nachweis einer diagnostischen Monitorfreigabe.

### 24.2 Meldungen und Skalierung
INV-002: Statusmeldungen und vollständige Inventarisierung getrennt ausführen. Folgende Intervalle sind vorgeschlagene, zentral konfigurierbare Standardwerte:

| Vorgang | Intervall |
|---|---|
| Heartbeat / Last Seen | 1 Minute |
| Konfigurationsabgleich | 1 Minute |
| Vollständiges Inventar | Beim Anwendungsstart und alle 24 Stunden |
| Dynamische Ressourceninformationen | Alle 5 Minuten |
| Monitoränderungen | Ereignisgesteuert |
| Versionsänderungen | Nach Start der neuen Version |
| DICOM-Server-Verbindungsstatus | Bei Änderung |

Last Seen aus dem serverseitigen Empfangszeitpunkt einer erfolgreich authentifizierten Meldung bestimmen; First Seen persistent halten. Online bedeutet nur kürzlich erreichbarer nodu-Client, nicht eingeschalteter Rechner oder aktiver Benutzer. Offline-Schwelle konfigurierbar (Vorschlag: drei ausgebliebene Heartbeats). Zeitliche Streuung (Jitter), Backoff bei Fehlern, kleine Payloads und Änderungserkennung verhindern Lastspitzen. Inventarisierung darf UI, Studienabruf und Befundung nicht blockieren. Lasttests mit repräsentativen großen Klinikinstallationen durchführen.

### 24.3 Administrative Übersicht
INV-003: Zentrale Clientliste mit frei konfigurierbaren Spalten, Suche nach Hostname/AET, CPU/GPU, Version und Betriebssystem, Filterung nach Betriebsmodus, Standort, Abteilung, Online-Status und Freigabe. Detailansicht je Arbeitsplatz und Mehrfachauswahl für zulässige Konfigurationsänderungen. CSV-/JSON-Export entsprechend den Berechtigungen.

INV-004: Aggregierte Statistiken nach Hardwareausstattung, RAM, Datenträgerkapazität und freiem Speicher, Betriebssystem, Version, VIEWING/DIAGNOSTIC, Standort und Abteilung. Clients mit wenig freiem Speicher, veralteter Software, fehlender Konfigurationssynchronisation und längerer Inaktivität hervorheben; Grenzwerte zentral konfigurierbar. Keine Benutzerleistungs- oder Aktivitätsüberwachung.

### 24.4 Datenschutz, Sicherheit und Persistenz
INV-005: Keine Patientendaten, DICOM UIDs, Tokens, fremden Softwareinventarlisten oder Benutzeraktivitätsdaten in Inventarmeldungen und Exporten. Keine externe Telemetrie. Technische Geräteinformationen können personenbezogen sein; Zweckbindung, Zugriffsschutz, Aufbewahrung und Löschung dokumentieren. Zugriff über Keycloak-Rollen und abgesicherte Geräteidentität; Hostname allein genügt nicht. Administrative Aktionen auditieren. Inventar und Meldestatus persistent im Profile Service speichern; keine zusätzliche Client-Datenbank. Dateibasierte Serverablage bleibt der Ausgangspunkt, Schreiblast und Konsistenz bei vielen Clients müssen getestet werden. Aufbewahrungsfristen für inaktive Geräte sind noch festzulegen.

### 24.5 Module und Abnahme
Vorgeschlagene Rust-Module: `nodu-inventory`, `nodu-heartbeat`, `nodu-workstation-manager`, `nodu-update-manager` und Erweiterungen in `nodu-profile-server`. Betriebssysteminformationen möglichst über native Windows-/macOS-Schnittstellen ermitteln, ohne zusätzliche Dienste allein für die Inventarisierung.

Abnahme: Hardwarewerte auf beiden Plattformen gegen Systeminformationen prüfen; Unified Memory, mehrere GPUs/Volumes, Monitorwechsel, fehlende Werte, Hostname-Kollisionen, Pod-Neustart, Heartbeat-Ausfall, Wiederverbindung, veraltete Konfiguration, Versionswechsel über beide Verteilungswege, Rechteentzug, Datenminimierung, Export und Lastspitzen testen. Externe und integrierte Verteilung mit Freigabe-/Widerrufsregeln und deaktiviertem Updater prüfen. Keine Testergebnisse werden mit dieser Konzeptversion behauptet.

## Änderungshistorie v1.1
- Externe Klinik-Softwareverteilung und MSI-Paketierung zusätzlich zur integrierten serverseitigen Bereitstellung verbindlich aufgenommen.
- Zentrale Arbeitsplatzinventarisierung einschließlich CPU, GPU, RAM, Datenträgern, Monitoren, Last Seen und nodu-Version, Heartbeat, Filterung, Statistiken und Export konkretisiert.
- Meldeintervalle, Offline-Schwelle, Modulnamen und MSI-Eigenschaften sind technische Vorschläge; alle übrigen Architekturentscheidungen aus v1.0 bleiben bestehen. Konzeptversion unabhängig von Anwendungsversion.

## 25. Adaptive Rendering Engine (Ergänzung A06)
Windows 11 x64: dedizierte oder integrierte GPU über DirectX 12; automatische Erkennung und Funktionstest, manuelle Auswahl und CPU-basierter Software-Renderer als gezielt zu implementierender Fallback. Eine dedizierte GPU ist keine Voraussetzung. Die Leistungsfähigkeit hängt von Hardware, Treiber und Studiengröße ab. Rendering-Modus, Fehler, Fallbacks, Frame-Zeiten und GPU-Auslastung in Diagnose und Arbeitsplatzinventar aufnehmen. Arbeitsplatzeinstellungen zentral verwalten.

macOS 26+ auf Apple Silicon: Metal-beschleunigte Darstellung, kein separater CPU-Renderer vorgesehen. Unified Memory bei Cache-Budgets berücksichtigen. GPU-Initialisierungsfehler, Kontextverlust und Speichermangel kontrolliert behandeln; keine stillschweigende fehlerhafte Darstellung.

DIAGNOSTIC: ausschließlich validierte Rendering-Pfade und freigegebene Arbeitsplatzkonfigurationen. Bei nicht validiertem Fallback diagnostischen Betrieb sperren und eindeutig informieren. Bildqualität und Messgenauigkeit dürfen nicht zugunsten der Geschwindigkeit reduziert werden. Abnahme: integrierte und dedizierte Windows-GPU, CPU-Fallback, Apple Silicon, Speicherengpässe, Treiberfehler, Mehrmonitorbetrieb und vergleichbare Pixel-/Messresultate.

## 26. Web Readiness by Design
Desktop zuerst; eine spätere Webvariante (zunächst VIEWING) wird architektonisch ermöglicht, ist aber noch kein verbindlicher Implementierungsauftrag. Kein Electron. Medizinische Kernlogik, Such- und Listenlogik, Hanging Protocols, Geometrie, Messungen und Annotationen vom UI-Framework und betriebssystemspezifischen Schnittstellen trennen. WebAssembly-Kompatibilität geeigneter Module und WebGPU frühzeitig prüfen; keine pauschale Zusage, dass alle nativen Codecs oder Bibliotheken im Browser funktionieren.

Desktop greift weiterhin direkt auf DICOM-Server zu. Ein Browser kann nicht unmittelbar klassisches DIMSE über TCP nutzen; für Web sind DICOMweb und gegebenenfalls ein abgesichertes Gateway, CORS, OIDC und serverseitige Autorisierung zu klären. Keine zusätzliche medizinische Datenhaltung im Profile Service. Gemeinsame Profile und API-Verträge; browserabhängige Speicher-, Fenster- und Monitorgrenzen gesondert bewerten. Eine spätere diagnostische Webvariante bedarf eigener Validierung und regulatorischer Bewertung.

## 27. Gemeinsames Corporate Design für Desktop und Web (Ergänzung A07)
Ein Produktname (nodu, fest), ein zentral verwaltetes Design System, ein möglichst einheitliches Bedienkonzept. Versionierte Design Tokens für Farben, Typografie, Abstände, Icons, Logos, Tabellen, Symbolleisten, Fortschritts- und Statusanzeigen sowie Dark/Light-Themes. Dieselben Assets und semantischen Stildefinitionen für native und webbasierte UI verwenden. Plattformadapter übersetzen Tokens in native Styles bzw. Web-Styles; keine ausführbaren Theme-Skripte. Benutzerbezogene Schriftgröße, Theme, Werkzeuganordnung, Spalten und Layouts bleiben arbeitsplatzübergreifend, innerhalb administrativer Vorgaben. Plattformbedingte Unterschiede sind zulässig und zu dokumentieren. Sicherheitsrelevante Statusanzeigen und medizinische Pixelverarbeitung bleiben unabhängig vom CI.

Abnahme: gemeinsamer Theme-Vertrag, identische semantische Farben/Icons, Kontrast, Layout und Bedienabläufe, Theme-Versionierung, Rückfall bei ungültigen Assets und keine Veränderung der medizinischen Darstellung. Webtests erst bei Umsetzung der Webvariante.

## Änderungshistorie v1.2
- Windows: adaptive GPU-/CPU-Rendering-Strategie; macOS: Metal ohne separaten CPU-Fallback.
- Webfähigkeit als langfristige Architekturvorgabe; Desktop zuerst, keine sofortige Webimplementierung.
- Gemeinsames CI und Design System für beide Oberflächen verbindlich. Diese Ergänzungen haben bei Widersprüchen Vorrang gegenüber älteren Formulierungen. Konzeptstand, keine Implementierungs- oder Zulassungsbestätigung.

## 28. Getrennte Server und vereinfachte Verbindungskonfiguration

DICOM-Server und Keycloak werden unabhängig vom nodu Server betrieben; keine verpflichtende gemeinsame Installation im nodu-Kubernetes-Cluster. Der Desktopclient kommuniziert direkt mit DICOM-Server (DIMSE/WADO) und Keycloak (OIDC). Die nodu Serverkomponente stellt Profile, CI, Verwaltung und Software bereit und ist nicht im Bilddatenpfad.

- CONN-001: nodu, DIMSE und Keycloak sind unabhängig konfigurierbar. Hostfelder akzeptieren ausschließlich IP-Adressen (IPv4/IPv6) oder FQDN, jeweils optional mit Port; keine vollständigen URLs, Pfade, Zugangsdaten oder Query-Parameter in Hostfeldern.
- CONN-002: Ohne Port gilt der Dienststandard. IPv6 mit Port in eckigen Klammern; ohne Port auch ungekammert zulässig. Ports 1–65535 und Hostsyntax validieren. HTTPS für nodu, Keycloak und WADO; Zertifikatsprüfung verpflichtend, bei IP-Adressen muss das Zertifikat die IP als SAN enthalten. DIMSE-TLS gemäß verifizierter DICOM-Server-Konfiguration, keine stillschweigende unverschlüsselte Ausweichverbindung.
- CONN-003: Called AET, WADO-Host/-Pfad, Realm, Client ID und gegebenenfalls Issuer-Pfad separat zentral verwalten. Calling AET standardmäßig kurzer Hostname gemäß A06. WADO kann separat konfiguriert werden, auch wenn es denselben Host wie DICOM-Server nutzt.
- CONN-004: Zentrale Verwaltung und Helm-Werte für Server-Endpunkte; initiale Client-Bootstrap-Konfiguration lokal bzw. über das Installationsprofil. Vertrauenswürdige Bootstrap-Informationen sind vor der Keycloak-Anmeldung verfügbar, ohne vertrauliche Daten offenzulegen. Endpunktänderungen nur autorisiert und kontrolliert anwenden.

| Dienst | Standardport (Vorschlag, zu validieren) | Beispieleingabe |
|---|---:|---|
| nodu (HTTPS) | 443 | nodu.klinik.local |
| DIMSE | 104 | 192.168.100.20:104 |
| DIMSE mit TLS | 2762 | dicom.klinik.local:2762 |
| Keycloak (HTTPS) | 443 | sso.klinik.local |
| WADO (HTTPS) | 443 | dicom.klinik.local:8443 |

IPv6-Beispiele: `2001:db8::10` und `[2001:db8::10]:8443`. Alle Adressen sind fiktiv. Konkrete Standardports und TLS-Einstellungen mit DICOM-Server abstimmen.

**Testumgebung (Planungswert, keine Produktivdimensionierung):** separate Single-Node-Kubernetes-VM für nodu, K3s auf Debian 13 x86_64, 2 vCPU, 4 GB RAM, 60 GB SSD, keine GPU erforderlich. DICOM-Server und Keycloak laufen separat. PVC-Größe für Installationspakete, Profile und Backup sowie CPU/RAM-Last praktisch prüfen; für größere Installationen gesondert dimensionieren.

## 29. Zentral vorkonfigurierte Installation und sichere Registrierung

- INST-001: Der nodu Server stellt einen administrativen Installationskonfigurator bereit. Wiederverwendbare Profile pro Standort/Abteilung enthalten nodu-, DIMSE- und Keycloak-Host (IP/FQDN mit optionalem Port), Verteilungsweg, gewünschte Arbeitsplatzgruppe/Betriebsart und administrative Konfigurationssperre. Zusätzliche dienstspezifische Parameter werden zentral verwaltet.
- INST-002: Vorkonfigurierte MSI- und lokale interaktive Installationen unter Windows sowie entsprechende PKG-Installationen unter macOS. Auch bei lokaler Installation sind die zentral vorgegebenen Werte vorausgefüllt bzw. automatisch übernommen. Manuelle Installation ohne Profil bleibt nach administrativer Richtlinie möglich. Silent Install und externe Klinik-Softwareverteilung unterstützen.
- INST-003: Unverändertes, später signiertes Basis-MSI mit separater MST-Transformation oder MSI-Eigenschaften (technischer Vorschlag). Für macOS signiertes PKG mit separater geschützter Konfiguration; Mechanismus auf der Plattform validieren. Installationsprofile müssen authentisch und gegen Manipulation geschützt sein; eine MSI-Signatur allein schützt eine externe MST nicht. Kein nachträgliches Verändern signierter Pakete. Keine Passwörter, dauerhaften Tokens oder Client Secrets in Installern, Profilen, Kommandozeilen oder Logs.
- INST-004: Sicherer Bootstrap und Arbeitsplatzregistrierung mit verifizierter Serveridentität und autorisierter Geräteaufnahme; Hostname allein ist keine Authentifizierung. Geräte-ID und geschützte Geräteauthentifizierung. Konfiguration abrufen, Hostname als Calling AET prüfen, Keycloak-Anmeldung, Benutzerprofil und Arbeitslisten laden. Kein automatischer diagnostischer Zugriff allein aufgrund eines Installationsflags: DIAGNOSTIC-Zuweisung und Freigabe bleiben serverseitig kontrolliert.
- INST-005: Konfigurationsvorrang, Sperrung lokaler Änderungen, revisionsbasierte Synchronisation, Auditierung und sichere Fehlerbehandlung. Bei Upgrade bestehende Geräteidentität und zulässige Einstellungen erhalten; zentrale Richtlinien haben Vorrang. Kein unbeabsichtigter Wechsel von Server, Benutzer oder Betriebsmodus. Unfreigegebene Pakete nicht verteilen; manuelle Freigabe bleibt Pflicht, auch bei externer Softwareverteilung organisatorisch sicherstellen.

Beispiel (vorgeschlagene MSI-Eigenschaften, noch nicht implementiert):

```powershell
msiexec /i nodu-x64.msi TRANSFORMS="klinik.mst" /qn /norestart
```

```powershell
msiexec /i nodu-x64.msi /qn /norestart `
  NODU_HOST="nodu.klinik.local" `
  DIMSE_HOST="dicom.klinik.local:104" `
  KEYCLOAK_HOST="sso.klinik.local"
```

**Abnahme:** lokale Installation mit vorausgefüllten Werten, MSI/MST und Silent Install, macOS PKG, externe Softwareverteilung, IPv4/IPv6/FQDN mit/ohne Port, ungültige Host-/Port-Eingaben, Zertifikatsfehler, getrennte Server, manipulierte Profile, unberechtigte Registrierung, Offline-/Wiederanlauf, Upgrade ohne Identitätsverlust, zentrale Konfigurationssperre und keine unberechtigte DIAGNOSTIC-Aktivierung. Ziel: Zero-Touch-Installation bei administrativ vorbereitetem Arbeitsplatz, anschließend nur noch Keycloak-Anmeldung.

## Änderungshistorie v1.3
- Getrennte Bereitstellung von nodu, DICOM-Server und Keycloak; vereinfachte Hostkonfiguration und Test-VM-Dimensionierung ergänzt.
- Zentral vorbereitete MSI-/PKG- und lokale Installationen, Installationsprofile, Bootstrap und Abnahmekriterien ergänzt.
- Kapitel 28 und 29 haben bei Widersprüchen Vorrang vor früheren Konfigurations- und Installationsbeispielen. Portvorgaben, MSI/MST- und PKG-Mechanismen sowie Ressourcenwerte sind technische Vorschläge, noch nicht praktisch validiert. Alle übrigen Anforderungen aus v1.2 bleiben bestehen.
