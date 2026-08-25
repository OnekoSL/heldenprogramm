use std::{fmt, str};

use heldenprogramm_domain::{Heldenentwurf, Regelversion};
use heldenprogramm_rule_data::{Regelpaketmanifest, Regelpaketpruefsumme, Regelpaketversion};
use serde::{de::IgnoredAny, Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(transparent)]
pub struct Heldendateiformatversion(u16);

impl Heldendateiformatversion {
    pub const V1: Self = Self(1);

    pub const fn wert(self) -> u16 {
        self.0
    }
}

impl<'de> Deserialize<'de> for Heldendateiformatversion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        match u16::deserialize(deserializer)? {
            1 => Ok(Self::V1),
            _ => Err(serde::de::Error::custom("format_version muss 1 sein")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketreferenz {
    pub format_version: u16,
    pub regelversion: Regelversion,
    pub paket_version: Regelpaketversion,
    pub schema_version: u16,
    pub pruefsumme: Regelpaketpruefsumme,
}

impl Regelpaketreferenz {
    pub fn aus_manifest(manifest: &Regelpaketmanifest) -> Self {
        Self {
            format_version: manifest.format_version.wert(),
            regelversion: manifest.regelversion.clone(),
            paket_version: manifest.paket_version.clone(),
            schema_version: manifest.schema_version.wert(),
            pruefsumme: manifest.pruefsumme.clone(),
        }
    }

    pub fn pruefe_manifest(
        &self,
        manifest: &Regelpaketmanifest,
    ) -> Result<(), Regelpaketabweichung> {
        let mut felder = Vec::new();
        if self.format_version != manifest.format_version.wert() {
            felder.push(Regelpaketfeld::FormatVersion);
        }
        if self.regelversion != manifest.regelversion {
            felder.push(Regelpaketfeld::Regelversion);
        }
        if self.paket_version != manifest.paket_version {
            felder.push(Regelpaketfeld::PaketVersion);
        }
        if self.schema_version != manifest.schema_version.wert() {
            felder.push(Regelpaketfeld::SchemaVersion);
        }
        if self.pruefsumme != manifest.pruefsumme {
            felder.push(Regelpaketfeld::Pruefsumme);
        }
        if felder.is_empty() {
            Ok(())
        } else {
            Err(Regelpaketabweichung { felder })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Regelpaketfeld {
    FormatVersion,
    Regelversion,
    PaketVersion,
    SchemaVersion,
    Pruefsumme,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Regelpaketabweichung {
    pub felder: Vec<Regelpaketfeld>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Heldendatei {
    pub format_version: Heldendateiformatversion,
    pub regelpaket: Regelpaketreferenz,
    pub heldenentwurf: Heldenentwurf,
}

impl Heldendatei {
    pub fn neu(
        heldenentwurf: Heldenentwurf,
        manifest: &Regelpaketmanifest,
    ) -> Result<Self, Heldendateifehler> {
        let datei = Self {
            format_version: Heldendateiformatversion::V1,
            regelpaket: Regelpaketreferenz::aus_manifest(manifest),
            heldenentwurf,
        };
        datei.pruefe_konsistenz()?;
        Ok(datei)
    }

    pub fn pruefe_regelpaket(
        &self,
        manifest: &Regelpaketmanifest,
    ) -> Result<(), Heldendateifehler> {
        self.regelpaket
            .pruefe_manifest(manifest)
            .map_err(Heldendateifehler::Regelpaketabweichung)
    }

    fn pruefe_konsistenz(&self) -> Result<(), Heldendateifehler> {
        if self.regelpaket.regelversion == self.heldenentwurf.regelversion {
            Ok(())
        } else {
            Err(Heldendateifehler::WiderspruechlicheRegelversion {
                held: self.heldenentwurf.regelversion.clone(),
                regelpaket: self.regelpaket.regelversion.clone(),
            })
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Migrationsschritt {
    pub von: u16,
    pub nach: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct GeladeneHeldendatei {
    pub dokument: Heldendatei,
    pub migrationen: Vec<Migrationsschritt>,
}

#[derive(Deserialize)]
struct Versionskopf {
    #[serde(default)]
    format_version: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldendateiV0 {
    format_version: Nullversion,
    regelpaket_format_version: u16,
    regelversion: Regelversion,
    paket_version: Regelpaketversion,
    regelpaket_schema_version: u16,
    regelpaket_pruefsumme: Regelpaketpruefsumme,
    heldenentwurf: Heldenentwurf,
}

#[derive(Deserialize)]
#[serde(transparent)]
struct Nullversion(u16);

impl Nullversion {
    fn pruefe(self) -> Result<(), Heldendateifehler> {
        if self.0 == 0 {
            Ok(())
        } else {
            Err(Heldendateifehler::UngueltigeVersionsstruktur {
                format_version: 0,
                detail: "v0-Dokument muss format_version 0 enthalten".to_owned(),
            })
        }
    }
}

pub fn lade_heldendatei(bytes: &[u8]) -> Result<GeladeneHeldendatei, Heldendateifehler> {
    let source = str::from_utf8(bytes).map_err(|_| Heldendateifehler::UngueltigesUtf8)?;
    serde_json::from_str::<IgnoredAny>(source)
        .map_err(|error| Heldendateifehler::UngueltigesJson(error.to_string()))?;
    let kopf = serde_json::from_str::<Versionskopf>(source)
        .map_err(|error| Heldendateifehler::UngueltigeFormatversion(error.to_string()))?;
    let format_version = kopf
        .format_version
        .ok_or(Heldendateifehler::FehlendeFormatversion)?;

    let geladen = match format_version {
        0 => migriere_v0(parse_version::<HeldendateiV0>(source, 0)?)?,
        1 => GeladeneHeldendatei {
            dokument: parse_version::<Heldendatei>(source, 1)?,
            migrationen: Vec::new(),
        },
        gefunden => {
            return Err(Heldendateifehler::NichtUnterstuetzteFormatversion {
                gefunden,
                aktuell: Heldendateiformatversion::V1.wert(),
            });
        }
    };
    geladen.dokument.pruefe_konsistenz()?;
    Ok(geladen)
}

fn parse_version<'a, T: Deserialize<'a>>(
    source: &'a str,
    format_version: u16,
) -> Result<T, Heldendateifehler> {
    serde_json::from_str(source).map_err(|error| Heldendateifehler::UngueltigeVersionsstruktur {
        format_version,
        detail: error.to_string(),
    })
}

fn migriere_v0(alt: HeldendateiV0) -> Result<GeladeneHeldendatei, Heldendateifehler> {
    alt.format_version.pruefe()?;
    Ok(GeladeneHeldendatei {
        dokument: Heldendatei {
            format_version: Heldendateiformatversion::V1,
            regelpaket: Regelpaketreferenz {
                format_version: alt.regelpaket_format_version,
                regelversion: alt.regelversion,
                paket_version: alt.paket_version,
                schema_version: alt.regelpaket_schema_version,
                pruefsumme: alt.regelpaket_pruefsumme,
            },
            heldenentwurf: alt.heldenentwurf,
        },
        migrationen: vec![Migrationsschritt { von: 0, nach: 1 }],
    })
}

pub fn serialisiere_heldendatei(dokument: &Heldendatei) -> Result<Vec<u8>, Heldendateifehler> {
    dokument.pruefe_konsistenz()?;
    let mut bytes = serde_json::to_vec_pretty(dokument)
        .map_err(|error| Heldendateifehler::Serialisierung(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heldendateifehler {
    UngueltigesUtf8,
    UngueltigesJson(String),
    FehlendeFormatversion,
    UngueltigeFormatversion(String),
    NichtUnterstuetzteFormatversion {
        gefunden: u64,
        aktuell: u16,
    },
    UngueltigeVersionsstruktur {
        format_version: u16,
        detail: String,
    },
    WiderspruechlicheRegelversion {
        held: Regelversion,
        regelpaket: Regelversion,
    },
    Regelpaketabweichung(Regelpaketabweichung),
    Serialisierung(String),
}

impl fmt::Display for Heldendateifehler {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UngueltigesUtf8 => formatter.write_str("Heldendatei ist kein gültiges UTF-8"),
            Self::UngueltigesJson(detail) => {
                write!(formatter, "Heldendatei ist kein gültiges JSON: {detail}")
            }
            Self::FehlendeFormatversion => {
                formatter.write_str("Heldendatei enthält keine format_version")
            }
            Self::UngueltigeFormatversion(detail) => {
                write!(formatter, "format_version ist ungültig: {detail}")
            }
            Self::NichtUnterstuetzteFormatversion { gefunden, aktuell } => write!(
                formatter,
                "format_version {gefunden} wird nicht unterstützt; aktuell ist {aktuell}"
            ),
            Self::UngueltigeVersionsstruktur {
                format_version,
                detail,
            } => write!(
                formatter,
                "Heldendatei v{format_version} ist ungültig: {detail}"
            ),
            Self::WiderspruechlicheRegelversion { held, regelpaket } => write!(
                formatter,
                "Regelversion des Helden ({}) widerspricht dem Regelpaket ({})",
                held.as_str(),
                regelpaket.as_str()
            ),
            Self::Regelpaketabweichung(abweichung) => write!(
                formatter,
                "Regelpaket weicht in folgenden Feldern ab: {:?}",
                abweichung.felder
            ),
            Self::Serialisierung(detail) => write!(
                formatter,
                "Heldendatei kann nicht serialisiert werden: {detail}"
            ),
        }
    }
}

impl std::error::Error for Heldendateifehler {}
