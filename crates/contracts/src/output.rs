//! Desktop output commands. These options are session state, never hero data.
use crate::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Ausgabeabschnitt {
    Stammdaten,
    Talente,
    Kampf,
    Besitz,
}
impl Ausgabeabschnitt {
    pub const ALLE: [Self; 4] = [Self::Stammdaten, Self::Talente, Self::Kampf, Self::Besitz];
    pub fn titel(self) -> &'static str {
        match self {
            Self::Stammdaten => "Stammdaten",
            Self::Talente => "Talente",
            Self::Kampf => "Kampf",
            Self::Besitz => "Besitz",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct AusgabeoptionenDto {
    pub dokument: DruckoptionenDto,
    pub pdf: PdfoptionenDto,
    pub abschnitte: Vec<Ausgabeabschnitt>,
}
impl Default for AusgabeoptionenDto {
    fn default() -> Self {
        Self {
            dokument: DruckoptionenDto::default(),
            pdf: PdfoptionenDto::default(),
            abschnitte: Ausgabeabschnitt::ALLE.to_vec(),
        }
    }
}
impl AusgabeoptionenDto {
    pub fn pruefe(&self) -> Result<(), AusgabefehlerDto> {
        if self.abschnitte.is_empty()
            || self
                .abschnitte
                .iter()
                .enumerate()
                .any(|(i, s)| self.abschnitte[..i].contains(s))
        {
            return Err(AusgabefehlerDto::Optionen { meldung: "Mindestens einen Kernabschnitt wählen; Abschnitte dürfen nicht mehrfach vorkommen.".into() });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct AusgabeseiteDto {
    pub nummer: u32,
    pub breite_mm: f64,
    pub hoehe_mm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct AusgabeauftragDto {
    pub id: String,
    pub revision: String,
    pub optionen: AusgabeoptionenDto,
    pub dateiname: String,
    pub pdf_sha256: String,
    pub seiten: Vec<AusgabeseiteDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum AusgabestatusDto {
    Laeuft {
        id: String,
        phase: String,
    },
    Bereit {
        auftrag: AusgabeauftragDto,
    },
    Fehler {
        id: String,
        fehler: AusgabefehlerDto,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum AusgabefehlerDto {
    SitzungNichtBereit,
    Veraltet,
    AuftragFehlt,
    Optionen { meldung: String },
    Projektion { fehler: DruckprojektionsfehlerDto },
    Pdf { fehler: PdfRenderfehlerDto },
    Windows { meldung: String },
    Datei { meldung: String },
    ZieldateiGeaendert,
    Abgebrochen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum AusgabeaktionDto {
    Gespeichert,
    AnWindowsUebergeben,
    Abgebrochen,
}

/// Opaque, single-use target authorisation. A path is never returned to page rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PdfSpeicherzielDto {
    pub token: String,
    pub vorhanden: bool,
}
