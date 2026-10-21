//! DOC-004 QA: inspect and rasterise existing PDF bytes through the production adapter.
use std::{env, fs, path::Path};
fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 3, "inspect_output <pdf> <output-directory>");
    let pdf = fs::read(&args[1]).unwrap();
    let out = Path::new(&args[2]);
    fs::create_dir_all(out).unwrap();
    let pages = heldenprogramm_hero_print::seiten(&pdf).unwrap();
    for p in &pages {
        heldenprogramm_hero_print::pruefe_a4(p).unwrap();
        let image = heldenprogramm_hero_print::seitenbild(&pdf, p.nummer, 1000).unwrap();
        assert!(image.starts_with(b"\x89PNG"));
        fs::write(out.join(format!("seite-{}.png", p.nummer)), image).unwrap();
    }
    println!(
        "{} A4-Seiten über Windows.Data.Pdf geprüft und gerendert.",
        pages.len()
    );
    assert!(heldenprogramm_hero_print::seitenbild(&pdf, 0, 1000).is_err());
    assert!(heldenprogramm_hero_print::seitenbild(&pdf, 1, 3401).is_err());
}
