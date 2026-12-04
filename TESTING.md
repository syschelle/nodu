# Testing

## v0.1.2 theme correction

Windows 11 user smoke test of v0.1.1 confirmed that the executable launches and accepts a DIMSE FQDN with an explicit port. Light mode changed controls and text but left the content background black. v0.1.2 uses a full-size themed CentralPanel and requests repaint on theme changes. CI and visual retest pending. Verify both themes, repeated switching, resize/maximize, and startup with saved theme; the entire content area must follow the selected theme. Do not treat compilation alone as visual validation.

## v0.1.1 development prototype

Core tests cover endpoint acceptance/default ports, invalid endpoints, Calling AET, polling and default modes. New configuration tests cover persistence, replacement, malformed JSON and rejection of invalid input without overwriting existing valid data.

CI runs workspace tests and Clippy on Linux, Windows and macOS, followed by a Windows x64 release build and SHA-256 artifact generation. Compilation and test results are **pending** until CI reports success. Cargo.lock must be generated and committed before reproducible release builds can be claimed.

Manual acceptance on Windows 11: launch nodu.exe, verify version and warning, switch DE/EN and dark/light, enter valid and invalid endpoints (including IPv6), save/restart, discard changes and verify that no network connections are initiated. Test invalid saved configuration and explicit replacement. Apple Silicon, GPU fallback, multi-monitor, DDS, Keycloak, installation, security and regulatory validation remain pending.

Use synthetic or properly de-identified data only.
