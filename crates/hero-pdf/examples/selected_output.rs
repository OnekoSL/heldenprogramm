//! Neutral DOC-004 section-selection proof, independent of desktop commands.
use heldenprogramm_contracts::*;
use heldenprogramm_hero_pdf::*;
use std::{env, fs, path::Path};
fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(
        args.len(),
        4,
        "selected_output <document.json> <resources> <output-directory>"
    );
    let input = fs::read(&args[1]).unwrap();
    let d: HeldendokumentDto = serde_json::from_slice(&input).unwrap();
    let r = Rendererressourcen::laden(Path::new(&args[2])).unwrap();
    let root = Path::new(&args[3]);
    fs::create_dir_all(root).unwrap();
    for (name, sections) in [
        (
            "besitz-kampf",
            vec![Ausgabeabschnitt::Besitz, Ausgabeabschnitt::Kampf],
        ),
        ("talente", vec![Ausgabeabschnitt::Talente]),
    ] {
        let options = PdfoptionenDto {
            seitenprofil: PdfSeitenprofil::Duplex,
            quellenanhang: true,
        };
        let a = rendere_heldendokument_auswahl_pdf(
            &d,
            &options,
            &sections,
            &r,
            &PdfAbbruchsignal::default(),
        )
        .unwrap();
        let b = rendere_heldendokument_auswahl_pdf(
            &d,
            &options,
            &sections,
            &r,
            &PdfAbbruchsignal::default(),
        )
        .unwrap();
        assert_eq!(a.bytes, b.bytes);
        assert_eq!(a.nachweis.abschnitte, Some(sections));
        fs::write(root.join(format!("{name}.pdf")), a.bytes).unwrap();
        fs::write(
            root.join(format!("{name}.json")),
            serde_json::to_vec_pretty(&a.nachweis).unwrap(),
        )
        .unwrap();
    }
    assert_eq!(fs::read(&args[1]).unwrap(), input);
}
