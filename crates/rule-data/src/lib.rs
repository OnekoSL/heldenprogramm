use std::collections::{BTreeMap, BTreeSet};

pub use heldenprogramm_domain::Geschlecht;
use heldenprogramm_domain::{
    AusstehenderReferenzgrund, Fertigkeitsart, KatalogId, Katalogart, Quellenreferenz, RegelId,
    Steigerungsspalte, WeitereProfessionsgrund, Zauberkomplexitaet,
};
use schemars::JsonSchema;
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};
use ts_rs::TS;

mod animal_validation;
mod animals;
mod besonderer_besitz;
mod grundausruestung;
mod liturgies;
mod liturgy_validation;
mod package_verification;
mod paket_sonderfertigkeiten;
mod punktmerkmale;
mod regionale_sprachschriftwahl;
mod ritual_validation;
mod rituals;
mod rule_package;
pub mod schema_export;
#[cfg(test)]
mod sf_wirkungen_tests;
mod spell_validation;
mod spells;
mod sprachbegabung;
mod sprachschriftwahl;
mod talentbegabung;
mod talentumverteilung;
mod validation;
mod viertelzauberer;
mod weihevergabe;

pub use animals::*;
pub use besonderer_besitz::{
    besitzgegenstand, besitzvorteil, besitzwahl_id, besitzwahl_ursprung, BESITZSTUFE_MAXIMUM,
    BESITZVORTEIL_ID,
};
pub use liturgies::*;
pub use package_verification::*;
pub use paket_sonderfertigkeiten::{
    paketsonderfertigkeitsurspruenge, paketsonderfertigkeitsvorgaenger,
    Paketsonderfertigkeitsursprung,
};
pub use punktmerkmale::{merkmalsvergabe_gueltig, punktmerkmal_gueltig};
pub use regionale_sprachschriftwahl::{
    regionale_sprachschriftwahl_gueltig, regionaler_sprachschriftzusatz_basis,
};
pub use rituals::*;
pub use rule_package::*;
pub use spells::*;
pub use sprachbegabung::{merkmalshinweis_ursprung, sprachbegabung, SPRACHBEGABUNG_ID};
pub use sprachschriftwahl::sprachschriftwahl_gueltig;
pub use talentbegabung::talentbegabung_ziel;
pub use talentumverteilung::talentumverteilung_gueltig;
pub use validation::*;
pub use viertelzauberer::viertelzauberer_modifikation;
pub use weihevergabe::weihevergabe;

