//! Catalogue data only. No individual animal state, dice rolls or account changes.
use std::collections::BTreeMap;

use heldenprogramm_domain::{KatalogId, Quellenreferenz, Steigerungsspalte};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{RegelEigenschaft, RegeldatenKatalogreferenz, Schemaversion};

macro_rules! struktur {
    ($name:ident { $($fields:tt)* }) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $name { $($fields)* }
    };
}
macro_rules! arten {
    ($name:ident { $($variants:ident),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, JsonSchema)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name { $($variants),* }
    };
}
macro_rules! eintrag {
    ($name:ident { $($fields:tt)* }) => {
        struktur! { $name {
            pub id: KatalogId,
            #[schemars(length(min = 1))]
            pub anzeig_name: String,
            pub aliasnamen: Vec<String>,
            $($fields)*
            pub referenzen: Vec<RegeldatenKatalogreferenz>,
            pub offene_angaben: Vec<Tierquellenluecke>,
            pub quelle: Quellenreferenz,
            pub errata: Vec<Tierkurzregel>,
        } }
    };
}
macro_rules! dokument {
    ($name:ident, $variant:ident, $entry:ident) => {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
        #[serde(tag = "katalogart", rename_all = "kebab-case", deny_unknown_fields)]
        pub enum $name {
            $variant {
                schema_version: Schemaversion,
                eintrag: $entry,
            },
        }
    };
}

struktur! { Tierkurzregel {
    #[schemars(length(min = 1))]
    pub text: String,
    pub quelle: Quellenreferenz,
} }

arten! { Tiereinheit {
    Punkte, Lep, Asp, Aup, Ap, Gp, TapStern, SchrittProSekunde, MeilenProStunde, Schritt, Meilen, Mass,
    Finger, Spann, Stein, Unzen, Dukaten, Silbertaler, Heller,
    Aktionen, Kampfrunden, Spielrunden, Zeiteinheiten, Minuten, Stunden,
    Tage, Wochen, Monate, Jahre, Prozent, Faktor, Stufen, Proben,
} }

/// A range describes variation, never generation start and maximum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Tierregelwert {
    Fest {
        wert: f64,
        einheit: Tiereinheit,
        quelle: Quellenreferenz,
    },
    Intervall {
        minimum: f64,
        maximum: f64,
        einheit: Tiereinheit,
        quelle: Quellenreferenz,
    },
    Wuerfel {
        #[schemars(range(min = 1))]
        anzahl: u16,
        #[schemars(range(min = 2))]
        seiten: u16,
        zuschlag: i32,
        einheit: Tiereinheit,
        quelle: Quellenreferenz,
    },
    Formel {
        ausdruck: String,
        einheit: Tiereinheit,
        regel: Tierkurzregel,
    },
    Meisterentscheid {
        regel: Tierkurzregel,
    },
    NichtAngegeben {
        regel: Tierkurzregel,
    },
    NichtAnwendbar {
        regel: Tierkurzregel,
    },
    GemeinsameRegel {
        referenz: RegeldatenKatalogreferenz,
        regel: Tierkurzregel,
    },
    Ungeklaert {
        regel: Tierkurzregel,
    },
}

arten! { Tierprofilart { Art, Rasse, Gruppenprofil } }
arten! { Tierbewegungsart { Boden, Flug, Schwimmen, Tauchen, Klettern, Graben } }
arten! { Tiergangart { Allgemein, Schritt, Trab, Galopp, Sprint, Pass, Trendeln } }
arten! { Tierkampfmodus { Allgemein, Boden, Luft, Wasser } }
arten! { Tierdistanzklasse { H, N, S, P } }
arten! { Tierschadensart { Tp, Sp, TpAusdauer } }
arten! { Tierressource { Lebensenergie, Astralenergie, Ausdauerpunkte } }

struktur! { Tierangriff {
    pub id: KatalogId,
    pub anzeig_name: String,
    pub modus: Tierkampfmodus,
    pub distanzklassen: Vec<Tierdistanzklasse>,
    pub attacke: Tierregelwert,
    pub schaden: Tierregelwert,
    pub schadensart: Tierschadensart,
    pub zusatzregeln: Vec<Tierkurzregel>,
} }
struktur! { Tierparade {
    pub modus: Tierkampfmodus,
    pub wert: Tierregelwert,
} }
struktur! { Tierruestung {
    pub zone: String,
    pub wert: Tierregelwert,
} }
struktur! { Tierbewegung {
    pub art: Tierbewegungsart,
    pub gangart: Tiergangart,
    pub geschwindigkeit: Tierregelwert,
    pub ausdauerzeit: Tierregelwert,
} }
struktur! { Tierloyalitaet {
    pub start: Tierregelwert,
    pub erziehung: Tierregelwert,
    pub freie_haltung: Tierregelwert,
    pub ausbildung: Tierregelwert,
    pub maximum: Tierregelwert,
    pub regeln: Vec<Tierkurzregel>,
} }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Tiermagieresistenz {
    Einheitlich {
        wert: Box<Tierregelwert>,
    },
    Geteilt {
        geist: Box<Tierregelwert>,
        koerper: Box<Tierregelwert>,
    },
}
struktur! { Tierprofilwerte {
    /// Only attributes actually provided by the source. Missing keys are not zero.
    pub eigenschaften: BTreeMap<RegelEigenschaft, Tierregelwert>,
    pub lebensenergie: Tierregelwert,
    pub astralenergie: Tierregelwert,
    pub ausdauerpunkte: Tierregelwert,
    pub initiative: Tierregelwert,
    pub angriffe: Vec<Tierangriff>,
    pub paraden: Vec<Tierparade>,
    pub ruestungsschutz: Vec<Tierruestung>,
    pub bewegung: Vec<Tierbewegung>,
    pub magieresistenz: Tiermagieresistenz,
    pub loyalitaet: Tierloyalitaet,
    pub faehrtensuchen: Tierregelwert,
    pub gefahrenwert: Tierregelwert,
    pub tragkraft: Tierregelwert,
    pub zugkraft: Tierregelwert,
} }

