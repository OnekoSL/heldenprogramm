fn main() {
    // tauri-build 2.8 embeds its Common Controls 6 manifest in every target,
    // including the DOC examples. A separate /MANIFEST:EMBED would duplicate it.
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
