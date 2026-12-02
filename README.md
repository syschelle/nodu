# nodu

Native Rust PACS client and Kubernetes management service for DeepUnity DICOM Services.

**Status: v0.1.0 development bootstrap; not a usable viewer and not for clinical use.**

The governing requirements are in [NODU_DREHBUCH.md](NODU_DREHBUCH.md) (v1.3).

The initial `nodu-core` crate contains endpoint validation, a default Calling AET helper, a minimum polling interval and operating/logging mode definitions. It does not open network connections or enforce authentication. Default ports are provisional and must be verified against DDS.

With Rust stable installed:

```sh
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Target platforms: Windows 11 x86_64, macOS 26+ Apple Silicon; Linux x86_64 for the future Kubernetes service. Native UI/rendering, server, Helm, DICOM, Keycloak, installation packages and web support are pending. No licence has been selected; keep the repository private.
