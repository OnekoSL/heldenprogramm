use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use schemars::{generate::SchemaSettings, JsonSchema};
use serde::Serialize;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use tempfile::Builder;

use crate::{
    Altersgrundgruppendokument, Ausruestungsdokument, Fertigkeitsdokument, Kulturdokument,
    Liturgiedokument, Merkmalsdokument, Professionsdokument, Rassendokument, Referenzdokument,
    Regelpaket, Repraesentationsdokument, Ritualdokument, Sonderfertigkeitsdokument,
    Tierausbildungsdokument, Tierdokument, Tierfaehigkeitsdokument, Tierregeldokument,
    Traditionsdokument, Vertrautenprofildokument, Weihedokument, Zauberdokument,
};

type Schemafactory = fn() -> Value;
type Schemabeschreibung = (&'static str, &'static str, Schemafactory);

const SCHEMAS: [Schemabeschreibung; 21] = [
    ("tiere.schema.json", "tiere", schema_value::<Tierdokument>),
    (
        "tierausbildungen.schema.json",
        "tierausbildungen",
        schema_value::<Tierausbildungsdokument>,
    ),
    (
        "tierfaehigkeiten.schema.json",
        "tierfaehigkeiten",
        schema_value::<Tierfaehigkeitsdokument>,
    ),
    (
        "vertrautenprofile.schema.json",
        "vertrautenprofile",
        schema_value::<Vertrautenprofildokument>,
    ),
    (
        "tierregeln.schema.json",
        "tierregeln",
        schema_value::<Tierregeldokument>,
    ),
    (
        "altersgrundgruppen.schema.json",
        "altersgrundgruppen",
        schema_value::<Altersgrundgruppendokument>,
    ),
    (
        "ausruestung.schema.json",
        "ausruestung",
        schema_value::<Ausruestungsdokument>,
    ),
    (
        "fertigkeiten.schema.json",
        "fertigkeiten",
        schema_value::<Fertigkeitsdokument>,
    ),
    (
        "liturgien.schema.json",
        "liturgien",
        schema_value::<Liturgiedokument>,
    ),
    (
        "kulturen.schema.json",
        "kulturen",
        schema_value::<Kulturdokument>,
    ),
    (
        "merkmale.schema.json",
        "merkmale",
        schema_value::<Merkmalsdokument>,
    ),
    (
        "professionen.schema.json",
        "professionen",
        schema_value::<Professionsdokument>,
    ),
    (
        "rassen.schema.json",
        "rassen",
        schema_value::<Rassendokument>,
    ),
    (
        "referenzen.schema.json",
        "referenzen",
        schema_value::<Referenzdokument>,
    ),
    (
        "repraesentationen.schema.json",
        "repraesentationen",
        schema_value::<Repraesentationsdokument>,
    ),
    (
        "rituale.schema.json",
        "rituale",
        schema_value::<Ritualdokument>,
    ),
    (
        "regelpaket.schema.json",
        "regelpaket",
        schema_value::<Regelpaket>,
    ),
    (
        "sonderfertigkeiten.schema.json",
        "sonderfertigkeiten",
        schema_value::<Sonderfertigkeitsdokument>,
    ),
    (
        "traditionen.schema.json",
        "traditionen",
        schema_value::<Traditionsdokument>,
    ),
    (
        "weihen.schema.json",
        "weihen",
        schema_value::<Weihedokument>,
    ),
    (
        "zauber.schema.json",
        "zauber",
        schema_value::<Zauberdokument>,
    ),
];

#[derive(Serialize)]
struct Schemamanifest {
    schema_version: u16,
    generator_version: &'static str,
    dateien: BTreeMap<String, String>,
}

fn schema_value<T: JsonSchema>() -> Value {
    serde_json::to_value(
        SchemaSettings::draft2020_12()
            .into_generator()
            .into_root_schema_for::<T>(),
    )
    .expect("Schema ist JSON-serialisierbar")
}

