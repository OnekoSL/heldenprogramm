//! DOC-001 only: prove a pinned local renderer can run from the actual Tauri
//! runtime. No production IPC, hero projection, settings or print integration.
use std::{path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let renderer = PathBuf::from(args.next().ok_or("typst.exe path required")?);
    let output = PathBuf::from(args.next().ok_or("output PDF path required")?);
    let webview_helper = PathBuf::from(args.next().ok_or("WebView helper path required")?);
    if !renderer.is_absolute()
        || !output.is_absolute()
        || !webview_helper.is_absolute()
        || args.next().is_some()
    {
        return Err("three absolute paths required".into());
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../prototypes/hero-document")
        .canonicalize()?;
    let version = Command::new(&renderer).arg("--version").output()?;
    if !version.status.success() || !String::from_utf8(version.stdout)?.starts_with("typst 0.15.1 ")
    {
        return Err("Typst 0.15.1 required".into());
    }
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    tauri::Builder::default()
        .setup(move |app| {
            let mut command = Command::new(&renderer);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x0800_0000);
            }
            let result = command
                .args([
                    "compile",
                    "--ignore-system-fonts",
                    "--creation-timestamp",
                    "0",
                ])
                .arg("--root")
                .arg(&root)
                .arg("--font-path")
                .arg(root.join("fonts"))
                .args(["--input", "fixture=fixture.json"])
                .arg(root.join("template.typ"))
                .arg(&output)
                .output()?;
            if !result.status.success() {
                return Err(String::from_utf8_lossy(&result.stderr).to_string().into());
            }
            let directory = output.parent().ok_or("output directory required")?;
            let mut webview = Command::new(&webview_helper);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                webview.creation_flags(0x0800_0000);
            }
            let result = webview
                .arg(directory.join("webview.html"))
                .arg(directory.join("tauri-webview.pdf"))
                .arg(directory.join("tauri-webview-home"))
                .output()?;
            if !result.status.success() {
                return Err(String::from_utf8_lossy(&result.stderr).to_string().into());
            }
            app.handle().exit(0);
            Ok(())
        })
        .run(context)?;
    Ok(())
}
