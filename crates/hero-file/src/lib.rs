use std::{collections::BTreeMap, fmt, str};

use heldenprogramm_domain::*;
use heldenprogramm_hld_import::HldAltbestand;
use heldenprogramm_rule_data::{Regelpaketmanifest, Regelpaketpruefsumme, Regelpaketversion};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(transparent)]
pub struct Heldendateiformatversion(u16);

impl Heldendateiformatversion {
    pub const V6: Self = Self(6);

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
            6 => Ok(Self::V6),
            _ => Err(serde::de::Error::custom("format_version muss 6 sein")),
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
    pub inhalt: Heldendateiinhalt,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Heldendateiinhalt {
    Heldenentwurf {
        regelpaket: Regelpaketreferenz,
        heldenentwurf: Box<Heldenentwurf>,
    },
    HldAltbestand {
        altbestand: Box<HldAltbestand>,
    },
}

impl Heldendatei {
    pub fn neu(
        heldenentwurf: Heldenentwurf,
        manifest: &Regelpaketmanifest,
    ) -> Result<Self, Heldendateifehler> {
        let datei = Self {
            format_version: Heldendateiformatversion::V6,
            inhalt: Heldendateiinhalt::Heldenentwurf {
                regelpaket: Regelpaketreferenz::aus_manifest(manifest),
                heldenentwurf: Box::new(heldenentwurf),
            },
        };
        datei.pruefe_konsistenz()?;
        Ok(datei)
    }

    pub fn pruefe_regelpaket(
        &self,
        manifest: &Regelpaketmanifest,
    ) -> Result<(), Heldendateifehler> {
        match &self.inhalt {
            Heldendateiinhalt::Heldenentwurf { regelpaket, .. } => regelpaket
                .pruefe_manifest(manifest)
                .map_err(Heldendateifehler::Regelpaketabweichung),
            Heldendateiinhalt::HldAltbestand { .. } => {
                Err(Heldendateifehler::AltbestandOhneRegelpaket)
            }
        }
    }

    pub fn aus_hld_altbestand(altbestand: HldAltbestand) -> Self {
        Self {
            format_version: Heldendateiformatversion::V6,
            inhalt: Heldendateiinhalt::HldAltbestand {
                altbestand: Box::new(altbestand),
            },
        }
    }

    pub fn heldenentwurf(&self) -> Option<&Heldenentwurf> {
        match &self.inhalt {
            Heldendateiinhalt::Heldenentwurf { heldenentwurf, .. } => Some(heldenentwurf),
            Heldendateiinhalt::HldAltbestand { .. } => None,
        }
    }

    pub fn heldenentwurf_mut(&mut self) -> Option<&mut Heldenentwurf> {
        match &mut self.inhalt {
            Heldendateiinhalt::Heldenentwurf { heldenentwurf, .. } => Some(heldenentwurf),
            Heldendateiinhalt::HldAltbestand { .. } => None,
        }
    }

    pub fn regelpaket(&self) -> Option<&Regelpaketreferenz> {
        match &self.inhalt {
            Heldendateiinhalt::Heldenentwurf { regelpaket, .. } => Some(regelpaket),
            Heldendateiinhalt::HldAltbestand { .. } => None,
        }
    }

    pub fn hld_altbestand(&self) -> Option<&HldAltbestand> {
        match &self.inhalt {
            Heldendateiinhalt::HldAltbestand { altbestand } => Some(altbestand),
            Heldendateiinhalt::Heldenentwurf { .. } => None,
        }
    }

