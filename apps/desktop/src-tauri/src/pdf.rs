//! Resource resolution shared by the application and the DOC-003 integration probe.
use heldenprogramm_contracts::PdfRenderfehlerDto;
use heldenprogramm_hero_pdf::Rendererressourcen;
use tauri::{path::BaseDirectory, Manager};

pub fn rendererressourcen(
    app: &tauri::AppHandle,
) -> Result<Rendererressourcen, PdfRenderfehlerDto> {
    let root = app
        .path()
        .resolve("pdf", BaseDirectory::Resource)
        .map_err(|_| PdfRenderfehlerDto::RessourceFehlt {
            datei: "PDF-Anwendungsressourcen".into(),
        })?;
    Rendererressourcen::laden(&root)
}
