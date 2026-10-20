use heldenprogramm_domain::{KatalogId, Quellenreferenz};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{spells::PflichtoptionSchema, RegelEigenschaft, RegeldatenKatalogreferenz};

/// Quellenbelegte Beschreibung; weder Formeln noch Kurzregeln werden ausgeführt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgiekurzregel {
    #[schemars(length(min = 1))]
    pub text: String,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Liturgieeinheit {
    Aktionen,
    Kampfrunden,
    Spielrunden,
    Sekunden,
    Minuten,
    Stunden,
    Tage,
    Wochen,
    Monate,
    Jahre,
    Schritt,
    Meilen,
    Kap,
    Ap,
    Punkte,
    Personen,
    Objekte,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Liturgiereichweitenkategorie {
    Selbst,
    Beruehrung,
    Sicht,
    Fern,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Liturgieregelwert {
    Fest {
        wert: f64,
        einheit: Liturgieeinheit,
        quelle: Quellenreferenz,
    },
    Intervall {
        minimum: f64,
        maximum: f64,
        einheit: Liturgieeinheit,
        quelle: Quellenreferenz,
    },
    Formel {
        #[schemars(length(min = 1))]
        ausdruck: String,
        einheit: Liturgieeinheit,
        regel: Liturgiekurzregel,
    },
    Kategorie {
        #[schemars(length(min = 1))]
        kategorien: Vec<Liturgiereichweitenkategorie>,
        regel: Liturgiekurzregel,
    },
    Speziell {
        regel: Liturgiekurzregel,
    },
    Augenblicklich {
        regel: Liturgiekurzregel,
    },
    Dauerhaft {
        regel: Liturgiekurzregel,
    },
    Bedingt {
        regel: Liturgiekurzregel,
    },
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Kultgruppe {
    Zwoelfgoetter,
    Universell,
    Hochschamanen,
    Hranga,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Liturgiekultziel {
    Weihe { referenz: RegeldatenKatalogreferenz },
    Gruppe { gruppe: Kultgruppe },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgiekultzuordnung {
    pub ziel: Liturgiekultziel,
    pub einschraenkungen: Vec<Liturgiekurzregel>,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Liturgiezugangsart {
    Allgemein,
    Speziell,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgiezugang {
    pub art: Liturgiezugangsart,
    pub kulte: Vec<Liturgiekultzuordnung>,
    pub regel: Liturgiekurzregel,
}

impl Liturgiezugang {
    /// Prüft ausschließlich den Kultzugang, nicht spätere Lernvoraussetzungen.
    /// Allgemeine Liturgien sind nicht auf ihre bekannte Herkunft beschränkt.
    pub fn erlaubt_fuer(&self, weihe: &Weiheeintrag) -> bool {
        self.art == Liturgiezugangsart::Allgemein
            || self.kulte.iter().any(|kult| match &kult.ziel {
                Liturgiekultziel::Weihe {
                    referenz: RegeldatenKatalogreferenz::Aufgeloest { id, .. },
                } => *id == weihe.id,
                Liturgiekultziel::Gruppe { gruppe } => {
                    *gruppe == Kultgruppe::Universell || weihe.gruppen.contains(gruppe)
                }
                Liturgiekultziel::Weihe { .. } => false,
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Liturgieart {
    Segnung,
    Liturgie,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Liturgiezielkategorie {
    G,
    P,
    Pp,
    Ppp,
    Pppp,
    Ppppp,
    Z,
    Zz,
    Zzz,
    Zzzz,
    Zzzzz,
    Speziell,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgieziel {
    #[schemars(length(min = 1))]
    pub kategorien: Vec<Liturgiezielkategorie>,
    pub regel: Liturgiekurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgieerwerb {
    pub ap_kosten: Liturgieregelwert,
    pub voraussetzungen: Vec<Liturgiekurzregel>,
    pub regel: Liturgiekurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgieprobe {
    pub eigenschaften: [RegelEigenschaft; 3],
    /// Enthält auch kultabhängige Ersatzproben, insbesondere für Hochschamanen.
    pub zuschlaege: Vec<Liturgiekurzregel>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgiekosten {
    pub gesamt: Liturgieregelwert,
    /// Permanenter Anteil an `gesamt`, keine zusätzlich zu zahlenden KaP.
    pub davon_permanent: Liturgieregelwert,
    pub regel: Liturgiekurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgieaufstufung {
    pub erlaubt: bool,
    pub regel: Liturgiekurzregel,
    pub ausnahmen: Vec<Liturgiekurzregel>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Liturgievariantenerwerbsart {
    Separat,
    Enthalten,
    Spontan,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Liturgievariantenfeld {
    Grad,
    Erwerb,
    Probe,
    Ritualdauer,
    Kosten,
    Ziel,
    Reichweite,
    Wirkungsdauer,
    Ritus,
    Wirkung,
    Aufstufung,
    Zugang,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgievariantenaenderung {
    pub feld: Liturgievariantenfeld,
    pub regel: Liturgiekurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgiegradbereich {
    pub minimum: u8,
    pub maximum: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgiekultname {
    #[schemars(length(min = 1))]
    pub name: String,
    #[schemars(length(min = 1))]
    pub kulte: Vec<Liturgiekultzuordnung>,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgievariante {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub aliasnamen: Vec<String>,
    pub kultnamen: Vec<Liturgiekultname>,
    /// Beide Gradfelder `null` übernehmen den Grundgrad.
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<u8>")]
    pub grad: Option<u8>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<Liturgiegradbereich>")]
    pub grad_bereich: Option<Liturgiegradbereich>,
    pub erwerbsart: Liturgievariantenerwerbsart,
    pub ap_kosten: Liturgieregelwert,
    pub voraussetzungen: Vec<Liturgiekurzregel>,
    pub kulte: Vec<Liturgiekultzuordnung>,
    pub erschwernis: Liturgieregelwert,
    pub kombination: Liturgiekurzregel,
    #[schemars(length(min = 1))]
    pub aenderungen: Vec<Liturgievariantenaenderung>,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgievariantenreferenz {
    pub liturgie: RegeldatenKatalogreferenz,
    pub variante: KatalogId,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgiequellenluecke {
    /// Relativer JSON-Zeiger auf das betroffene Feld, z. B. `kosten/gesamt`.
    #[schemars(length(min = 1))]
    pub feld: String,
    pub regel: Liturgiekurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Liturgieeintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub aliasnamen: Vec<String>,
    pub kultnamen: Vec<Liturgiekultname>,
    pub art: Liturgieart,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<u8>")]
    pub grad: Option<u8>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<Liturgiegradbereich>")]
    pub grad_bereich: Option<Liturgiegradbereich>,
    pub herkunft: Vec<Liturgiekultzuordnung>,
    pub zugang: Liturgiezugang,
    pub erwerb: Liturgieerwerb,
    pub probe: Liturgieprobe,
    pub ritualdauer: Liturgieregelwert,
    pub kosten: Liturgiekosten,
    pub ziel: Liturgieziel,
    pub reichweite: Liturgieregelwert,
    pub wirkungsdauer: Liturgieregelwert,
    pub ritus: Liturgiekurzregel,
    pub wirkung: Liturgiekurzregel,
    pub aufstufung: Liturgieaufstufung,
    pub varianten: Vec<Liturgievariante>,
    pub ergaenzende_regeln: Vec<Liturgiekurzregel>,
    pub referenzen: Vec<RegeldatenKatalogreferenz>,
    pub variantenreferenzen: Vec<Liturgievariantenreferenz>,
    pub offene_angaben: Vec<Liturgiequellenluecke>,
    pub quelle: Quellenreferenz,
    pub errata: Vec<Liturgiekurzregel>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Mirakelziel {
    Eigenschaft {
        eigenschaft: RegelEigenschaft,
    },
    Fertigkeit {
        referenz: RegeldatenKatalogreferenz,
    },
    Grundwert {
        id: KatalogId,
    },
    Gruppe {
        #[schemars(length(min = 1))]
        bezeichnung: String,
    },
    Auswahl {
        #[schemars(range(min = 1))]
        anzahl: u16,
        #[schemars(length(min = 1))]
        moeglichkeiten: Vec<Mirakelziel>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Mirakelzuordnung {
    pub ziel: Mirakelziel,
    pub regel: Liturgiekurzregel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Weiheeintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub aliasnamen: Vec<String>,
    pub gruppen: Vec<Kultgruppe>,
    /// Anwendungskenntnis; Hochschamanen dürfen eine belegte Ritualkenntnis nutzen.
    pub liturgiekenntnis: RegeldatenKatalogreferenz,
    pub mirakel_plus: Vec<Mirakelzuordnung>,
    pub mirakel_minus: Vec<Mirakelzuordnung>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "PflichtoptionSchema<RegeldatenKatalogreferenz>")]
    pub primaere_segnung: Option<RegeldatenKatalogreferenz>,
    pub ergaenzende_regeln: Vec<Liturgiekurzregel>,
    pub offene_angaben: Vec<Liturgiequellenluecke>,
    pub quelle: Quellenreferenz,
}
