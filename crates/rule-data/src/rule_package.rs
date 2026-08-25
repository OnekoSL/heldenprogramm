use std::collections::BTreeMap;

use heldenprogramm_domain::{KatalogId, Katalogversion, Quellenreferenz, Regelversion};
use schemars::JsonSchema;
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::{
    Kultureintrag, Kulturvariante, Merkmalseintrag, Professionseintrag, Rasseneintrag,
    Rassenvariante, Schemaversion, Sonderfertigkeitseintrag,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS, JsonSchema)]
#[serde(transparent)]
pub struct Regelpaketformatversion(#[schemars(range(min = 1, max = 1))] u16);

impl Regelpaketformatversion {
    pub const V1: Self = Self(1);

    pub const fn wert(self) -> u16 {
        self.0
    }
}

impl<'de> Deserialize<'de> for Regelpaketformatversion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match u16::deserialize(deserializer)? {
            1 => Ok(Self::V1),
            _ => Err(D::Error::custom("format_version muss 1 sein")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, TS, JsonSchema)]
#[serde(transparent)]
pub struct Regelpaketversion(#[schemars(regex(pattern = "^[a-z0-9][a-z0-9.-]*$"))] String);

impl Regelpaketversion {
    pub fn neu(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        if ist_ascii_versionstoken(&value) {
            Ok(Self(value))
        } else {
            Err("Paketversion muss ein nicht leeres ASCII-Token sein")
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Regelpaketversion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::neu(String::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

fn ist_ascii_versionstoken(value: &str) -> bool {
    !value.is_empty()
        && value.is_ascii()
        && value
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b".-".contains(&byte))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Pruefsummenalgorithmus {
    Sha256,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, TS, JsonSchema)]
#[serde(transparent)]
pub struct Sha256Pruefsumme(#[schemars(regex(pattern = "^[0-9a-f]{64}$"))] String);

impl Sha256Pruefsumme {
    pub fn neu(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        if value.len() == 64
            && value.is_ascii()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            Ok(Self(value))
        } else {
            Err("SHA-256-Prüfsumme muss aus 64 kleinen Hex-Zeichen bestehen")
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Sha256Pruefsumme {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::neu(String::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketpruefsumme {
    pub algorithmus: Pruefsummenalgorithmus,
    pub wert: Sha256Pruefsumme,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketeintragsanzahlen {
    pub rasse: u32,
    pub rassenvariante: u32,
    pub kultur: u32,
    pub kulturvariante: u32,
    pub profession: u32,
    pub professionsvariante: u32,
    pub merkmal: u32,
    pub sonderfertigkeit: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketmanifest {
    pub format_version: Regelpaketformatversion,
    pub regelversion: Regelversion,
    pub paket_version: Regelpaketversion,
    pub schema_version: Schemaversion,
    pub eintragsanzahlen: Regelpaketeintragsanzahlen,
    pub pruefsumme: Regelpaketpruefsumme,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketkataloge {
    pub rasse: BTreeMap<KatalogId, Rasseneintrag>,
    pub rassenvariante: BTreeMap<KatalogId, Rassenvariante>,
    pub kultur: BTreeMap<KatalogId, Kultureintrag>,
    pub kulturvariante: BTreeMap<KatalogId, Kulturvariante>,
    pub profession: BTreeMap<KatalogId, Professionseintrag>,
    pub professionsvariante: BTreeMap<KatalogId, Professionseintrag>,
    pub merkmal: BTreeMap<KatalogId, Merkmalseintrag>,
    pub sonderfertigkeit: BTreeMap<KatalogId, Sonderfertigkeitseintrag>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Katalogindexeintrag {
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub katalogversion: Katalogversion,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketreferenzindex {
    pub rasse: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub rassenvariante: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub kultur: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub kulturvariante: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub profession: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub professionsvariante: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub merkmal: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub sonderfertigkeit: BTreeMap<KatalogId, Katalogindexeintrag>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regelpaket {
    pub manifest: Regelpaketmanifest,
    pub kataloge: Regelpaketkataloge,
    pub referenzindex: Regelpaketreferenzindex,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn akzeptiert_nur_formatversion_eins() {
        assert_eq!(
            serde_json::from_value::<Regelpaketformatversion>(json!(1)).unwrap(),
            Regelpaketformatversion::V1
        );
        assert!(serde_json::from_value::<Regelpaketformatversion>(json!(2)).is_err());
    }

    #[test]
    fn validiert_paketversionen() {
        assert!(Regelpaketversion::neu("0.1.0-alpha.0").is_ok());
        assert!(Regelpaketversion::neu("").is_err());
        assert!(Regelpaketversion::neu("Version 1").is_err());
        assert!(serde_json::from_value::<Regelpaketversion>(json!("Änderung")).is_err());
    }

    #[test]
    fn validiert_sha256_pruefsummen() {
        let digest = "0123456789abcdef".repeat(4);
        assert_eq!(Sha256Pruefsumme::neu(&digest).unwrap().as_str(), digest);
        assert!(Sha256Pruefsumme::neu("abc").is_err());
        assert!(Sha256Pruefsumme::neu("A".repeat(64)).is_err());
    }

    #[test]
    fn deserialisiert_ein_geschlossenes_leeres_regelpaket() {
        let leere_kataloge = json!({
            "rasse": {},
            "rassenvariante": {},
            "kultur": {},
            "kulturvariante": {},
            "profession": {},
            "professionsvariante": {},
            "merkmal": {},
            "sonderfertigkeit": {}
        });
        let paket = json!({
            "manifest": {
                "format_version": 1,
                "regelversion": "dsa-4.1-wdh3",
                "paket_version": "0.1.0-alpha.0",
                "schema_version": 1,
                "eintragsanzahlen": {
                    "rasse": 0,
                    "rassenvariante": 0,
                    "kultur": 0,
                    "kulturvariante": 0,
                    "profession": 0,
                    "professionsvariante": 0,
                    "merkmal": 0,
                    "sonderfertigkeit": 0
                },
                "pruefsumme": {
                    "algorithmus": "sha256",
                    "wert": "0".repeat(64)
                }
            },
            "kataloge": leere_kataloge.clone(),
            "referenzindex": leere_kataloge
        });

        let parsed = serde_json::from_value::<Regelpaket>(paket.clone()).unwrap();
        assert_eq!(serde_json::to_value(parsed).unwrap(), paket);

        let mut ungeschlossen = paket;
        ungeschlossen["zusatz"] = json!(true);
        assert!(serde_json::from_value::<Regelpaket>(ungeschlossen).is_err());
    }
}
