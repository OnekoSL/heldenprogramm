use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum WizardPaketbereich {
    Rasse,
    Kultur,
    Profession,
}

impl WizardPaketbereich {
    pub fn schritt(self) -> Erstellungsschritt {
        match self {
            Self::Rasse => Erstellungsschritt::Rasse,
            Self::Kultur => Erstellungsschritt::Kultur,
            Self::Profession => Erstellungsschritt::Profession,
        }
    }
}

#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct WizardKatalogschluesselDto {
    pub katalogart: Katalogart,
    pub id: KatalogId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum WizardAuswahlstatus {
    Passend,
    Offen,
    FreigabeErforderlich,
    Gesperrt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSonderfertigkeitsvarianteDto {
    pub id: KatalogId,
    pub anzeig_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketoptionDto {
    /// Für einen untergeordneten Suchtreffer die Basis und alle Varianten bis zum Ziel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub profilpfad: Vec<WizardKatalogschluesselDto>,
    /// Fachlich berechnete Vergabe dieser Wahl, ohne eigene Steigerungen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub startzauber_vorschau: Option<Box<Zauberzustand>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub sonderfertigkeitsvarianten: Vec<WizardSonderfertigkeitsvarianteDto>,
    pub schluessel: WizardKatalogschluesselDto,
    pub anzeig_name: String,
    pub kategorie: String,
    pub suchbegriffe: Vec<String>,
    pub basis_id: Option<KatalogId>,
    pub kosten_gp: Option<i32>,
    pub status: WizardAuswahlstatus,
    pub gruende: Vec<String>,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketentscheidungDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub sonderfertigkeitsvariante: Option<KatalogId>,
    pub ursprung: WizardKatalogschluesselDto,
    pub wahlgruppen_id: KatalogId,
    pub gewaehlt: Vec<WizardKatalogschluesselDto>,
    pub punkteverteilung: Option<BTreeMap<KatalogId, i32>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketwahlgruppeDto {
    pub ursprung: WizardKatalogschluesselDto,
    pub id: KatalogId,
    pub titel: String,
    pub minimum: u16,
    pub maximum: u16,
    pub verschieden: bool,
    pub punktebudget: Option<i32>,
    pub maximum_pro_option: Option<i32>,
    pub optionen: Vec<WizardPaketoptionDto>,
    pub aktuelle_wahl: WizardPaketentscheidungDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketaenderungDto {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub sonderfertigkeitsalternativen: BTreeMap<InstanzId, Option<KatalogId>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub sonderfertigkeitsbenennungen: BTreeMap<InstanzId, Option<String>>,
    pub bereich: WizardPaketbereich,
    pub eintrag: Option<WizardKatalogschluesselDto>,
    pub varianten: Vec<WizardKatalogschluesselDto>,
    pub paketwahlen: Vec<WizardPaketentscheidungDto>,
    pub wuerfe: BTreeMap<KatalogId, Vec<u16>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sonderfertigkeitswahlen: BTreeMap<InstanzId, Option<KatalogId>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sonderfertigkeitsbelege: BTreeMap<InstanzId, Option<Sonderfertigkeitslernbeleg>>,
    #[serde(default)]
    pub freigaben: Vec<WizardFreigabewahlDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardFreigabewahlDto {
    pub regel_id: RegelId,
    pub kontext: Entscheidungskontext,
    pub akzeptiert: bool,
    pub begruendung: String,
    pub entschieden_von: String,
    pub zeitpunkt: Zeitstempel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardFreigabeanlassDto {
    pub regel_id: RegelId,
    pub kontext: Entscheidungskontext,
    pub entscheidung: Option<WizardFreigabewahlDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardTalentgrenzenDto {
    pub merkmal: String,
    pub maximum: u8,
    pub belegt: usize,
    pub talente: Vec<WizardLerntalentDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub grundlagen: Vec<WizardLerntalentDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardLerntalentDto {
    pub talent: KatalogId,
    pub name: String,
    pub start: i32,
    pub wert: i32,
    pub ziele: Vec<i32>,
    pub ap: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardRitualkenntnisDto {
    pub talent: KatalogId,
    pub name: String,
    pub start: i32,
    pub wert: i32,
    pub maximum: i32,
    pub ap: i32,
    pub sperrgrund: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSpezialisierungDto {
    pub talent: KatalogId,
    pub variante: KatalogId,
    pub name: String,
    pub gebiet: String,
    pub start: i32,
    pub ziel: i32,
    pub ap: i32,
    pub gesteigert: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardTiergestaltDto {
    pub zauber: KatalogId,
    pub tierart: String,
    pub start: i32,
    pub wert: i32,
    pub maximum: Option<i32>,
    pub ap: i32,
    pub sperrgrund: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardGestaltzielDto {
    pub tierart: String,
    pub erwartet: i32,
    pub ziel: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardLehrzauberDto {
    pub id: KatalogId,
    pub anzeig_name: String,
    pub ap: i32,
    pub freigabe: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<_>", optional)]
    pub abgeraten: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<_>", optional)]
    pub selbststudium: bool,
    pub repraesentation: String,
    pub spalte: Steigerungsspalte,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WizardLehrzielDto {
    pub erwartet: i32,
    pub ziel: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardLehrsteigerungDto {
    pub zauber: KatalogId,
    pub name: String,
    pub repraesentation: String,
    pub eigene_repraesentation: bool,
    pub start: i32,
    pub hauszauber: bool,
    pub wert: i32,
    pub maximum: Option<i32>,
    pub aktivierung_ap: i32,
    pub steigerung_ap: i32,
    pub spalte: Steigerungsspalte,
    pub selbststudium: bool,
    pub sperrgrund: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardAusbildungszeitDto {
    pub profil: KatalogId,
    pub regel: HistorischeAusbildung,
    pub zeit: Option<Ausbildungszeit>,
    #[serde(default)]
    pub lehrzauber: Vec<WizardLehrzauberDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub lehrsteigerungen: Vec<WizardLehrsteigerungDto>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub bezeichnungen: BTreeMap<KatalogId, String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub gebundene_tierformen: Vec<KatalogId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardPaketformularDto {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub profilsuche: Vec<WizardPaketoptionDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub historische_ausbildung: Option<WizardAusbildungszeitDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<_>", optional)]
    pub sonderfertigkeitsalternativen: Vec<WizardSonderfertigkeitsalternativeDto>,
    pub kataloghinweis: Option<String>,
    pub bereich: WizardPaketbereich,
    pub optionen: Vec<WizardPaketoptionDto>,
    pub varianten: Vec<WizardPaketoptionDto>,
    pub gebundene_varianten: Vec<WizardKatalogschluesselDto>,
    pub wahlgruppen: Vec<WizardPaketwahlgruppeDto>,
    pub wuerfe: Vec<WizardWurfanforderungDto>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sonderfertigkeitswahlen: Vec<WizardSonderfertigkeitswahlDto>,
    pub voraussetzungen: Vec<Professionsanforderung>,
    pub wirkungen: Vec<String>,
    pub gp_kosten: Option<i32>,
    pub aktuelle_auswahl: WizardPaketaenderungDto,
    pub freigaben: Vec<WizardFreigabeanlassDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSonderfertigkeitswahlDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub freie_auspraegung: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub aktuelle_benennung: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<_>", optional)]
    pub reisebeleg_erlaubt: bool,
    pub instanz_id: InstanzId,
    pub titel: String,
    pub bindung_fest: bool,
    pub vergabe: Sonderfertigkeitsvergabeart,
    pub erworben: bool,
    pub optionen: Vec<WizardKatalogoptionDto>,
    pub aktuelle_variante: Option<KatalogId>,
    pub aufenthalt_minimum_monate: Option<u16>,
    pub aktueller_lernbeleg: Option<Sonderfertigkeitslernbeleg>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kontext: Option<WizardSonderfertigkeitskontextDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSonderfertigkeitsalternativeDto {
    pub instanz_id: InstanzId,
    pub beschreibung: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(as = "Option<_>", optional)]
    pub vergabe: Option<Sonderfertigkeitsvergabeart>,
    pub optionen: Vec<WizardKatalogoptionDto>,
    pub aktuelle_wahl: Option<KatalogId>,
    pub erworben: bool,
    pub quelle: Quellenreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct WizardSonderfertigkeitskontextDto {
    pub beschreibung: String,
    pub optionen: Vec<WizardKatalogoptionDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum WizardVorschauAntwortDto {
    Bereit {
        basisrevision: String,
        snapshot: Box<WizardSnapshotDto>,
    },
    Fehler {
        fehler: WizardAenderungsfehlerDto,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RegelpaketoptionDto {
    pub dateiname: String,
    pub referenz: Regelpaketreferenz,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RegelpaketdifferenzDto {
    pub bereich: String,
    pub vorher: String,
    pub nachher: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct RegelpaketwechselDto {
    pub basisrevision: String,
    pub ziel: RegelpaketoptionDto,
    pub bisher: Regelpaketreferenz,
    pub differenzen: Vec<RegelpaketdifferenzDto>,
    pub erneute_freigaben: usize,
    pub snapshot: Box<WizardSnapshotDto>,
}
