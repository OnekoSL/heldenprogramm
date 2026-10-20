use heldenprogramm_domain::{KatalogId, Quellenreferenz};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::RegeldatenKatalogreferenz;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Zauberprobeneigenschaft {
    Mu,
    Kl,
    In,
    Ch,
    Ff,
    Ge,
    Ko,
    Kk,
    GesteigerteEigenschaft,
}
/// Quellenbelegte Kurzregel; Beschreibungen und Formeln werden nicht ausgeführt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zauberkurzregel {
    #[schemars(length(min = 1))]
    pub text: String,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Zauberregelwert {
    Fest {
        wert: f64,
        einheit: Zaubereinheit,
        hinweis: Option<String>,
        quelle: Quellenreferenz,
    },
    Formel {
        #[schemars(length(min = 1))]
        formel: String,
        einheit: Zaubereinheit,
        hinweis: Option<String>,
        quelle: Quellenreferenz,
    },
    Speziell {
        regel: Zauberkurzregel,
    },
    Dauerhaft {
        regel: Zauberkurzregel,
    },
    Aufrechterhalten {
        regel: Zauberkurzregel,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Zaubereinheit {
    Anzahl,
    Aktion,
    Kampfrunde,
    Spielrunde,
    Sekunde,
    Minute,
    Stunde,
    Tag,
    Woche,
    Monat,
    Jahr,
    Spann,
    Schritt,
    Meile,
    Asp,
    PermanenteAsp,
    ZfpStern,
    Ohne,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Zaubermagieresistenz {
    Keine,
    Einfach,
    Doppelt,
    Speziell { regel: Zauberkurzregel },
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Zaubermerkmalart {
    Antimagie,
    Beschwoerung,
    Daemonisch,
    Einfluss,
    Elementar,
    Eigenschaften,
    Form,
    Geister,
    Hellsicht,
    Herbeirufung,
    Heilung,
    Herrschaft,
    Illusion,
    Kraft,
    Limbus,
    Metamagie,
    Objekt,
    Schaden,
    Telekinese,
    Temporal,
    Umwelt,
    Verstaendigung,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zaubermerkmal {
    pub merkmal: Zaubermerkmalart,
    pub aspekt: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zaubermerkmalsvariante {
    #[schemars(length(min = 1))]
    pub repraesentationen: Vec<RegeldatenKatalogreferenz>,
    #[schemars(length(min = 1))]
    pub merkmale: Vec<Zaubermerkmal>,
    pub regel: Zauberkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zauberverbreitung {
    pub tradition: RegeldatenKatalogreferenz,
    pub repraesentation: RegeldatenKatalogreferenz,
    #[schemars(range(max = 7))]
    pub grad: u8,
    pub einschraenkungen: Vec<Zauberkurzregel>,
    pub quelle: Quellenreferenz,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Zauberzielart {
    Einzelperson,
    Einzelwesen,
    Einzelobjekt,
    MehrerePersonen,
    MehrereWesen,
    MehrereObjekte,
    Zone,
    EinzelnerZauber,
    Selbst,
    Sonstige,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zauberzielobjekte {
    #[schemars(length(min = 1))]
    pub arten: Vec<Zauberzielart>,
    pub regel: Zauberkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpontaneZaubermodifikation {
    pub id: KatalogId,
    pub regel: Zauberkurzregel,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Zaubervariantenfeld {
    Probe,
    Zaubertechnik,
    Merkmale,
    Zauberdauer,
    Kosten,
    Zielobjekte,
    Reichweite,
    Wirkungsdauer,
    Wirkung,
    SpontaneModifikationen,
    Reversalis,
    Antimagie,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zaubervariantenaenderung {
    pub feld: Zaubervariantenfeld,
    pub regel: Zauberkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zaubervariante {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<u8>")]
    pub minimum_zfw: Option<u8>,
    pub repraesentationen: Vec<RegeldatenKatalogreferenz>,
    pub voraussetzungen: Vec<Zauberkurzregel>,
    pub erschwernis: Zauberregelwert,
    pub kombination: Zauberkurzregel,
    #[schemars(length(min = 1))]
    pub aenderungen: Vec<Zaubervariantenaenderung>,
    pub quelle: Quellenreferenz,
}

// Schemars must require the property while retaining Option's nullable value.
// Its `required` annotation alone instead removes null from the value schema.
pub(crate) struct PflichtoptionSchema<T>(std::marker::PhantomData<T>);

impl<T: JsonSchema> JsonSchema for PflichtoptionSchema<T> {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        format!("Pflichtoption{}", T::schema_name()).into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        <Option<T>>::json_schema(generator)
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Zauberangabefeld {
    Eigenschaftsprobe,
    Komplexitaet,
    Magieresistenz,
    Zaubertechnik,
    Merkmale,
    Zauberdauer,
    Kosten,
    Zielobjekte,
    Reichweite,
    Wirkungsdauer,
    Wirkung,
    SpontaneModifikationen,
    Reversalis,
    Antimagie,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Zauberquellenluecke {
    pub feld: Zauberangabefeld,
    pub regel: Zauberkurzregel,
}