struktur! { Tiermassangabe {
    pub bezeichnung: String,
    pub wert: Tierregelwert,
} }
struktur! { Tierpreis {
    pub bezeichnung: String,
    pub betrag: Tierregelwert,
    pub bedingungen: Vec<Tierkurzregel>,
} }
arten! { Tierbedarfart { Futter, Wasser, Ruhe, Haltung, Sonstiges } }
struktur! { Tierhaltungsbedarf {
    pub art: Tierbedarfart,
    pub wert: Tierregelwert,
    pub bedingung: Tierkurzregel,
} }

arten! { Tierwertart {
    Initiative, Attacke, Parade, Trefferpunkte, Ruestungsschutz, Geschwindigkeit,
    Ausdauerzeit, MagieresistenzGeist, MagieresistenzKoerper, Loyalitaet,
    Faehrtensuchen, Gefahrenwert, Tragkraft, Zugkraft, Probenmodifikator,
} }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Tierwertziel {
    Eigenschaft { eigenschaft: RegelEigenschaft },
    Ressource { ressource: Tierressource },
    Wert { wert: Tierwertart, kontext: String },
}
arten! { Tieraenderungsart { Addieren, Ersetzen, Multiplizieren } }
arten! { Tieraenderungsbezug { Grundprofil, Ausbildung, Vertrautengenerierung } }
struktur! { Tierwertaenderung {
    pub ziel: Tierwertziel,
    pub operation: Tieraenderungsart,
    pub wert: Tierregelwert,
    pub bezug: Tieraenderungsbezug,
    /// Documentary statement, not an instruction to apply this contribution again.
    pub bereits_enthalten: bool,
    pub regel: Tierkurzregel,
} }
struktur! { Tierfaehigkeitszuordnung {
    pub faehigkeit: RegeldatenKatalogreferenz,
    pub eingerechnet_in: Vec<Tierwertziel>,
    pub regel: Tierkurzregel,
} }
struktur! { Tierprofilvariante {
    pub id: KatalogId,
    pub anzeig_name: String,
    pub bedingungen: Vec<Tierkurzregel>,
    pub aenderungen: Vec<Tierwertaenderung>,
    /// Resolved profiles or abilities specific to this variant, not implied acquisitions.
    pub referenzen: Vec<RegeldatenKatalogreferenz>,
    pub regeln: Vec<Tierkurzregel>,
    pub quelle: Quellenreferenz,
} }
struktur! { Tierzugang {
    pub tiere: Vec<RegeldatenKatalogreferenz>,
    pub traditionen: Vec<RegeldatenKatalogreferenz>,
    pub voraussetzungen: Vec<RegeldatenKatalogreferenz>,
    pub beschraenkungen: Vec<Tierkurzregel>,
} }
arten! { Tierausbildungsbeschraenkungsart { Bedingt, Ausgeschlossen } }
struktur! { Tierausbildungsbeschraenkung {
    pub ausbildung: RegeldatenKatalogreferenz,
    pub art: Tierausbildungsbeschraenkungsart,
    pub bedingungen: Vec<Tierkurzregel>,
} }
struktur! { Tierquellenluecke {
    /// Relative JSON pointer within the entry.
    pub feld: String,
    pub regel: Tierkurzregel,
} }

eintrag! { Tiereintrag {
    pub art: Tierprofilart,
    pub familie: String,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    pub basisprofil: Option<RegeldatenKatalogreferenz>,
    pub verwendung: Vec<String>,
    pub werte: Tierprofilwerte,
    pub masse: Vec<Tiermassangabe>,
    pub preise: Vec<Tierpreis>,
    pub haltung: Vec<Tierhaltungsbedarf>,
    pub faehigkeiten: Vec<Tierfaehigkeitszuordnung>,
    pub ausbildungen: Vec<RegeldatenKatalogreferenz>,
    pub ausbildungsbeschraenkungen: Vec<Tierausbildungsbeschraenkung>,
    pub varianten: Vec<Tierprofilvariante>,
    pub regeln: Vec<Tierkurzregel>,
} }

