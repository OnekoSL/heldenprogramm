//! DOC-003 QA entry point; no production IPC or print command.
use heldenprogramm_contracts::{HeldendokumentDto, PdfoptionenDto};
use heldenprogramm_hero_pdf::{rendere_heldendokument_pdf, PdfAbbruchsignal};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("document_pdf_probe DATENSATZ.json AUSGABEVERZEICHNIS".into());
    }
    let d: HeldendokumentDto = serde_json::from_slice(&fs::read(&args[0])?)?;
    let output = PathBuf::from(&args[1]);
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    tauri::Builder::default()
        .setup(move |app| {
            let r = heldenprogramm_lib::pdf::rendererressourcen(app.handle())?;
            let pdf = rendere_heldendokument_pdf(
                &d,
                &PdfoptionenDto::default(),
                &r,
                &PdfAbbruchsignal::default(),
            )?;
            fs::create_dir_all(&output)?;
            fs::write(output.join("heldendokument.pdf"), &pdf.bytes)?;
            fs::write(
                output.join("rendernachweis.json"),
                serde_json::to_vec_pretty(&pdf.nachweis)?,
            )?;
            app.handle().exit(0);
            Ok(())
        })
        .run(context)?;
    Ok(())
}
