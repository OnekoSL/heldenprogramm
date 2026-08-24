use serde::Serialize;

const APP_NAME: &str = "Heldenprogramm";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfoDto {
    name: &'static str,
    version: &'static str,
}

#[tauri::command]
fn get_app_info() -> AppInfoDto {
    AppInfoDto {
        name: APP_NAME,
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_app_info])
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
