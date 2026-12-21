use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    Bereichsbeleg, BuchungsId, EntscheidungsId, Fachzahl, Formeltext, HeldenId, InstanzId,
    KatalogId, Katalogreferenz, Quellenreferenz, Rabattbeleg, RegelId, RegelprofilId, Regelversion,
    UrsprungId, Zeitstempel,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Heldenstatus {
    Entwurf,
    Pruefbar,
    Regelkonform,
    Freigegeben,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TS,
    schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Geschlecht {
    Weiblich,
    Maennlich,
    Divers,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Regelprofil {
    pub id: RegelprofilId,
    pub standardregeln_aktiv: bool,
    pub optionale_regeln: BTreeSet<RegelId>,
    pub spielleiterentscheidungen: BTreeSet<EntscheidungsId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Konzept {
    pub rolle: String,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub notizen: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Auswahlen {
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub rasse: Option<Katalogreferenz>,
    pub rassenvarianten: Vec<Katalogreferenz>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub kultur: Option<Katalogreferenz>,
    pub kulturvarianten: Vec<Katalogreferenz>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub profession: Option<Katalogreferenz>,
    pub professionsvarianten: Vec<Katalogreferenz>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub professionshauptvariante: Option<KatalogId>,
    pub weitere_professionen: Vec<Professionsauswahl>,
    pub paketwahlen: Vec<Paketwahl>,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TS,
    schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum WeitereProfessionsgrund {
    BreitgefaecherteBildung,
    Veteran,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Professionsauswahl {
    pub profession: Katalogreferenz,
    pub varianten: Vec<Katalogreferenz>,
    pub grund: WeitereProfessionsgrund,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Paketwahl {
    /// Explizite Ausprägung der einzelnen SF einer Ersatzverbilligungswahl.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub sonderfertigkeitsvariante: Option<Katalogreferenz>,
    pub ursprung: Katalogreferenz,
    pub wahlgruppen_id: KatalogId,
    pub gewaehlt: Vec<Katalogreferenz>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub punkteverteilung: Option<BTreeMap<KatalogId, i32>>,
}

impl Auswahlen {
    pub fn leer() -> Self {
        Self {
            rasse: None,
            rassenvarianten: Vec::new(),
            kultur: None,
            kulturvarianten: Vec::new(),
            profession: None,
            professionsvarianten: Vec::new(),
            professionshauptvariante: None,
            weitere_professionen: Vec::new(),
            paketwahlen: Vec::new(),
        }
    }
}

impl Default for Auswahlen {
    fn default() -> Self {
        Self::leer()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Aussehenswurf {
    pub tabelle_id: KatalogId,
    pub ergebnisse: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Aussehenszustand {
    pub wuerfe: Vec<Aussehenswurf>,
    pub tabellenwerte: BTreeMap<KatalogId, String>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub groesse_cm: Option<i32>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub gewicht_stein: Option<Fachzahl>,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TS,
    schemars::JsonSchema,
)]
pub enum Eigenschaft {
    #[serde(rename = "MU")]
    Mut,
    #[serde(rename = "KL")]
    Klugheit,
    #[serde(rename = "IN")]
    Intuition,
    #[serde(rename = "CH")]
    Charisma,
    #[serde(rename = "FF")]
    Fingerfertigkeit,
    #[serde(rename = "GE")]
    Gewandtheit,
    #[serde(rename = "KO")]
    Konstitution,
    #[serde(rename = "KK")]
    Koerperkraft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Wertbeitragsart {
    Rasse,
    Kultur,
    Profession,
    Vorteil,
    Nachteil,
    Sonderfertigkeit,
    Regel,
    Manuell,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Wertbeitrag {
    pub wert: Fachzahl,
    pub art: Wertbeitragsart,
    pub ursprung_id: UrsprungId,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Wertzustand {
    pub basiswert: Fachzahl,
    pub modifikatoren: Vec<Wertbeitrag>,
    pub endwert: Fachzahl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Waehrung {
    Gp,
    Ap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Zahlungsart {
    Automatisch,
    Gewaehlt,
    Verbilligt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ApAusgabenkategorie {
    Talent,
    Zauber,
    Gabe,
    UebernatuerlicheBegabung,
    Liturgiekenntnis,
    Ritualkenntnis,
    Sonderfertigkeit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ApZweckbindung {
    pub erlaubte_kategorien: BTreeSet<ApAusgabenkategorie>,
    pub erlaubte_katalog_ids: BTreeSet<KatalogId>,
}

impl ApZweckbindung {
    pub fn neu(
        erlaubte_kategorien: BTreeSet<ApAusgabenkategorie>,
        erlaubte_katalog_ids: BTreeSet<KatalogId>,
    ) -> Result<Self, &'static str> {
        if erlaubte_kategorien.is_empty() && erlaubte_katalog_ids.is_empty() {
            Err("mindestens ein Zweckbindungsfilter muss gesetzt sein")
        } else {
            Ok(Self {
                erlaubte_kategorien,
                erlaubte_katalog_ids,
            })
        }
    }

    pub fn erlaubt(&self, kategorie: ApAusgabenkategorie, katalog_id: Option<&KatalogId>) -> bool {
        (self.erlaubte_kategorien.is_empty() || self.erlaubte_kategorien.contains(&kategorie))
            && (self.erlaubte_katalog_ids.is_empty()
                || katalog_id.is_some_and(|id| self.erlaubte_katalog_ids.contains(id)))
    }
}

impl<'de> Deserialize<'de> for ApZweckbindung {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Rohwert {
            erlaubte_kategorien: BTreeSet<ApAusgabenkategorie>,
            erlaubte_katalog_ids: BTreeSet<KatalogId>,
        }

        let rohwert = Rohwert::deserialize(deserializer)?;
        Self::neu(rohwert.erlaubte_kategorien, rohwert.erlaubte_katalog_ids)
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Buchung {
    pub id: BuchungsId,
    pub betrag: i32,
    pub kategorie: String,
    pub ursprung_id: UrsprungId,
    pub zahlungsart: Zahlungsart,
    pub quelle: Quellenreferenz,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub zweckbindung: Option<ApZweckbindung>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Punktekonto {
    pub waehrung: Waehrung,
    pub startwert: i32,
    pub buchungen: Vec<Buchung>,
    pub saldo: i32,
}

impl Punktekonto {
    pub fn gp_startkonto() -> Self {
        Self {
            waehrung: Waehrung::Gp,
            startwert: 110,
            buchungen: Vec::new(),
            saldo: 110,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Sozialstatus {
    pub profession_minimum: i32,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub kultur_maximum: Option<i32>,
    pub profession_maximum: i32,
    pub effektives_maximum: i32,
    pub gewaehlt: i32,
    pub gp_kosten: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(
    tag = "art",
    content = "wert",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
pub enum Merkmalsauspraegung {
    Boolean(bool),
    Integer(i32),
    Stufe(i32),
    Spezialisierung(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
pub enum Merkmalsmarker {
    M,
    Z,
    H,
    V,
    #[serde(rename = "SE")]
    Se,
    #[serde(rename = "Gabe")]
    Gabe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Merkmalsherkunft {
    Rasse,
    Kultur,
    Profession,
    Gewaehlt,
    Ersatzwahl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Auswahlstatus {
    Standard,
    Paketgebunden,
    Spielleiterentscheid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Merkmalswahl {
    pub katalog: Katalogreferenz,
    pub instanz_id: InstanzId,
    pub herkunft: Merkmalsherkunft,
    pub auspraegung: Merkmalsauspraegung,
    pub gp_formel: Formeltext,
    pub gp_wert_effektiv: i32,
    pub auswahlstatus: Auswahlstatus,
    pub marker: BTreeSet<Merkmalsmarker>,
    pub voraussetzungen_erfuellt: bool,
    pub zaehlt_zum_nachteil_limit: bool,
    pub zaehlt_zum_schlechte_eigenschaft_limit: bool,
    pub automatisch: bool,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Fertigkeitsart {
    Talent,
    Gabe,
    UebernatuerlicheBegabung,
    Liturgiekenntnis,
    Ritualkenntnis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Steigerungsspalte {
    APlus,
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Steigerungsgrund {
    Aktivierung,
    Negativausgleich,
    Wertsteigerung,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Steigerung {
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub von: Option<i32>,
    pub auf: i32,
    pub ap_kosten: i32,
    pub grund: Steigerungsgrund,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Fertigkeitszustand {
    pub katalog: Katalogreferenz,
    pub art: Fertigkeitsart,
    pub basis_talent: bool,
    pub aktiviert: bool,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub startwert_aus_paketen: Option<i32>,
    pub steigerungen: Vec<Steigerung>,
    pub endwert: i32,
    pub steigerungsspalte: Steigerungsspalte,
    pub eigenschaftsprobe: Vec<Eigenschaft>,
    pub begabung: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Zauberkomplexitaet {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Zauberzustand {
    pub katalog: Katalogreferenz,
    pub aktiviert: bool,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub startwert_aus_paketen: Option<i32>,
    pub steigerungen: Vec<Steigerung>,
    pub endwert: i32,
    pub komplexitaet: Zauberkomplexitaet,
    pub effektive_steigerungsspalte: Steigerungsspalte,
    pub repraesentation: Katalogreferenz,
    pub eigene_repraesentation: bool,
    pub hauszauber: bool,
    pub merkmale: Vec<Katalogreferenz>,
    pub begabung_zauber: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Sonderfertigkeitsherkunft {
    Rasse,
    Kultur,
    Profession,
    Gekauft,
    Ersatzwahl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Zahlungswaehrung {
    Enthalten,
    Gp,
    Ap,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "art",
    content = "wert",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
pub enum ListenpreisAp {
    Fest(i32),
    Formel(Formeltext),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "art",
    content = "wert",
    rename_all = "kebab-case",
    deny_unknown_fields
)]
pub enum Verbreitung {
    Fest(i32),
    Bereich(Bereichsbeleg),
    Variantenabhaengig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Sonderfertigkeitszustand {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub freie_auspraegung: Option<String>,
    pub katalog: Katalogreferenz,
    pub instanz_id: InstanzId,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub variante: Option<Katalogreferenz>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub lernbeleg: Option<Sonderfertigkeitslernbeleg>,
    pub herkunft: Sonderfertigkeitsherkunft,
    pub zahlungswaehrung: Zahlungswaehrung,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub listenpreis_ap: Option<ListenpreisAp>,
    pub rabattquellen: Vec<Rabattbeleg>,
    pub effektive_ap_kosten: i32,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub effektive_gp_kosten: Option<i32>,
    pub verbreitung: Verbreitung,
    pub voraussetzungen_erfuellt: bool,
    pub erworben: bool,
    pub einsetzbar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Sonderfertigkeitslernbeleg {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<_>", optional)]
    pub reisebeleg: bool,
    pub monate: u16,
    pub laengere_unterbrechungen: bool,
    pub anerkannt: bool,
    pub begruendung: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Alterszustand {
    pub grundgruppe: Katalogreferenz,
    pub minimum: Fachzahl,
    pub maximum: Fachzahl,
    pub zufallsformel: Formeltext,
    pub wahl: Alterswahl,
    pub modifikatoren: Vec<Wertbeitrag>,
    pub endalter: Fachzahl,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Alterswahl {
    Frei { alter: Fachzahl },
    Gewuerfelt { ergebnisse: Vec<u16> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct AbgeleiteteWerte {
    pub lebensenergie: Wertzustand,
    pub ausdauer: Wertzustand,
    pub wundschwelle: Wertzustand,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub astralenergie: Option<Wertzustand>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub karmaenergie: Option<Wertzustand>,
    pub at_basis: Wertzustand,
    pub pa_basis: Wertzustand,
    pub fk_basis: Wertzustand,
    pub ini_basis: Wertzustand,
    pub magieresistenz: Wertzustand,
    pub geschwindigkeit: Wertzustand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Kampfmodus {
    Nahkampf,
    Fernkampf,
    ReineAttacke,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Kampfwert {
    pub talent: Katalogreferenz,
    pub modus: Kampfmodus,
    pub talentwert: i32,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub at_anteil: Option<i32>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub pa_anteil: Option<i32>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub attacke: Option<i32>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub parade: Option<i32>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub fernkampf: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Ausruestungsreferenz {
    pub katalog: Katalogreferenz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum BesondererBesitz {
    Gegenstand { katalog: Katalogreferenz },
    Bargeld { betrag_silbertaler: Fachzahl },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Ausruestungsposition {
    pub katalog: Katalogreferenz,
    pub anzahl: u32,
    pub gesamtpreis_silbertaler: Fachzahl,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub notiz: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Ausruestung {
    pub professionspaket: Vec<Ausruestungsreferenz>,
    pub startkapital_silbertaler: i32,
    pub zusatzbudget_silbertaler: i32,
    pub kauefe: Vec<Ausruestungsposition>,
    pub restgeld_silbertaler: Fachzahl,
    pub besonderer_besitz: Vec<BesondererBesitz>,
}

impl Ausruestung {
    /// Fasst die aufeinanderfolgenden Stücke einer Paketvergabe für die Anzeige
    /// zusammen. Die gespeicherte Liste enthält wie bisher eine Referenz je Stück.
    pub fn paketpositionen(&self) -> impl Iterator<Item = (usize, &Katalogreferenz, u32)> {
        self.professionspaket
            .chunk_by(PartialEq::eq)
            .scan(0, |index, stuecke| {
                let position = (*index, &stuecke[0].katalog, stuecke.len() as u32);
                *index += stuecke.len();
                Some(position)
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Biografie {
    pub name: String,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub aussehen: Option<String>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub hintergrund: Option<String>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub motivation: Option<String>,
    pub zwanzig_fragen: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Pruefschweregrad {
    Fehler,
    FreigabeErforderlich,
    Warnung,
    Hinweis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Pruefergebnis {
    pub regel_id: RegelId,
    pub code: crate::Pruefcode,
    pub schweregrad: Pruefschweregrad,
    pub pfad: crate::Pruefpfad,
    pub meldung: String,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Entscheidungswert {
    Akzeptiert,
    Abgelehnt,
}

/// Der konkrete Anlass einer Freigabe. Alte Entscheidungen ohne diesen Kontext
/// bleiben als Protokoll erhalten, können aber keine neue Auswahl freigeben.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Entscheidungskontext {
    pub code: crate::Pruefcode,
    pub pfad: crate::Pruefpfad,
    pub anlass: String,
    pub auswahl: Vec<Katalogreferenz>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Entscheidung {
    pub id: EntscheidungsId,
    pub regel_id: RegelId,
    pub entscheidung: Entscheidungswert,
    pub begruendung: String,
    pub entschieden_von: String,
    pub zeitpunkt: Zeitstempel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kontext: Option<Entscheidungskontext>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Besatzungshaltung {
    Neutral,
    Abgelehnt,
    Reichsfeindlich,
}

#[derive(
    Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Wandelschulwahl {
    pub tierarten: [String; 3],
    pub nachteil: Option<KatalogId>,
    pub besatzung: Option<Besatzungshaltung>,
    pub rastullahglaeubig: Option<bool>,
    pub rur_und_gror_feindlich: Option<bool>,
    pub unterricht_beim_leiter: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Schulabschlussweg {
    PrivateVorbildung,
    NachFlucht,
}

#[derive(
    Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Schmerzschulwahl {
    pub weg: Option<Schulabschlussweg>,
    pub kult_aufgeschlossen: Option<bool>,
    pub skrupellos: Option<bool>,
    pub gruppe_geeignet: Option<bool>,
    pub lehrmeister: Option<String>,
    pub nach_eroeffnung: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Konstruktionsthese {
    pub zauber: KatalogId,
    pub name: String,
    pub verbreitung: u8,
    pub qualitaet: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Namenswahl {
    pub grundwissen: BTreeMap<String, u8>,
    pub integra: Option<String>,
    pub niedere: BTreeMap<String, u8>,
    pub gehoernte: BTreeMap<String, u8>,
    pub thesen: Vec<Konstruktionsthese>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Aufnahmewahl {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub namenswahl: Option<Box<Namenswahl>>,
    /// Nur für den Abschluss im Austritts- oder Beitrittsjahr.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ab_stichtag: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub verpflichtung: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tierart: Option<String>,
    pub bekenntnis: Option<bool>,
    pub zusatzbindung: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ausbildungszeit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub aufnahme: Option<Aufnahmewahl>,
    /// Optionale Lernregel für die im Lehrplan belegten Hexalogien.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hexalogien_anwenden: Option<bool>,
    /// Abweichende Dauer der Zusatzausbildung. Ohne Wahl gilt der übliche Zuschlag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub zusaetzliche_lehrjahre: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub schmerzschule: Option<Schmerzschulwahl>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub wandelschule: Option<Box<Wandelschulwahl>>,
    pub profil: KatalogId,
    pub abschluss_bf: Option<u16>,
    pub spielbeginn_bf: Option<u16>,
    pub vor_schliessung: Option<bool>,
    /// Im Schulformular bezahlte Aktivierungen, getrennt von den Startwerten.
    #[serde(default)]
    pub zusatzzauber: Vec<KatalogId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Heldenentwurf {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ausbildungszeit: Option<Ausbildungszeit>,
    pub id: HeldenId,
    pub regelversion: Regelversion,
    pub regelprofil: Regelprofil,
    pub status: Heldenstatus,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub geschlecht: Option<Geschlecht>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub aussehen: Option<Aussehenszustand>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub konzept: Option<Konzept>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub auswahlen: Option<Auswahlen>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub eigenschaften: Option<BTreeMap<Eigenschaft, Wertzustand>>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub sozialstatus: Option<Sozialstatus>,
    pub gp_konto: Punktekonto,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub vorteile: Option<Vec<Merkmalswahl>>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub nachteile: Option<Vec<Merkmalswahl>>,
    pub sonderfertigkeiten: Vec<Sonderfertigkeitszustand>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub ap_konto: Option<Punktekonto>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub talente: Option<BTreeMap<KatalogId, Fertigkeitszustand>>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub zauber: Option<BTreeMap<KatalogId, Zauberzustand>>,
    pub weitere_fertigkeiten: Vec<Fertigkeitszustand>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub alter: Option<Alterszustand>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub abgeleitete_werte: Option<AbgeleiteteWerte>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub kampfwerte: Option<Vec<Kampfwert>>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub ausruestung: Option<Ausruestung>,
    #[serde(deserialize_with = "crate::deserialize_required_option")]
    pub biografie: Option<Biografie>,
    pub entscheidungen: Vec<Entscheidung>,
    pub pruefergebnisse: Vec<Pruefergebnis>,
}

impl Heldenentwurf {
    pub fn neu(regelversion: Regelversion, regelprofil: Regelprofil) -> Self {
        Self {
            id: HeldenId::neu(),
            ausbildungszeit: None,
            regelversion,
            regelprofil,
            status: Heldenstatus::Entwurf,
            geschlecht: None,
            aussehen: None,
            konzept: None,
            auswahlen: None,
            eigenschaften: None,
            sozialstatus: None,
            gp_konto: Punktekonto::gp_startkonto(),
            vorteile: None,
            nachteile: None,
            sonderfertigkeiten: Vec::new(),
            ap_konto: None,
            talente: None,
            zauber: None,
            weitere_fertigkeiten: Vec::new(),
            alter: None,
            abgeleitete_werte: None,
            kampfwerte: None,
            ausruestung: None,
            biografie: None,
            entscheidungen: Vec::new(),
            pruefergebnisse: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::{Katalogart, Katalogversion, QuellenId, Seitenbereich};

    fn regelprofil() -> Regelprofil {
        Regelprofil {
            id: RegelprofilId::neu("standard").unwrap(),
            standardregeln_aktiv: true,
            optionale_regeln: BTreeSet::new(),
            spielleiterentscheidungen: BTreeSet::new(),
        }
    }

    fn quelle() -> Quellenreferenz {
        Quellenreferenz {
            quelle_id: QuellenId::neu("WdH3").unwrap(),
            buchseiten: vec![Seitenbereich::neu(10, 12).unwrap()],
            pdf_seiten: vec![Seitenbereich::neu(11, 13).unwrap()],
            hinweis: None,
        }
    }

    fn referenz(katalogart: Katalogart, id: &str, name: &str) -> Katalogreferenz {
        Katalogreferenz::Aufgeloest {
            katalogart,
            id: KatalogId::neu(id).unwrap(),
            anzeig_name: name.to_owned(),
            katalogversion: Katalogversion::neu("0.1.0").unwrap(),
            quelle: quelle(),
        }
    }

    fn wertzustand(wert: f64) -> Wertzustand {
        let wert = Fachzahl::neu(wert).unwrap();
        Wertzustand {
            basiswert: wert,
            modifikatoren: Vec::new(),
            endwert: wert,
        }
    }

    #[test]
    fn neuer_entwurf_hat_definierten_ausgangszustand() {
        let entwurf = Heldenentwurf::neu(Regelversion::neu("dsa-4.1-wdh3").unwrap(), regelprofil());
        let json = serde_json::to_value(&entwurf).unwrap();

        assert_eq!(entwurf.status, Heldenstatus::Entwurf);
        assert_eq!(entwurf.gp_konto.startwert, 110);
        assert_eq!(entwurf.gp_konto.saldo, 110);
        assert_eq!(json["geschlecht"], Value::Null);
        assert_eq!(json["aussehen"], Value::Null);
        assert_eq!(json["konzept"], Value::Null);
        assert_eq!(json["auswahlen"], Value::Null);
        assert_eq!(json["zauber"], Value::Null);
        assert_eq!(json["entscheidungen"], serde_json::json!([]));
    }

    #[test]
    fn nichtmagischer_entwurf_durchlaeuft_json_roundtrip() {
        let mut entwurf =
            Heldenentwurf::neu(Regelversion::neu("dsa-4.1-wdh3").unwrap(), regelprofil());
        entwurf.konzept = Some(Konzept {
            rolle: "Handwerker".to_owned(),
            notizen: None,
        });
        entwurf.aussehen = Some(Aussehenszustand {
            wuerfe: vec![Aussehenswurf {
                tabelle_id: KatalogId::neu("groesse").unwrap(),
                ergebnisse: vec![8, 12],
            }],
            tabellenwerte: BTreeMap::new(),
            groesse_cm: Some(180),
            gewicht_stein: Some(Fachzahl::neu(80.0).unwrap()),
        });
        entwurf.auswahlen = Some(Auswahlen {
            rasse: Some(referenz(Katalogart::Rasse, "mittellaender", "Mittelländer")),
            rassenvarianten: Vec::new(),
            kultur: Some(referenz(
                Katalogart::Kultur,
                "mittellaendische-staedte",
                "Mittelländische Städte",
            )),
            kulturvarianten: Vec::new(),
            profession: Some(referenz(
                Katalogart::Profession,
                "handwerker-handwerkerin",
                "Handwerker/Handwerkerin",
            )),
            professionsvarianten: Vec::new(),
            weitere_professionen: Vec::new(),
            professionshauptvariante: None,
            paketwahlen: Vec::new(),
        });
        entwurf.eigenschaften = Some(BTreeMap::from([
            (Eigenschaft::Mut, wertzustand(12.0)),
            (Eigenschaft::Klugheit, wertzustand(13.0)),
            (Eigenschaft::Intuition, wertzustand(12.0)),
            (Eigenschaft::Charisma, wertzustand(11.0)),
            (Eigenschaft::Fingerfertigkeit, wertzustand(14.0)),
            (Eigenschaft::Gewandtheit, wertzustand(12.0)),
            (Eigenschaft::Konstitution, wertzustand(13.0)),
            (Eigenschaft::Koerperkraft, wertzustand(12.0)),
        ]));
        entwurf.sozialstatus = Some(Sozialstatus {
            profession_minimum: 5,
            kultur_maximum: Some(12),
            profession_maximum: 10,
            effektives_maximum: 10,
            gewaehlt: 5,
            gp_kosten: 0,
        });
        entwurf.vorteile = Some(Vec::new());
        entwurf.nachteile = Some(Vec::new());
        entwurf.ap_konto = Some(Punktekonto {
            waehrung: Waehrung::Ap,
            startwert: 0,
            buchungen: Vec::new(),
            saldo: 0,
        });
        entwurf.talente = Some(BTreeMap::new());
        entwurf.alter = Some(Alterszustand {
            grundgruppe: referenz(
                Katalogart::Altersgrundgruppe,
                "mittellaender",
                "Mittelländer",
            ),
            minimum: Fachzahl::neu(16.0).unwrap(),
            maximum: Fachzahl::neu(40.0).unwrap(),
            zufallsformel: Formeltext::neu("16+2W6").unwrap(),
            wahl: Alterswahl::Frei {
                alter: Fachzahl::neu(24.0).unwrap(),
            },
            modifikatoren: Vec::new(),
            endalter: Fachzahl::neu(24.0).unwrap(),
        });
        let basiswert = wertzustand(10.0);
        entwurf.abgeleitete_werte = Some(AbgeleiteteWerte {
            lebensenergie: basiswert.clone(),
            ausdauer: basiswert.clone(),
            wundschwelle: basiswert.clone(),
            astralenergie: None,
            karmaenergie: None,
            at_basis: basiswert.clone(),
            pa_basis: basiswert.clone(),
            fk_basis: basiswert.clone(),
            ini_basis: basiswert.clone(),
            magieresistenz: basiswert.clone(),
            geschwindigkeit: basiswert,
        });
        entwurf.kampfwerte = Some(Vec::new());
        entwurf.ausruestung = Some(Ausruestung {
            professionspaket: Vec::new(),
            startkapital_silbertaler: 100,
            zusatzbudget_silbertaler: 0,
            kauefe: Vec::new(),
            restgeld_silbertaler: Fachzahl::neu(100.0).unwrap(),
            besonderer_besitz: vec![BesondererBesitz::Gegenstand {
                katalog: referenz(Katalogart::Ausruestung, "werkzeug", "Werkzeug"),
            }],
        });
        entwurf.biografie = Some(Biografie {
            name: "Alrik".to_owned(),
            aussehen: None,
            hintergrund: Some("Mittelreich".to_owned()),
            motivation: None,
            zwanzig_fragen: BTreeMap::from([
                ("02".to_owned(), "Neugierig".to_owned()),
                ("01".to_owned(), "Besonnen".to_owned()),
            ]),
        });

        let json = serde_json::to_string(&entwurf).unwrap();
        let wieder_gelesen: Heldenentwurf = serde_json::from_str(&json).unwrap();

        assert_eq!(wieder_gelesen, entwurf);
        assert!(wieder_gelesen.zauber.is_none());
        assert!(json.find("\"01\"").unwrap() < json.find("\"02\"").unwrap());
    }

    #[test]
    fn enumwerte_folgen_dem_vertrag() {
        assert_eq!(
            serde_json::to_value(Pruefschweregrad::FreigabeErforderlich).unwrap(),
            "freigabe-erforderlich"
        );
        assert_eq!(
            serde_json::to_value(Steigerungsspalte::APlus).unwrap(),
            "a-plus"
        );
        assert_eq!(serde_json::to_value(Eigenschaft::Mut).unwrap(), "MU");
        assert_eq!(
            serde_json::to_value(Geschlecht::Maennlich).unwrap(),
            "maennlich"
        );
    }

    #[test]
    fn ap_zweckbindungen_verlangen_filter_und_verknuepfen_sie() {
        assert!(ApZweckbindung::neu(BTreeSet::new(), BTreeSet::new()).is_err());
        assert!(serde_json::from_value::<ApZweckbindung>(serde_json::json!({
            "erlaubte_kategorien": [],
            "erlaubte_katalog_ids": []
        }))
        .is_err());

        let id = KatalogId::neu("schwerter").unwrap();
        let bindung = ApZweckbindung::neu(
            BTreeSet::from([ApAusgabenkategorie::Talent]),
            BTreeSet::from([id.clone()]),
        )
        .unwrap();
        assert!(bindung.erlaubt(ApAusgabenkategorie::Talent, Some(&id)));
        assert!(!bindung.erlaubt(ApAusgabenkategorie::Zauber, Some(&id)));
        assert!(!bindung.erlaubt(
            ApAusgabenkategorie::Talent,
            Some(&KatalogId::neu("dolche").unwrap())
        ));
    }
}
