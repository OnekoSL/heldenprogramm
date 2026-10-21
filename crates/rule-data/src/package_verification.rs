use std::{error::Error, fmt};

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::{pruefe_regeldaten, Regeldatenproblem, Regelpaket};

#[derive(Debug)]
pub enum Regelpaketprueffehler {
    UngueltigesJson(serde_json::Error),
    UngueltigePruefsummenstruktur,
    Kanonisierung(serde_json::Error),
    PruefsummeAbweichend {
        erwartet: String,
        tatsaechlich: String,
    },
    Regeldaten(Vec<Regeldatenproblem>),
}

impl fmt::Display for Regelpaketprueffehler {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UngueltigesJson(fehler) => {
                write!(formatter, "Das Regelpaket ist kein gültiges typisiertes JSON: {fehler}")
            }
            Self::UngueltigePruefsummenstruktur => formatter.write_str(
                "Das Regelpaket besitzt keine entfernbare Manifest-Prüfsummenstruktur.",
            ),
            Self::Kanonisierung(fehler) => {
                write!(formatter, "Das Regelpaket konnte nicht kanonisiert werden: {fehler}")
            }
            Self::PruefsummeAbweichend {
                erwartet,
                tatsaechlich,
            } => write!(
                formatter,
                "Die Regelpaket-Prüfsumme weicht ab (erwartet {erwartet}, berechnet {tatsaechlich})."
            ),
            Self::Regeldaten(probleme) => write!(
                formatter,
                "Das Regelpaket verletzt {} fachliche Regeldateninvariante(n).",
                probleme.len()
            ),
        }
    }
}

impl Error for Regelpaketprueffehler {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::UngueltigesJson(fehler) | Self::Kanonisierung(fehler) => Some(fehler),
            _ => None,
        }
    }
}

/// Deserialisiert und verifiziert ein vollständiges Regelpaket ohne Dateisystemzugriff.
///
/// Die Prüfsumme entspricht dem Paketbuilder: SHA-256 über die RFC-8785-
/// kanonisierte Paketstruktur ohne `manifest.pruefsumme`.
pub fn pruefe_regelpaket_bytes(bytes: &[u8]) -> Result<Regelpaket, Regelpaketprueffehler> {
    let paket: Regelpaket =
        serde_json::from_slice(bytes).map_err(Regelpaketprueffehler::UngueltigesJson)?;
    let erwartet = paket.manifest.pruefsumme.wert.as_str().to_owned();

    let mut wert: Value =
        serde_json::from_slice(bytes).map_err(Regelpaketprueffehler::UngueltigesJson)?;
    let entfernt = wert
        .get_mut("manifest")
        .and_then(Value::as_object_mut)
        .and_then(|manifest| manifest.remove("pruefsumme"));
    if entfernt.is_none() {
        return Err(Regelpaketprueffehler::UngueltigePruefsummenstruktur);
    }

    let kanonisch =
        serde_json_canonicalizer::to_vec(&wert).map_err(Regelpaketprueffehler::Kanonisierung)?;
    let tatsaechlich = format!("{:x}", Sha256::digest(kanonisch));
    if tatsaechlich != erwartet {
        return Err(Regelpaketprueffehler::PruefsummeAbweichend {
            erwartet,
            tatsaechlich,
        });
    }

    let probleme = pruefe_regeldaten(&paket);
    if !probleme.is_empty() {
        return Err(Regelpaketprueffehler::Regeldaten(probleme));
    }

    Ok(paket)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEUTRALES_PAKET: &[u8] =
        include_bytes!("../../rule-engine/tests/fixtures/neutral.rulepack.json");

    #[test]
    fn akzeptiert_das_vom_node_builder_erzeugte_neutrale_paket() {
        let paket = pruefe_regelpaket_bytes(NEUTRALES_PAKET).unwrap();

        assert_eq!(paket.manifest.format_version.wert(), 2);
        assert_eq!(paket.manifest.schema_version.wert(), 7);
    }

    #[test]
    fn lehnt_manipulierte_fachdaten_ab() {
        let mut wert: Value = serde_json::from_slice(NEUTRALES_PAKET).unwrap();
        wert["manifest"]["regelversion"] = Value::String("manipuliert".to_owned());
        let bytes = serde_json::to_vec(&wert).unwrap();

        assert!(matches!(
            pruefe_regelpaket_bytes(&bytes),
            Err(Regelpaketprueffehler::PruefsummeAbweichend { .. })
        ));
    }

    #[test]
    fn lehnt_unbekannte_felder_als_typfehler_ab() {
        let mut wert: Value = serde_json::from_slice(NEUTRALES_PAKET).unwrap();
        wert["unbekannt"] = Value::Bool(true);
        let bytes = serde_json::to_vec(&wert).unwrap();

        assert!(matches!(
            pruefe_regelpaket_bytes(&bytes),
            Err(Regelpaketprueffehler::UngueltigesJson(_))
        ));
    }

    #[test]
    fn lehnt_beschaedigtes_json_ab() {
        assert!(matches!(
            pruefe_regelpaket_bytes(b"{kaputt"),
            Err(Regelpaketprueffehler::UngueltigesJson(_))
        ));
    }
}
