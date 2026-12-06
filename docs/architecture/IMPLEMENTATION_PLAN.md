# Initial implementation sequence

1. Establish Rust build and test matrix; review formatting and lint output.
2. Validate egui/wgpu native multi-window rendering, including Windows software fallback and macOS Metal. Keep the clinical core independent of the UI.
3. Implement INFO/DEBUG/TRACE logging, non-patient metrics and shared design tokens.
4. Build the Rust/Axum server, secure bootstrap and device identity, OIDC, PVC-backed configuration and Helm deployment.
5. Implement verified DICOM DIMSE/WADO capabilities and authorization with a controlled test environment.

Requirements are governed by the full Drehbuch v1.3. All third-party libraries and release runner choices need review. Separate product and clinical release approval from development builds.
