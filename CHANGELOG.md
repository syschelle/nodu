# Changelog

## 0.1.5 – responsive worklist and improved contrast (unreleased)

- Stronger light-mode text, borders, row stripes and blue action accents; larger logical font sizes in both themes.
- Native egui_extras table with adaptive column widths, sticky header, compact virtualized rows, select-all and horizontal scrolling on narrow windows.
- Search editor collapsed by default for saved worklists, with localized applied-filter summary, explicit unapplied-change indicator and bounded expanded editor.
- Full-width search bar, compact adaptive sidebar and improved use of available vertical space.
- Preserve local settings and saved filter format; add summary and column sizing tests.

CI and Windows visual verification pending. Synthetic data only.

## 0.1.4 – native worklist prototype (unreleased)

- Add compact collapsible sidebar with user-named filter groups and favorites.
- Add editable search criteria, AND/OR, free-text filtering, counts and sortable synthetic study table.
- Persist filter groups and UI preferences locally in a separate worklists.json file.
- Move existing server configuration to a dedicated settings window; preserve settings.json compatibility.
- Refine near-black dark and light theme, retain DE/EN and Windows GUI subsystem.
- Add filtering and persistence tests.

CI and Windows UI verification pending. Synthetic demo data only; no DICOM connections, authentication, or clinical functionality.

## 0.1.3 – Windows GUI subsystem (unreleased)

- Launch the Windows release executable without a separate console window.
- Retain the console for local debug builds.
- Verify the executable's PE GUI subsystem in Windows CI before uploading the artifact.

CI and Windows launch retest pending.

## 0.1.2 – theme background fix (unreleased)

- Paint the complete desktop content area using the active egui theme.
- Restore normal panel margins and request repaint on theme changes.
- Preserve the existing endpoint and settings behavior.

Windows visual retest and CI pending.

## 0.1.1 – native client prototype (unreleased)

- Add native egui/wgpu desktop client and version display.
- Add German/English and dark/light UI preferences.
- Add validated nodu, DIMSE and Keycloak host configuration and local JSON persistence.
- Add explicit non-clinical VIEWING prototype indication.
- Add Windows x64 release-build workflow and SHA-256 artifact.
- Add configuration persistence tests and update documentation.

No clinical functionality, live network connections, MSI, central enrollment or validated renderer fallback yet.

## 0.1.0 – development bootstrap (unreleased)

- Preserve the v1.3 architecture and requirements baseline.
- Introduce the dependency-free Rust core and initial configuration validation.
- Add security and testing documentation and a starter CI workflow.

No clinical functionality or validated platform support yet.
