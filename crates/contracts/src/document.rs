//! Rendererunabhängiger Druckvertrag v1. Keine persistierten Heldenzustände.
use crate::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub enum Druckvertragsversion {
    #[serde(rename = "1")]
    V1,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckoptionenDto {
    pub hintergrund: bool,
    pub ausgabedatum: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DruckwertDto<T> {
    Bekannt { wert: T },
    Vorlaeufig { wert: T, hinweise: Vec<String> },
    Unbekannt { grund: String },
    NichtAnwendbar { grund: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Druckeinheit {
    Punkte,
    Gp,
    Ap,
    Jahre,
    Zentimeter,
    Stein,
    Silbertaler,
    Stueck,
    SchrittProAktion,
}

/// Herkunft mit Domänenpfad oder Katalogidentität; niemals ein Dateisystempfad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckherkunftDto {
    pub pfad: String,
    pub quellen: Vec<Quellenreferenz>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckfeldDto<T> {
    pub id: String,
    pub beschriftung: String,
    pub einheit: Option<Druckeinheit>,
    pub wert: DruckwertDto<T>,
    pub herkunft: Vec<DruckherkunftDto>,
    pub schreibfeld: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckwertezeileDto {
    pub id: String,
    pub beschriftung: String,
    pub basiswert: DruckfeldDto<Fachzahl>,
    pub modifikatoren: DruckfeldDto<Vec<Wertbeitrag>>,
    pub endwert: DruckfeldDto<Fachzahl>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckauswahlDto {
    pub id: String,
    pub name: DruckfeldDto<String>,
    pub varianten: Vec<DruckfeldDto<String>>,
    pub grund: Option<WeitereProfessionsgrund>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckmerkmalDto {
    pub id: String,
    pub name: DruckfeldDto<String>,
    pub auspraegung: Merkmalsauspraegung,
    pub art: Merkmalsart,
    pub magisch: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DrucksonderfertigkeitDto {
    pub id: String,
    pub name: DruckfeldDto<String>,
    pub variante: Option<DruckfeldDto<String>>,
    pub kategorie: Option<Sonderfertigkeitskategorie>,
    pub einsetzbar: DruckfeldDto<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckstammdatenDto {
    pub texte: Vec<DruckfeldDto<String>>,
    pub zahlen: Vec<DruckfeldDto<Fachzahl>>,
    pub auswahlen: Vec<DruckauswahlDto>,
    pub eigenschaften: Vec<DruckwertezeileDto>,
    pub ressourcen: Vec<DruckwertezeileDto>,
    pub merkmale: Vec<DruckmerkmalDto>,
    pub sonderfertigkeiten: Vec<DrucksonderfertigkeitDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Druckfertigkeitsgruppe {
    Gaben,
    Kampf,
    Koerper,
    Gesellschaft,
    Natur,
    Wissen,
    Handwerk,
    Sprache,
    Schrift,
    UebernatuerlicheBegabung,
    Ritualkenntnis,
    Liturgiekenntnis,
    Ungeklaert,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DruckprobeDto {
    Eigenschaften {
        eigenschaften: Vec<RegelEigenschaft>,
    },
    Ritualabhaengig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckfertigkeitDto {
    pub id: String,
    pub gruppe: Druckfertigkeitsgruppe,
    pub basis_talent: bool,
    pub name: DruckfeldDto<String>,
    pub wert: DruckfeldDto<i32>,
    pub probe: DruckfeldDto<DruckprobeDto>,
    pub spalte: DruckfeldDto<Steigerungsspalte>,
    pub behinderungsregel: DruckfeldDto<EffektiveBehinderung>,
    pub komplexitaet: DruckfeldDto<u16>,
    pub sprachrolle: DruckfeldDto<Sprachrolle>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckzauberDto {
    pub id: String,
    pub hauszauber: bool,
    pub name: DruckfeldDto<String>,
    pub repraesentation: DruckfeldDto<String>,
    pub probe: DruckfeldDto<String>,
    pub spalte: DruckfeldDto<Steigerungsspalte>,
    pub wert: DruckfeldDto<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckkampfzeileDto {
    pub id: String,
    pub name: DruckfeldDto<String>,
    pub modus: Kampfmodus,
    pub talentwert: DruckfeldDto<i32>,
    pub at_anteil: DruckfeldDto<i32>,
    pub pa_anteil: DruckfeldDto<i32>,
    pub attacke: DruckfeldDto<i32>,
    pub parade: DruckfeldDto<i32>,
    pub fernkampf: DruckfeldDto<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckbesitzzeileDto {
    pub id: String,
    pub name: DruckfeldDto<String>,
    pub anzahl: DruckfeldDto<u32>,
    pub gesamtpreis: DruckfeldDto<Fachzahl>,
    pub notiz: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DruckbesitzDto {
    pub startbudget: Vec<DruckfeldDto<Fachzahl>>,
    pub startausruestung: Vec<DruckbesitzzeileDto>,
    pub einkaufsliste: Vec<DruckbesitzzeileDto>,
    pub besonderer_besitz: Vec<DruckbesitzzeileDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct DrucklueckeDto {
    pub feld_id: String,
    pub grund: String,
    pub folgeaufgabe: String,
    pub schreibfeld: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HeldendokumentDto {
    pub vertragsversion: Druckvertragsversion,
    pub sprache: String,
    pub held_id: HeldenId,
    pub regelpaket: Regelpaketreferenz,
    pub status: Heldenstatus,
    pub entwurf: bool,
    pub optionen: DruckoptionenDto,
    pub hinweise: Vec<Pruefergebnis>,
    pub stammdaten: DruckstammdatenDto,
    pub talente: Vec<DruckfertigkeitDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub zauber: Option<Vec<DruckzauberDto>>,
    pub kampf: Vec<DruckkampfzeileDto>,
    pub besitz: DruckbesitzDto,
    pub hintergrund: Vec<DruckfeldDto<String>>,
    pub luecken: Vec<DrucklueckeDto>,
    pub schreibbereiche: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum DruckprojektionsfehlerDto {
    AltbestandNichtUnterstuetzt,
    Paketabweichung { felder: Vec<Regelpaketfeld> },
    AuswertungFehlgeschlagen { detail: String },
}
