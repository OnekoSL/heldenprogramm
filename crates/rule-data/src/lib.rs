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
mod fremdzauber;
mod grundausruestung;
mod historische_ausbildung;
mod lehrsprachen;
mod liturgies;
mod liturgy_validation;
pub use fremdzauber::fremdaufschlag;
mod magische_ausbildung;
pub use magische_ausbildung::gegenelement;
mod merkmalskenntnisse;
#[cfg(test)]
mod merkmalskenntnisse_tests;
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
mod sprachprofile;
#[cfg(test)]
mod sprachprofile_tests;
mod sprachschriftwahl;
mod talentbegabung;
mod talentumverteilung;
mod validation;
mod viertelzauberer;
mod weihevergabe;

pub use animals::*;
pub use besonderer_besitz::{
    besitzbasis_id, besitzgegenstand, besitzvorteil, besitzwahl_id, besitzwahl_ursprung,
    BESITZSTUFE_MAXIMUM, BESITZVORTEIL_ID,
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
pub struct Schemaversion(#[schemars(range(min = 7, max = 78))] u16);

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
    pub const V33: Self = Self(33);
    pub const V34: Self = Self(34);
    pub const V35: Self = Self(35);
    pub const V36: Self = Self(36);
    pub const V37: Self = Self(37);
    pub const V38: Self = Self(38);
    pub const V39: Self = Self(39);
    pub const V40: Self = Self(40);
    pub const V41: Self = Self(41);
    pub const V42: Self = Self(42);
    pub const V43: Self = Self(43);
    pub const V44: Self = Self(44);
    pub const V45: Self = Self(45);
    pub const V46: Self = Self(46);
    pub const V47: Self = Self(47);
    pub const V48: Self = Self(48);
    pub const V49: Self = Self(49);
    pub const V50: Self = Self(50);
    pub const V51: Self = Self(51);
    pub const V52: Self = Self(52);
    pub const V53: Self = Self(53);
    pub const V54: Self = Self(54);
    pub const V55: Self = Self(55);
    pub const V56: Self = Self(56);
    pub const V57: Self = Self(57);
    pub const V58: Self = Self(58);
    pub const V59: Self = Self(59);
    pub const V60: Self = Self(60);
    pub const V61: Self = Self(61);
    pub const V62: Self = Self(62);
    pub const V63: Self = Self(63);
    pub const V64: Self = Self(64);
    pub const V65: Self = Self(65);
    pub const V66: Self = Self(66);
    pub const V67: Self = Self(67);
    pub const V68: Self = Self(68);
    pub const V69: Self = Self(69);
    pub const V70: Self = Self(70);
    pub const V71: Self = Self(71);
    pub const V72: Self = Self(72);
    pub const V73: Self = Self(73);
    pub const V74: Self = Self(74);
    pub const V75: Self = Self(75);
    pub const V76: Self = Self(76);
    pub const V77: Self = Self(77);
    pub const V78: Self = Self(78);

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
            wert @ 7..=78 => Ok(Self(wert)),
            _ => Err(D::Error::custom("schema_version muss 7 bis 78 sein")),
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
    PaBasis,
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
    Zauberwert {
        zauber: RegeldatenKatalogreferenz,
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
    /// Die gewählte Sonderfertigkeit ist bereits eindeutig bestimmt.
    OhneParameter,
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
datenstruktur! { pub struct Kultursprachprofil {
    pub muttersprache: ReferenzOderWahlgruppe,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub zweitsprache: Option<ReferenzOderWahlgruppe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub weitere: Vec<Wahlgruppe>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub entfallende_talentwahlen: BTreeSet<KatalogId>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub entfallende_talentwerte: BTreeSet<KatalogId>,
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "typ", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Lehrsprache {
    Referenz {
        referenz: RegeldatenKatalogreferenz,
    },
    Wahl {
        gruppe: Wahlgruppe,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        #[schemars(range(min = 1))]
        bonus_andere: Option<u16>,
    },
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sprachprofil: Option<Kultursprachprofil>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sprachprofil: Option<Kultursprachprofil>,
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
datenstruktur! { pub struct Fremdzauber {
    pub zauber: RegeldatenKatalogreferenz,
    pub repraesentation: RegeldatenKatalogreferenz,
} }
// Eine gemeinsame Ausbildung mit abweichenden persönlichen Lehrplänen.
datenstruktur! { pub struct Akademielehre {
    pub vorteil: RegeldatenKatalogreferenz,
    pub privatunterricht: Vec<RegeldatenKatalogreferenz>,
    pub ritual_leiteigenschaft: RegelEigenschaft,
    pub lerngruppen: Vec<Talentgruppe>,
    pub bis_taw: u8,
    pub mit_veteran_bis_taw: u8,
    pub asp_bei_zukauf: i16,
} }

datenstruktur! { pub struct ProfessionsMagiepaket {
    #[serde(default, skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub akademielehre: Option<Akademielehre>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub fremdzauber: Vec<Fremdzauber>,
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
// Tausch der enthaltenen Kenntnis gegen eine erlaubnispflichtige Alternative.
// Der Aufpreis stammt aus dem Lehrplan und wird einmal mit Start-AP bezahlt.
datenstruktur! { pub struct Merkmalskenntnisalternative {
    pub sonderfertigkeit: RegeldatenKatalogreferenz,
    #[schemars(range(min=1))]
    pub start_ap: u16,
    #[schemars(length(min=1))]
    pub bedingung: String,
    pub quelle: Quellenreferenz,
} }
datenstruktur! { pub struct Merkmalskenntniswahl {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub alternative: Option<Merkmalskenntnisalternative>,
    pub gruppe: Wahlgruppe,
    pub vergabe: Sonderfertigkeitsvergabeart,
} }
datenstruktur! { pub struct Lehrangebot {
    pub repraesentation: RegeldatenKatalogreferenz,
    #[schemars(range(min = 1, max = 7))]
    pub ab_verbreitung: u8,
    pub gilde_ab_bf: Option<u16>,
    pub gildenzauber: Vec<RegeldatenKatalogreferenz>,
    pub ausgeschlossen: Vec<RegeldatenKatalogreferenz>,
    #[schemars(length(min = 1))]
    pub hinweis: String,
} }

datenstruktur! { pub struct Schulnachteil {
    pub merkmal: RegeldatenKatalogreferenz,
    #[schemars(range(min=1,max=12))]
    pub wert: u8,
    pub bezug: String,
} }

// Feste Bindung neben dem gewählten Schulnachteil. Die zeitliche
// Untergrenze betrifft nur den persönlichen Unterricht.
datenstruktur! { pub struct Wandelschulordnung {
    pub verpflichtungen: RegeldatenKatalogreferenz,
    #[schemars(length(min=1))]
    pub gegenueber: String,
    pub reisekleidung: RegeldatenKatalogreferenz,
    pub kulturkleidung: RegeldatenKatalogreferenz,
    #[schemars(length(min=1))]
    pub verbotene_tierarten: Vec<String>,
    #[schemars(range(min=1))]
    pub unterricht_fruehestens_bf: u16,
    #[schemars(length(min=1))]
    pub unterricht_hinweis: String,
} }

datenstruktur! { pub struct Wandelschule {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub ordnung: Option<Wandelschulordnung>,
    pub grundzauber: RegeldatenKatalogreferenz,
    pub formen: [RegeldatenKatalogreferenz;3],
    pub tierarten: Vec<String>,
    pub nachteile: [Schulnachteil;2],
    pub verbotene_merkmale: Vec<Zaubermerkmalart>,
    pub erschwerte_merkmale: Vec<Zaubermerkmalart>,
    pub ausnahmen: Vec<RegeldatenKatalogreferenz>,
    pub ausgeschlossen: Vec<RegeldatenKatalogreferenz>,
    pub besondere_lehre: Vec<RegeldatenKatalogreferenz>,
    pub mu_minimum:u8,
    pub in_minimum:u8,
    pub leiterzauber: Vec<RegeldatenKatalogreferenz>,
    pub leiterrepraesentation: RegeldatenKatalogreferenz,
} }

datenstruktur! { pub struct Schmerzschulordnung {
    pub reisekleidung: RegeldatenKatalogreferenz,
    pub kulturkleidung: RegeldatenKatalogreferenz,
    #[schemars(length(min=1))]
    pub ausgeschlossene_lehrmeister: Vec<String>,
    #[schemars(length(min=1))]
    pub fluchthinweis: String,
} }

datenstruktur! { pub struct Schmerzschule {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub ordnung: Option<Schmerzschulordnung>,
    pub gesuchter_nachteil: RegeldatenKatalogreferenz,
    pub gebiet: String,
    pub eroeffnung: String,
    pub weitere_zauber: Vec<RegeldatenKatalogreferenz>,
    pub kanon: RegeldatenKatalogreferenz,
    pub gildenpflicht: Vec<RegeldatenKatalogreferenz>,
} }

// Der bereits enthaltene Kreis bestimmt den Listenpreis des weiterführenden
// Kreises. Ein Kauf verbraucht dessen Ritualangebot.
datenstruktur! { pub struct Kreisunterricht {
    pub grundkreis: RegeldatenKatalogreferenz,
    pub ritual: RegeldatenKatalogreferenz,
    pub sonderfertigkeit: RegeldatenKatalogreferenz,
} }

// Die Formeln der gemeinsamen Lehre sind am historischen Zweig belegt.
// Die spätere Lehre ist in diesem Zeitraum auch mit Freigabe ausgeschlossen.
datenstruktur! { pub struct GemeinsameLehre {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub kreisunterricht: Option<Kreisunterricht>,
    pub verpflichtungen: RegeldatenKatalogreferenz,
    #[schemars(length(min = 1))]
    pub gegenueber: String,
    #[schemars(length(min = 1))]
    pub weitere_zauber: Vec<RegeldatenKatalogreferenz>,
    #[schemars(length(min = 1))]
    pub spaetere_zauber: Vec<RegeldatenKatalogreferenz>,
} }

// Nach dem Wegfall eines Zweigs gilt ein eigener Lehrplan für die
// fortbestehende Schule. Bestimmte Merkmale erfordern Selbststudium.
datenstruktur! { pub struct Elementarschule {
    pub verpflichtungen: RegeldatenKatalogreferenz,
    #[schemars(length(min = 1))]
    pub gegenueber: String,
    #[schemars(length(min = 1))]
    pub weitere_zauber: Vec<RegeldatenKatalogreferenz>,
    #[schemars(length(min = 1))]
    pub selbststudium: Vec<Zaubermerkmalart>,
} }

// Die Lernkosten der Kenntnis und der Kauf des Objektrituals sind getrennt.
datenstruktur! { pub struct Ritualunterricht {
    /// Bereits in der Grundprofession erlernte Bindung des Artefakts.
    #[serde(default, skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub bindungsritual: Option<RegeldatenKatalogreferenz>,
    pub kenntnis: RegeldatenKatalogreferenz,
    pub leiteigenschaft: RegelEigenschaft,
    pub ritual: RegeldatenKatalogreferenz,
    pub sonderfertigkeit: RegeldatenKatalogreferenz,
} }

// Das Konzil hat eine verlängerte Lehrzeit und Unterricht in zwei
// Repräsentationen. Für diesen Lehrplan gibt es kein Schließungsdatum.
datenstruktur! { pub struct Konzilslehre {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub ritualunterricht: Option<Ritualunterricht>,
    #[schemars(range(min=1))]
    pub mindestjahre: u16,
    #[schemars(range(min=1))]
    pub uebliche_jahre: u16,
    pub prinzipientreue: RegeldatenKatalogreferenz,
    #[schemars(length(min=1))]
    pub prinzipien: String,
    pub druidisch: RegeldatenKatalogreferenz,
    #[schemars(length(min=1))]
    pub druidische_zauber: Vec<RegeldatenKatalogreferenz>,
    /// Je Gruppe die belegten Mitglieder in stabiler Reihenfolge.
    #[serde(default, skip_serializing_if="Vec::is_empty")]
    pub hexalogien: Vec<Vec<RegeldatenKatalogreferenz>>,
    #[schemars(length(min=1))]
    pub weitere_zauber: Vec<RegeldatenKatalogreferenz>,
    pub ausgeschlossen: Vec<RegeldatenKatalogreferenz>,
    pub verbotene_merkmale: Vec<Zaubermerkmalart>,
    pub abgeratene_merkmale: Vec<Zaubermerkmalart>,
} }

// Feste Bindungen und die vom Gildenwechsel abhängige Reisekleidung.
datenstruktur! { pub struct Schulordnung {
    pub prinzipientreue: RegeldatenKatalogreferenz,
    #[schemars(length(min=1))]
    pub prinzipien: String,
    pub verpflichtungen: RegeldatenKatalogreferenz,
    #[schemars(length(min=1))]
    pub gegenueber: String,
    pub ritualunterricht: Ritualunterricht,
    pub reisekleidung: RegeldatenKatalogreferenz,
    pub vor_wechsel: RegeldatenKatalogreferenz,
    pub ab_wechsel: RegeldatenKatalogreferenz,
} }

// Aufnahme mit Bekenntnis oder einer persönlichen Aufnahmebedingung.
datenstruktur! { pub struct Tiergestalt {
    pub zauber: RegeldatenKatalogreferenz,
    #[schemars(length(min = 1))]
    pub tierarten: Vec<String>,
} }

datenstruktur! { pub struct Aufnahmeordnung {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub tiergestalt: Option<Tiergestalt>,
    // Genau eine der beiden Fragen ist zulässig. Die Antwort bleibt
    // im profilgebundenen Ja/Nein-Feld der Aufnahmewahl.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub bekenntnis: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub aufnahmefrage: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub zusatzbindung: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub reisekleidung: Option<RegeldatenKatalogreferenz>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub reisegewand: Option<RegeldatenKatalogreferenz>,
    pub bedingte_zauber: Vec<RegeldatenKatalogreferenz>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub lehrbedingung: Option<String>,
} }

datenstruktur! { pub struct Schulkodex {
    pub prinzipientreue: RegeldatenKatalogreferenz,
    #[schemars(length(min = 1))]
    pub prinzipien: String,
} }

// Die Erschwernis gilt je Formel einmal, auch bei mehreren Treffern.
datenstruktur! { pub struct Lernerschwernis {
    #[schemars(length(min = 1))]
    pub merkmale: Vec<Zaubermerkmalart>,
    pub ausnahmen: Vec<Zaubermerkmalart>,
} }

// Einzelne Sprachen können einen gesonderten Nachweis erfordern.
datenstruktur! { pub struct Fremdsprachenwahl {
    pub gruppe: KatalogId,
    pub sprachbedingungen: BTreeMap<KatalogId, String>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub passende_schrift: Option<PassendeSchriftwahl>,
    // Zwei verschiedene Sprachen aus derselben Liste, jeweils ohne
    // Mutter- und Zweitsprache. Die Zuschläge stehen an den Wahlgruppen.
    #[serde(default, skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub zweite_fremdsprache: Option<KatalogId>,
} }

// Eine zu der gewählten Einzelsprache belegte Schrift mit eigenem Bonus.
datenstruktur! { pub struct PassendeSchriftwahl {
    pub gruppe: KatalogId,
    pub schriftbindungen: BTreeMap<KatalogId, Sprachschriftbindung>,
} }

// Das Schulschiff führt einen eigenen Lehrplan ab dem ersten Abschlussjahr.
datenstruktur! { pub struct Bordunterricht {
    pub fremdsprachenwahl: KatalogId,
    pub sprachbedingungen: BTreeMap<KatalogId, String>,
    #[schemars(length(min = 1))]
    pub bordzauber: Vec<RegeldatenKatalogreferenz>,
} }

// Unterhalb der regulären Verbreitung entscheidet die Spielleitung.
// Benannte seltene Formeln können auch unterhalb dieser Schwelle liegen.
datenstruktur! { pub struct Lehrfreigabe {
    #[schemars(range(min = 1, max = 6))]
    pub ab_verbreitung: u8,
    pub seltene_zauber: Vec<RegeldatenKatalogreferenz>,
    // Nur bei der Aktivierung der betreffenden Zusatzformel zu wählen.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub tiergestalt: Option<Tiergestalt>,
    #[schemars(length(min = 1))]
    pub bedingung: String,
} }

// Unterricht in einer anderen Repräsentation. Eine Bedingung erfordert
// eine Einzelentscheidung der Spielleitung pro Formel.
datenstruktur! { pub struct Fremdunterricht {
    pub repraesentation: RegeldatenKatalogreferenz,
    #[schemars(length(min = 1))]
    pub zauber: Vec<RegeldatenKatalogreferenz>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub bedingung: Option<String>,
} }

// Das zusätzliche Angebot gilt nur bei nachgewiesenem Abschluss ab dem Stichtag.
datenstruktur! { pub struct Lehrplanerweiterung {
    #[schemars(range(min = 1))]
    pub ab_bf: u16,
    #[schemars(length(min = 1))]
    pub zauber: Vec<RegeldatenKatalogreferenz>,
} }

// Dieses Zeitfenster ersetzt bei gleichnamigen Formeln die heutige
// Lehrform. Auch feste Startwerte werden nur einmal vergeben.
datenstruktur! { pub struct FruehererUnterricht {
    #[schemars(range(min = 1))]
    pub ab_bf: u16,
    #[schemars(range(min = 1))]
    pub bis_bf: u16,
    pub repraesentation: RegeldatenKatalogreferenz,
    #[schemars(length(min = 1))]
    pub zauber: Vec<RegeldatenKatalogreferenz>,
} }

// Nur die bezeichneten Gruppen schränken den allgemeinen Merkmalshinweis ein.
datenstruktur! { pub struct Vorurteilsgruppe {
    #[schemars(length(min = 1))]
    pub name: String,
    pub weitere_bezeichnungen: Vec<String>,
} }

// Unterricht von Gästen in der eigenen Repräsentation mit Einzelfreigabe.
datenstruktur! { pub struct Gastunterricht {
    #[schemars(length(min = 1))]
    pub zauber: Vec<RegeldatenKatalogreferenz>,
    #[schemars(length(min = 1))]
    pub bedingung: String,
} }

// Feste Kleidung aus dem Schulpaket ersetzt eine Position der Grundausrüstung.
datenstruktur! { pub struct Schulkleidung {
    pub reisekleidung: RegeldatenKatalogreferenz,
    pub reisegewand: RegeldatenKatalogreferenz,
} }

// Bei einer Einfachwahl kann jedes Talent einen eigenen festen Bonus haben.
datenstruktur! { pub struct TalentwahlMitBoni {
    pub gruppe: KatalogId,
    pub boni: BTreeMap<KatalogId, i16>,
} }

// Reguläres Erststudium, gegebenenfalls mit einem ersten Abschlussjahr.
// Zugehörigkeit der Schule zum Abschlusszeitpunkt.
datenstruktur! { pub struct Gildenwechsel {
    pub bisher: String,
    pub danach: String,
    pub austritt_bf: u16,
    pub beitritt_bf: u16,
    pub austritt: String,
    pub beitritt: String,
    pub neues_geloebnis: String,
    pub quelle: Quellenreferenz,
} }

aufzaehlung! { pub enum Daemonenrang { Nieder, Gehoernt, Beide } }

datenstruktur! { pub struct Namensregel {
    pub rang: Daemonenrang,
    #[schemars(range(min=1,max=7))]
    pub verbreitung: u8,
    #[schemars(range(min=1,max=7))]
    pub maximum: u8,
} }

// Die beiden Zauber liefern getrennte Anteile am selben Punktevorrat.
// Zusätzlich gekaufte Kenntnisse gehören nicht in diesen Vorrat.
datenstruktur! { pub struct Namenslehre {
    pub minor: KatalogId,
    pub maior: KatalogId,
    pub integra: KatalogId,
    pub namen: BTreeMap<String, Namensregel>,
    pub besitz: KatalogId,
    pub niedere: u8,
    pub gehoernte: u8,
    pub gesamtqualitaet: u8,
    pub konstruktion: Vec<KatalogId>,
    pub vorlagen: Vec<heldenprogramm_domain::Konstruktionsthese>,
    pub quelle: Quellenreferenz,
    pub thesenquelle: Quellenreferenz,
} }

datenstruktur! { pub struct Kreiswahl {
    pub unterricht: Kreisunterricht,
    #[schemars(range(min=1))]
    pub einzelpreis_ap: i32,
} }

datenstruktur! { pub struct RegulaereLehre {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub kreiswahl: Option<Kreiswahl>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub namenslehre: Option<Namenslehre>,
    // Nur für zusätzlichen regulären Unterricht. Die festen Startwerte,
    // Sonderangebote und das Selbststudium bleiben davon unabhängig.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min=1))]
    pub lehrlistenbedingung: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub gildenwechsel: Option<Gildenwechsel>,
    // Zuschlag für einzelne zusätzliche Formeln, unabhängig von Repräsentation und Merkmal.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub erschwerte_zauber: Option<Vec<RegeldatenKatalogreferenz>>,
    // Höchstens eine zusätzliche Formel aus dieser Liste, auch über mehrere Repräsentationen hinweg.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 2))]
    pub fremdzauber_einzelwahl: Option<Vec<RegeldatenKatalogreferenz>>,
    // Bei einem wählbaren Startzauber gilt die Tierart nur für die gewählte Formel.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub tiergestalt_wahlgruppe: Option<KatalogId>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub talentwahl: Option<TalentwahlMitBoni>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub schulkleidung: Option<Schulkleidung>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub gastunterricht: Option<Gastunterricht>,
    // Erläuterung zur Vergabe oder Empfehlung, ohne zusätzliche GP-Buchung.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub merkmalszusatz: Option<BTreeMap<KatalogId, String>>,
    // Gesonderte Aufnahmebedingung außerhalb der üblichen Kulturen.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub ausnahmepruefung: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub lehrplanerweiterung: Option<Lehrplanerweiterung>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub frueherer_unterricht: Option<FruehererUnterricht>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub fremdsprachenwahl: Option<Fremdsprachenwahl>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub vorurteilsgruppen: Option<Vec<Vorurteilsgruppe>>,
    // Ein fester Nachteil mit genau einem bei der Aufnahme bestimmten Empfänger.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 2))]
    pub verpflichtungswahl: Option<Vec<String>>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub weltfremd_bereiche: Option<Vec<String>>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub meisterhandwerk: Option<Vec<RegeldatenKatalogreferenz>>,
    // Fester Startzauber ohne gesonderte Aufnahmeordnung.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub tiergestalt: Option<Tiergestalt>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub selbststudium: Option<Vec<RegeldatenKatalogreferenz>>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub fremdunterricht: Option<Vec<Fremdunterricht>>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub lehrfreigabe: Option<Lehrfreigabe>,
    // Wo die Schule eine abschließende Liste vorgibt, reicht eine
    // Verbreitungsangabe oder eine zugängliche Thesis allein nicht aus.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub lehrliste: Option<Vec<RegeldatenKatalogreferenz>>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub kodex: Option<Schulkodex>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub bordunterricht: Option<Bordunterricht>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub aufnahme: Option<Aufnahmeordnung>,
    pub weitere_zauber: Vec<RegeldatenKatalogreferenz>,
    pub ausgeschlossen: Vec<RegeldatenKatalogreferenz>,
    pub bester_ruf: Vec<RegeldatenKatalogreferenz>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub lernerschwernis: Option<Lernerschwernis>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub verpflichtungen: Option<RegeldatenKatalogreferenz>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(length(min = 1))]
    pub gegenueber: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub ritualunterricht: Option<Ritualunterricht>,
} }

datenstruktur! { pub struct HistorischeAusbildung {
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub regulaere_lehre: Option<RegulaereLehre>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub schulordnung: Option<Schulordnung>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub konzil: Option<Konzilslehre>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub elementarschule: Option<Elementarschule>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub gemeinsame_lehre: Option<GemeinsameLehre>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub schmerzschule: Option<Schmerzschule>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    pub wandelschule: Option<Wandelschule>,
    pub ab_bf: Option<u16>,
    pub schliessung_bf: Option<u16>,
    #[schemars(length(min = 1))]
    pub ereignis: String,
    #[schemars(length(min = 1))]
    pub hinweis: String,
    pub uebliche_kulturen: Vec<RegeldatenKatalogreferenz>,
    pub lehrangebot: Option<Lehrangebot>,
} }

datenstruktur! { pub struct Professionseintrag {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub historische_ausbildung: Option<HistorischeAusbildung>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    #[schemars(length(max = 2))]
    pub lehrsprachen: Vec<Lehrsprache>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub merkmalskenntniswahlen: Vec<Merkmalskenntniswahl>,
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
    Spruchmerkmal {
        merkmal: Zaubermerkmalart,
    },
    Talentgruppenunfaehigkeit {
        gruppe: Talentgruppe,
    },
    /// Verdoppelt den Erwerbspreis der genannten Sonderfertigkeiten vor der Rundung.
    DoppelteLernkosten {
        #[schemars(length(min = 1))]
        sonderfertigkeiten: Vec<RegeldatenKatalogreferenz>,
    },
    /// Ein individueller Nachteil mit Beschreibung und vereinbarter GP-Gutschrift.
    VereinbarterGpWert {
        #[schemars(range(min = 1))]
        minimum: u8,
    },
    Erschaffungsgrenzen {
        #[schemars(length(min = 1))]
        eigenschaften: Vec<RegelEigenschaft>,
        #[schemars(range(min = 1))]
        eigenschaftsmaximum: u8,
        #[schemars(length(min = 1))]
        talentgruppen: Vec<Talentgruppe>,
        #[schemars(range(min = 1))]
        anzahl_talente: u8,
        #[schemars(range(min = 1))]
        zuwachs_je_talent: u8,
    },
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
    Ausruestungsbudget {
        #[schemars(range(min = 1))]
        silbertaler_pro_gp_und_so: u16,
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
    LebensenergieProPunkt {
        #[schemars(range(min = 1))]
        wert: u8,
    },
    AusdauerProPunkt {
        #[schemars(range(min = 1))]
        wert: u8,
        /// Ab dieser Stufe steigt die Erschöpfungsschwelle je Stufe um eins.
        #[schemars(range(min = 1))]
        erschoepfung_ab: u8,
    },
    Wundschwellenmodifikator {
        wert: i16,
    },
    Eigenschaftsmodifikator {
        eigenschaft: RegelEigenschaft,
        wert: i16,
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
aufzaehlung! { pub enum MagischeAusbildungsart {
    Standard, Lernnachweis, Runenkunde, GefaessDerSterne, Matrixverstaendnis, ZweiteRepraesentation, ElementarharmonisierteAura,
} }

impl MagischeAusbildungsart {
    pub fn lernmonate(self) -> Option<u16> {
        match self {
            Self::Lernnachweis => Some(0),
            Self::ZweiteRepraesentation => Some(12),
            Self::ElementarharmonisierteAura => Some(6),
            _ => None,
        }
    }
}

datenstruktur! { pub struct MagischeAusbildung {
    pub art: MagischeAusbildungsart,
    #[schemars(length(min = 1))]
    pub hinweis: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub repraesentation: Option<RegeldatenKatalogreferenz>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub elemente: Vec<Zaubermerkmal>,
} }

datenstruktur! { pub struct Sonderfertigkeitseintrag {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub magische_ausbildung: Option<MagischeAusbildung>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub merkmalskenntnis: Option<Zaubermerkmal>,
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
    /// Fester Inhalt eines im Professionspaket enthaltenen Geldbeutels.
    #[serde(default,skip_serializing_if="Option::is_none")]
    #[ts(optional)]
    #[schemars(range(min = 1))]
    pub paketgeld_silbertaler: Option<u16>,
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
    fn schema_version_akzeptiert_v7_bis_v78() {
        for wert in 0..=79 {
            let version = serde_json::from_str::<Schemaversion>(&wert.to_string());
            if (Schemaversion::V7.wert()..=Schemaversion::V78.wert()).contains(&wert) {
                assert_eq!(version.unwrap().wert(), wert);
            } else {
                assert!(version.is_err());
            }
        }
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
