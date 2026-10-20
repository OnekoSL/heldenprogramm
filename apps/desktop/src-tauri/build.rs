fn main() {
    // Tauri supplies this manifest for the application binary. The isolated
    // DOC-001 example also uses Common Controls 6 (TaskDialogIndirect).
    #[cfg(windows)]
    {
        println!("cargo:rustc-link-arg-examples=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-examples=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'");
    }
    #[cfg(feature = "e2e")]
    {
        println!("cargo:rerun-if-changed=e2e/capability.json");
        tauri_build::try_build(
            tauri_build::Attributes::new().capabilities_path_pattern("./e2e/*.json"),
        )
        .expect("failed to build the E2E Tauri context");
    }

    #[cfg(not(feature = "e2e"))]
    tauri_build::build()
}
