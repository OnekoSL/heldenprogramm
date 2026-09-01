fn main() {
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