fn kanonisch(value: Value) -> Value {
    match value {
        Value::Array(values) => Value::Array(values.into_iter().map(kanonisch).collect()),
        Value::Object(values) => {
            let sorted = values
                .into_iter()
                .map(|(key, value)| (key, kanonisch(value)))
                .collect::<BTreeMap<_, _>>();
            Value::Object(sorted.into_iter().collect::<Map<_, _>>())
        }
        scalar => scalar,
    }
}

fn serialisiere(value: &Value) -> Result<Vec<u8>, Schemafehler> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn schreibe_schemas(output: &Path) -> Result<(), Schemafehler> {
    fs::create_dir_all(output)?;
    let mut pruefsummen = BTreeMap::new();

    for (datei, id, erzeuge) in SCHEMAS {
        let mut schema = erzeuge();
        schema
            .as_object_mut()
            .expect("Wurzelschema ist ein Objekt")
            .insert(
                "$id".to_owned(),
                Value::String(format!("urn:heldenprogramm:regeldaten:v32:{id}")),
            );
        let bytes = serialisiere(&kanonisch(schema))?;
        pruefsummen.insert(datei.to_owned(), format!("{:x}", Sha256::digest(&bytes)));
        fs::write(output.join(datei), bytes)?;
    }

    let manifest = Schemamanifest {
        schema_version: 32,
        generator_version: env!("CARGO_PKG_VERSION"),
        dateien: pruefsummen,
    };
    fs::write(
        output.join("manifest.json"),
        serialisiere(&kanonisch(serde_json::to_value(manifest)?))?,
    )?;
    Ok(())
}

pub fn aktualisiere_schemas(ziel: &Path) -> Result<(), Schemafehler> {
    pruefe_ziel(ziel)?;
    let parent = ziel
        .parent()
        .ok_or_else(|| Schemafehler::UnsicheresZiel(ziel.into()))?;
    fs::create_dir_all(parent)?;
    let temp = Builder::new()
        .prefix("rule-schemas-generate-")
        .tempdir_in(parent)?;
    schreibe_schemas(temp.path())?;
    if ziel.exists() {
        fs::remove_dir_all(ziel)?;
    }
    kopiere_verzeichnis(temp.path(), ziel)
}

pub fn pruefe_schemas(ziel: &Path) -> Result<(), Schemafehler> {
    let parent = ziel
        .parent()
        .ok_or_else(|| Schemafehler::UnsicheresZiel(ziel.into()))?;
    let temp = Builder::new()
        .prefix("rule-schemas-check-")
        .tempdir_in(parent)?;
    schreibe_schemas(temp.path())?;
    vergleiche_verzeichnisse(temp.path(), ziel)
}

