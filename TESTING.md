# Testing

## v0.1.1 development prototype

Core tests cover endpoint acceptance/default ports, invalid endpoints, Calling AET, polling and default modes. New configuration tests cover persistence, replacement, malformed JSON and rejection of invalid input without overwriting existing valid data.

CI runs workspace tests and Clippy on Linux, Windows and macOS, followed by a Windows x64 release build and SHA-256 artifact generation. Compilation and test results are **pending** until CI reports success. Cargo.lock must be generated and committed before reproducible release builds can be claimed.

Manual acceptance on Windows 11: launch nodu.exe, verify version and warning, switch DE/EN and dark/light, enter valid and invalid endpoints (including IPv6), save/restart, discard changes and verify that no network connections are initiated. Test invalid saved configuration and explicit replacement. Apple Silicon, GPU fallback, multi-monitor, DDS, Keycloak, installation, security and regulatory validation remain pending.

Use synthetic or properly de-identified data only.
