use std::{collections::BTreeMap, fmt, str};

use heldenprogramm_domain::*;
use heldenprogramm_rule_data::{Regelpaketmanifest, Regelpaketpruefsumme, Regelpaketversion};
use serde::{de::IgnoredAny, Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(transparent)]
pub struct Heldendateiformatversion(u16);

impl Heldendateiformatversion {
    pub const V2: Self = Self(2);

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
            2 => Ok(Self::V2),
            _ => Err(serde::de::Error::custom("format_version muss 2 sein")),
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
            format_version: Heldendateiformatversion::V2,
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
    heldenentwurf: HeldenentwurfV1,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldendateiV1 {
    format_version: Einsversion,
    regelpaket: Regelpaketreferenz,
    heldenentwurf: HeldenentwurfV1,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldenentwurfV1 {
    id: HeldenId,
    regelversion: Regelversion,
    regelprofil: Regelprofil,
    status: Heldenstatus,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    konzept: Option<Konzept>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    auswahlen: Option<Auswahlen>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    eigenschaften: Option<BTreeMap<Eigenschaft, Wertzustand>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    sozialstatus: Option<Sozialstatus>,
    gp_konto: PunktekontoV1,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    vorteile: Option<Vec<Merkmalswahl>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    nachteile: Option<Vec<Merkmalswahl>>,
    sonderfertigkeiten: Vec<Sonderfertigkeitszustand>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    ap_konto: Option<PunktekontoV1>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    talente: Option<BTreeMap<KatalogId, Fertigkeitszustand>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    zauber: Option<BTreeMap<KatalogId, Zauberzustand>>,
    weitere_fertigkeiten: Vec<Fertigkeitszustand>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    alter: Option<Alterszustand>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    abgeleitete_werte: Option<AbgeleiteteWerte>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    kampfwerte: Option<Vec<Kampfwert>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    ausruestung: Option<Ausruestung>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    biografie: Option<Biografie>,
    entscheidungen: Vec<Entscheidung>,
    pruefergebnisse: Vec<Pruefergebnis>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PunktekontoV1 {
    waehrung: Waehrung,
    startwert: i32,
    buchungen: Vec<BuchungV1>,
    saldo: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuchungV1 {
    id: BuchungsId,
    betrag: i32,
    kategorie: String,
    ursprung_id: UrsprungId,
    zahlungsart: Zahlungsart,
    quelle: Quellenreferenz,
}

impl From<BuchungV1> for Buchung {
    fn from(alt: BuchungV1) -> Self {
        Self {
            id: alt.id,
            betrag: alt.betrag,
            kategorie: alt.kategorie,
            ursprung_id: alt.ursprung_id,
            zahlungsart: alt.zahlungsart,
            quelle: alt.quelle,
            zweckbindung: None,
        }
    }
}

impl From<PunktekontoV1> for Punktekonto {
    fn from(alt: PunktekontoV1) -> Self {
        Self {
            waehrung: alt.waehrung,
            startwert: alt.startwert,
            buchungen: alt.buchungen.into_iter().map(Into::into).collect(),
            saldo: alt.saldo,
        }
    }
}

impl From<HeldenentwurfV1> for Heldenentwurf {
    fn from(alt: HeldenentwurfV1) -> Self {
        Self {
            id: alt.id,
            regelversion: alt.regelversion,
            regelprofil: alt.regelprofil,
            status: alt.status,
            geschlecht: None,
            konzept: alt.konzept,
            auswahlen: alt.auswahlen,
            eigenschaften: alt.eigenschaften,
            sozialstatus: alt.sozialstatus,
            gp_konto: alt.gp_konto.into(),
            vorteile: alt.vorteile,
            nachteile: alt.nachteile,
            sonderfertigkeiten: alt.sonderfertigkeiten,
            ap_konto: alt.ap_konto.map(Into::into),
            talente: alt.talente,
            zauber: alt.zauber,
            weitere_fertigkeiten: alt.weitere_fertigkeiten,
            alter: alt.alter,
            abgeleitete_werte: alt.abgeleitete_werte,
            kampfwerte: alt.kampfwerte,
            ausruestung: alt.ausruestung,
            biografie: alt.biografie,
            entscheidungen: alt.entscheidungen,
            pruefergebnisse: alt.pruefergebnisse,
        }
    }
}

#[derive(Deserialize)]
#[serde(transparent)]
struct Nullversion(u16);

#[derive(Deserialize)]
#[serde(transparent)]
struct Einsversion(u16);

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

impl Einsversion {
    fn pruefe(self) -> Result<(), Heldendateifehler> {
        if self.0 == 1 {
            Ok(())
        } else {
            Err(Heldendateifehler::UngueltigeVersionsstruktur {
                format_version: 1,
                detail: "v1-Dokument muss format_version 1 enthalten".to_owned(),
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
        1 => migriere_v1(parse_version::<HeldendateiV1>(source, 1)?)?,
        2 => GeladeneHeldendatei {
            dokument: parse_version::<Heldendatei>(source, 2)?,
            migrationen: Vec::new(),
        },
        gefunden => {
            return Err(Heldendateifehler::NichtUnterstuetzteFormatversion {
                gefunden,
                aktuell: Heldendateiformatversion::V2.wert(),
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
    let dokument = migriere_v1_dokument(
        Regelpaketreferenz {
            format_version: alt.regelpaket_format_version,
            regelversion: alt.regelversion,
            paket_version: alt.paket_version,
            schema_version: alt.regelpaket_schema_version,
            pruefsumme: alt.regelpaket_pruefsumme,
        },
        alt.heldenentwurf,
    );
    Ok(GeladeneHeldendatei {
        dokument,
        migrationen: vec![
            Migrationsschritt { von: 0, nach: 1 },
            Migrationsschritt { von: 1, nach: 2 },
        ],
    })
}

fn migriere_v1(alt: HeldendateiV1) -> Result<GeladeneHeldendatei, Heldendateifehler> {
    alt.format_version.pruefe()?;
    Ok(GeladeneHeldendatei {
        dokument: migriere_v1_dokument(alt.regelpaket, alt.heldenentwurf),
        migrationen: vec![Migrationsschritt { von: 1, nach: 2 }],
    })
}

fn migriere_v1_dokument(
    regelpaket: Regelpaketreferenz,
    heldenentwurf: HeldenentwurfV1,
) -> Heldendatei {
    Heldendatei {
        format_version: Heldendateiformatversion::V2,
        regelpaket,
        heldenentwurf: heldenentwurf.into(),
    }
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