fn pruefe_ziel(ziel: &Path) -> Result<(), Schemafehler> {
    let teile = ziel
        .components()
        .rev()
        .take(3)
        .map(|teil| teil.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    if teile == ["v32", "regeldaten", "schemas"] {
        Ok(())
    } else {
        Err(Schemafehler::UnsicheresZiel(ziel.into()))
    }
}

fn kopiere_verzeichnis(quelle: &Path, ziel: &Path) -> Result<(), Schemafehler> {
    fs::create_dir_all(ziel)?;
    for (pfad, inhalt) in dateien(quelle)? {
        fs::write(ziel.join(pfad), inhalt)?;
    }
    Ok(())
}

fn vergleiche_verzeichnisse(erwartet: &Path, vorhanden: &Path) -> Result<(), Schemafehler> {
    let erwartet = dateien(erwartet)?;
    let vorhanden = dateien(vorhanden)?;
    let mut abweichungen = Vec::new();
    for (pfad, inhalt) in &erwartet {
        match vorhanden.get(pfad) {
            None => abweichungen.push(format!("fehlt: {}", pfad.display())),
            Some(alt) if alt != inhalt => {
                abweichungen.push(format!("abweichend: {}", pfad.display()))
            }
            Some(_) => {}
        }
    }
    for pfad in vorhanden.keys() {
        if !erwartet.contains_key(pfad) {
            abweichungen.push(format!("zusätzlich: {}", pfad.display()));
        }
    }
    if abweichungen.is_empty() {
        Ok(())
    } else {
        Err(Schemafehler::Abweichung(abweichungen))
    }
}

fn dateien(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, Schemafehler> {
    if !root.is_dir() {
        return Ok(BTreeMap::new());
    }
    let mut ergebnis = BTreeMap::new();
    for eintrag in fs::read_dir(root)? {
        let eintrag = eintrag?;
        if eintrag.file_type()?.is_file() {
            ergebnis.insert(
                PathBuf::from(eintrag.file_name()),
                fs::read(eintrag.path())?,
            );
        }
    }
    Ok(ergebnis)
}

#[derive(Debug)]
pub enum Schemafehler {
    Io(io::Error),
    Json(serde_json::Error),
    UnsicheresZiel(PathBuf),
    Abweichung(Vec<String>),
}

impl std::fmt::Display for Schemafehler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "Dateifehler: {error}"),
            Self::Json(error) => write!(formatter, "JSON-Fehler: {error}"),
            Self::UnsicheresZiel(path) => write!(formatter, "unsicheres Schemaziel: {}", path.display()),
            Self::Abweichung(abweichungen) => write!(formatter, "Regeldatenschemas sind nicht aktuell:\n{}\nBitte `pnpm rules:schema:generate` ausführen.", abweichungen.join("\n")),
        }
    }
}

impl std::error::Error for Schemafehler {}
impl From<io::Error> for Schemafehler {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl From<serde_json::Error> for Schemafehler {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historische_schemas_duerfen_nicht_ueberschrieben_werden() {
        for version in [
            "v1", "v2", "v3", "v4", "v5", "v6", "v7", "v8", "v9", "v10", "v11", "v22", "v23",
            "v24", "v25", "v26", "v27", "v28", "v29", "v30", "v31",
        ] {
            assert!(pruefe_ziel(Path::new(&format!("schemas/regeldaten/{version}"))).is_err());
        }
        assert!(pruefe_ziel(Path::new("schemas/regeldaten/v32")).is_ok());
    }

    #[test]
    fn wiederholte_erzeugung_ist_bytegleich() {
        let root = tempfile::tempdir().unwrap();
        let eins = root.path().join("eins");
        let zwei = root.path().join("zwei");
        schreibe_schemas(&eins).unwrap();
        schreibe_schemas(&zwei).unwrap();
        vergleiche_verzeichnisse(&eins, &zwei).unwrap();
    }

    #[test]
    fn erkennt_geaenderte_fehlende_und_zusaetzliche_dateien() {
        let root = tempfile::tempdir().unwrap();
        let erwartet = root.path().join("erwartet");
        let vorhanden = root.path().join("vorhanden");
        fs::create_dir_all(&erwartet).unwrap();
        fs::create_dir_all(&vorhanden).unwrap();
        fs::write(erwartet.join("gleich"), "gleich").unwrap();
        fs::write(erwartet.join("anders"), "neu").unwrap();
        fs::write(erwartet.join("fehlt"), "fehlt").unwrap();
        fs::write(vorhanden.join("gleich"), "gleich").unwrap();
        fs::write(vorhanden.join("anders"), "alt").unwrap();
        fs::write(vorhanden.join("extra"), "extra").unwrap();
        let fehler = vergleiche_verzeichnisse(&erwartet, &vorhanden)
            .unwrap_err()
            .to_string();
        assert!(fehler.contains("abweichend: anders"));
        assert!(fehler.contains("fehlt: fehlt"));
        assert!(fehler.contains("zusätzlich: extra"));
    }
}
