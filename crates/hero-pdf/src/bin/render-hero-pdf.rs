use heldenprogramm_contracts::{HeldendokumentDto, PdfSeitenprofil, PdfoptionenDto};
use heldenprogramm_hero_pdf::{rendere_heldendokument_pdf, PdfAbbruchsignal, Rendererressourcen};
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() < 3 {
        return Err("Aufruf: render-hero-pdf DATENSATZ.json RESSOURCEN AUSGABEVERZEICHNIS [--duplex] [--quellen]".into());
    }
    let mut options = PdfoptionenDto::default();
    for a in &args[3..] {
        match a.to_str() {
            Some("--duplex") => options.seitenprofil = PdfSeitenprofil::Duplex,
            Some("--quellen") => options.quellenanhang = true,
            _ => return Err("Unbekannte PDF-Option".into()),
        }
    }
    let d: HeldendokumentDto = serde_json::from_slice(&fs::read(&args[0])?)?;
    let resources = Rendererressourcen::laden(&PathBuf::from(&args[1]))?;
    let result =
        rendere_heldendokument_pdf(&d, &options, &resources, &PdfAbbruchsignal::default())?;
    let output = PathBuf::from(&args[2]);
    fs::create_dir_all(&output)?;
    fs::write(output.join("heldendokument.pdf"), &result.bytes)?;
    fs::write(
        output.join("rendernachweis.json"),
        serde_json::to_vec_pretty(&result.nachweis)?,
    )?;
    println!(
        "PDF erzeugt: {} Bytes, SHA-256 {}",
        result.bytes.len(),
        result.nachweis.pdf_sha256
    );
    Ok(())
}
