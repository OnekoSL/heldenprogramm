use heldenprogramm_domain::{KatalogId, Quellenreferenz};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    spells::PflichtoptionSchema, Bedingung, RegelEigenschaft, RegeldatenKatalogreferenz,
    Zaubermerkmal,
};

/// Beschreibende, quellenbelegte Regel. Enthaltene Formeln werden nicht ausgeführt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualkurzregel {
    #[schemars(length(min = 1))]
    pub text: String,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualeinheit {
    Aktionen,
    Kampfrunden,
    Spielrunden,
    Zeiteinheiten,
    Sekunden,
    Minuten,
    Stunden,
    Tage,
    Wochen,
    Monate,
    Jahre,
    Schritt,
    Meilen,
    Asp,
    Lep,
    Aup,
    Ap,
    Punkte,
    Personen,
    Objekte,
    Volumenpunkte,
    Rituale,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Ritualregelwert {
    Fest {
        wert: f64,
        einheit: Ritualeinheit,
        quelle: Quellenreferenz,
    },
    Intervall {
        minimum: f64,
        maximum: f64,
        einheit: Ritualeinheit,
        quelle: Quellenreferenz,
    },
    Formel {
        #[schemars(length(min = 1))]
        ausdruck: String,
        einheit: Ritualeinheit,
        regel: Ritualkurzregel,
    },
    Speziell {
        regel: Ritualkurzregel,
    },
    Augenblicklich {
        regel: Ritualkurzregel,
    },
    Dauerhaft {
        regel: Ritualkurzregel,
    },
    Bedingt {
        regel: Ritualkurzregel,
    },
    Aufrechterhalten {
        regel: Ritualkurzregel,
    },
    NichtAnwendbar {
        regel: Ritualkurzregel,
    },
    GemeinsameRegel {
        regel_id: KatalogId,
        regel: Ritualkurzregel,
    },
    Ungeklaert {
        regel: Ritualkurzregel,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Ritualkenntnisprobe {
    Fest {
        eigenschaften: [RegelEigenschaft; 3],
    },
    Ritualabhaengig {
        regel: Ritualkurzregel,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Ritualprobe {
    Eigenschaft {
        eigenschaft: RegelEigenschaft,
        modifikator: Ritualregelwert,
        regel: Ritualkurzregel,
    },
    Fertigkeit {
        #[schemars(length(min = 1))]
        fertigkeiten: Vec<RegeldatenKatalogreferenz>,
        eigenschaften: [RegelEigenschaft; 3],
        modifikator: Ritualregelwert,
        regel: Ritualkurzregel,
    },
    Kombiniert {
        #[schemars(length(min = 2))]
        proben: Vec<Ritualprobe>,
        regel: Ritualkurzregel,
    },
    Alternativ {
        #[schemars(length(min = 2))]
        proben: Vec<Ritualprobe>,
        regel: Ritualkurzregel,
    },
    Speziell {
        regel: Ritualkurzregel,
    },
    NichtAnwendbar {
        regel: Ritualkurzregel,
    },
    GemeinsameRegel {
        regel_id: KatalogId,
        regel: Ritualkurzregel,
    },
    Ungeklaert {
        regel: Ritualkurzregel,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualart {
    Objekt,
    Hexenfluch,
    Vertrautenzauber,
    Elfenlied,
    MagischerTanz,
    Schamanenritual,
    Arkanoglyphe,
    Zusatzzeichen,
    Bannkreis,
    Schutzkreis,
    Rune,
    Sonstiges,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualzugangsart {
    Allgemein,
    Traditionsgebunden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualausfuehrender {
    Zaubernder,
    Vertrautentier,
    Gruppe,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualzugang {
    pub art: Ritualzugangsart,
    pub traditionen: Vec<RegeldatenKatalogreferenz>,
    pub repraesentationen: Vec<RegeldatenKatalogreferenz>,
    pub ritualkenntnisse: Vec<RegeldatenKatalogreferenz>,
    pub ausfuehrender: Ritualausfuehrender,
    pub regel: Ritualkurzregel,
}

impl Ritualzugang {
    /// Prüft lediglich den Traditionszugang, nicht die Voraussetzungen späteren Lernens.
    pub fn erlaubt_fuer(&self, tradition: &KatalogId) -> bool {
        self.art == Ritualzugangsart::Allgemein || self.traditionen.iter().any(|referenz| {
            matches!(referenz, RegeldatenKatalogreferenz::Aufgeloest { id, .. } if id == tradition)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualerwerb {
    pub ap_kosten: Ritualregelwert,
    pub voraussetzungen: Vec<Ritualvoraussetzung>,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualphasenart {
    Erlernen,
    Erschaffen,
    Binden,
    Anwenden,
    Aktivieren,
    Reaktivieren,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualressource {
    Asp,
    Lep,
    Aup,
    Ap,
    Sonstige,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualkosten {
    pub ressource: Ritualressource,
    pub gesamt: Ritualregelwert,
    #[schemars(description = "Bereits in `gesamt` enthalten; wird nicht zusätzlich erhoben.")]
    pub davon_permanent: Ritualregelwert,
    pub wiederkehrend: bool,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualphase {
    pub id: KatalogId,
    pub art: Ritualphasenart,
    pub probe: Ritualprobe,
    pub dauer: Ritualregelwert,
    pub kosten: Vec<Ritualkosten>,
    pub ritus: Ritualkurzregel,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualobjekt {
    pub gegenstaende: Vec<RegeldatenKatalogreferenz>,
    pub kapazitaet: Ritualregelwert,
    pub belegung: Ritualregelwert,
    pub vorausgehende_rituale: Vec<RegeldatenKatalogreferenz>,
    pub ausschluesse: Vec<RegeldatenKatalogreferenz>,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualzeichen {
    pub komplexitaet: Ritualregelwert,
    pub herstellung: Ritualkurzregel,
    pub zusatzzeichen: Vec<RegeldatenKatalogreferenz>,
    pub kombination: Ritualkurzregel,
    pub reaktivierung: Ritualkurzregel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualvariantenerwerbsart {
    Separat,
    Enthalten,
    Spontan,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Ritualvariantenfeld {
    Grad,
    Aufstufung,
    Erwerb,
    Probe,
    Dauer,
    Kosten,
    Ziel,
    Reichweite,
    Wirkungsdauer,
    Ritus,
    Wirkung,
    Zugang,
    Objekt,
    Zeichen,
    Merkmale,
    Phasen,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualvariantenaenderung {
    pub feld: Ritualvariantenfeld,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualvariante {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub aliasnamen: Vec<String>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<u8>")]
    pub grad: Option<u8>,
    pub erwerbsart: Ritualvariantenerwerbsart,
    pub ap_kosten: Ritualregelwert,
    pub voraussetzungen: Vec<Ritualvoraussetzung>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<Ritualzugang>")]
    pub zugang: Option<Ritualzugang>,
    pub erschwernis: Ritualregelwert,
    pub kombination: Ritualkurzregel,
    #[schemars(length(min = 1))]
    pub aenderungen: Vec<Ritualvariantenaenderung>,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualvariantenreferenz {
    pub ritual: RegeldatenKatalogreferenz,
    pub variante: KatalogId,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualquellenluecke {
    #[schemars(length(min = 1))]
    pub feld: String,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualeintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub aliasnamen: Vec<String>,
    pub art: Ritualart,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<u8>")]
    pub grad: Option<u8>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<Ritualaufstufung>")]
    pub aufstufung: Option<Ritualaufstufung>,
    pub zugang: Ritualzugang,
    pub verbreitung: Vec<Ritualverbreitung>,
    pub erwerb: Ritualerwerb,
    #[schemars(length(min = 1))]
    pub phasen: Vec<Ritualphase>,
    pub ziel: Ritualkurzregel,
    pub reichweite: Ritualregelwert,
    pub wirkungsdauer: Ritualregelwert,
    pub wirkung: Ritualkurzregel,
    pub merkmale: Vec<Zaubermerkmal>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<Ritualobjekt>")]
    pub objekt: Option<Ritualobjekt>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<Ritualzeichen>")]
    pub zeichen: Option<Ritualzeichen>,
    pub varianten: Vec<Ritualvariante>,
    pub referenzen: Vec<RegeldatenKatalogreferenz>,
    pub variantenreferenzen: Vec<Ritualvariantenreferenz>,
    pub ergaenzende_regeln: Vec<Ritualkurzregel>,
    pub offene_angaben: Vec<Ritualquellenluecke>,
    pub quelle: Quellenreferenz,
    pub errata: Vec<Ritualkurzregel>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualverbreitung {
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<RegeldatenKatalogreferenz>")]
    pub tradition: Option<RegeldatenKatalogreferenz>,
    pub grad: Ritualregelwert,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualvoraussetzung {
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<Bedingung>")]
    pub bedingung: Option<Bedingung>,
    pub regel: Ritualkurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ritualaufstufung {
    pub erlaubt: bool,
    pub regel: Ritualkurzregel,
    pub ausnahmen: Vec<Ritualkurzregel>,
}
