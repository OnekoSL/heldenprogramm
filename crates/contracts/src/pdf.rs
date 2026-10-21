use crate::*;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum PdfSeitenprofil {
    #[default]
    Einseitig,
    Duplex,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PdfoptionenDto {
    pub seitenprofil: PdfSeitenprofil,
    pub quellenanhang: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum PdfRenderfehlerDto {
    Vertragsabweichung { detail: String },
    RessourceFehlt { datei: String },
    RessourceAbweichend { datei: String },
    ZeichenNichtDarstellbar { zeichen: String },
    StartFehlgeschlagen,
    KompilierungFehlgeschlagen { detail: String },
    Zeitlimit,
    Abgebrochen,
    Dateifehler,
}

impl std::fmt::Display for PdfRenderfehlerDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PDF-Erzeugung fehlgeschlagen: {self:?}")
    }
}
impl std::error::Error for PdfRenderfehlerDto {}
