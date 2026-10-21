use schemars::JsonSchema;
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::{KatalogId, Katalogversion, QuellenId, Validierungsfehler};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Seitenbereich {
    pub von: u16,
    pub bis: u16,
}

impl Seitenbereich {
    pub fn neu(von: u16, bis: u16) -> Result<Self, Validierungsfehler> {
        if von <= bis {
            Ok(Self { von, bis })
        } else {
            Err(Validierungsfehler(
                "Beginn eines Seitenbereichs darf nicht hinter seinem Ende liegen",
            ))
        }
    }
}

impl<'de> Deserialize<'de> for Seitenbereich {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Rohdaten {
            von: u16,
            bis: u16,
        }

        let raw = Rohdaten::deserialize(deserializer)?;
        Self::neu(raw.von, raw.bis).map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Quellenreferenz {
    pub quelle_id: QuellenId,
    pub buchseiten: Vec<Seitenbereich>,
    pub pdf_seiten: Vec<Seitenbereich>,
    pub hinweis: Option<String>,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Katalogart {
    Rasse,
    Rassenvariante,
    Kultur,
    Kulturvariante,
    Profession,
    Professionsvariante,
    Professionsgruppe,
    Merkmal,
    Sonderfertigkeit,
    Fertigkeit,
    Zauber,
    Repraesentation,
    Liturgie,
    Ritual,
    Tradition,
    Weihe,
    Altersgrundgruppe,
    Ausruestung,
    Tier,
    Tierausbildung,
    Tierfaehigkeit,
    Vertrautenprofil,
    Tierregel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AusstehenderReferenzgrund {
    KatalogeintragFehlt,
    KatalogtypNochNichtFormalisiert,
    ExterneQuelleNichtVerfuegbar,
    ImportwertNichtZugeordnet,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Katalogreferenz {
    Aufgeloest {
        katalogart: Katalogart,
        id: KatalogId,
        anzeig_name: String,
        katalogversion: Katalogversion,
        quelle: Quellenreferenz,
    },
    Ausstehend {
        katalogart: Katalogart,
        #[serde(deserialize_with = "crate::deserialize_required_option")]
        erwartete_id: Option<KatalogId>,
        anzeig_name: String,
        grund: AusstehenderReferenzgrund,
        #[serde(deserialize_with = "crate::deserialize_required_option")]
        detail: Option<String>,
        #[serde(deserialize_with = "crate::deserialize_required_option")]
        quelle: Option<Quellenreferenz>,
    },
}

impl Katalogreferenz {
    pub fn ist_aufgeloest(&self) -> bool {
        matches!(self, Self::Aufgeloest { .. })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validiert_seitenbereiche_auch_beim_deserialisieren() {
        assert!(Seitenbereich::neu(10, 12).is_ok());
        assert!(Seitenbereich::neu(12, 10).is_err());
        assert!(serde_json::from_value::<Seitenbereich>(json!({ "von": 12, "bis": 10 })).is_err());
    }

    #[test]
    fn serialisiert_beide_referenzzustaende_mit_status() {
        let ausstehend = Katalogreferenz::Ausstehend {
            katalogart: Katalogart::Profession,
            erwartete_id: Some(KatalogId::neu("handwerker-handwerkerin").unwrap()),
            anzeig_name: "Handwerker/Handwerkerin".to_owned(),
            grund: AusstehenderReferenzgrund::KatalogtypNochNichtFormalisiert,
            detail: None,
            quelle: None,
        };
        let value = serde_json::to_value(ausstehend).unwrap();

        assert_eq!(value["status"], "ausstehend");
        assert_eq!(value["grund"], "katalogtyp-noch-nicht-formalisiert");
    }

    #[test]
    fn alle_ausstehenden_gruende_haben_stabile_werte() {
        let faelle = [
            (
                AusstehenderReferenzgrund::KatalogeintragFehlt,
                "katalogeintrag-fehlt",
            ),
            (
                AusstehenderReferenzgrund::KatalogtypNochNichtFormalisiert,
                "katalogtyp-noch-nicht-formalisiert",
            ),
            (
                AusstehenderReferenzgrund::ExterneQuelleNichtVerfuegbar,
                "externe-quelle-nicht-verfuegbar",
            ),
            (
                AusstehenderReferenzgrund::ImportwertNichtZugeordnet,
                "importwert-nicht-zugeordnet",
            ),
        ];

        for (grund, erwartet) in faelle {
            assert_eq!(serde_json::to_value(grund).unwrap(), erwartet);
        }
    }
}
