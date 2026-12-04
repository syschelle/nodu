# nodu

Native Rust PACS client and future Kubernetes management service for DeepUnity DICOM Services.

**Status: v0.1.3 development prototype. Not for clinical use.**

The governing requirements are in [NODU_DREHBUCH.md](NODU_DREHBUCH.md) (v1.3).

The native client uses egui/eframe and wgpu. It provides German/English, dark/light themes, version display and local host configuration with IP/FQDN and optional ports. No network connections, DICOM display, authentication, installer or central configuration enforcement exist yet. Windows software rendering fallback and Apple Silicon/Metal validation remain pending.

## Build and test

With Rust stable installed:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p nodu-client
```

On Windows x64:

```powershell
cargo build --release -p nodu-client --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\nodu.exe
```

GitHub Actions uploads the unsigned development executable and SHA-256 checksum as `nodu-windows-x64` after successful CI. Extract the artifact and run only on a test workstation. Windows release builds use the GUI subsystem and do not open a separate console. Local debug builds retain a console for startup diagnostics. Persistent startup logging is pending.

Settings are stored in the user's configuration directory (Windows: `%LOCALAPPDATA%\nodu\settings.json`). They contain endpoints and UI preferences only. Do not enter credentials or patient information. All three hosts must be valid before saving.

Target platforms: Windows 11 x86_64, macOS 26+ Apple Silicon; Linux x86_64 for the future Kubernetes service. No licence has been selected; keep the repository private.
