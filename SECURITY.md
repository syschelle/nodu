# Security policy

Pre-release development only. No clinical deployment and no real patient data, credentials, private keys or production tokens in this repository or CI. Report vulnerabilities privately to the project maintainers. A public disclosure contact and supported release policy are pending.

v0.1.6 stores endpoints and UI preferences plus user-defined synthetic filter criteria in user-local JSON files, validates host syntax, and uses temporary-file replacement. Do not enter real patient identifiers, names, credentials or sensitive search terms in the prototype: saved filter values and free-text queries are persisted locally without encryption. Malformed worklists.json is not silently overwritten. No connections, authentication, clinical functionality or central configuration enforcement are implemented. Release builds no longer open a separate console; persistent startup diagnostics remain pending. The executable is unsigned and for controlled test use only. Dependency lockfile, vulnerability/licence checks, supply-chain pinning and signing remain release prerequisites.

Before clinical use: authenticated and authorized connections, verified TLS, secure workstation enrollment, threat model, dependency and licence review, audit logging, privacy assessment and applicable regulatory validation. A hostname is not an authentication credential. Operating mode is not regulatory approval.

The 0.1.5 UI uses egui_extras pinned to the same 0.37.0 version as eframe. Dependency review and lockfile validation remain required before production. No change to network access or stored data format.

Version 0.1.6 adds no new dependencies or network access. The service dots indicate disconnected in this offline prototype; age and sex details are synthetic only. No clinical use.

Version 0.1.7 stores only column order and widths in the existing per-OS-user worklist preferences. No additional dependencies, clinical data or authentication are introduced. Central authenticated profile separation/sync remains unimplemented.

Version 0.1.8 introduces no new dependencies, network access or stored data fields. Live gestures remain in memory until release; final column preferences use the existing atomic local save. No clinical use.

Version 0.1.9 reads monitor geometry locally at startup only. It adds no dependencies, network access, persistent monitor inventory or changes to display mode. The monitor selection is best-effort, not a validated diagnostic-display assignment.

Version 0.1.10 stores local monitor name/geometry and window preferences in window.json per OS account. No patient data, network access or external telemetry added. Corrupt preferences are preserved and reported. Startup placement is not a validated diagnostic monitor assignment.

Version 0.1.11 changes table sizing and displays counts of the existing synthetic result set only. No additional dependencies, data fields, persistence changes or network access.

Version 0.1.12 adds no dependencies, network access or patient-data persistence. Changes are presentation and terminology only; no interoperability claims or clinical approval are implied.

Version 0.1.13 changes only table presentation and locally generated, cached generic icon masks. No new dependencies, data fields, persistence or network access.

Version 0.1.14 changes worklist presentation only. No new dependencies, storage fields or network access.

Version 0.1.15 adds chrono (localized date formatting, default features disabled) and sys-locale (system locale retrieval). No network access or patient data persistence added. Synthetic study keys are distinct from patient IDs. Real DICOM integration must use issuer-qualified patient identifiers and Study Instance UIDs before clinical workflows; demo grouping is not a clinical identity resolution mechanism.

Version 0.1.16 changes only synthetic worklist presentation and transient hover state. No new dependencies, network access or persisted patient information. Hover state clears on filter changes.

Version 0.1.17 corrects tooltip text alignment only. No new dependencies, storage or network behavior.

Version 0.1.18 changes synthetic worklist presentation only. Series/instance counts are synthetic, not queried DICOM metadata. No new dependencies, network access or patient data persistence. Legacy column settings are migrated independently of saved filters.

Version 0.1.19 changes patient icon tint only; no new dependencies, storage or network behavior.

Version 0.1.20 adds an optional local worklist description field and modal editing of synthetic filter definitions. Existing atomic persistence and malformed-file protection are retained. The UI continues to warn against entering real patient data. No new dependencies or network access.

Version 0.1.21 adds local management of synthetic worklist definitions only. Deletion requires confirmation and does not delete studies or patient data. Atomic persistence and malformed-file protection are retained. No new dependencies or network access.

Version 0.1.22 adds local search-field preferences and synthetic metadata only. No live archive discovery, real patient data, network requests or new dependencies. Existing atomic persistence and malformed-file protection retained.

Version 0.1.23 changes sidebar heading labels only. No new dependencies, storage or network behavior.

Version 0.1.24 is a rebuild without application code, dependency, storage or network changes.
