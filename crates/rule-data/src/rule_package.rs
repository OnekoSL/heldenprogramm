use std::collections::BTreeMap;

use heldenprogramm_domain::{KatalogId, Katalogversion, Quellenreferenz, Regelversion};
use schemars::JsonSchema;
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::{
    Altersgrundgruppeneintrag, Ausruestungseintrag, Fertigkeitseintrag, Kultureintrag,
    Kulturvariante, Liturgieeintrag, Merkmalseintrag, Professionseintrag, Rasseneintrag,
    Rassenvariante, Repraesentationseintrag, Ritualeintrag, Schemaversion,
    Sonderfertigkeitseintrag, Tierausbildungseintrag, Tiereintrag, Tierfaehigkeitseintrag,
    Tierregeleintrag, Traditionseintrag, Vertrautenprofileintrag, Weiheeintrag, Zaubereintrag,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS, JsonSchema)]
#[serde(transparent)]
pub struct Regelpaketformatversion(#[schemars(range(min = 2, max = 2))] u16);

impl Regelpaketformatversion {
    pub const V2: Self = Self(2);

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
            2 => Ok(Self::V2),
            _ => Err(D::Error::custom("format_version muss 2 sein")),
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
    pub altersgrundgruppe: u32,
    pub ausruestung: u32,
    pub fertigkeit: u32,
    pub liturgie: u32,
    pub rasse: u32,
    pub rassenvariante: u32,
    pub kultur: u32,
    pub kulturvariante: u32,
    pub profession: u32,
    pub professionsvariante: u32,
    pub merkmal: u32,
    pub repraesentation: u32,
    pub ritual: u32,
    pub sonderfertigkeit: u32,
    pub tradition: u32,
    pub weihe: u32,
    pub zauber: u32,
    pub tier: u32,
    pub tierausbildung: u32,
    pub tierfaehigkeit: u32,
    pub vertrautenprofil: u32,
    pub tierregel: u32,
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
    pub altersgrundgruppe: BTreeMap<KatalogId, Altersgrundgruppeneintrag>,
    pub ausruestung: BTreeMap<KatalogId, Ausruestungseintrag>,
    pub fertigkeit: BTreeMap<KatalogId, Fertigkeitseintrag>,
    pub liturgie: BTreeMap<KatalogId, Liturgieeintrag>,
    pub rasse: BTreeMap<KatalogId, Rasseneintrag>,
    pub rassenvariante: BTreeMap<KatalogId, Rassenvariante>,
    pub kultur: BTreeMap<KatalogId, Kultureintrag>,
    pub kulturvariante: BTreeMap<KatalogId, Kulturvariante>,
    pub profession: BTreeMap<KatalogId, Professionseintrag>,
    pub professionsvariante: BTreeMap<KatalogId, Professionseintrag>,
    pub merkmal: BTreeMap<KatalogId, Merkmalseintrag>,
    pub repraesentation: BTreeMap<KatalogId, Repraesentationseintrag>,
    pub ritual: BTreeMap<KatalogId, Ritualeintrag>,
    pub sonderfertigkeit: BTreeMap<KatalogId, Sonderfertigkeitseintrag>,
    pub tradition: BTreeMap<KatalogId, Traditionseintrag>,
    pub weihe: BTreeMap<KatalogId, Weiheeintrag>,
    pub zauber: BTreeMap<KatalogId, Zaubereintrag>,
    pub tier: BTreeMap<KatalogId, Tiereintrag>,
    pub tierausbildung: BTreeMap<KatalogId, Tierausbildungseintrag>,
    pub tierfaehigkeit: BTreeMap<KatalogId, Tierfaehigkeitseintrag>,
    pub vertrautenprofil: BTreeMap<KatalogId, Vertrautenprofileintrag>,
    pub tierregel: BTreeMap<KatalogId, Tierregeleintrag>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Katalogindexeintrag {
    /// Schemaversion des validierten Quelldokuments, unabhängig vom Paketcontainer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ursprungs_schema_version: Option<Schemaversion>,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub katalogversion: Katalogversion,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketreferenzindex {
    pub altersgrundgruppe: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub ausruestung: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub fertigkeit: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub liturgie: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub rasse: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub rassenvariante: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub kultur: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub kulturvariante: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub profession: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub professionsvariante: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub merkmal: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub repraesentation: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub ritual: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub sonderfertigkeit: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub tradition: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub weihe: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub zauber: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub tier: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub tierausbildung: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub tierfaehigkeit: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub vertrautenprofil: BTreeMap<KatalogId, Katalogindexeintrag>,
    pub tierregel: BTreeMap<KatalogId, Katalogindexeintrag>,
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
    fn akzeptiert_nur_formatversion_zwei() {
        assert_eq!(
            serde_json::from_value::<Regelpaketformatversion>(json!(2)).unwrap(),
            Regelpaketformatversion::V2
        );
        assert!(serde_json::from_value::<Regelpaketformatversion>(json!(1)).is_err());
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
            "tier": {},
            "tierausbildung": {},
            "tierfaehigkeit": {},
            "vertrautenprofil": {},
            "tierregel": {},
            "altersgrundgruppe": {},
            "ausruestung": {},
            "fertigkeit": {},
            "liturgie": {},
            "rasse": {},
            "rassenvariante": {},
            "kultur": {},
            "kulturvariante": {},
            "profession": {},
            "professionsvariante": {},
            "repraesentation": {},
            "ritual": {},
            "merkmal": {},
            "sonderfertigkeit": {},
            "tradition": {},
            "weihe": {},
            "zauber": {}
        });
        let paket = json!({
            "manifest": {
                "format_version": 2,
                "regelversion": "dsa-4.1-wdh3",
                "paket_version": "0.2.0-alpha.0",
                "schema_version": 7,
                "eintragsanzahlen": {
                    "tier": 0,
                    "tierausbildung": 0,
                    "tierfaehigkeit": 0,
                    "vertrautenprofil": 0,
                    "tierregel": 0,
                    "altersgrundgruppe": 0,
                    "ausruestung": 0,
                    "fertigkeit": 0,
                    "liturgie": 0,
                    "rasse": 0,
                    "rassenvariante": 0,
                    "kultur": 0,
                    "kulturvariante": 0,
                    "profession": 0,
                    "professionsvariante": 0,
                    "repraesentation": 0,
                    "ritual": 0,
                    "merkmal": 0,
                    "sonderfertigkeit": 0,
                    "tradition": 0,
                    "weihe": 0,
                    "zauber": 0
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
