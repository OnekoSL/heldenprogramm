pub mod pdf;
use heldenprogramm_contracts::AppInfoDto;

mod legacy;
mod mcp;
mod output;
mod wizard;

const APP_NAME: &str = "Heldenprogramm";

#[tauri::command]
fn get_app_info() -> AppInfoDto {
    AppInfoDto::neu(APP_NAME, env!("CARGO_PKG_VERSION"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(feature = "e2e")]
    let builder = builder
        .plugin(tauri_plugin_wdio::init())
        .plugin(tauri_plugin_wdio_webdriver::init());

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(wizard::WizardSitzung::default())
        .manage(legacy::LegacySitzung::default())
        .manage(output::Ausgabesitzung::default())
        .manage(mcp::McpSteuerung::default())
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            mcp::mcp_status,
            mcp::mcp_starten,
            mcp::mcp_trennen,
            output::starte_ausgabe,
            output::ausgabestatus,
            output::ausgabeseite,
            output::abbrechen_ausgabe,
            output::freigeben_ausgabe,
            output::pdf_speicherziel,
            output::pdf_speichern,
            output::pdf_drucken,
            wizard::initialisiere_wizard,
            wizard::erstelle_neuen_heldenentwurf,
            wizard::oeffne_heldendatei,
            wizard::oeffne_heldendatei_sicherung,
            wizard::speichere_heldendatei,
            wizard::speichere_heldendatei_unter,
            wizard::aktualisiere_wizard,
            wizard::vorschau_wizard,
            wizard::paketwechsel::regelpaketoptionen,
            wizard::paketwechsel::vorschau_regelpaketwechsel,
            wizard::paketwechsel::uebernehme_regelpaketwechsel,
            legacy::analysiere_hld_archiv,
            legacy::importiere_hld_eintrag,
            legacy::aktualisiere_hld_altbestand
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_contains_product_name_and_package_version() {
        let app_info = get_app_info();

        assert_eq!(app_info.name, "Heldenprogramm");
        assert_eq!(app_info.version, env!("CARGO_PKG_VERSION"));
    }
}