arten! { Tierausbildungsart { Erziehung, Dressur, Ausbildungsaufsatz, Reittierausbildung, Spezialisierung, Sonderausbildung } }
arten! { Tierregelstufe { Grundregel, Optional, Experte } }
arten! { Tierkostentraeger { Held, Tier } }
arten! { Tierbindungsart { Gewoehnlich, MagischerVertrauter, ElfischerTierbegleiter } }
arten! { Tierausfuehrender { Held, Tier } }
arten! { Tierkostenanlass { Erwerb, Bindung, Generierung, Ausbildung, Steigerung, Uebertragung, Unterhalt, Vereinigung } }
struktur! { Tierkosten {
    pub anlass: Tierkostenanlass,
    pub traeger: Tierkostentraeger,
    pub wert: Tierregelwert,
    pub regel: Tierkurzregel,
} }
struktur! { Tierausbildungsprobe {
    pub fertigkeit: RegeldatenKatalogreferenz,
    pub zuschlag: Tierregelwert,
    pub fortschritt: Tierregelwert,
    pub zeitaufwand: Tierregelwert,
    pub regel: Tierkurzregel,
} }
struktur! { Tierauswahlaenderung {
    #[schemars(range(min = 1))]
    pub anzahl: u16,
    pub optionen: Vec<Tierwertaenderung>,
    pub regel: Tierkurzregel,
} }
eintrag! { Tierausbildungseintrag {
    pub art: Tierausbildungsart,
    pub regelstufe: Tierregelstufe,
    pub zugang: Tierzugang,
    pub vorausbildungen: Vec<RegeldatenKatalogreferenz>,
    pub ersetzt: Vec<RegeldatenKatalogreferenz>,
    pub voraussetzungen: Vec<Tierkurzregel>,
    pub proben: Vec<Tierausbildungsprobe>,
    pub kosten: Vec<Tierkosten>,
    pub aenderungen: Vec<Tierwertaenderung>,
    pub wahlaenderungen: Vec<Tierauswahlaenderung>,
    pub faehigkeiten: Vec<RegeldatenKatalogreferenz>,
    pub varianten: Vec<Tierprofilvariante>,
    pub regeln: Vec<Tierkurzregel>,
} }

arten! { Tierfaehigkeitsart { Befehl, Trick, AngeborenesMerkmal, ErworbeneEigenart, Kampffaehigkeit } }
eintrag! { Tierfaehigkeitseintrag {
    pub art: Tierfaehigkeitsart,
    pub zugang: Tierzugang,
    pub voraussetzungen: Vec<Tierkurzregel>,
    pub erwerb: Vec<Tierkurzregel>,
    pub wirkung: Tierkurzregel,
    pub aenderungen: Vec<Tierwertaenderung>,
    pub varianten: Vec<Tierprofilvariante>,
} }

struktur! { Vertrautenstartvergabe {
    pub referenz: RegeldatenKatalogreferenz,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    pub wert: Option<Tierregelwert>,
    pub bedingungen: Vec<Tierkurzregel>,
    pub quelle: Quellenreferenz,
} }
eintrag! { Vertrautenprofileintrag {
    pub zugang: Tierzugang,
    pub bindungsart: Tierbindungsart,
    pub faehigkeitsausfuehrender: Tierausfuehrender,
    pub werte: Tierprofilwerte,
    pub generierungsmaxima: BTreeMap<RegelEigenschaft, Tierregelwert>,
    pub bindung: RegeldatenKatalogreferenz,
    pub kenntnis: RegeldatenKatalogreferenz,
    pub steigerungsspalte: Steigerungsspalte,
    pub startvergaben: Vec<Vertrautenstartvergabe>,
    pub kosten: Vec<Tierkosten>,
    pub generierung: Vec<RegeldatenKatalogreferenz>,
    pub entwicklung: Vec<RegeldatenKatalogreferenz>,
    pub machtvolle_formen: Vec<Tierprofilvariante>,
    pub varianten: Vec<Tierprofilvariante>,
    pub regeln: Vec<Tierkurzregel>,
} }

eintrag! { Tierregeleintrag {
    pub regelstufe: Tierregelstufe,
    pub regel: Tierkurzregel,
    pub parameter: BTreeMap<String, Tierregelwert>,
    pub kosten: Vec<Tierkosten>,
    pub abhaengigkeiten: Vec<RegeldatenKatalogreferenz>,
} }

dokument!(Tierdokument, Tier, Tiereintrag);
dokument!(
    Tierausbildungsdokument,
    Tierausbildung,
    Tierausbildungseintrag
);
dokument!(
    Tierfaehigkeitsdokument,
    Tierfaehigkeit,
    Tierfaehigkeitseintrag
);
dokument!(
    Vertrautenprofildokument,
    Vertrautenprofil,
    Vertrautenprofileintrag
);
dokument!(Tierregeldokument, Tierregel, Tierregeleintrag);