    fn pruefe_konsistenz(&self) -> Result<(), Heldendateifehler> {
        match &self.inhalt {
            Heldendateiinhalt::Heldenentwurf {
                regelpaket,
                heldenentwurf,
            } if regelpaket.regelversion != heldenentwurf.regelversion => {
                Err(Heldendateifehler::WiderspruechlicheRegelversion {
                    held: heldenentwurf.regelversion.clone(),
                    regelpaket: regelpaket.regelversion.clone(),
                })
            }
            _ => Ok(()),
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
struct HeldendateiV2 {
    format_version: Zweiversion,
    regelpaket: Regelpaketreferenz,
    heldenentwurf: HeldenentwurfV2,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldendateiV3 {
    format_version: Dreiversion,
    regelpaket: Regelpaketreferenz,
    heldenentwurf: Heldenentwurf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldendateiV4 {
    #[serde(rename = "format_version")]
    _format_version: u16,
    inhalt: Heldendateiinhalt,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AuswahlenV2 {
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    rasse: Option<Katalogreferenz>,
    rassenvarianten: Vec<Katalogreferenz>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    kultur: Option<Katalogreferenz>,
    kulturvarianten: Vec<Katalogreferenz>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    profession: Option<Katalogreferenz>,
    professionsvarianten: Vec<Katalogreferenz>,
}

impl From<AuswahlenV2> for Auswahlen {
    fn from(alt: AuswahlenV2) -> Self {
        Self {
            rasse: alt.rasse,
            rassenvarianten: alt.rassenvarianten,
            kultur: alt.kultur,
            kulturvarianten: alt.kulturvarianten,
            profession: alt.profession,
            professionsvarianten: alt.professionsvarianten,
            professionshauptvariante: None,
            weitere_professionen: Vec::new(),
            paketwahlen: Vec::new(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AlterszustandV2 {
    grundgruppe: Katalogreferenz,
    minimum: Fachzahl,
    maximum: Fachzahl,
    zufallsformel: Formeltext,
    gewaehlt_oder_gewuerfelt: Fachzahl,
    modifikatoren: Vec<Wertbeitrag>,
    endalter: Fachzahl,
}

impl From<AlterszustandV2> for Alterszustand {
    fn from(alt: AlterszustandV2) -> Self {
        Self {
            grundgruppe: alt.grundgruppe,
            minimum: alt.minimum,
            maximum: alt.maximum,
            zufallsformel: alt.zufallsformel,
            wahl: Alterswahl::Frei {
                alter: alt.gewaehlt_oder_gewuerfelt,
            },
            modifikatoren: alt.modifikatoren,
            endalter: alt.endalter,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AusruestungV2 {
    professionspaket: Vec<Ausruestungsreferenz>,
    startkapital_silbertaler: i32,
    zusatzbudget_silbertaler: i32,
    kauefe: Vec<Ausruestungsposition>,
    restgeld_silbertaler: Fachzahl,
    besonderer_besitz: Vec<Ausruestungsreferenz>,
}

impl From<AusruestungV2> for Ausruestung {
    fn from(alt: AusruestungV2) -> Self {
        Self {
            professionspaket: alt.professionspaket,
            startkapital_silbertaler: alt.startkapital_silbertaler,
            zusatzbudget_silbertaler: alt.zusatzbudget_silbertaler,
            kauefe: alt.kauefe,
            restgeld_silbertaler: alt.restgeld_silbertaler,
            besonderer_besitz: alt
                .besonderer_besitz
                .into_iter()
                .map(|wert| BesondererBesitz::Gegenstand {
                    katalog: wert.katalog,
                })
                .collect(),
        }
    }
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
    auswahlen: Option<AuswahlenV2>,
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
    alter: Option<AlterszustandV2>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    abgeleitete_werte: Option<AbgeleiteteWerte>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    kampfwerte: Option<Vec<Kampfwert>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    ausruestung: Option<AusruestungV2>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    biografie: Option<Biografie>,
    entscheidungen: Vec<Entscheidung>,
    pruefergebnisse: Vec<Pruefergebnis>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HeldenentwurfV2 {
    id: HeldenId,
    regelversion: Regelversion,
    regelprofil: Regelprofil,
    status: Heldenstatus,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    geschlecht: Option<Geschlecht>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    konzept: Option<Konzept>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    auswahlen: Option<AuswahlenV2>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    eigenschaften: Option<BTreeMap<Eigenschaft, Wertzustand>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    sozialstatus: Option<Sozialstatus>,
    gp_konto: Punktekonto,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    vorteile: Option<Vec<Merkmalswahl>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    nachteile: Option<Vec<Merkmalswahl>>,
    sonderfertigkeiten: Vec<Sonderfertigkeitszustand>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    ap_konto: Option<Punktekonto>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    talente: Option<BTreeMap<KatalogId, Fertigkeitszustand>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    zauber: Option<BTreeMap<KatalogId, Zauberzustand>>,
    weitere_fertigkeiten: Vec<Fertigkeitszustand>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    alter: Option<AlterszustandV2>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    abgeleitete_werte: Option<AbgeleiteteWerte>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    kampfwerte: Option<Vec<Kampfwert>>,
    #[serde(deserialize_with = "heldenprogramm_domain::deserialize_required_option")]
    ausruestung: Option<AusruestungV2>,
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
            ausbildungszeit: None,
            id: alt.id,
            regelversion: alt.regelversion,
            regelprofil: alt.regelprofil,
            status: alt.status,
            geschlecht: None,
            aussehen: None,
            konzept: alt.konzept,
            auswahlen: alt.auswahlen.map(Into::into),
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
            alter: alt.alter.map(Into::into),
            abgeleitete_werte: alt.abgeleitete_werte,
            kampfwerte: alt.kampfwerte,
            ausruestung: alt.ausruestung.map(Into::into),
            biografie: alt.biografie,
            entscheidungen: alt.entscheidungen,
            pruefergebnisse: alt.pruefergebnisse,
        }
    }
}

impl From<HeldenentwurfV2> for Heldenentwurf {
    fn from(alt: HeldenentwurfV2) -> Self {
        Self {
            ausbildungszeit: None,
            id: alt.id,
            regelversion: alt.regelversion,
            regelprofil: alt.regelprofil,
            status: alt.status,
            geschlecht: alt.geschlecht,
            aussehen: None,
            konzept: alt.konzept,
            auswahlen: alt.auswahlen.map(Into::into),
            eigenschaften: alt.eigenschaften,
            sozialstatus: alt.sozialstatus,
            gp_konto: alt.gp_konto,
            vorteile: alt.vorteile,
            nachteile: alt.nachteile,
            sonderfertigkeiten: alt.sonderfertigkeiten,
            ap_konto: alt.ap_konto,
            talente: alt.talente,
            zauber: alt.zauber,
            weitere_fertigkeiten: alt.weitere_fertigkeiten,
            alter: alt.alter.map(Into::into),
            abgeleitete_werte: alt.abgeleitete_werte,
            kampfwerte: alt.kampfwerte,
            ausruestung: alt.ausruestung.map(Into::into),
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

#[derive(Deserialize)]
#[serde(transparent)]
struct Zweiversion(u16);

#[derive(Deserialize)]
#[serde(transparent)]
struct Dreiversion(u16);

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

impl Zweiversion {
    fn pruefe(self) -> Result<(), Heldendateifehler> {
        if self.0 == 2 {
            Ok(())
        } else {
            Err(Heldendateifehler::UngueltigeVersionsstruktur {
                format_version: 2,
                detail: "v2-Dokument muss format_version 2 enthalten".to_owned(),
            })
        }
    }
}

impl Dreiversion {
    fn pruefe(self) -> Result<(), Heldendateifehler> {
        if self.0 == 3 {
            Ok(())
        } else {
            Err(Heldendateifehler::UngueltigeVersionsstruktur {
                format_version: 3,
                detail: "v3-Dokument muss format_version 3 enthalten".to_owned(),
            })
        }
    }
}

// Die JSON-Vormigration darf doppelte Felder nicht stillschweigend auflösen.
struct EindeutigesJson;

impl<'de> Deserialize<'de> for EindeutigesJson {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Besucher;
        impl<'de> serde::de::Visitor<'de> for Besucher {
            type Value = EindeutigesJson;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("JSON ohne doppelte Felder")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Self::Value, A::Error> {
                let mut gesehen = std::collections::BTreeSet::new();
                while let Some(schluessel) = map.next_key::<String>()? {
                    if !gesehen.insert(schluessel) {
                        return Err(serde::de::Error::custom("Doppeltes JSON-Feld"));
                    }
                    map.next_value::<EindeutigesJson>()?;
                }
                Ok(EindeutigesJson)
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Self::Value, A::Error> {
                while seq.next_element::<EindeutigesJson>()?.is_some() {}
                Ok(EindeutigesJson)
            }
            fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(EindeutigesJson)
            }
            fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(EindeutigesJson)
            }
            fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(EindeutigesJson)
            }
            fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(EindeutigesJson)
            }
            fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(EindeutigesJson)
            }
            fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                Ok(EindeutigesJson)
            }
        }
        deserializer.deserialize_any(Besucher)
    }
}

pub fn lade_heldendatei(bytes: &[u8]) -> Result<GeladeneHeldendatei, Heldendateifehler> {
    let source = str::from_utf8(bytes).map_err(|_| Heldendateifehler::UngueltigesUtf8)?;
    serde_json::from_str::<EindeutigesJson>(source)
        .map_err(|error| Heldendateifehler::UngueltigesJson(error.to_string()))?;
    let kopf = serde_json::from_str::<Versionskopf>(source)
        .map_err(|error| Heldendateifehler::UngueltigeFormatversion(error.to_string()))?;
    let format_version = kopf
        .format_version
        .ok_or(Heldendateifehler::FehlendeFormatversion)?;

    // Alte Dateien haben keinen Aufenthaltsbeleg. Die Migration ergänzt nur
    // unbekannt (null); sie erfindet keine Monate und keine Anerkennung.
    let migrationsquelle;
    let source = if format_version < 6 {
        let mut json: serde_json::Value = serde_json::from_str(source)
            .map_err(|error| Heldendateifehler::UngueltigesJson(error.to_string()))?;
        let held = if json.get("inhalt").is_some() {
            json.get_mut("inhalt")
                .and_then(|inhalt| inhalt.get_mut("heldenentwurf"))
        } else {
            json.get_mut("heldenentwurf")
        };
        if let Some(werte) = held
            .and_then(|held| held.get_mut("sonderfertigkeiten"))
            .and_then(|sf| sf.as_array_mut())
        {
            for sf in werte {
                if let Some(objekt) = sf.as_object_mut() {
                    if objekt.contains_key("lernbeleg") {
                        return Err(Heldendateifehler::UngueltigesJson(
                            "Historische Sonderfertigkeit darf keinen Lernbeleg enthalten".into(),
                        ));
                    }
                    objekt.insert("lernbeleg".into(), serde_json::Value::Null);
                }
            }
        }
        if format_version == 5 {
            json["format_version"] = serde_json::json!(6);
        }
        migrationsquelle = serde_json::to_string(&json).expect("JSON-Wert");
        migrationsquelle.as_str()
    } else {
        source
    };
    let mut geladen = match format_version {
        0 => migriere_v0(parse_version::<HeldendateiV0>(source, 0)?)?,
        1 => migriere_v1(parse_version::<HeldendateiV1>(source, 1)?)?,
        2 => migriere_v2(parse_version::<HeldendateiV2>(source, 2)?)?,
        3 => migriere_v3(parse_version::<HeldendateiV3>(source, 3)?)?,
        4 => GeladeneHeldendatei {
            dokument: Heldendatei {
                format_version: Heldendateiformatversion::V6,
                inhalt: parse_version::<HeldendateiV4>(source, 4)?.inhalt,
            },
            migrationen: Vec::new(),
        },
        5 | 6 => GeladeneHeldendatei {
            dokument: parse_version::<Heldendatei>(source, 6)?,
            migrationen: Vec::new(),
        },
        gefunden => {
            return Err(Heldendateifehler::NichtUnterstuetzteFormatversion {
                gefunden,
                aktuell: Heldendateiformatversion::V6.wert(),
            });
        }
    };
    if format_version < 5 {
        if let Some(held) = geladen.dokument.heldenentwurf_mut() {
            // Ohne beweisbaren Anlass darf eine historische Freigabe nicht
            // übernommen werden. Die ursprünglichen Angaben bleiben lesbar.
            held.regelprofil.spielleiterentscheidungen.clear();
            for entscheidung in &mut held.entscheidungen {
                entscheidung.kontext = None;
            }
        }
        geladen
            .migrationen
            .push(Migrationsschritt { von: 4, nach: 5 });
    }
    if format_version < 6 {
        geladen
            .migrationen
            .push(Migrationsschritt { von: 5, nach: 6 });
    }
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
            Migrationsschritt { von: 2, nach: 3 },
            Migrationsschritt { von: 3, nach: 4 },
        ],
    })
}

fn migriere_v1(alt: HeldendateiV1) -> Result<GeladeneHeldendatei, Heldendateifehler> {
    alt.format_version.pruefe()?;
    Ok(GeladeneHeldendatei {
        dokument: migriere_v1_dokument(alt.regelpaket, alt.heldenentwurf),
        migrationen: vec![
            Migrationsschritt { von: 1, nach: 2 },
            Migrationsschritt { von: 2, nach: 3 },
            Migrationsschritt { von: 3, nach: 4 },
        ],
    })
}

fn migriere_v2(alt: HeldendateiV2) -> Result<GeladeneHeldendatei, Heldendateifehler> {
    alt.format_version.pruefe()?;
    Ok(GeladeneHeldendatei {
        dokument: heldenentwurf_dokument(alt.regelpaket, alt.heldenentwurf.into()),
        migrationen: vec![
            Migrationsschritt { von: 2, nach: 3 },
            Migrationsschritt { von: 3, nach: 4 },
        ],
    })
}

fn migriere_v3(alt: HeldendateiV3) -> Result<GeladeneHeldendatei, Heldendateifehler> {
    alt.format_version.pruefe()?;
    Ok(GeladeneHeldendatei {
        dokument: heldenentwurf_dokument(alt.regelpaket, alt.heldenentwurf),
        migrationen: vec![Migrationsschritt { von: 3, nach: 4 }],
    })
}

fn migriere_v1_dokument(
    regelpaket: Regelpaketreferenz,
    heldenentwurf: HeldenentwurfV1,
) -> Heldendatei {
    heldenentwurf_dokument(regelpaket, heldenentwurf.into())
}

fn heldenentwurf_dokument(
    regelpaket: Regelpaketreferenz,
    heldenentwurf: Heldenentwurf,
) -> Heldendatei {
    Heldendatei {
        format_version: Heldendateiformatversion::V6,
        inhalt: Heldendateiinhalt::Heldenentwurf {
            regelpaket,
            heldenentwurf: Box::new(heldenentwurf),
        },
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
    AltbestandOhneRegelpaket,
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
            Self::AltbestandOhneRegelpaket => {
                formatter.write_str("HLD-Altbestand besitzt bewusst keine Regelpaketbindung")
            }
            Self::Serialisierung(detail) => write!(
                formatter,
                "Heldendatei kann nicht serialisiert werden: {detail}"
            ),
        }
    }
}

impl std::error::Error for Heldendateifehler {}
