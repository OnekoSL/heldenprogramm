use super::*;
use schemars::JsonSchema;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct McpStatusDto {
    pub aktiv: bool,
    pub konfiguration: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct McpPruefungseingabeDto {
    /// Sitzungsrevision aus held_lesen; Änderungen an einem älteren Stand werden abgewiesen.
    pub basisrevision: String,
    /// Vollständige Eingaben eines Erstellungsschritts. Nicht geänderte Eingaben erhalten.
    pub aenderung: WizardAenderungDto,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct McpUebernahmeeingabeDto {
    /// Einmalige ID aus aenderung_pruefen für genau diese Änderung und Sitzungsrevision.
    pub pruefung_id: String,
}
