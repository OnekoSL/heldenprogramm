use std::{fmt, str::FromStr};

use schemars::JsonSchema;
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Validierungsfehler(pub(crate) &'static str);

impl fmt::Display for Validierungsfehler {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for Validierungsfehler {}

fn ist_ascii_kebab_case(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && !value.ends_with('-')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !value.contains("--")
}

fn ist_ascii_versionstoken(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'.')
        })
}

macro_rules! string_newtype {
    ($name:ident, $validation:expr, $message:literal, $schema_attribute:meta) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, TS, JsonSchema)]
        #[serde(transparent)]
        pub struct $name(#[$schema_attribute] String);

        impl $name {
            pub fn neu(value: impl Into<String>) -> Result<Self, Validierungsfehler> {
                let value = value.into();
                if ($validation)(&value) {
                    Ok(Self(value))
                } else {
                    Err(Validierungsfehler($message))
                }
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = Validierungsfehler;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::neu(value)
            }
        }

        impl FromStr for $name {
            type Err = Validierungsfehler;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::neu(value)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let value = String::deserialize(deserializer)?;
                Self::neu(value).map_err(D::Error::custom)
            }
        }
    };
}

string_newtype!(
    RegelId,
    ist_ascii_kebab_case,
    "Regel-ID muss ASCII-kebab-case sein",
    schemars(regex(pattern = "^[a-z0-9]+(?:-[a-z0-9]+)*$"))
);
string_newtype!(
    KatalogId,
    ist_ascii_kebab_case,
    "Katalog-ID muss ASCII-kebab-case sein",
    schemars(regex(pattern = "^[a-z0-9]+(?:-[a-z0-9]+)*$"))
);
string_newtype!(
    Regelversion,
    ist_ascii_versionstoken,
    "Regelversion muss ein nicht leeres ASCII-Token sein",
    schemars(regex(pattern = "^[a-z0-9][a-z0-9.-]*$"))
);
string_newtype!(
    Katalogversion,
    ist_ascii_versionstoken,
    "Katalogversion muss ein nicht leeres ASCII-Token sein",
    schemars(regex(pattern = "^[a-z0-9][a-z0-9.-]*$"))
);
string_newtype!(
    BuchungsId,
    |value: &str| !value.trim().is_empty(),
    "Buchungs-ID darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    InstanzId,
    |value: &str| !value.trim().is_empty(),
    "Instanz-ID darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    EntscheidungsId,
    |value: &str| !value.trim().is_empty(),
    "Entscheidungs-ID darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    RegelprofilId,
    |value: &str| !value.trim().is_empty(),
    "Regelprofil-ID darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    QuellenId,
    |value: &str| !value.trim().is_empty(),
    "Quellen-ID darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    UrsprungId,
    |value: &str| !value.trim().is_empty(),
    "Ursprungs-ID darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    Formeltext,
    |value: &str| !value.trim().is_empty(),
    "Formeltext darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    Rabattbeleg,
    |value: &str| !value.trim().is_empty(),
    "Rabattbeleg darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    Bereichsbeleg,
    |value: &str| !value.trim().is_empty(),
    "Bereichsbeleg darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    Pruefcode,
    |value: &str| !value.trim().is_empty(),
    "Prüfcode darf nicht leer sein",
    schemars(length(min = 1))
);
string_newtype!(
    Pruefpfad,
    |value: &str| value.is_empty() || value.starts_with('/'),
    "Prüfpfad muss ein JSON-Pointer sein",
    schemars(regex(pattern = "^(?:$|/).*$"))
);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct HeldenId(Uuid);

impl HeldenId {
    pub fn neu() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl Default for HeldenId {
    fn default() -> Self {
        Self::neu()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, TS, JsonSchema)]
#[serde(transparent)]
pub struct Zeitstempel(String);

impl Zeitstempel {
    pub fn neu(value: impl Into<String>) -> Result<Self, Validierungsfehler> {
        let value = value.into();
        jiff::Timestamp::from_str(&value)
            .map_err(|_| Validierungsfehler("Zeitstempel muss RFC-3339 entsprechen"))?;
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Zeitstempel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::neu(value).map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, TS, JsonSchema)]
#[serde(transparent)]
pub struct Fachzahl(f64);

impl Fachzahl {
    pub fn neu(value: f64) -> Result<Self, Validierungsfehler> {
        if value.is_finite() {
            Ok(Self(value))
        } else {
            Err(Validierungsfehler("Fachzahl muss endlich sein"))
        }
    }

    pub fn wert(self) -> f64 {
        self.0
    }
}

impl TryFrom<f64> for Fachzahl {
    type Error = Validierungsfehler;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::neu(value)
    }
}

impl<'de> Deserialize<'de> for Fachzahl {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = f64::deserialize(deserializer)?;
        Self::neu(value).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validiert_identifikatoren() {
        assert!(RegelId::neu("eigenschaften-minimum").is_ok());
        assert!(KatalogId::neu("mittellaender").is_ok());
        assert!(RegelId::neu("Ungültig").is_err());
        assert!(KatalogId::neu("doppelt--getrennt").is_err());
    }

    #[test]
    fn erzeugt_uuid_v7() {
        let erste = HeldenId::neu();
        let zweite = HeldenId::neu();

        assert_eq!(erste.as_uuid().get_version_num(), 7);
        assert_eq!(zweite.as_uuid().get_version_num(), 7);
        assert_ne!(erste, zweite);
    }

    #[test]
    fn validiert_zeitstempel_und_fachzahlen() {
        assert!(Zeitstempel::neu("2026-08-24T20:00:00Z").is_ok());
        assert!(Zeitstempel::neu("24.08.2026").is_err());
        assert!(Fachzahl::neu(0.5).is_ok());
        assert!(Fachzahl::neu(f64::NAN).is_err());
        assert!(Fachzahl::neu(f64::INFINITY).is_err());
        assert!(serde_json::from_str::<Fachzahl>("1e999").is_err());
    }
}