macro_rules! datenstruktur {
    ($(#[$meta:meta])* $vis:vis struct $name:ident { $($fields:tt)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
        #[serde(deny_unknown_fields)]
        $vis struct $name { $($fields)* }
    };
}

macro_rules! aufzaehlung {
    ($(#[$meta:meta])* $vis:vis enum $name:ident { $($variants:tt)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema)]
        #[serde(rename_all = "kebab-case")]
        $vis enum $name { $($variants)* }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS, JsonSchema)]
#[serde(transparent)]
pub struct Schemaversion(#[schemars(range(min = 7, max = 32))] u16);

impl Schemaversion {
    pub const V7: Self = Self(7);
    pub const V8: Self = Self(8);
    pub const V9: Self = Self(9);
    pub const V10: Self = Self(10);
    pub const V11: Self = Self(11);
    pub const V12: Self = Self(12);
    pub const V13: Self = Self(13);
    pub const V14: Self = Self(14);
    pub const V15: Self = Self(15);
    pub const V16: Self = Self(16);
    pub const V17: Self = Self(17);
    pub const V18: Self = Self(18);
    pub const V19: Self = Self(19);
    pub const V20: Self = Self(20);
    pub const V21: Self = Self(21);
    pub const V22: Self = Self(22);
    pub const V23: Self = Self(23);
    pub const V24: Self = Self(24);
    pub const V25: Self = Self(25);
    pub const V26: Self = Self(26);
    pub const V27: Self = Self(27);
    pub const V28: Self = Self(28);
    pub const V29: Self = Self(29);
    pub const V30: Self = Self(30);
    pub const V31: Self = Self(31);
    pub const V32: Self = Self(32);

    pub const fn wert(self) -> u16 {
        self.0
    }
}

impl<'de> Deserialize<'de> for Schemaversion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match u16::deserialize(deserializer)? {
            7 => Ok(Self::V7),
            8 => Ok(Self::V8),
            9 => Ok(Self::V9),
            10 => Ok(Self::V10),
            11 => Ok(Self::V11),
            12 => Ok(Self::V12),
            13 => Ok(Self::V13),
            14 => Ok(Self::V14),
            15 => Ok(Self::V15),
            16 => Ok(Self::V16),
            17 => Ok(Self::V17),
            18 => Ok(Self::V18),
            19 => Ok(Self::V19),
            20 => Ok(Self::V20),
            21 => Ok(Self::V21),
            22 => Ok(Self::V22),
            23 => Ok(Self::V23),
            24 => Ok(Self::V24),
            25 => Ok(Self::V25),
            26 => Ok(Self::V26),
            27 => Ok(Self::V27),
            28 => Ok(Self::V28),
            29 => Ok(Self::V29),
            30 => Ok(Self::V30),
            31 => Ok(Self::V31),
            32 => Ok(Self::V32),
            _ => Err(D::Error::custom("schema_version muss 7 bis 32 sein")),
        }
    }
}

aufzaehlung! { pub enum AusstehenderRegelgrund {
    RegelNichtFormalisiert,
    ExterneQuelleNichtVerfuegbar,
    QuelltextMehrdeutig,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum RegeldatenKatalogreferenz {
    Aufgeloest {
        katalogart: Katalogart,
        id: KatalogId,
    },
    Ausstehend {
        katalogart: Katalogart,
        erwartete_id: Option<KatalogId>,
        #[schemars(length(min = 1))]
        anzeig_name: String,
        grund: AusstehenderReferenzgrund,
        detail: Option<String>,
        quelle: Option<Quellenreferenz>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Regelreferenz {
    Aufgeloest {
        id: RegelId,
    },
    Ausstehend {
        erwartete_id: Option<RegelId>,
        grund: AusstehenderRegelgrund,
        #[schemars(length(min = 1))]
        detail: String,
        quelle: Option<Quellenreferenz>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(
    tag = "referenzart",
    content = "referenz",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
pub enum Referenzdokument {
    Katalog(RegeldatenKatalogreferenz),
    Regel(Regelreferenz),
}

aufzaehlung! { pub enum OffenerGrund {
    NichtFormalisiert,
    QuelltextMehrdeutig,
    KatalogFehlt,
} }

aufzaehlung! { pub enum RegelEigenschaft { Mu, Kl, In, Ch, Ff, Ge, Ko, Kk } }
aufzaehlung! { pub enum Magiestatus { Vollzauberer, Halbzauberer, Viertelzauberer } }
aufzaehlung! { pub enum Rundungsart { Mathematisch, Aufwaerts, Abwaerts } }
aufzaehlung! { pub enum Vergleichsoperator {
    Gleich, Ungleich, Mindestens, Hoechstens, Groesser, Kleiner, Enthaelt, EnthaeltNicht,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "typ", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Wertausdruck {
    Ganzzahl {
        wert: i32,
    },
    Dezimalzahl {
        wert: f64,
    },
    Wahrheitswert {
        wert: bool,
    },
    Text {
        #[schemars(length(min = 1))]
        wert: String,
    },
    Eigenschaft {
        eigenschaft: RegelEigenschaft,
    },
    Sozialstatus,
    IniBasis,
    Wenn {
        bedingung: Box<Bedingung>,
        dann: Box<Wertausdruck>,
        sonst: Box<Wertausdruck>,
    },
    Geschlecht,
    Magiestatus,
    Merkmalswert {
        merkmal: RegeldatenKatalogreferenz,
    },
    Fertigkeitswert {
        fertigkeit: RegeldatenKatalogreferenz,
    },
    Summe {
        werte: Vec<Wertausdruck>,
    },
    Differenz {
        links: Box<Wertausdruck>,
        rechts: Box<Wertausdruck>,
    },
    Produkt {
        werte: Vec<Wertausdruck>,
    },
    Quotient {
        zaehler: Box<Wertausdruck>,
        nenner: Box<Wertausdruck>,
    },
    Minimum {
        werte: Vec<Wertausdruck>,
    },
    Maximum {
        werte: Vec<Wertausdruck>,
    },
    Rundung {
        art: Rundungsart,
        wert: Box<Wertausdruck>,
    },
    Ausstehend {
        grund: OffenerGrund,
        #[schemars(length(min = 1))]
        detail: String,
        quelle: Quellenreferenz,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "typ", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Bedingung {
    Alle {
        bedingungen: Vec<Bedingung>,
    },
    MindestensEine {
        bedingungen: Vec<Bedingung>,
    },
    Nicht {
        bedingung: Box<Bedingung>,
    },
    Vergleich {
        links: Wertausdruck,
        operator: Vergleichsoperator,
        rechts: Wertausdruck,
    },
    Katalogauswahl {
        referenz: RegeldatenKatalogreferenz,
        gewaehlt: bool,
    },
    Sonderfertigkeitsbesitz {
        referenz: RegeldatenKatalogreferenz,
        nur_paketherkunft: bool,
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        herkuenfte: BTreeSet<Sonderfertigkeitsquelle>,
    },
    Merkmalsbesitz {
        referenz: RegeldatenKatalogreferenz,
        nur_paketherkunft: bool,
    },
    Merkmalsparameter {
        merkmal: KatalogId,
        wert: String,
        gewaehlt: bool,
    },
    Ausstehend {
        grund: OffenerGrund,
        #[schemars(length(min = 1))]
        detail: String,
        quelle: Quellenreferenz,
    },
}

aufzaehlung! { pub enum Wertzielart {
    Eigenschaft, Grundwert, SozialstatusMinimum, SozialstatusMaximum, Talentwert,
    Sprachwert, Asp, Kap,
} }
datenstruktur! { pub struct Wertziel {
    pub art: Wertzielart,
    pub id: Option<KatalogId>,
    pub eigenschaft: Option<RegelEigenschaft>,
} }
aufzaehlung! { pub enum Sammlungsziel {
    Vorteile, Nachteile, EmpfohleneMerkmale, UngeeigneteMerkmale, Sonderfertigkeiten,
    VerbilligteSonderfertigkeiten, Ausruestung, BesondererBesitz,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "operation", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Paketoperation {
    Grundausruestung {
        definition: Grundausruestung,
    },
    BesondererBesitzErsetzen {
        optionen: Vec<RegeldatenKatalogreferenz>,
        quelle: Quellenreferenz,
    },
    SprachSchriftwahl {
        definition: SprachSchriftwahl,
    },
    RegionaleSprachSchriftwahl {
        definition: Box<RegionaleSprachSchriftwahl>,
    },
    RegionalerSprachSchriftzusatz {
        definition: Box<RegionalerSprachSchriftzusatz>,
    },
    MerkmalVergeben {
        definition: Merkmalsvergabe,
    },
    WeiheVergeben {
        definition: Box<Weihevergabe>,
    },
    TalentwahlUmverteilung {
        definition: Talentumverteilung,
    },
    SonderfertigkeitAlternative {
        id: KatalogId,
        beschreibung: String,
        vergabe: Sonderfertigkeitsvergabeart,
        optionen: Vec<Sonderfertigkeitsalternative>,
        quelle: Quellenreferenz,
    },
    SonderfertigkeitVergeben {
        id: KatalogId,
        sonderfertigkeit: RegeldatenKatalogreferenz,
        vergabe: Sonderfertigkeitsvergabeart,
        variante: Sonderfertigkeitsparameterbindung,
        quelle: Quellenreferenz,
    },
    SonderfertigkeitErsetzen {
        ziel: Paketsonderfertigkeitsziel,
        id: KatalogId,
        sonderfertigkeit: RegeldatenKatalogreferenz,
        vergabe: Sonderfertigkeitsvergabeart,
        variante: Sonderfertigkeitsparameterbindung,
        quelle: Quellenreferenz,
    },
    SonderfertigkeitEntfernen {
        ziel: Paketsonderfertigkeitsziel,
        quelle: Quellenreferenz,
    },
    WertAddieren {
        ziel: Wertziel,
        wert: Wertausdruck,
    },
    WertErsetzen {
        ziel: Wertziel,
        wert: Wertausdruck,
    },
    ReferenzHinzufuegen {
        ziel: Sammlungsziel,
        referenz: RegeldatenKatalogreferenz,
    },
    ReferenzEntfernen {
        ziel: Sammlungsziel,
        referenz: RegeldatenKatalogreferenz,
    },
    SammlungErsetzen {
        ziel: Sammlungsziel,
        referenzen: Vec<RegeldatenKatalogreferenz>,
    },
    EigenschaftsmodifikatorenErsetzen {
        werte: BTreeMap<RegelEigenschaft, i16>,
    },
    GrundwertmodifikatorenErsetzen {
        werte: BTreeMap<KatalogId, i16>,
    },
    TalentmodifikatorenErsetzen {
        werte: BTreeMap<KatalogId, i16>,
    },
    WuerfeltabelleErsetzen {
        tabelle: Box<Wuerfeltabelle>,
    },
    WuerfeltabelleEntfernen {
        id: KatalogId,
    },
    AussehenswertFestsetzen {
        id: KatalogId,
        wert_id: KatalogId,
        #[schemars(length(min = 1))]
        anzeig_name: String,
    },
    GroessenformelErsetzen {
        formel: Groessenformel,
    },
    GewichtsformelErsetzen {
        formel: Gewichtsformel,
    },
    Ausstehend {
        grund: OffenerGrund,
        #[schemars(length(min = 1))]
        detail: String,
        quelle: Quellenreferenz,
    },
}

aufzaehlung! { pub enum Sonderfertigkeitsvergabeart { Automatisch, Verbilligt } }

datenstruktur! {
/// Paketbestand und ausdrückliche Einzelwahlen einer Basisprofession.
pub struct Grundausruestung {
    #[schemars(length(min = 1))]
    pub gegenstaende: Vec<Grundausruestungsgegenstand>,
    pub wahlen: Vec<Grundausruestungswahl>,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Grundausruestungsgegenstand {
    pub gegenstand: RegeldatenKatalogreferenz,
    #[schemars(range(min = 1, max = 1000))]
    pub anzahl: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub voraussetzungen: Vec<Bedingung>,
} }
datenstruktur! { pub struct Grundausruestungswahl {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub titel: String,
    /// Stabile ID einer Einzelwahl unter den Kampftalenten derselben Profession.
    pub talentwahl: Option<KatalogId>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<_>", optional)]
    pub optional: bool,
    #[schemars(length(min = 1))]
    pub optionen: Vec<Grundausruestungsoption>,
} }
datenstruktur! { pub struct Grundausruestungsoption {
    pub gegenstand: RegeldatenKatalogreferenz,
    pub kampftalent: Option<KatalogId>,
} }

datenstruktur! {
/// Quellgebundene Fremdsprachen- und Schriftwahl einer Basisprofession.
pub struct SprachSchriftwahl {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub beschreibung: String,
    #[schemars(length(min = 1))]
    pub fremdsprachen: Vec<Talentwahlstufe>,
    pub mutterschrift: Schriftwahlbonus,
    pub weitere_schrift: Schriftwahlbonus,
    pub schriftbindungen: BTreeMap<KatalogId, Sprachschriftbindung>,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Schriftwahlbonus {
    pub id: KatalogId,
    #[schemars(range(min = 1))]
    pub bonus: i16,
} }
aufzaehlung! { pub enum Schriftbindungsstatus { Belegt, Schriftlos, Ungeklaert } }
datenstruktur! { pub struct Sprachschriftbindung {
    pub status: Schriftbindungsstatus,
    pub schriften: BTreeSet<KatalogId>,
    pub quelle: Quellenreferenz,
} }

datenstruktur! {
/// Zwei unabhängige Berufswahlen anhand belegter Regional- und Schriftbindungen.
pub struct RegionaleSprachSchriftwahl {
    pub id: KatalogId,
    pub fremdsprache: Schriftwahlbonus,
    pub mutterschrift: Schriftwahlbonus,
    pub regionen: BTreeMap<KatalogId, RegionaleSprachbindung>,
    pub schriftbindungen: BTreeMap<KatalogId, Sprachschriftbindung>,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct RegionaleSprachbindung {
    pub kultur: KatalogId,
    #[schemars(length(min = 1))]
    pub sprachen: BTreeSet<KatalogId>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ausgeschlossene_kulturvarianten: BTreeSet<KatalogId>,
    pub quelle: Quellenreferenz,
} }

datenstruktur! {
/// Profilgebundene zweite Fremdsprache und Zuschlag zur gewählten Mutterschrift.
pub struct RegionalerSprachSchriftzusatz {
    pub basiswahl: KatalogId,
    pub fremdsprache: Schriftwahlbonus,
    #[schemars(range(min = 1))]
    pub mutterschrift_bonus: i16,
    pub quelle: Quellenreferenz,
} }

datenstruktur! {
/// Gekoppelte Talentwahl mit ausdrücklich verschobenen, quellgebundenen Boni.
pub struct Talentumverteilung {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub beschreibung: String,
    #[schemars(length(min = 1))]
    pub stufen: Vec<Talentwahlstufe>,
    #[schemars(length(min = 2))]
    pub talente: BTreeSet<KatalogId>,
    pub quellboni: Vec<Pakettalentbonus>,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Talentwahlstufe {
    pub id: KatalogId,
    #[schemars(range(min = 1))]
    pub anzahl: u16,
    #[schemars(range(min = 1))]
    pub bonus: i16,
} }
datenstruktur! { pub struct Pakettalentbonus {
    pub ursprung: RegeldatenKatalogreferenz,
    pub talent: KatalogId,
    #[schemars(range(min = 1))]
    pub bonus: i16,
} }

/// Identifiziert ausschließlich eine Vergabe eines geerbten Ursprungspakets.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Paketsonderfertigkeitsziel {
    pub katalogart: Katalogart,
    pub ursprung_id: KatalogId,
    pub vergabe_id: KatalogId,
}

/// Die Parameter gehören zur einzelnen Paketvergabe, nicht zur Identität der SF.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Sonderfertigkeitsparameterbindung {
    Benannt,
    Kontextauswahl {
        #[schemars(length(min = 1))]
        beschreibung: String,
        #[schemars(length(min = 1))]
        optionen: Vec<Sonderfertigkeitskontextoption>,
    },
    Ausstehend {
        grund: OffenerGrund,
        #[schemars(length(min = 1))]
        detail: String,
    },
    Fest {
        id: KatalogId,
    },
    Auswahl {
        #[schemars(length(min = 1))]
        optionen: std::collections::BTreeSet<KatalogId>,
        /// Lokale Vergabe-IDs desselben Ursprungspakets; keine Auswertungsreihenfolge.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        ausschluss_slots: Vec<KatalogId>,
    },
}

datenstruktur! { pub struct Sonderfertigkeitsalternative {
    pub id: KatalogId,
    pub sonderfertigkeit: RegeldatenKatalogreferenz,
    pub variante: Sonderfertigkeitsparameterbindung,
} }

datenstruktur! {
/// Ein Kontext bestimmt genau eine Ausprägung. Ihre ID speichert zugleich die
/// ausdrückliche Kontextwahl; Lernbelege bleiben separat.
pub struct Sonderfertigkeitskontextoption {
    pub variante: KatalogId,
    #[schemars(length(min = 1))]
    pub bezeichnung: String,
    pub voraussetzungen: Vec<Bedingung>,
    pub quelle: Quellenreferenz,
} }

aufzaehlung! { pub enum Katalogauswahlstatus { Standard, Optional, Spielleiterentscheid, Spielleiterfreigabe, Ausstehend } }
aufzaehlung! { pub enum Kostenart { Gesamt, Aufschlag, Profilabhaengig } }
datenstruktur! { pub struct Kosten {
    pub kostenart: Kostenart,
    pub gp_angabe: i16,
    pub effektive_gp: i16,
} }
datenstruktur! { pub struct Intervall { pub von: i16, pub bis: i16 } }
datenstruktur! { pub struct Wuerfelausdruck {
    #[schemars(range(min = 1))]
    pub anzahl: u8,
    #[schemars(range(min = 2))]
    pub seiten: u16,
    pub bonus: i16,
} }
datenstruktur! { pub struct BedingterWurf { pub wenn: Bedingung, pub wurf: Wuerfelausdruck } }
datenstruktur! { pub struct Wuerfeltabelleneintrag {
    pub von: i16,
    pub bis: i16,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub wert_id: KatalogId,
} }
aufzaehlung! { pub enum Wuerfelauswertungsart {
    Summe, JeWurf, ZweiWuerfeGleichheit,
} }
datenstruktur! { pub struct Wuerfeltabelle {
    pub id: KatalogId,
    pub wurf: Wuerfelausdruck,
    #[schemars(range(min = 1))]
    pub anzahl_wuerfe: u8,
    pub auswertung: Wuerfelauswertungsart,
    pub eintraege: Vec<Wuerfeltabelleneintrag>,
    pub bedingung: Option<Bedingung>,
} }
datenstruktur! { pub struct Groessenformel {
    pub konstante_cm: i16,
    pub wurf: Wuerfelausdruck,
    pub zusaetzliche_wuerfe: Vec<BedingterWurf>,
    pub minimum_cm: u16,
    pub maximum_cm: u16,
} }
datenstruktur! { pub struct Gewichtsformel {
    pub bezug: Gewichtsbezug,
    pub offset_stein: i16,
    pub einheit: Gewichtseinheit,
} }
aufzaehlung! { pub enum Gewichtsbezug { GroesseCm } }
aufzaehlung! { pub enum Gewichtseinheit { Stein } }
datenstruktur! { pub struct Aussehen {
    pub wuerfeltabellen: Vec<Wuerfeltabelle>,
    pub groesse: Groessenformel,
    pub gewicht: Gewichtsformel,
} }
datenstruktur! { pub struct BedingteReferenz {
    pub referenz: RegeldatenKatalogreferenz,
    pub bedingung: Option<Bedingung>,
} }
datenstruktur! { pub struct BedingteRegel {
    pub regel: Regelreferenz,
    pub status: Katalogauswahlstatus,
    pub wenn: Bedingung,
    pub dann: Vec<Paketoperation>,
    pub sonst: Vec<Paketoperation>,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Variantenwahlgruppe {
    pub id: KatalogId,
    pub minimum: u16,
    pub maximum: u16,
    pub optionen: BTreeSet<KatalogId>,
} }

datenstruktur! { pub struct RkpAuswahlmetadaten {
    pub kategorie: String,
    pub suchbegriffe: Vec<String>,
    pub vollstaendig: bool,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub waehlbare_teilpfade: BTreeSet<KatalogId>,
} }

datenstruktur! { pub struct Rasseneintrag {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auswahlmetadaten: Option<RkpAuswahlmetadaten>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altersgrundgruppe: Option<RegeldatenKatalogreferenz>,
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub auswahlstatus: Katalogauswahlstatus,
    pub kosten: Kosten,
    pub aussehen: Aussehen,
    pub eigenschaftsmodifikatoren: BTreeMap<RegelEigenschaft, i16>,
    pub grundwertmodifikatoren: BTreeMap<KatalogId, i16>,
    pub automatische_vorteile: Vec<RegeldatenKatalogreferenz>,
    pub automatische_nachteile: Vec<RegeldatenKatalogreferenz>,
    pub empfohlene_vorteile: Vec<RegeldatenKatalogreferenz>,
    pub empfohlene_nachteile: Vec<RegeldatenKatalogreferenz>,
    pub ungeeignete_vorteile: Vec<RegeldatenKatalogreferenz>,
    pub ungeeignete_nachteile: Vec<RegeldatenKatalogreferenz>,
    pub uebliche_kulturen: Vec<BedingteReferenz>,
    pub moegliche_kulturen: Vec<BedingteReferenz>,
    pub talentmodifikatoren: BTreeMap<KatalogId, i16>,
    pub sonderfertigkeiten: Vec<RegeldatenKatalogreferenz>,
    pub verbilligte_sonderfertigkeiten: Vec<RegeldatenKatalogreferenz>,
    pub variantenwahlgruppen: Vec<Variantenwahlgruppe>,
    pub besonderheiten: Vec<BedingteRegel>,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Rassenkulturzugaenge {
    pub ueblich: Vec<BedingteReferenz>,
    pub moeglich: Vec<BedingteReferenz>,
} }

datenstruktur! { pub struct Rassenvariante {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kulturzugaenge: Option<Rassenkulturzugaenge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auswahlmetadaten: Option<RkpAuswahlmetadaten>,
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub basis_id: KatalogId,
    pub auswaehlbar_als_eintrag: bool,
    pub kostenart: Kostenart,
    pub gp_angabe: i16,
    pub effektive_gp: i16,
    pub operationen: Vec<Paketoperation>,
    pub erbt_unveraendert: BTreeSet<String>,
    pub kompatibel_mit: BTreeSet<KatalogId>,
    pub unvereinbar_mit: BTreeSet<KatalogId>,
    pub quelle: Quellenreferenz,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Rassendokument {
    Rasse {
        schema_version: Schemaversion,
        eintrag: Box<Rasseneintrag>,
    },
    Rassenvariante {
        schema_version: Schemaversion,
        eintrag: Box<Rassenvariante>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GpKosten {
    Fest {
        wert: i16,
    },
    Geschlechtsabhaengig {
        weiblich: i16,
        maennlich: i16,
        divers: i16,
    },
}
aufzaehlung! { pub enum Haeufigkeit { Ueblich, Selten } }
aufzaehlung! { pub enum Kombinationsprioritaet {
    Gleichrangig, KulturGewinnt, ProfessionGewinnt, AusschlussGewinnt,
} }
datenstruktur! { pub struct Professionzugang {
    pub referenz: RegeldatenKatalogreferenz,
    pub haeufigkeit: Haeufigkeit,
    pub bedingungen: Vec<Bedingung>,
    pub ausschluesse: Vec<RegeldatenKatalogreferenz>,
    pub prioritaet: Kombinationsprioritaet,
} }
aufzaehlung! { pub enum Sprachrolle { Muttersprache, Zweitsprache, Lehrsprache, Weitere } }
datenstruktur! { pub struct Sprachwert {
    pub sprache: RegeldatenKatalogreferenz,
    pub rolle: Sprachrolle,
    pub wert: Wertausdruck,
} }
datenstruktur! { pub struct Wertvergabe {
    pub referenz: RegeldatenKatalogreferenz,
    pub wert: Wertausdruck,
} }
datenstruktur! { pub struct Wahlgruppe {
    pub id: KatalogId,
    pub minimum: u16,
    pub maximum: u16,
    pub verschieden: bool,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ausschluss_wahlgruppen: BTreeSet<KatalogId>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ausgeschlossene_optionen: BTreeSet<KatalogId>,
    pub optionen: Vec<RegeldatenKatalogreferenz>,
    pub wert_je_wahl: Wertausdruck,
    pub punktebudget: Option<i16>,
    pub maximum_pro_option: Option<i16>,
    pub ziel_muss_aktiv_sein: bool,
} }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "typ", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WertOderWahlgruppe {
    Wert { vergabe: Wertvergabe },
    Wahl { gruppe: Wahlgruppe },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "typ", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ReferenzOderWahlgruppe {
    Referenz { referenz: RegeldatenKatalogreferenz },
    Wahl { gruppe: Wahlgruppe },
}
datenstruktur! { pub struct Magiepaket {
    /// Zulässige freiwillige Begabungen; keine Vergabe oder Aktivierung von Zaubern.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub optionale_uebernatuerliche_begabungen: Vec<RegeldatenKatalogreferenz>,
    pub zauberlisten: Vec<ReferenzOderWahlgruppe>,
    pub hauszauber_wahlen: Vec<Wahlgruppe>,
    pub leittalent_wahlen: Vec<Wahlgruppe>,
    pub magische_sonderfertigkeiten: Vec<RegeldatenKatalogreferenz>,
    pub ausruestung: Vec<ReferenzOderWahlgruppe>,
    pub besonderer_besitz: Vec<ReferenzOderWahlgruppe>,
} }
datenstruktur! { pub struct Kultureintrag {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auswahlmetadaten: Option<RkpAuswahlmetadaten>,
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub auswahlstatus: Katalogauswahlstatus,
    pub gp_kosten: GpKosten,
    pub so_maximum: Option<u8>,
    pub modifikationen: Vec<Paketoperation>,
    pub automatische_merkmale: Vec<RegeldatenKatalogreferenz>,
    pub empfohlene_merkmale: Vec<RegeldatenKatalogreferenz>,
    pub ungeeignete_merkmale: Vec<RegeldatenKatalogreferenz>,
    pub professionzugaenge: Vec<Professionzugang>,
    pub talentwerte: Vec<WertOderWahlgruppe>,
    pub sprachwerte: Vec<Sprachwert>,
    pub sonderfertigkeiten: Vec<RegeldatenKatalogreferenz>,
    pub verbilligte_sonderfertigkeiten: Vec<RegeldatenKatalogreferenz>,
    pub magiepaket: Option<Magiepaket>,
    pub ausruestung: Vec<ReferenzOderWahlgruppe>,
    pub besonderer_besitz: Vec<ReferenzOderWahlgruppe>,
    pub varianten: Vec<KatalogId>,
    pub variantenwahlgruppen: Vec<Variantenwahlgruppe>,
    pub kontextregeln: Vec<BedingteRegel>,
    pub quelle: Quellenreferenz,
} }
aufzaehlung! { pub enum Kombinationsstatus { Erlaubt, Verboten, Spielleiterentscheid } }
datenstruktur! { pub struct Kulturvariante {
    /// Ersetzt Talentwahlen der Grundkultur anhand ihrer Gruppen-ID; der Ursprung bleibt erhalten.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub ersetzte_kulturwahlgruppen: Vec<Wahlgruppe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auswahlmetadaten: Option<RkpAuswahlmetadaten>,
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub basis_id: KatalogId,
    pub gp_aufschlag: i16,
    pub voraussetzungen: Vec<Bedingung>,
    pub konflikte: BTreeSet<KatalogId>,
    pub kombinationsstatus: Kombinationsstatus,
    pub operationen: Vec<Paketoperation>,
    /// Zusätzliche Talentwahlen dieser Variante, mit eigenem Paketursprung.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub wahlgruppen: Vec<Wahlgruppe>,
    pub quelle: Quellenreferenz,
} }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Kulturdokument {
    Kultur {
        schema_version: Schemaversion,
        eintrag: Box<Kultureintrag>,
    },
    Kulturvariante {
        schema_version: Schemaversion,
        eintrag: Box<Kulturvariante>,
    },
}

aufzaehlung! { pub enum Paketrolle { Eigenstaendig, BasisMitPflichtprofil, Pflichtprofil, Variante } }
aufzaehlung! { pub enum Zeitaufwandsgrund { Ausdruecklich, PreisUeberFuenfzehnGp, AkademischeAusbildung, Ausnahme } }
aufzaehlung! { pub enum VoraussetzungArt {
    Eigenschaft, Geschlecht, Rasse, Kultur, Sozialstatus, Vorteil, Nachteil, Magiestatus, Ausschluss, Sonstige,
} }
aufzaehlung! { pub enum VoraussetzungOperator { Gleich, Mindestens, Hoechstens, Enthalten, NichtEnthalten } }
aufzaehlung! { pub enum Pruefzeitpunkt { NachRasseUndKulturVorProfession } }
datenstruktur! { pub struct Professionsvoraussetzung {
    pub art: VoraussetzungArt,
    pub eigenschaft: Option<RegelEigenschaft>,
    pub referenz: Option<RegeldatenKatalogreferenz>,
    pub operator: VoraussetzungOperator,
    pub sollwert: Wertausdruck,
    pub pruefzeitpunkt: Pruefzeitpunkt,
} }
datenstruktur! { pub struct ProfessionsMagiepaket {
    pub magiestatus: Option<Magiestatus>,
    pub asp_modifikation: Option<i16>,
    pub repraesentation: Option<RegeldatenKatalogreferenz>,
    pub ritualkenntnis: Option<Wertvergabe>,
    pub merkmale: Vec<ReferenzOderWahlgruppe>,
    pub hauszauber: Vec<ReferenzOderWahlgruppe>,
    pub zauber: Vec<WertOderWahlgruppe>,
    pub verbilligte_zauber: Vec<RegeldatenKatalogreferenz>,
    pub sonderfertigkeiten: Vec<ReferenzOderWahlgruppe>,
} }
datenstruktur! { pub struct Liturgiepaket {
    pub weihe: RegeldatenKatalogreferenz,
    pub moralkodex: RegeldatenKatalogreferenz,
    pub kap_modifikation: Option<i16>,
    pub liturgiekenntnis: Wertvergabe,
    pub mirakel: Vec<RegeldatenKatalogreferenz>,
    pub liturgien: Vec<ReferenzOderWahlgruppe>,
    pub verbilligte_liturgien: Vec<ReferenzOderWahlgruppe>,
} }
datenstruktur! { pub struct BedingteRitualvergabe {
    pub bedingungen: Vec<Bedingung>,
    pub rituale: Vec<ReferenzOderWahlgruppe>,
    pub verbilligte_rituale: Vec<ReferenzOderWahlgruppe>,
    pub quelle: Quellenreferenz,
} }

datenstruktur! { pub struct Ritualpaket {
    pub tradition: RegeldatenKatalogreferenz,
    pub ritualkenntnisse: Vec<Wertvergabe>,
    pub rituale: Vec<ReferenzOderWahlgruppe>,
    pub verbilligte_rituale: Vec<ReferenzOderWahlgruppe>,
    pub bedingte_rituale: Vec<BedingteRitualvergabe>,
    pub ritualgegenstaende: Vec<ReferenzOderWahlgruppe>,
    pub bedingungen: Vec<Bedingung>,
} }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum GpAngabe {
    Fest { wert: i16 },
    Profilabhaengig,
}
datenstruktur! { pub struct Professionseintrag {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auswahlmetadaten: Option<RkpAuswahlmetadaten>,
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub auswahlstatus: Katalogauswahlstatus,
    pub gp_angabe: GpAngabe,
    pub paketrolle: Paketrolle,
    pub basisreferenz: Option<RegeldatenKatalogreferenz>,
    pub kostenart: Kostenart,
    pub so_rahmen: Option<Intervall>,
    pub voraussetzungen: Vec<Professionsvoraussetzung>,
    pub zeitaufwendig: bool,
    pub zeitaufwandsgrund: BTreeSet<Zeitaufwandsgrund>,
    pub operationen: Vec<Paketoperation>,
    pub wahlgruppen: Vec<Wahlgruppe>,
    pub variantenwahlgruppen: Vec<Variantenwahlgruppe>,
    pub kontextregeln: Vec<BedingteRegel>,
    #[serde(default)]
    pub kompatibel_mit: BTreeSet<KatalogId>,
    #[serde(default)]
    pub unvereinbar_mit: BTreeSet<KatalogId>,
    pub ausruestung: Vec<ReferenzOderWahlgruppe>,
    pub besonderer_besitz: Vec<ReferenzOderWahlgruppe>,
    pub magiepaket: Option<ProfessionsMagiepaket>,
    pub liturgiepaket: Option<Liturgiepaket>,
    pub ritualpaket: Option<Ritualpaket>,
    pub quelle: Quellenreferenz,
} }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Professionsdokument {
    Profession {
        schema_version: Schemaversion,
        eintrag: Professionseintrag,
    },
    Professionsvariante {
        schema_version: Schemaversion,
        eintrag: Professionseintrag,
    },
}

aufzaehlung! { pub enum Merkmalsart { Vorteil, Nachteil } }
aufzaehlung! { pub enum Merkmalsdefinitionauspraegung { Binaer, Stufen, Punkte, Spezialisiert, Varianten } }
datenstruktur! { pub struct Merkmalsdefinitionsmarker {
    pub magisch: bool,
    pub magiestatus: BTreeSet<Magiestatus>,
    pub schlechte_eigenschaft: bool,
    pub gabe: bool,
} }
datenstruktur! { pub struct Punktebereich {
    pub minimum: i16,
    pub maximum: i16,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Merkmalsauswahl {
    Fest {
        merkmal: RegeldatenKatalogreferenz,
    },
    Wahl {
        optionen: Vec<RegeldatenKatalogreferenz>,
    },
}

datenstruktur! { pub struct Merkmalsvergabe {
    pub id: KatalogId,
    pub beschreibung: String,
    pub auswahl: Merkmalsauswahl,
    pub wert: i16,
    pub quelle: Quellenreferenz,
} }

datenstruktur! { pub struct Weihevergabe {
    pub weihe: RegeldatenKatalogreferenz,
    pub geweiht: RegeldatenKatalogreferenz,
    pub moralkodex: RegeldatenKatalogreferenz,
    #[schemars(range(min = 3, max = 12))]
    pub moralkodex_wert: i16,
    pub verpflichtungen: RegeldatenKatalogreferenz,
    pub quelle: Quellenreferenz,
} }

datenstruktur! { pub struct Merkmalseintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub art: Merkmalsart,
    pub auspraegung: Merkmalsdefinitionauspraegung,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub punktebereich: Option<Punktebereich>,
    pub auswahlstatus: Katalogauswahlstatus,
    pub gp_berechnung: Wertausdruck,
    pub marker: Merkmalsdefinitionsmarker,
    pub voraussetzungen: Vec<Bedingung>,
    pub unvereinbar_mit: BTreeSet<KatalogId>,
    pub wirkungen: Vec<Merkmalswirkung>,
    pub quelle: Quellenreferenz,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Merkmalswirkung {
    ViertelzaubererGrundlage {
        asp_modifikation: i16,
    },
    Talentbegabung {
        talent: RegeldatenKatalogreferenz,
    },
    Sprachschriftbegabung,
    MerkmalErsetzen {
        merkmal: KatalogId,
    },
    SonderfertigkeitEnthalten {
        sonderfertigkeit: RegeldatenKatalogreferenz,
    },
    Talentmodifikation {
        fertigkeiten: Vec<RegeldatenKatalogreferenz>,
        wert: i16,
        spaltenverschiebung: i16,
    },
    ProbenErleichterung {
        anlass: Sonderfertigkeitsanlass,
        fertigkeiten: Vec<RegeldatenKatalogreferenz>,
        eigenschaften: Vec<RegelEigenschaft>,
        wert: i16,
    },
    Kurzregel {
        regel: Ritualkurzregel,
    },
    MagiestatusSetzen {
        status: Magiestatus,
    },
    StartapProGp {
        faktor: i32,
    },
    AktivierungslimitTalent {
        maximum: u16,
    },
    AktivierungslimitZauber {
        maximum: u16,
    },
    FertigkeitsmaximumBonus {
        bonus: i16,
    },
    StartkapitalFaktor {
        faktor: f64,
    },
    AltersmodifikatorFest {
        jahre: f64,
    },
    AltersmodifikatorProGp {
        jahre: f64,
    },
    Geschwindigkeitsmodifikator {
        wert: i16,
    },
    WeitereProfession {
        grund: WeitereProfessionsgrund,
    },
    FreieWahlVerboten,
    Paketgebunden,
    Ausstehend {
        grund: OffenerGrund,
        #[schemars(length(min = 1))]
        detail: String,
        quelle: Quellenreferenz,
    },
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Merkmalsdokument {
    Merkmal {
        schema_version: Schemaversion,
        eintrag: Merkmalseintrag,
    },
}

aufzaehlung! { pub enum Sonderfertigkeitskategorie { Allgemein, Kampf, Magisch, Klerikal } }
aufzaehlung! { pub enum Sonderfertigkeitsmarker { M, Z, H, V, G, Or, Paketgebunden } }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Regelverbreitung {
    Fest { wert: u8 },
    Bereich { minimum: u8, maximum: u8 },
    Variantenabhaengig,
    Speziell { regel: Ritualkurzregel },
}
datenstruktur! { pub struct Rabattregel {
    pub wenn: Bedingung,
    pub faktor: Wertausdruck,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Sonderfertigkeitskosten {
    pub ap_berechnung: Wertausdruck,
    pub rabattregeln: Vec<Rabattregel>,
    pub gp_bei_generierung: Wertausdruck,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erwerbsstaffel: Option<Sonderfertigkeitserwerbsstaffel>,
} }

datenstruktur! { pub struct Sonderfertigkeitserwerbsstaffel {
    pub weitere_ap: i32,
    pub weitere_gp: i32,
} }

aufzaehlung! { pub enum Sonderfertigkeitsanlass { BalanceHalten, Gelaende } }
aufzaehlung! { pub enum Sonderfertigkeitsquelle { Rasse, Kultur, Profession, Gekauft, Ersatzwahl } }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Sonderfertigkeitswirkung {
    WaffenloserStilbonus {
        talent: RegeldatenKatalogreferenz,
        #[schemars(range(min = 0, max = 2))]
        attacke: i16,
        #[schemars(range(min = 0, max = 2))]
        parade: i16,
    },
    Ausweichbonus {
        wert: i16,
    },
    ProbenErleichterung {
        anlass: Sonderfertigkeitsanlass,
        fertigkeiten: Vec<RegeldatenKatalogreferenz>,
        eigenschaften: Vec<RegelEigenschaft>,
        wert: i16,
    },
    Kurzregel {
        regel: Ritualkurzregel,
    },
}
datenstruktur! { pub struct Sonderfertigkeitsvariante {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub voraussetzungen: Vec<Bedingung>,
    pub verbreitung: Option<Regelverbreitung>,
    pub kosten: Option<Sonderfertigkeitskosten>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub wirkungen: Vec<Sonderfertigkeitswirkung>,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Sonderfertigkeitseintrag {
    /// Genau eine ausdrückliche Variante; die SF ist variantenübergreifend einmalig.
    #[serde(default, skip_serializing_if="std::ops::Not::not")]
    #[ts(as="Option<_>", optional)]
    pub exklusive_variantenwahl: bool,
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub kategorie: Sonderfertigkeitskategorie,
    pub marker: BTreeSet<Sonderfertigkeitsmarker>,
    pub voraussetzungen: Vec<Bedingung>,
    pub verbreitung: Regelverbreitung,
    pub kosten: Sonderfertigkeitskosten,
    pub varianten: Vec<Sonderfertigkeitsvariante>,
    /// Beschreibung einer ausdrücklich benannten, nicht katalogisierten Ausprägung.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freie_auspraegung: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reisebeleg_erlaubt: bool,
    pub bei_generierung_waehlbar: bool,
    pub ersatzverbilligung_uebertragbar: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub ersatzverbilligungsziele: Vec<RegeldatenKatalogreferenz>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wirkungen: Vec<Sonderfertigkeitswirkung>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aufenthalt_monate: Option<u16>,
    pub quelle: Quellenreferenz,
} }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Sonderfertigkeitsdokument {
    Sonderfertigkeit {
        schema_version: Schemaversion,
        eintrag: Sonderfertigkeitseintrag,
    },
}

aufzaehlung! { pub enum Talentgruppe {
    Kampf, Koerperlich, Gesellschaftlich, Natur, Wissen, Sprache, Schrift, Handwerk,
} }

aufzaehlung! { pub enum Talentaktivierung { Basis, Spezial, Sprachabhaengig } }

aufzaehlung! { pub enum Kampftalentart {
    BewaffneterNahkampf, ReineAttacketechnik, Fernkampf, WaffenloserKampf,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Talentprobe {
    Eigenschaftsprobe {
        eigenschaften: [RegelEigenschaft; 3],
    },
    Kampftechnik {
        kampfart: Kampftalentart,
    },
    Sprache {
        eigenschaften: [RegelEigenschaft; 3],
        #[schemars(range(min = 1))]
        komplexitaet: u16,
        sprachfamilie: KatalogId,
    },
    Schrift {
        eigenschaften: [RegelEigenschaft; 3],
        #[schemars(range(min = 1))]
        komplexitaet: u16,
        sprachfamilien: BTreeSet<KatalogId>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum EffektiveBehinderung {
    Keine,
    Linear {
        #[schemars(range(min = 1))]
        faktor: u8,
        freibetrag: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Talentmaximum {
    EigenschaftPlus {
        eigenschaften: BTreeSet<RegelEigenschaft>,
        normal: u8,
        begabung: u8,
    },
    Komplexitaet {
        #[schemars(range(min = 1))]
        faktor: u8,
    },
}

datenstruktur! { pub struct Talentwertvoraussetzung {
    pub ab_talentwert: i16,
    pub bedingung: Bedingung,
} }

datenstruktur! { pub struct Ersatzfertigkeit {
    pub fertigkeit: RegeldatenKatalogreferenz,
    #[schemars(range(min = 0))]
    pub erschwernis: u8,
} }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Spezialisierungsregel {
    NichtErlaubt,
    Frei {
        vorschlaege: BTreeSet<String>,
    },
    Auswahlliste {
        #[schemars(length(min = 1))]
        optionen: BTreeSet<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Talenteinsatzregel {
    AlternativeProbe {
        id: KatalogId,
        eigenschaften: [RegelEigenschaft; 3],
    },
    Regelreferenz {
        regel: Regelreferenz,
    },
    Abhaengigkeit {
        referenz: RegeldatenKatalogreferenz,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Fertigkeitseintrag {
    Talent {
        id: KatalogId,
        #[schemars(length(min = 1))]
        anzeig_name: String,
        gruppe: Talentgruppe,
        aktivierung: Talentaktivierung,
        steigerungsspalte: Steigerungsspalte,
        probe: Talentprobe,
        effektive_behinderung: EffektiveBehinderung,
        maximum: Talentmaximum,
        voraussetzungen: Vec<Talentwertvoraussetzung>,
        ersatzfertigkeiten: Vec<Ersatzfertigkeit>,
        spezialisierung: Spezialisierungsregel,
        einsatzregeln: Vec<Talenteinsatzregel>,
        abhaengige_referenzen: Vec<RegeldatenKatalogreferenz>,
        quelle: Quellenreferenz,
        errata: Vec<Quellenreferenz>,
    },
    Gabe {
        id: KatalogId,
        #[schemars(length(min = 1))]
        anzeig_name: String,
        steigerungsspalte: Steigerungsspalte,
        eigenschaftsprobe: Vec<RegelEigenschaft>,
        basis_talent: bool,
        quelle: Quellenreferenz,
    },
    UebernatuerlicheBegabung {
        id: KatalogId,
        #[schemars(length(min = 1))]
        anzeig_name: String,
        steigerungsspalte: Steigerungsspalte,
        eigenschaftsprobe: Vec<RegelEigenschaft>,
        basis_talent: bool,
        quelle: Quellenreferenz,
    },
    Liturgiekenntnis {
        id: KatalogId,
        #[schemars(length(min = 1))]
        anzeig_name: String,
        steigerungsspalte: Steigerungsspalte,
        eigenschaftsprobe: Vec<RegelEigenschaft>,
        basis_talent: bool,
        quelle: Quellenreferenz,
    },
    Ritualkenntnis {
        id: KatalogId,
        #[schemars(length(min = 1))]
        anzeig_name: String,
        steigerungsspalte: Steigerungsspalte,
        probe: Ritualkenntnisprobe,
        basis_talent: bool,
        quelle: Quellenreferenz,
    },
}

impl Fertigkeitseintrag {
    pub fn id(&self) -> &KatalogId {
        match self {
            Self::Talent { id, .. }
            | Self::Gabe { id, .. }
            | Self::UebernatuerlicheBegabung { id, .. }
            | Self::Liturgiekenntnis { id, .. }
            | Self::Ritualkenntnis { id, .. } => id,
        }
    }

    pub fn anzeig_name(&self) -> &String {
        match self {
            Self::Talent { anzeig_name, .. }
            | Self::Gabe { anzeig_name, .. }
            | Self::UebernatuerlicheBegabung { anzeig_name, .. }
            | Self::Liturgiekenntnis { anzeig_name, .. }
            | Self::Ritualkenntnis { anzeig_name, .. } => anzeig_name,
        }
    }

    pub fn quelle(&self) -> &Quellenreferenz {
        match self {
            Self::Talent { quelle, .. }
            | Self::Gabe { quelle, .. }
            | Self::UebernatuerlicheBegabung { quelle, .. }
            | Self::Liturgiekenntnis { quelle, .. }
            | Self::Ritualkenntnis { quelle, .. } => quelle,
        }
    }

    pub fn art(&self) -> Fertigkeitsart {
        match self {
            Self::Talent { .. } => Fertigkeitsart::Talent,
            Self::Gabe { .. } => Fertigkeitsart::Gabe,
            Self::UebernatuerlicheBegabung { .. } => Fertigkeitsart::UebernatuerlicheBegabung,
            Self::Liturgiekenntnis { .. } => Fertigkeitsart::Liturgiekenntnis,
            Self::Ritualkenntnis { .. } => Fertigkeitsart::Ritualkenntnis,
        }
    }

    pub fn steigerungsspalte(&self) -> Steigerungsspalte {
        match self {
            Self::Talent {
                steigerungsspalte, ..
            }
            | Self::Gabe {
                steigerungsspalte, ..
            }
            | Self::UebernatuerlicheBegabung {
                steigerungsspalte, ..
            }
            | Self::Liturgiekenntnis {
                steigerungsspalte, ..
            }
            | Self::Ritualkenntnis {
                steigerungsspalte, ..
            } => *steigerungsspalte,
        }
    }

    pub fn basis_talent(&self) -> bool {
        match self {
            Self::Talent { aktivierung, .. } => *aktivierung == Talentaktivierung::Basis,
            Self::Gabe { basis_talent, .. }
            | Self::UebernatuerlicheBegabung { basis_talent, .. }
            | Self::Liturgiekenntnis { basis_talent, .. }
            | Self::Ritualkenntnis { basis_talent, .. } => *basis_talent,
        }
    }

    pub fn eigenschaftsprobe(&self) -> Vec<RegelEigenschaft> {
        match self {
            Self::Talent { probe, .. } => match probe {
                Talentprobe::Eigenschaftsprobe { eigenschaften }
                | Talentprobe::Sprache { eigenschaften, .. }
                | Talentprobe::Schrift { eigenschaften, .. } => eigenschaften.to_vec(),
                Talentprobe::Kampftechnik { .. } => Vec::new(),
            },
            Self::Gabe {
                eigenschaftsprobe, ..
            }
            | Self::UebernatuerlicheBegabung {
                eigenschaftsprobe, ..
            }
            | Self::Liturgiekenntnis {
                eigenschaftsprobe, ..
            } => eigenschaftsprobe.clone(),
            Self::Ritualkenntnis { probe, .. } => match probe {
                Ritualkenntnisprobe::Fest { eigenschaften } => eigenschaften.to_vec(),
                Ritualkenntnisprobe::Ritualabhaengig { .. } => Vec::new(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Fertigkeitsdokument {
    Fertigkeit {
        schema_version: Schemaversion,
        eintrag: Fertigkeitseintrag,
    },
}

datenstruktur! { pub struct Zaubereintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub aliasnamen: Vec<String>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "crate::spells::PflichtoptionSchema<Zauberkomplexitaet>")]
    pub komplexitaet: Option<Zauberkomplexitaet>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "crate::spells::PflichtoptionSchema<[Zauberprobeneigenschaft; 3]>")]
    pub eigenschaftsprobe: Option<[Zauberprobeneigenschaft; 3]>,
    pub offene_angaben: Vec<Zauberquellenluecke>,
    pub probenzuschlaege: Vec<Zauberkurzregel>,
    pub magieresistenz: Zaubermagieresistenz,
    pub zaubertechnik: Zauberkurzregel,
    #[schemars(length(min = 1))]
    pub merkmale: Vec<Zaubermerkmal>,
    // Replaces the base traits for the explicitly listed representations.
    pub merkmalsvarianten: Vec<Zaubermerkmalsvariante>,
    pub verbreitung: Vec<Zauberverbreitung>,
    pub verbreitungsdetails: Zauberkurzregel,
    // Abgeleitete, eindeutige Liste der Repräsentationen aus der Verbreitung.
    pub repraesentationen: Vec<RegeldatenKatalogreferenz>,
    pub zauberdauer: Zauberregelwert,
    pub kosten: Zauberregelwert,
    pub zielobjekte: Zauberzielobjekte,
    pub reichweite: Zauberregelwert,
    pub wirkungsdauer: Zauberregelwert,
    pub wirkung: Zauberkurzregel,
    pub ergaenzende_regeln: Vec<Zauberkurzregel>,
    pub spontane_modifikationen: Vec<SpontaneZaubermodifikation>,
    pub varianten: Vec<Zaubervariante>,
    pub reversalis: Zauberkurzregel,
    pub antimagie: Zauberkurzregel,
    pub abhaengige_referenzen: Vec<RegeldatenKatalogreferenz>,
    pub quelle: Quellenreferenz,
    pub errata: Vec<Quellenreferenz>,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Zauberdokument {
    Zauber {
        schema_version: Schemaversion,
        eintrag: Zaubereintrag,
    },
}

datenstruktur! { pub struct Repraesentationseintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub quelle: Quellenreferenz,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Repraesentationsdokument {
    Repraesentation {
        schema_version: Schemaversion,
        eintrag: Repraesentationseintrag,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Liturgiedokument {
    Liturgie {
        schema_version: Schemaversion,
        eintrag: Liturgieeintrag,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Ritualdokument {
    Ritual {
        schema_version: Schemaversion,
        eintrag: Ritualeintrag,
    },
}

datenstruktur! { pub struct Traditionseintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub quelle: Quellenreferenz,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Traditionsdokument {
    Tradition {
        schema_version: Schemaversion,
        eintrag: Traditionseintrag,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Weihedokument {
    Weihe {
        schema_version: Schemaversion,
        eintrag: Weiheeintrag,
    },
}

datenstruktur! { pub struct Altersgrundgruppeneintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub minimum: f64,
    pub maximum: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<_>", optional)]
    pub freies_alter_ohne_obergrenze: bool,
    pub zufallsformel: Wuerfelausdruck,
    pub allgemeiner_professionsaufschlag_enthalten: bool,
    pub quelle: Quellenreferenz,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Altersgrundgruppendokument {
    Altersgrundgruppe {
        schema_version: Schemaversion,
        eintrag: Altersgrundgruppeneintrag,
    },
}

aufzaehlung! { pub enum Ausruestungsart { Gegenstand, Bargeld } }
datenstruktur! { pub struct Ausruestungseintrag {
    pub id: KatalogId,
    #[schemars(length(min = 1))]
    pub anzeig_name: String,
    pub art: Ausruestungsart,
    #[schemars(description = "`null` für quellenbelegte Gegenstandstypen ohne allgemeinen Kaufpreis.")]
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    #[schemars(with = "crate::spells::PflichtoptionSchema<f64>")]
    pub preis_silbertaler: Option<f64>,
    pub als_besonderer_besitz_zulaessig: bool,
    pub quelle: Quellenreferenz,
} }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Ausruestungsdokument {
    Ausruestung {
        schema_version: Schemaversion,
        eintrag: Ausruestungseintrag,
    },
}

pub trait Katalogdokument {
    fn katalogart(&self) -> Katalogart;
    fn id(&self) -> &KatalogId;
}

macro_rules! dokument_impl {
    ($type:ty, $( $variant:ident => $art:expr ),+ $(,)?) => {
        impl Katalogdokument for $type {
            fn katalogart(&self) -> Katalogart {
                match self { $(Self::$variant { .. } => $art),+ }
            }
            fn id(&self) -> &KatalogId {
                match self { $(Self::$variant { eintrag, .. } => &eintrag.id),+ }
            }
        }
    };
}

dokument_impl!(Rassendokument, Rasse => Katalogart::Rasse, Rassenvariante => Katalogart::Rassenvariante);
dokument_impl!(Kulturdokument, Kultur => Katalogart::Kultur, Kulturvariante => Katalogart::Kulturvariante);
dokument_impl!(Professionsdokument, Profession => Katalogart::Profession, Professionsvariante => Katalogart::Professionsvariante);
dokument_impl!(Merkmalsdokument, Merkmal => Katalogart::Merkmal);
dokument_impl!(Sonderfertigkeitsdokument, Sonderfertigkeit => Katalogart::Sonderfertigkeit);
impl Katalogdokument for Fertigkeitsdokument {
    fn katalogart(&self) -> Katalogart {
        Katalogart::Fertigkeit
    }

    fn id(&self) -> &KatalogId {
        match self {
            Self::Fertigkeit { eintrag, .. } => eintrag.id(),
        }
    }
}
dokument_impl!(Zauberdokument, Zauber => Katalogart::Zauber);
dokument_impl!(Repraesentationsdokument, Repraesentation => Katalogart::Repraesentation);
dokument_impl!(Liturgiedokument, Liturgie => Katalogart::Liturgie);
dokument_impl!(Ritualdokument, Ritual => Katalogart::Ritual);
dokument_impl!(Traditionsdokument, Tradition => Katalogart::Tradition);
dokument_impl!(Weihedokument, Weihe => Katalogart::Weihe);
dokument_impl!(Altersgrundgruppendokument, Altersgrundgruppe => Katalogart::Altersgrundgruppe);
dokument_impl!(Ausruestungsdokument, Ausruestung => Katalogart::Ausruestung);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn schema_version_akzeptiert_v7_bis_v32() {
        assert_eq!(
            serde_json::from_str::<Schemaversion>("7").unwrap(),
            Schemaversion::V7
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("8").unwrap(),
            Schemaversion::V8
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("9").unwrap(),
            Schemaversion::V9
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("10").unwrap(),
            Schemaversion::V10
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("11").unwrap(),
            Schemaversion::V11
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("12").unwrap(),
            Schemaversion::V12
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("13").unwrap(),
            Schemaversion::V13
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("14").unwrap(),
            Schemaversion::V14
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("15").unwrap(),
            Schemaversion::V15
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("16").unwrap(),
            Schemaversion::V16
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("17").unwrap(),
            Schemaversion::V17
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("18").unwrap(),
            Schemaversion::V18
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("19").unwrap(),
            Schemaversion::V19
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("20").unwrap(),
            Schemaversion::V20
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("21").unwrap(),
            Schemaversion::V21
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("22").unwrap(),
            Schemaversion::V22
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("23").unwrap(),
            Schemaversion::V23
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("24").unwrap(),
            Schemaversion::V24
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("25").unwrap(),
            Schemaversion::V25
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("26").unwrap(),
            Schemaversion::V26
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("27").unwrap(),
            Schemaversion::V27
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("28").unwrap(),
            Schemaversion::V28
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("29").unwrap(),
            Schemaversion::V29
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("30").unwrap(),
            Schemaversion::V30
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("31").unwrap(),
            Schemaversion::V31
        );
        assert_eq!(
            serde_json::from_str::<Schemaversion>("32").unwrap(),
            Schemaversion::V32
        );
        assert!(serde_json::from_str::<Schemaversion>("33").is_err());
        assert!(serde_json::from_str::<Schemaversion>("2").is_err());
        assert!(serde_json::from_str::<Schemaversion>("4").is_err());
        assert!(serde_json::from_str::<Schemaversion>("5").is_err());
    }

    #[test]
    fn referenzen_bleiben_diskriminiert() {
        let referenz = RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Kultur,
            id: KatalogId::neu("neutrale-kultur").unwrap(),
        };
        let json = serde_json::to_value(referenz).unwrap();
        assert_eq!(json["status"], "aufgeloest");
        assert_eq!(json["katalogart"], "kultur");
        assert!(json.get("anzeig_name").is_none());
    }

    #[test]
    fn ausdruck_und_bedingung_haben_stabile_typen() {
        let bedingung = Bedingung::Vergleich {
            links: Wertausdruck::Eigenschaft {
                eigenschaft: RegelEigenschaft::Mu,
            },
            operator: Vergleichsoperator::Mindestens,
            rechts: Wertausdruck::Ganzzahl { wert: 11 },
        };
        let json = serde_json::to_value(bedingung).unwrap();
        assert_eq!(json["typ"], "vergleich");
        assert_eq!(json["links"]["typ"], "eigenschaft");
    }

    #[test]
    fn data_004_auswahl_und_wuerfelvertraege_haben_stabile_namen() {
        assert_eq!(
            serde_json::to_value(Wuerfelauswertungsart::ZweiWuerfeGleichheit).unwrap(),
            "zwei-wuerfe-gleichheit"
        );
        assert_eq!(
            serde_json::to_value(Kombinationsprioritaet::AusschlussGewinnt).unwrap(),
            "ausschluss-gewinnt"
        );
        let gruppe = Variantenwahlgruppe {
            id: KatalogId::neu("pflichtprofil").unwrap(),
            minimum: 1,
            maximum: 1,
            optionen: BTreeSet::from([KatalogId::neu("profil-eins").unwrap()]),
        };
        let json = serde_json::to_value(gruppe).unwrap();
        assert_eq!(json["minimum"], 1);
        assert_eq!(json["optionen"][0], "profil-eins");
    }

    #[test]
    fn data_004_paketoperationen_bleiben_typisiert() {
        let operation = Paketoperation::AussehenswertFestsetzen {
            id: KatalogId::neu("haarfarbe").unwrap(),
            wert_id: KatalogId::neu("schwarz").unwrap(),
            anzeig_name: "schwarz".to_owned(),
        };
        let json = serde_json::to_value(operation).unwrap();
        assert_eq!(json["operation"], "aussehenswert-festsetzen");
        assert_eq!(json["id"], "haarfarbe");
        assert!(json.get("feldpfad").is_none());
    }

    #[test]
    fn talentvertrag_unterscheidet_eigenschaft_kampf_sprache_und_schrift() {
        let faelle = [
            json!({ "art": "eigenschaftsprobe", "eigenschaften": ["mu", "kl", "in"] }),
            json!({ "art": "kampftechnik", "kampfart": "fernkampf" }),
            json!({
                "art": "sprache",
                "eigenschaften": ["kl", "in", "ch"],
                "komplexitaet": 18,
                "sprachfamilie": "garethi-familie"
            }),
            json!({
                "art": "schrift",
                "eigenschaften": ["kl", "kl", "ff"],
                "komplexitaet": 12,
                "sprachfamilien": ["garethi-familie"]
            }),
        ];
        for fall in faelle {
            let probe: Talentprobe = serde_json::from_value(fall.clone()).unwrap();
            assert_eq!(serde_json::to_value(probe).unwrap(), fall);
        }
    }

    #[test]
    fn talentvertrag_lehnt_alte_und_unbekannte_felder_ab() {
        let alt = json!({
            "schema_version": 7,
            "katalogart": "fertigkeit",
            "eintrag": {
                "id": "altes-talent",
                "anzeig_name": "Altes Talent",
                "art": "talent",
                "steigerungsspalte": "b",
                "eigenschaftsprobe": ["mu", "kl", "in"],
                "basis_talent": true,
                "quelle": {
                    "quelle_id": "wdh3",
                    "buchseiten": [],
                    "pdf_seiten": [],
                    "hinweis": null
                }
            }
        });
        assert!(serde_json::from_value::<Fertigkeitsdokument>(alt).is_err());

        let mut probe = json!({ "art": "kampftechnik", "kampfart": "fernkampf" });
        probe["eigenschaften"] = json!(["ff", "ge", "kk"]);
        assert!(serde_json::from_value::<Talentprobe>(probe).is_err());
    }
}
