use std::{env, path::Path, process::ExitCode};

use heldenprogramm_rule_data::schema_export::{aktualisiere_schemas, pruefe_schemas};

fn main() -> ExitCode {
    match ausfuehren() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn ausfuehren() -> Result<(), String> {
    let mut argumente = env::args().skip(1);
    let modus = argumente.next();
    let ziel = argumente.next();
    if argumente.next().is_some() {
        return Err(hilfe());
    }
    let ziel = ziel.ok_or_else(hilfe)?;
    match modus.as_deref() {
        Some("generate") => aktualisiere_schemas(Path::new(&ziel)),
        Some("check") => pruefe_schemas(Path::new(&ziel)),
        _ => return Err(hilfe()),
    }
    .map_err(|error| error.to_string())
}

fn hilfe() -> String {
    "Aufruf: export-json-schema <generate|check> <pfad-zu-schemas/regeldaten/v23>".to_owned()
}
