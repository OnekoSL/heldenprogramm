mod document;
pub use document::*;
mod pdf;
pub use pdf::*;
mod output;
pub use output::*;
mod rkp;
pub use rkp::*;
mod mcp;
pub use mcp::*;

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

pub use heldenprogramm_domain::*;
pub use heldenprogramm_hero_file::*;
pub use heldenprogramm_hld_import::*;
pub use heldenprogramm_rule_data::*;
pub use heldenprogramm_rule_engine::*;
use serde::{Deserialize, Serialize};
use tempfile::Builder;
use ts_rs::{Config, TS};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum WizardSchrittstatus {
    Aktuell,
    Offen,
    Blockiert,
    Abgeschlossen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardKatalogoptionDto {
    pub id: KatalogId,
    pub anzeig_name: String,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardWurfanforderungDto {
    pub id: KatalogId,
    pub titel: String,
    pub anzahl: u8,
    pub seiten: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub seiten_je_wurf: Option<Vec<u16>>,
    pub bonus: i16,
    pub aktuelle_ergebnisse: Vec<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardKampfangebotDto {
    pub talent: WizardKatalogoptionDto,
    pub werte: Kampfwert,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stilbonus: Option<WizardStilbonusDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardStilbonusDto {
    pub attacke: i32,
    pub parade: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardGrundausruestungDto {
    pub katalog: Katalogreferenz,
    pub anzahl: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardMerkmalshinweisDto {
    pub id: KatalogId,
    pub anzeig_name: String,
    pub definition_verfuegbar: bool,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSprachbegabungDto {
    pub option: WizardKatalogoptionDto,
    pub gp: i32,
    pub gewaehlt: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardFreiesMerkmalDto {
    pub option: WizardKatalogoptionDto,
    pub nachteil: bool,
    pub eingabe: Merkmalsdefinitionauspraegung,
    pub gewaehlt: Option<Merkmalsauspraegung>,
    pub gp: Option<i32>,
    pub regel: String,
    pub eingabehilfe: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub talente: Vec<WizardKatalogoptionDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub spezialisierungen: Vec<String>,
    pub zauber: Vec<WizardKatalogoptionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardMerkmalswahlDto {
    pub wahlen: BTreeMap<KatalogId, Option<Merkmalsauspraegung>>,
    #[serde(default)]
    pub freigaben: Vec<WizardFreigabewahlDto>,
    /// Historischer Feldname. Die Änderungsmap enthält auch weitere magische Ausbildungsrabatte.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub merkmalskenntnisse: BTreeMap<KatalogId, Option<WizardKaufwaehrung>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub lernbelege: BTreeMap<KatalogId, Sonderfertigkeitslernbeleg>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum WizardKaufwaehrung {
    Gp,
    Ap,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardMerkmalskenntnisDto {
    pub option: WizardKatalogoptionDto,
    pub gp: Option<i32>,
    pub ap: Option<i32>,
    pub gewaehlt: Option<WizardKaufwaehrung>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardMagischeSonderfertigkeitDto {
    pub option: WizardKatalogoptionDto,
    pub gp: Option<i32>,
    pub ap: Option<i32>,
    pub gewaehlt: Option<WizardKaufwaehrung>,
    pub hinweis: String,
    pub voraussetzungen_erfuellt: bool,
    pub lernmonate: Option<u16>,
    pub lernbeleg: Option<Sonderfertigkeitslernbeleg>,
    pub sperrgrund: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardMerkmalsangebotDto {
    #[serde(default)]
    pub frei: Vec<WizardFreiesMerkmalDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub merkmalskenntnisse: Vec<WizardMerkmalskenntnisDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub magische_sonderfertigkeiten: Vec<WizardMagischeSonderfertigkeitDto>,
    #[serde(default)]
    pub freigaben: Vec<WizardFreigabeanlassDto>,
    pub empfohlen: Vec<WizardMerkmalshinweisDto>,
    pub ungeeignet: Vec<WizardMerkmalshinweisDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub ausgeschlossen: Vec<WizardMerkmalshinweisDto>,
    pub sprachbegabung: Option<WizardSprachbegabungDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketkenntnisDto {
    pub katalog: Katalogreferenz,
    pub paketwert: i32,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketvergabeDto {
    pub katalog: Katalogreferenz,
    pub auspraegung: Option<String>,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketvergabenDto {
    pub liturgiekenntnis: Option<WizardPaketkenntnisDto>,
    pub liturgien: Vec<WizardPaketvergabeDto>,
    pub verbilligte_liturgien: Vec<WizardPaketvergabeDto>,
    pub sonderfertigkeiten: Vec<WizardPaketvergabeDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardBesitzvorteilDto {
    pub option: WizardKatalogoptionDto,
    pub stufe: i32,
    pub maximum: i32,
    pub wahl_verfuegbar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardBesitzwahlDto {
    pub stufe: i32,
    pub optionen: Vec<WizardKatalogoptionDto>,
    pub gewaehlt: Option<KatalogId>,
    pub freigaben: Vec<WizardFreigabeanlassDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardBesitzwahlaenderungDto {
    pub gegenstand: Option<KatalogId>,
    #[serde(default)]
    pub freigaben: Vec<WizardFreigabewahlDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPunktnachteilDto {
    pub option: WizardKatalogoptionDto,
    pub automatisch: i32,
    pub eigene_punkte: i32,
    pub gesamt: i32,
    pub minimum: i32,
    pub maximum: i32,
    pub eigene_punkte_maximum: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardKampfaufteilungDto {
    pub talent: KatalogId,
    pub at_anteil: Option<i32>,
    pub pa_anteil: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "typ", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WizardFormularDto {
    Hinweis {
        meldung: String,
    },
    Paketauswahl {
        formular: Box<WizardPaketformularDto>,
    },
    Konzept {
        rolle: String,
        notizen: Option<String>,
        geschlecht: Option<Geschlecht>,
    },
    Rasse {
        option: WizardKatalogoptionDto,
        ausgewaehlt: bool,
        wuerfe: Vec<WizardWurfanforderungDto>,
    },
    Kultur {
        option: WizardKatalogoptionDto,
        ausgewaehlt: bool,
        wahlgruppen_id: KatalogId,
        fernkampf_optionen: Vec<WizardKatalogoptionDto>,
        gewaehlte_fertigkeit: Option<KatalogId>,
    },
    Profession {
        option: WizardKatalogoptionDto,
        ausgewaehlt: bool,
    },
    EigenschaftenUndSozialstatus {
        basiswerte: BTreeMap<Eigenschaft, i32>,
        sozialstatus: Option<i32>,
        eigenschaft_minimum: i32,
        eigenschaft_maximum: i32,
        eigenschaftssumme_maximum: i32,
        sozialstatus_minimum: i32,
        sozialstatus_maximum: i32,
    },
    VorNachteileUndSonderfertigkeiten {
        veteran: bool,
        gebildet: Option<i32>,
        veteran_option: WizardKatalogoptionDto,
        gebildet_option: WizardKatalogoptionDto,
        punktnachteile: Vec<WizardPunktnachteilDto>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        paketweihe: Option<Box<Katalogreferenz>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        besitzvorteil: Option<Box<WizardBesitzvorteilDto>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        merkmalsangebot: Option<Box<WizardMerkmalsangebotDto>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        paketvergaben: Option<Box<WizardPaketvergabenDto>>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(as = "Option<_>", optional)]
        ersatzverbilligungen: Vec<WizardPaketwahlgruppeDto>,
    },
    StartApFertigkeitenZauberUndAlter {
        grundgruppe: WizardKatalogoptionDto,
        minimum: i32,
        maximum: Option<i32>,
        wurf: WizardWurfanforderungDto,
        alterswahl: Option<Alterswahl>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(as = "Option<_>", optional)]
        tiergestalten: Vec<WizardTiergestaltDto>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(as = "Option<_>", optional)]
        spezialisierungen: Vec<WizardSpezialisierungDto>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ritualkenntnis: Option<WizardRitualkenntnisDto>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        talentgrenzen: Option<WizardTalentgrenzenDto>,
    },
    AbgeleiteteWerte {
        berechnet: bool,
    },
    Kampfwerte {
        bestaetigt: bool,
        angebote: Vec<WizardKampfangebotDto>,
    },
    Ausruestung {
        bestaetigt: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[ts(as = "Option<_>", optional)]
        grundausruestung: Vec<WizardGrundausruestungDto>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        besitzwahl: Option<WizardBesitzwahlDto>,
    },
    Persoenlichkeit {
        name: String,
        aussehen: Option<String>,
        hintergrund: Option<String>,
        motivation: Option<String>,
    },
    Abschluss,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSchrittDto {
    pub schritt: Erstellungsschritt,
    pub nummer: u8,
    pub titel: String,
    pub status: WizardSchrittstatus,
    pub blockierende_anzahl: u16,
    pub warnungen_anzahl: u16,
    pub hinweise_anzahl: u16,
    pub formular: WizardFormularDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPruefergebnisDto {
    pub schritt: Erstellungsschritt,
    pub ergebnis: Pruefergebnis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSnapshotDto {
    #[serde(default)]
    #[ts(optional)]
    pub sitzungsrevision: Option<String>,
    pub heldenentwurf: Heldenentwurf,
    pub schritte: Vec<WizardSchrittDto>,
    pub pruefergebnisse: Vec<WizardPruefergebnisDto>,
    pub regelversion: String,
    pub paket_version: String,
    pub schema_version: u16,
    pub verworfene_folgeentscheidungen: Vec<VerworfeneFolgeentscheidung>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(tag = "schritt", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WizardAenderungDto {
    Paketauswahl {
        auswahl: WizardPaketaenderungDto,
    },
    Professionszeit {
        auswahl: WizardPaketaenderungDto,
        zeit: Option<Ausbildungszeit>,
    },
    Konzept {
        rolle: String,
        notizen: Option<String>,
        geschlecht: Geschlecht,
    },
    Rasse {
        id: KatalogId,
        wuerfe: BTreeMap<KatalogId, Vec<u16>>,
    },
    Kultur {
        id: KatalogId,
        fertigkeit: KatalogId,
    },
    Profession {
        id: KatalogId,
    },
    EigenschaftenUndSozialstatus {
        basiswerte: BTreeMap<Eigenschaft, i32>,
        sozialstatus: i32,
    },
    VorNachteileUndSonderfertigkeiten {
        veteran: bool,
        gebildet: Option<i32>,
        #[serde(default)]
        punkte_nachteile: BTreeMap<KatalogId, i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        besonderer_besitz_stufe: Option<i32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        sprachbegabung: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        freie_merkmale: Option<WizardMerkmalswahlDto>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ersatzverbilligungen: Option<Vec<WizardPaketentscheidungDto>>,
    },
    StartApFertigkeitenZauberUndAlter {
        alterswahl: Alterswahl,
    },
    TiergestaltenSteigern {
        alterswahl: Alterswahl,
        ziele: BTreeMap<KatalogId, WizardGestaltzielDto>,
    },
    LehrzauberSteigern {
        alterswahl: Alterswahl,
        ziele: BTreeMap<KatalogId, WizardLehrzielDto>,
    },
    TalentwerteSteigern {
        alterswahl: Alterswahl,
        ziele: BTreeMap<KatalogId, WizardLehrzielDto>,
    },
    RitualkenntnisSteigern {
        alterswahl: Alterswahl,
        talent: KatalogId,
        erwartet: i32,
        ziel: i32,
    },
    SpezialisierungSteigern {
        alterswahl: Alterswahl,
        talent: KatalogId,
        variante: KatalogId,
        steigern: bool,
    },
    AbgeleiteteWerte,
    Kampfwerte,
    Kampfwertaufteilung {
        aufteilungen: Vec<WizardKampfaufteilungDto>,
    },
    Ausruestung {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        besitzwahl: Option<WizardBesitzwahlaenderungDto>,
    },
    Persoenlichkeit {
        name: String,
        aussehen: Option<String>,
        hintergrund: Option<String>,
        motivation: Option<String>,
    },
}

impl WizardAenderungDto {
    pub fn erstellungsschritt(&self) -> Erstellungsschritt {
        match self {
            Self::Paketauswahl { auswahl } => auswahl.bereich.schritt(),
            Self::Professionszeit { .. } => Erstellungsschritt::Profession,
            Self::Konzept { .. } => Erstellungsschritt::Konzept,
            Self::Rasse { .. } => Erstellungsschritt::Rasse,
            Self::Kultur { .. } => Erstellungsschritt::Kultur,
            Self::Profession { .. } => Erstellungsschritt::Profession,
            Self::EigenschaftenUndSozialstatus { .. } => {
                Erstellungsschritt::EigenschaftenUndSozialstatus
            }
            Self::VorNachteileUndSonderfertigkeiten { .. } => {
                Erstellungsschritt::VorNachteileUndSonderfertigkeiten
            }
            Self::StartApFertigkeitenZauberUndAlter { .. }
            | Self::TiergestaltenSteigern { .. }
            | Self::LehrzauberSteigern { .. }
            | Self::TalentwerteSteigern { .. }
            | Self::RitualkenntnisSteigern { .. }
            | Self::SpezialisierungSteigern { .. } => {
                Erstellungsschritt::StartApFertigkeitenZauberUndAlter
            }
            Self::AbgeleiteteWerte => Erstellungsschritt::AbgeleiteteWerte,
            Self::Kampfwerte | Self::Kampfwertaufteilung { .. } => Erstellungsschritt::Kampfwerte,
            Self::Ausruestung { .. } => Erstellungsschritt::Ausruestung,
            Self::Persoenlichkeit { .. } => Erstellungsschritt::Persoenlichkeit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum WizardAenderungsfehlercode {
    AuswahlGesperrt,
    VeralteteRevision,
    SitzungNichtBereit,
    ReferenzpfadNichtVerfuegbar,
    EingabeStrukturellUngueltig,
    KatalogeintragFehlt,
    KatalogartFalsch,
    Enginefehler,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardAenderungsfehlerDto {
    pub code: WizardAenderungsfehlercode,
    pub meldung: String,
    pub feldpfad: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WizardAenderungsantwortDto {
    Bereit {
        snapshot: Box<WizardSnapshotDto>,
        datei: HeldendateisitzungDto,
    },
    Fehler {
        fehler: WizardAenderungsfehlerDto,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HeldendateisitzungDto {
    pub dateiname: Option<String>,
    pub gebunden: bool,
    pub ungespeichert: bool,
    pub aus_sicherung: bool,
    pub migrationen: Vec<Migrationsschritt>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DokumentansichtDto {
    Wizard { snapshot: Box<WizardSnapshotDto> },
    HldAltbestand { altbestand: Box<HldAltbestand> },
    Eingeschraenkt { grund: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Heldendateiaktionsfehlercode {
    SitzungNichtBereit,
    PfadUngueltig,
    EndungUngueltig,
    DateiFehlt,
    DateiZuGross,
    DateiNichtLesbar,
    DateiUngueltig,
    RegelpaketAbweichend,
    VeralteteRevision,
    ZielExistiert,
    ZielNichtGueltig,
    ExternGeaendert,
    SpeicherpfadFehlt,
    Schreibfehler,
    AtomarerAustauschFehlgeschlagen,
    Enginefehler,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HeldendateiaktionsfehlerDto {
    pub code: Heldendateiaktionsfehlercode,
    pub meldung: String,
    pub pfaddetail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum HeldendateiaktionDto {
    Bereit {
        dokument: DokumentansichtDto,
        datei: HeldendateisitzungDto,
    },
    WiederherstellungVerfuegbar {
        fehler: HeldendateiaktionsfehlerDto,
        sicherungsname: String,
    },
    Fehler {
        fehler: HeldendateiaktionsfehlerDto,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum WizardInitialisierungsfehlercode {
    UmgebungsvariableFehlt,
    PfadUngueltig,
    DateiFehlt,
    DateiZuGross,
    DateiNichtLesbar,
    JsonUngueltig,
    PruefsummeAbweichend,
    RegeldatenInkonsistent,
    ReferenzpfadNichtVerfuegbar,
    Enginefehler,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardInitialisierungsfehlerDto {
    pub code: WizardInitialisierungsfehlercode,
    pub meldung: String,
    pub pfaddetail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WizardInitialisierungDto {
    Bereit {
        snapshot: Box<WizardSnapshotDto>,
        datei: HeldendateisitzungDto,
    },
    Eingeschraenkt {
        grund: String,
        datei: HeldendateisitzungDto,
    },
    Fehler {
        fehler: WizardInitialisierungsfehlerDto,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldAktionsfehlerDto {
    pub code: String,
    pub meldung: String,
    pub pfaddetail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum HldArchivanalyseAntwortDto {
    Bereit { analyse: HldArchivanalyse },
    Fehler { fehler: HldAktionsfehlerDto },
}

impl AppInfoDto {
    pub fn neu(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
        }
    }
}

pub fn schreibe_typescript_vertraege(output: &Path) -> Result<(), Vertragsfehler> {
    fs::create_dir_all(output)?;
    let config = Config::new().with_out_dir(output);
    Heldenentwurf::export_all(&config)?;
    Altersgrundgruppendokument::export_all(&config)?;
    Ausruestungsdokument::export_all(&config)?;
    Fertigkeitsdokument::export_all(&config)?;
    Rassendokument::export_all(&config)?;
    Kulturdokument::export_all(&config)?;
    Professionsdokument::export_all(&config)?;
    Merkmalsdokument::export_all(&config)?;
    Sonderfertigkeitsdokument::export_all(&config)?;
    Zauberdokument::export_all(&config)?;
    Repraesentationsdokument::export_all(&config)?;
    Liturgiedokument::export_all(&config)?;
    Ritualdokument::export_all(&config)?;
    Tierdokument::export_all(&config)?;
    Tierausbildungsdokument::export_all(&config)?;
    Tierfaehigkeitsdokument::export_all(&config)?;
    Vertrautenprofildokument::export_all(&config)?;
    Tierregeldokument::export_all(&config)?;

    Traditionsdokument::export_all(&config)?;
    Weihedokument::export_all(&config)?;
    Referenzdokument::export_all(&config)?;
    Regelpaket::export_all(&config)?;
    Heldendatei::export_all(&config)?;
    GeladeneHeldendatei::export_all(&config)?;
    HldArchivanalyse::export_all(&config)?;
    HldEintragsauswahl::export_all(&config)?;
    HldAenderung::export_all(&config)?;
    Entwurfsabgleich::export_all(&config)?;
    AppInfoDto::export_all(&config)?;
    HeldendokumentDto::export_all(&config)?;
    PdfoptionenDto::export_all(&config)?;
    AusgabeoptionenDto::export_all(&config)?;
    AusgabestatusDto::export_all(&config)?;
    AusgabeaktionDto::export_all(&config)?;
    PdfSpeicherzielDto::export_all(&config)?;
    PdfRenderfehlerDto::export_all(&config)?;
    DruckprojektionsfehlerDto::export_all(&config)?;
    WizardInitialisierungDto::export_all(&config)?;
    HldArchivanalyseAntwortDto::export_all(&config)?;
    HeldendateiaktionDto::export_all(&config)?;
    WizardAenderungDto::export_all(&config)?;
    WizardAenderungsantwortDto::export_all(&config)?;
    WizardVorschauAntwortDto::export_all(&config)?;
    McpStatusDto::export_all(&config)?;
    RegelpaketwechselDto::export_all(&config)?;
    // Mehrzeilige ts-rs-Deklarationen können Leerzeichen vor dem Umbruch
    // enthalten. Auch diese Ausgabe bleibt bytegenau und ohne Zeilenrest.
    for datei in dateien(output)?.into_keys() {
        if datei.extension().and_then(|extension| extension.to_str()) == Some("ts") {
            let pfad = output.join(datei);
            let text = fs::read_to_string(&pfad)?;
            let kanonisch = format!(
                "{}\n",
                text.lines()
                    .map(str::trim_end)
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            if text != kanonisch {
                fs::write(pfad, kanonisch)?;
            }
        }
    }
    schreibe_index(output)?;
    Ok(())
}

pub fn aktualisiere_typescript_vertraege(ziel: &Path) -> Result<(), Vertragsfehler> {
    pruefe_sicheres_ziel(ziel)?;
    let parent = ziel
        .parent()
        .ok_or_else(|| Vertragsfehler::UnsicheresZiel(ziel.to_path_buf()))?;
    fs::create_dir_all(parent)?;
    let temp = Builder::new()
        .prefix("contracts-generate-")
        .tempdir_in(parent)?;
    schreibe_typescript_vertraege(temp.path())?;

    if ziel.exists() {
        fs::remove_dir_all(ziel)?;
    }
    kopiere_verzeichnis(temp.path(), ziel)?;
    Ok(())
}

pub fn pruefe_typescript_vertraege(ziel: &Path) -> Result<(), Vertragsfehler> {
    let parent = ziel
        .parent()
        .ok_or_else(|| Vertragsfehler::UnsicheresZiel(ziel.to_path_buf()))?;
    let temp = Builder::new()
        .prefix("contracts-check-")
        .tempdir_in(parent)?;
    schreibe_typescript_vertraege(temp.path())?;
    vergleiche_verzeichnisse(temp.path(), ziel)
}

fn pruefe_sicheres_ziel(ziel: &Path) -> Result<(), Vertragsfehler> {
    if ziel.file_name().and_then(|name| name.to_str()) == Some("generated")
        && ziel
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            == Some("src")
    {
        Ok(())
    } else {
        Err(Vertragsfehler::UnsicheresZiel(ziel.to_path_buf()))
    }
}

fn schreibe_index(output: &Path) -> Result<(), Vertragsfehler> {
    let mut module = String::from(
        "// Diese Datei wird von heldenprogramm-contracts erzeugt. Nicht manuell bearbeiten.\n\n",
    );
    let mut typen = dateien(output)?
        .into_keys()
        .filter_map(|path| {
            (path.extension().and_then(|extension| extension.to_str()) == Some("ts"))
                .then(|| path.file_stem()?.to_str().map(str::to_owned))
                .flatten()
        })
        .filter(|name| name != "index")
        .collect::<Vec<_>>();
    typen.sort();
    typen.dedup();

    for typ in typen {
        module.push_str(&format!("export type {{ {typ} }} from \"./{typ}\";\n"));
    }
    fs::write(output.join("index.ts"), module)?;
    Ok(())
}

fn kopiere_verzeichnis(quelle: &Path, ziel: &Path) -> Result<(), Vertragsfehler> {
    fs::create_dir_all(ziel)?;
    for eintrag in fs::read_dir(quelle)? {
        let eintrag = eintrag?;
        let typ = eintrag.file_type()?;
        let zielpfad = ziel.join(eintrag.file_name());
        if typ.is_dir() {
            kopiere_verzeichnis(&eintrag.path(), &zielpfad)?;
        } else if typ.is_file() {
            fs::copy(eintrag.path(), zielpfad)?;
        }
    }
    Ok(())
}

fn vergleiche_verzeichnisse(erwartet: &Path, vorhanden: &Path) -> Result<(), Vertragsfehler> {
    let erwartete_dateien = dateien(erwartet)?;
    let vorhandene_dateien = dateien(vorhanden)?;
    let mut abweichungen = Vec::new();

    for (pfad, inhalt) in &erwartete_dateien {
        match vorhandene_dateien.get(pfad) {
            None => abweichungen.push(format!("fehlt: {}", pfad.display())),
            Some(vorhanden) if vorhanden != inhalt => {
                abweichungen.push(format!("abweichend: {}", pfad.display()))
            }
            Some(_) => {}
        }
    }
    for pfad in vorhandene_dateien.keys() {
        if !erwartete_dateien.contains_key(pfad) {
            abweichungen.push(format!("zusätzlich: {}", pfad.display()));
        }
    }

    if abweichungen.is_empty() {
        Ok(())
    } else {
        Err(Vertragsfehler::Abweichung(abweichungen))
    }
}

fn dateien(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, Vertragsfehler> {
    if !root.is_dir() {
        return Ok(BTreeMap::new());
    }
    let mut ergebnis = BTreeMap::new();
    sammle_dateien(root, root, &mut ergebnis)?;
    Ok(ergebnis)
}

fn sammle_dateien(
    root: &Path,
    verzeichnis: &Path,
    ergebnis: &mut BTreeMap<PathBuf, Vec<u8>>,
) -> Result<(), Vertragsfehler> {
    let mut eintraege = fs::read_dir(verzeichnis)?.collect::<Result<Vec<_>, _>>()?;
    eintraege.sort_by_key(fs::DirEntry::file_name);
    for eintrag in eintraege {
        let typ = eintrag.file_type()?;
        if typ.is_dir() {
            sammle_dateien(root, &eintrag.path(), ergebnis)?;
        } else if typ.is_file() {
            let relativ = eintrag
                .path()
                .strip_prefix(root)
                .map_err(|_| Vertragsfehler::UnsicheresZiel(eintrag.path()))?
                .to_path_buf();
            ergebnis.insert(relativ, fs::read(eintrag.path())?);
        }
    }
    Ok(())
}

#[derive(Debug)]
pub enum Vertragsfehler {
    Io(io::Error),
    Export(ts_rs::ExportError),
    UnsicheresZiel(PathBuf),
    Abweichung(Vec<String>),
}

impl std::fmt::Display for Vertragsfehler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "Dateifehler: {error}"),
            Self::Export(error) => write!(formatter, "TypeScript-Export fehlgeschlagen: {error}"),
            Self::UnsicheresZiel(path) => write!(
                formatter,
                "unsicheres Vertragsziel {}; erwartet wird ein Verzeichnis src/generated",
                path.display()
            ),
            Self::Abweichung(abweichungen) => write!(
                formatter,
                "generierte TypeScript-Verträge sind nicht aktuell:\n{}\nBitte `pnpm contracts:generate` ausführen.",
                abweichungen.join("\n")
            ),
        }
    }
}

impl std::error::Error for Vertragsfehler {}

impl From<io::Error> for Vertragsfehler {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<ts_rs::ExportError> for Vertragsfehler {
    fn from(error: ts_rs::ExportError) -> Self {
        Self::Export(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_enthaelt_transportwerte() {
        let info = AppInfoDto::neu("Heldenprogramm", "0.1.0");

        assert_eq!(info.name, "Heldenprogramm");
        assert_eq!(info.version, "0.1.0");
    }

    #[test]
    fn erkennt_geaenderte_fehlende_und_zusaetzliche_dateien() {
        let root = tempfile::tempdir().unwrap();
        let erwartet = root.path().join("erwartet");
        let vorhanden = root.path().join("vorhanden");
        fs::create_dir_all(&erwartet).unwrap();
        fs::create_dir_all(&vorhanden).unwrap();
        fs::write(erwartet.join("gleich.ts"), "gleich").unwrap();
        fs::write(erwartet.join("anders.ts"), "neu").unwrap();
        fs::write(erwartet.join("fehlt.ts"), "fehlt").unwrap();
        fs::write(vorhanden.join("gleich.ts"), "gleich").unwrap();
        fs::write(vorhanden.join("anders.ts"), "alt").unwrap();
        fs::write(vorhanden.join("extra.ts"), "extra").unwrap();

        let error = vergleiche_verzeichnisse(&erwartet, &vorhanden).unwrap_err();
        let text = error.to_string();
        assert!(text.contains("abweichend: anders.ts"));
        assert!(text.contains("fehlt: fehlt.ts"));
        assert!(text.contains("zusätzlich: extra.ts"));
    }

    #[test]
    fn wiederholte_erzeugung_ist_bytegleich() {
        let root = tempfile::tempdir().unwrap();
        let erste = root.path().join("erste");
        let zweite = root.path().join("zweite");

        schreibe_typescript_vertraege(&erste).unwrap();
        schreibe_typescript_vertraege(&zweite).unwrap();

        vergleiche_verzeichnisse(&erste, &zweite).unwrap();
    }
}
