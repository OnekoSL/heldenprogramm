use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    io::{Cursor, Read},
};

use quick_xml::{events::Event, Reader, XmlVersion};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;
use zip::{CompressionMethod, ZipArchive};

pub const MAX_ARCHIV_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_EINTRAEGE: usize = 512;
pub const MAX_XML_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_ENTPACKT_BYTES: u64 = 128 * 1024 * 1024;
pub const MAX_KOMPRESSIONSVERHAELTNIS: u64 = 100;
pub const MAX_EINTRAGSNAME_ZEICHEN: usize = 255;
pub const MAX_XML_TIEFE: usize = 32;
pub const MAX_XML_KNOTEN: usize = 100_000;
pub const MAX_ATTRIBUTE: usize = 256;
pub const MAX_TEXT_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct HldSha256Pruefsumme(String);

impl HldSha256Pruefsumme {
    pub fn aus_bytes(bytes: &[u8]) -> Self {
        Self(hex(Sha256::digest(bytes).as_slice()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct HldHeldenId(String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct XmlName {
    pub lokal: String,
    pub namensraum: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct XmlAttribut {
    pub name: XmlName,
    pub wert: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum XmlKnoteninhalt {
    Element {
        name: XmlName,
        attribute: Vec<XmlAttribut>,
        kinder: Vec<XmlKnoten>,
    },
    Text {
        wert: String,
    },
    Cdata {
        wert: String,
    },
    Kommentar {
        wert: String,
    },
    Verarbeitungsanweisung {
        ziel: String,
        inhalt: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct XmlKnoten {
    pub id: String,
    pub inhalt: XmlKnoteninhalt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum HldBerichtsschweregrad {
    Hinweis,
    Warnung,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldImportberichtseintrag {
    pub code: String,
    pub schweregrad: HldBerichtsschweregrad,
    pub xml_pfad: String,
    pub quellwert: Option<String>,
    pub meldung: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldHerkunft {
    pub archivdateiname: String,
    pub archiv_pruefsumme: HldSha256Pruefsumme,
    pub eintragsname: String,
    pub eintrag_pruefsumme: HldSha256Pruefsumme,
    pub xml_version: Option<String>,
    pub legacy_key: String,
    pub regelsysteme: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldSemantischerBereich {
    pub id: String,
    pub titel: String,
    pub knoten_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldAltbestand {
    pub id: HldHeldenId,
    pub herkunft: HldHerkunft,
    pub xml_baum: XmlKnoten,
    pub bereiche: Vec<HldSemantischerBereich>,
    pub importbericht: Vec<HldImportberichtseintrag>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldEintragsvorschau {
    pub eintragsname: String,
    pub eintrag_pruefsumme: HldSha256Pruefsumme,
    pub importierbar: bool,
    pub anzeigename: Option<String>,
    pub xml_version: Option<String>,
    pub legacy_key: Option<String>,
    pub regelsysteme: Vec<String>,
    pub fehlercode: Option<String>,
    pub meldung: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldArchivanalyse {
    pub archiv_pruefsumme: HldSha256Pruefsumme,
    pub eintraege: Vec<HldEintragsvorschau>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct HldEintragsauswahl {
    pub archivdateiname: String,
    pub archiv_pruefsumme: HldSha256Pruefsumme,
    pub eintragsname: String,
    pub eintrag_pruefsumme: HldSha256Pruefsumme,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "art", rename_all = "kebab-case", deny_unknown_fields)]
pub enum HldAenderung {
    AttributAendern {
        knoten_id: String,
        name: XmlName,
        wert: String,
    },
    AttributEntfernen {
        knoten_id: String,
        name: XmlName,
    },
    TextAendern {
        knoten_id: String,
        wert: String,
    },
    KnotenEinfuegen {
        eltern_id: String,
        position: usize,
        knoten: XmlKnoten,
    },
    KnotenEntfernen {
        knoten_id: String,
    },
    KnotenVerschieben {
        knoten_id: String,
        neues_eltern_id: String,
        position: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HldImportfehler {
    ArchivZuGross,
    ArchivUngueltig(String),
    ZuVieleEintraege,
    UnsichererEintragsname(String),
    DoppelterEintragsname(String),
    VerzeichnisNichtErlaubt(String),
    KompressionNichtUnterstuetzt(String),
    VerschluesselungNichtErlaubt(String),
    EintragZuGross(String),
    EntpacktesLimitUeberschritten,
    KompressionsverhaeltnisUeberschritten(String),
    ArchivGeaendert,
    EintragGeaendert,
    EintragFehlt,
    XmlUngueltig(String),
    XmlGrenzeUeberschritten(String),
    DoctypeNichtErlaubt,
    HeldFehlt,
}

impl fmt::Display for HldImportfehler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArchivZuGross => f.write_str("HLD-Archiv überschreitet 64 MiB"),
            Self::ArchivUngueltig(d) => write!(f, "HLD-Archiv ist ungültig: {d}"),
            Self::ZuVieleEintraege => f.write_str("HLD-Archiv enthält mehr als 512 Einträge"),
            Self::UnsichererEintragsname(n) => write!(f, "unsicherer Archiveintrag: {n}"),
            Self::DoppelterEintragsname(n) => write!(f, "doppelter Archiveintrag: {n}"),
            Self::VerzeichnisNichtErlaubt(n) => write!(f, "Verzeichnis im HLD-Archiv: {n}"),
            Self::KompressionNichtUnterstuetzt(n) => {
                write!(f, "nicht unterstützte Kompression: {n}")
            }
            Self::VerschluesselungNichtErlaubt(n) => {
                write!(f, "verschlüsselter Archiveintrag: {n}")
            }
            Self::EintragZuGross(n) => write!(f, "XML-Eintrag überschreitet 4 MiB: {n}"),
            Self::EntpacktesLimitUeberschritten => {
                f.write_str("entpackte Gesamtgröße überschreitet 128 MiB")
            }
            Self::KompressionsverhaeltnisUeberschritten(n) => {
                write!(f, "Kompressionsverhältnis überschritten: {n}")
            }
            Self::ArchivGeaendert => f.write_str("HLD-Archiv wurde seit der Analyse verändert"),
            Self::EintragGeaendert => f.write_str("HLD-Eintrag wurde seit der Analyse verändert"),
            Self::EintragFehlt => f.write_str("ausgewählter HLD-Eintrag fehlt"),
            Self::XmlUngueltig(d) => write!(f, "XML ist ungültig: {d}"),
            Self::XmlGrenzeUeberschritten(d) => {
                write!(f, "XML-Sicherheitsgrenze überschritten: {d}")
            }
            Self::DoctypeNichtErlaubt => f.write_str("DOCTYPE ist in HLD-Dateien nicht erlaubt"),
            Self::HeldFehlt => f.write_str("XML enthält kein held-Element"),
        }
    }
}

impl std::error::Error for HldImportfehler {}

impl HldImportfehler {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::ArchivZuGross => "archiv-zu-gross",
            Self::ArchivUngueltig(_) => "archiv-ungueltig",
            Self::ZuVieleEintraege => "zu-viele-eintraege",
            Self::UnsichererEintragsname(_) => "unsicherer-eintragsname",
            Self::DoppelterEintragsname(_) => "doppelter-eintragsname",
            Self::VerzeichnisNichtErlaubt(_) => "verzeichnis-nicht-erlaubt",
            Self::KompressionNichtUnterstuetzt(_) => "kompression-nicht-unterstuetzt",
            Self::VerschluesselungNichtErlaubt(_) => "verschluesselung-nicht-erlaubt",
            Self::EintragZuGross(_) => "eintrag-zu-gross",
            Self::EntpacktesLimitUeberschritten => "entpacktes-limit-ueberschritten",
            Self::KompressionsverhaeltnisUeberschritten(_) => {
                "kompressionsverhaeltnis-ueberschritten"
            }
            Self::ArchivGeaendert => "archiv-geaendert",
            Self::EintragGeaendert => "eintrag-geaendert",
            Self::EintragFehlt => "eintrag-fehlt",
            Self::XmlUngueltig(_) => "xml-ungueltig",
            Self::XmlGrenzeUeberschritten(_) => "xml-grenze-ueberschritten",
            Self::DoctypeNichtErlaubt => "doctype-nicht-erlaubt",
            Self::HeldFehlt => "held-fehlt",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HldAenderungsfehler {
    WurzelUnveraenderlich,
    KnotenFehlt,
    KeinElement,
    KeinTextknoten,
    PositionUngueltig,
    Zyklus,
    DoppelteKnotenId,
    GrenzeUeberschritten,
}

impl fmt::Display for HldAenderungsfehler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HLD-Änderung ist ungültig: {self:?}")
    }
}

impl std::error::Error for HldAenderungsfehler {}

pub fn analysiere_hld_archiv(bytes: &[u8]) -> Result<HldArchivanalyse, HldImportfehler> {
    let archiv_pruefsumme = HldSha256Pruefsumme::aus_bytes(bytes);
    let eintraege = lese_archiv(bytes)?;
    let mut vorschauen = Vec::new();
    for (name, xml, pruefsumme) in eintraege {
        if name == "held.xml.tree" {
            continue;
        }
        match parse_held(&xml) {
            Ok(parsed) => vorschauen.push(HldEintragsvorschau {
                eintragsname: name,
                eintrag_pruefsumme: pruefsumme,
                importierbar: true,
                anzeigename: parsed.anzeigename,
                xml_version: parsed.xml_version,
                legacy_key: Some(parsed.legacy_key),
                regelsysteme: parsed.regelsysteme,
                fehlercode: None,
                meldung: None,
            }),
            Err(error) => vorschauen.push(HldEintragsvorschau {
                eintragsname: name,
                eintrag_pruefsumme: pruefsumme,
                importierbar: false,
                anzeigename: None,
                xml_version: None,
                legacy_key: None,
                regelsysteme: Vec::new(),
                fehlercode: Some(error.code().to_owned()),
                meldung: Some(error.to_string()),
            }),
        }
    }
    vorschauen.sort_by(|a, b| a.eintragsname.cmp(&b.eintragsname));
    Ok(HldArchivanalyse {
        archiv_pruefsumme,
        eintraege: vorschauen,
    })
}

pub fn importiere_hld_eintrag(
    bytes: &[u8],
    auswahl: &HldEintragsauswahl,
) -> Result<HldAltbestand, HldImportfehler> {
    let archiv_hash = HldSha256Pruefsumme::aus_bytes(bytes);
    if archiv_hash != auswahl.archiv_pruefsumme {
        return Err(HldImportfehler::ArchivGeaendert);
    }
    let (_, xml, eintrag_hash) = lese_archiv(bytes)?
        .into_iter()
        .find(|(name, _, _)| name == &auswahl.eintragsname)
        .ok_or(HldImportfehler::EintragFehlt)?;
    if eintrag_hash != auswahl.eintrag_pruefsumme {
        return Err(HldImportfehler::EintragGeaendert);
    }
    let parsed = parse_held(&xml)?;
    let id_seed = format!("{}:{}", parsed.legacy_key, eintrag_hash.as_str());
    Ok(HldAltbestand {
        id: HldHeldenId(format!(
            "hld-{}",
            &hex(Sha256::digest(id_seed.as_bytes()).as_slice())[..32]
        )),
        herkunft: HldHerkunft {
            archivdateiname: auswahl.archivdateiname.clone(),
            archiv_pruefsumme: archiv_hash,
            eintragsname: auswahl.eintragsname.clone(),
            eintrag_pruefsumme: eintrag_hash,
            xml_version: parsed.xml_version,
            legacy_key: parsed.legacy_key,
            regelsysteme: parsed.regelsysteme,
        },
        bereiche: projiziere_bereiche(&parsed.baum),
        xml_baum: parsed.baum,
        importbericht: parsed.bericht,
    })
}

pub fn wende_hld_aenderung_an(
    altbestand: &HldAltbestand,
    aenderung: HldAenderung,
) -> Result<HldAltbestand, HldAenderungsfehler> {
    let mut neu = altbestand.clone();
    let wurzel_id = neu.xml_baum.id.clone();
    match aenderung {
        HldAenderung::AttributAendern {
            knoten_id,
            name,
            wert,
        } => {
            let knoten =
                finde_mut(&mut neu.xml_baum, &knoten_id).ok_or(HldAenderungsfehler::KnotenFehlt)?;
            let XmlKnoteninhalt::Element { attribute, .. } = &mut knoten.inhalt else {
                return Err(HldAenderungsfehler::KeinElement);
            };
            if let Some(attribut) = attribute.iter_mut().find(|a| a.name == name) {
                attribut.wert = wert;
            } else {
                attribute.push(XmlAttribut { name, wert });
                attribute.sort_by(|a, b| {
                    a.name
                        .lokal
                        .cmp(&b.name.lokal)
                        .then(a.name.namensraum.cmp(&b.name.namensraum))
                });
            }
        }
        HldAenderung::AttributEntfernen { knoten_id, name } => {
            let knoten =
                finde_mut(&mut neu.xml_baum, &knoten_id).ok_or(HldAenderungsfehler::KnotenFehlt)?;
            let XmlKnoteninhalt::Element { attribute, .. } = &mut knoten.inhalt else {
                return Err(HldAenderungsfehler::KeinElement);
            };
            attribute.retain(|a| a.name != name);
        }
        HldAenderung::TextAendern { knoten_id, wert } => {
            pruefe_text(&wert)?;
            let knoten =
                finde_mut(&mut neu.xml_baum, &knoten_id).ok_or(HldAenderungsfehler::KnotenFehlt)?;
            match &mut knoten.inhalt {
                XmlKnoteninhalt::Text { wert: alt } | XmlKnoteninhalt::Cdata { wert: alt } => {
                    *alt = wert
                }
                _ => return Err(HldAenderungsfehler::KeinTextknoten),
            }
        }
        HldAenderung::KnotenEinfuegen {
            eltern_id,
            position,
            knoten,
        } => {
            pruefe_neuen_knoten(&neu.xml_baum, &knoten)?;
            let eltern =
                finde_mut(&mut neu.xml_baum, &eltern_id).ok_or(HldAenderungsfehler::KnotenFehlt)?;
            let XmlKnoteninhalt::Element { kinder, .. } = &mut eltern.inhalt else {
                return Err(HldAenderungsfehler::KeinElement);
            };
            if position > kinder.len() {
                return Err(HldAenderungsfehler::PositionUngueltig);
            }
            kinder.insert(position, knoten);
        }
        HldAenderung::KnotenEntfernen { knoten_id } => {
            if knoten_id == wurzel_id {
                return Err(HldAenderungsfehler::WurzelUnveraenderlich);
            }
            if entferne_knoten(&mut neu.xml_baum, &knoten_id).is_none() {
                return Err(HldAenderungsfehler::KnotenFehlt);
            }
        }
        HldAenderung::KnotenVerschieben {
            knoten_id,
            neues_eltern_id,
            position,
        } => {
            if knoten_id == wurzel_id {
                return Err(HldAenderungsfehler::WurzelUnveraenderlich);
            }
            if finde(&neu.xml_baum, &knoten_id).is_none()
                || finde(&neu.xml_baum, &neues_eltern_id).is_none()
            {
                return Err(HldAenderungsfehler::KnotenFehlt);
            }
            if finde(finde(&neu.xml_baum, &knoten_id).unwrap(), &neues_eltern_id).is_some() {
                return Err(HldAenderungsfehler::Zyklus);
            }
            let knoten = entferne_knoten(&mut neu.xml_baum, &knoten_id)
                .ok_or(HldAenderungsfehler::KnotenFehlt)?;
            let eltern = finde_mut(&mut neu.xml_baum, &neues_eltern_id)
                .ok_or(HldAenderungsfehler::KnotenFehlt)?;
            let XmlKnoteninhalt::Element { kinder, .. } = &mut eltern.inhalt else {
                return Err(HldAenderungsfehler::KeinElement);
            };
            if position > kinder.len() {
                return Err(HldAenderungsfehler::PositionUngueltig);
            }
            kinder.insert(position, knoten);
        }
    }
    neu.bereiche = projiziere_bereiche(&neu.xml_baum);
    Ok(neu)
}

fn lese_archiv(
    bytes: &[u8],
) -> Result<Vec<(String, Vec<u8>, HldSha256Pruefsumme)>, HldImportfehler> {
    if bytes.len() > MAX_ARCHIV_BYTES {
        return Err(HldImportfehler::ArchivZuGross);
    }
    let mut archiv = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| HldImportfehler::ArchivUngueltig(e.to_string()))?;
    if archiv.len() > MAX_EINTRAEGE {
        return Err(HldImportfehler::ZuVieleEintraege);
    }
    archiv
        .validate_header_consistency()
        .map_err(|e| HldImportfehler::ArchivUngueltig(e.to_string()))?;
    let mut namen = BTreeSet::new();
    let mut gesamt = 0u64;
    let mut ergebnis = Vec::new();
    for index in 0..archiv.len() {
        let datei = archiv
            .by_index_raw(index)
            .map_err(|e| HldImportfehler::ArchivUngueltig(e.to_string()))?;
        let name = datei
            .name()
            .map_err(|e| HldImportfehler::ArchivUngueltig(e.to_string()))?
            .into_owned();
        if datei.is_dir() {
            return Err(HldImportfehler::VerzeichnisNichtErlaubt(name));
        }
        pruefe_eintragsname(&name)?;
        if !namen.insert(name.to_ascii_lowercase()) {
            return Err(HldImportfehler::DoppelterEintragsname(name));
        }
        if !matches!(
            datei.compression(),
            CompressionMethod::Stored | CompressionMethod::Deflated
        ) {
            return Err(HldImportfehler::KompressionNichtUnterstuetzt(name));
        }
        if datei.encrypted() {
            return Err(HldImportfehler::VerschluesselungNichtErlaubt(name));
        }
        if datei.size() > MAX_XML_BYTES {
            return Err(HldImportfehler::EintragZuGross(name));
        }
        gesamt = gesamt
            .checked_add(datei.size())
            .ok_or(HldImportfehler::EntpacktesLimitUeberschritten)?;
        if gesamt > MAX_ENTPACKT_BYTES {
            return Err(HldImportfehler::EntpacktesLimitUeberschritten);
        }
        let komprimiert = datei.compressed_size().max(1);
        if datei.size() > komprimiert.saturating_mul(MAX_KOMPRESSIONSVERHAELTNIS) {
            return Err(HldImportfehler::KompressionsverhaeltnisUeberschritten(name));
        }
        drop(datei);
        let mut datei = archiv
            .by_index(index)
            .map_err(|e| HldImportfehler::ArchivUngueltig(e.to_string()))?;
        let mut xml = Vec::with_capacity(datei.size() as usize);
        datei
            .read_to_end(&mut xml)
            .map_err(|e| HldImportfehler::ArchivUngueltig(e.to_string()))?;
        let hash = HldSha256Pruefsumme::aus_bytes(&xml);
        ergebnis.push((name, xml, hash));
    }
    Ok(ergebnis)
}

fn pruefe_eintragsname(name: &str) -> Result<(), HldImportfehler> {
    if name.chars().count() > MAX_EINTRAGSNAME_ZEICHEN
        || name.is_empty()
        || name.contains('\0')
        || name.contains('\\')
        || name.starts_with('/')
        || name.split('/').any(|s| s == ".." || s.is_empty())
    {
        return Err(HldImportfehler::UnsichererEintragsname(name.to_owned()));
    }
    if !name.to_ascii_lowercase().ends_with(".xml") && name != "held.xml.tree" {
        return Err(HldImportfehler::UnsichererEintragsname(name.to_owned()));
    }
    Ok(())
}

struct ParsedHeld {
    baum: XmlKnoten,
    anzeigename: Option<String>,
    xml_version: Option<String>,
    legacy_key: String,
    regelsysteme: Vec<String>,
    bericht: Vec<HldImportberichtseintrag>,
}

fn parse_held(bytes: &[u8]) -> Result<ParsedHeld, HldImportfehler> {
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(false);
    let mut stack: Vec<XmlKnoten> = Vec::new();
    let mut root: Option<XmlKnoten> = None;
    let mut node_count = 0usize;
    let mut held_depth = None;
    let mut path_ordinals: Vec<usize> = Vec::new();
    loop {
        match reader
            .read_event()
            .map_err(|e| HldImportfehler::XmlUngueltig(e.to_string()))?
        {
            Event::Start(event) => {
                let name = xml_name(event.name().as_ref());
                if held_depth.is_none() && name.lokal.eq_ignore_ascii_case("held") {
                    held_depth = Some(stack.len());
                }
                if let Some(held_start) = held_depth {
                    if stack.len() - held_start >= MAX_XML_TIEFE {
                        return Err(HldImportfehler::XmlGrenzeUeberschritten(
                            "Tiefe 32".to_owned(),
                        ));
                    }
                    let attribute = parse_attribute(&event)?;
                    node_count += 1;
                    if node_count > MAX_XML_KNOTEN {
                        return Err(HldImportfehler::XmlGrenzeUeberschritten(
                            "100.000 Knoten".to_owned(),
                        ));
                    }
                    path_ordinals.push(stack.last().and_then(kinder_len).unwrap_or(0));
                    stack.push(XmlKnoten {
                        id: node_id(&path_ordinals, &name.lokal),
                        inhalt: XmlKnoteninhalt::Element {
                            name,
                            attribute,
                            kinder: Vec::new(),
                        },
                    });
                } else {
                    stack.push(XmlKnoten {
                        id: String::new(),
                        inhalt: XmlKnoteninhalt::Element {
                            name,
                            attribute: Vec::new(),
                            kinder: Vec::new(),
                        },
                    });
                }
            }
            Event::Empty(event) => {
                let name = xml_name(event.name().as_ref());
                if held_depth.is_some() || name.lokal.eq_ignore_ascii_case("held") {
                    let attribute = parse_attribute(&event)?;
                    let mut path = path_ordinals.clone();
                    path.push(stack.last().and_then(kinder_len).unwrap_or(0));
                    let knoten = XmlKnoten {
                        id: node_id(&path, &name.lokal),
                        inhalt: XmlKnoteninhalt::Element {
                            name: name.clone(),
                            attribute,
                            kinder: Vec::new(),
                        },
                    };
                    if held_depth.is_none() && name.lokal.eq_ignore_ascii_case("held") {
                        root = Some(knoten);
                    } else {
                        fuege_kind_an(&mut stack, knoten)?;
                    }
                    node_count += 1;
                    if node_count > MAX_XML_KNOTEN {
                        return Err(HldImportfehler::XmlGrenzeUeberschritten(
                            "100.000 Knoten".to_owned(),
                        ));
                    }
                }
            }
            Event::Text(event) => {
                if held_depth.is_some() {
                    let wert = event.xml_content(XmlVersion::default()).into_owned();
                    if !wert.is_empty() {
                        pruefe_text_import(&wert)?;
                        fuege_text(
                            &mut stack,
                            &path_ordinals,
                            XmlKnoteninhalt::Text { wert },
                            &mut node_count,
                        )?;
                    }
                }
            }
            Event::CData(event) => {
                if held_depth.is_some() {
                    let wert = event.xml_content(XmlVersion::default()).into_owned();
                    pruefe_text_import(&wert)?;
                    fuege_text(
                        &mut stack,
                        &path_ordinals,
                        XmlKnoteninhalt::Cdata { wert },
                        &mut node_count,
                    )?;
                }
            }
            Event::Comment(event) => {
                if held_depth.is_some() {
                    let wert = event.xml_content(XmlVersion::default()).into_owned();
                    pruefe_text_import(&wert)?;
                    fuege_text(
                        &mut stack,
                        &path_ordinals,
                        XmlKnoteninhalt::Kommentar { wert },
                        &mut node_count,
                    )?;
                }
            }
            Event::PI(event) => {
                if held_depth.is_some() {
                    let ziel = event.target().to_owned();
                    let inhalt = (!event.content().trim().is_empty())
                        .then(|| event.content().trim().to_owned());
                    fuege_text(
                        &mut stack,
                        &path_ordinals,
                        XmlKnoteninhalt::Verarbeitungsanweisung { ziel, inhalt },
                        &mut node_count,
                    )?;
                }
            }
            Event::GeneralRef(event) => {
                if held_depth.is_some() {
                    let name = event.as_ref();
                    let wert = match name {
                        "lt" => "<".to_owned(),
                        "gt" => ">".to_owned(),
                        "amp" => "&".to_owned(),
                        "apos" => "'".to_owned(),
                        "quot" => "\"".to_owned(),
                        _ => event
                            .resolve_char_ref()
                            .map_err(|e| HldImportfehler::XmlUngueltig(e.to_string()))?
                            .map(|c| c.to_string())
                            .ok_or_else(|| {
                                HldImportfehler::XmlUngueltig(format!(
                                    "unbekannte Entität &{name};"
                                ))
                            })?,
                    };
                    fuege_text(
                        &mut stack,
                        &path_ordinals,
                        XmlKnoteninhalt::Text { wert },
                        &mut node_count,
                    )?;
                }
            }
            Event::DocType(_) => return Err(HldImportfehler::DoctypeNichtErlaubt),
            Event::End(event) => {
                let name = xml_name(event.name().as_ref());
                let knoten = stack.pop().ok_or_else(|| {
                    HldImportfehler::XmlUngueltig("unerwartetes Endelement".to_owned())
                })?;
                if held_depth.is_some() {
                    path_ordinals.pop();
                }
                if name.lokal.eq_ignore_ascii_case("held") && held_depth.is_some() {
                    root = Some(knoten);
                    held_depth = None;
                } else if held_depth.is_some() {
                    fuege_kind_an(&mut stack, knoten)?;
                }
            }
            Event::Eof => break,
            Event::Decl(_) => {}
        }
    }
    let baum = root.ok_or(HldImportfehler::HeldFehlt)?;
    let attribute = sammle_attribute(&baum);
    let xml_version = attribute
        .get("Version")
        .or_else(|| attribute.get("version"))
        .cloned();
    let legacy_key = attribute
        .get("key")
        .or_else(|| attribute.get("Key"))
        .cloned()
        .unwrap_or_else(|| baum.id.clone());
    let anzeigename = finde_attributwert(&baum, &["name", "Name"]);
    let mut regelsysteme = sammle_regelsysteme(&baum);
    regelsysteme.sort();
    regelsysteme.dedup();
    let mut importbericht = Vec::new();
    if xml_version
        .as_deref()
        .is_some_and(|v| !(v.starts_with("4.7") || v.starts_with("5.0") || v == "5.5.3"))
    {
        importbericht.push(bericht(
            "UNBEKANNTE_XML_VERSION",
            "/held",
            xml_version.clone(),
            "Unbekannte XML-Version wird generisch erhalten.",
        ));
    }
    if regelsysteme
        .iter()
        .any(|r| !r.contains("DSA") && !r.contains("Myranor"))
    {
        importbericht.push(bericht(
            "UNBEKANNTES_REGELSYSTEM",
            "/held/basis/settings",
            regelsysteme.first().cloned(),
            "Unbekanntes Regelsystem wird generisch erhalten.",
        ));
    }
    importbericht.push(HldImportberichtseintrag {
        code: "SIGNATUR_NICHT_GEPRUEFT".to_owned(),
        schweregrad: HldBerichtsschweregrad::Hinweis,
        xml_pfad: "/helden/signature".to_owned(),
        quellwert: None,
        meldung: "XML-Signaturen werden nicht geprüft oder übernommen.".to_owned(),
    });
    sammle_generische_werte(&baum, "/held", &mut importbericht);
    Ok(ParsedHeld {
        baum,
        anzeigename,
        xml_version,
        legacy_key,
        regelsysteme,
        bericht: importbericht,
    })
}

fn parse_attribute(
    event: &quick_xml::events::BytesStart<'_>,
) -> Result<Vec<XmlAttribut>, HldImportfehler> {
    if event.attributes().count() > MAX_ATTRIBUTE {
        return Err(HldImportfehler::XmlGrenzeUeberschritten(
            "256 Attribute".to_owned(),
        ));
    }
    let mut ergebnis = Vec::new();
    for attribut in event.attributes() {
        let attribut = attribut.map_err(|e| HldImportfehler::XmlUngueltig(e.to_string()))?;
        let wert = attribut
            .normalized_value(XmlVersion::default())
            .map_err(|e| HldImportfehler::XmlUngueltig(e.to_string()))?
            .into_owned();
        pruefe_text_import(&wert)?;
        ergebnis.push(XmlAttribut {
            name: xml_name(attribut.key.as_ref()),
            wert,
        });
    }
    Ok(ergebnis)
}

fn xml_name(text: &str) -> XmlName {
    let lokal = text.rsplit(':').next().unwrap_or(text).to_owned();
    XmlName {
        lokal,
        namensraum: text.split_once(':').map(|(prefix, _)| prefix.to_owned()),
    }
}
fn node_id(path: &[usize], name: &str) -> String {
    format!(
        "xml-{}-{}",
        path.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join("-"),
        hex(Sha256::digest(name.as_bytes()).as_slice())[..8].to_owned()
    )
}
fn kinder_len(k: &XmlKnoten) -> Option<usize> {
    if let XmlKnoteninhalt::Element { kinder, .. } = &k.inhalt {
        Some(kinder.len())
    } else {
        None
    }
}
fn fuege_kind_an(stack: &mut [XmlKnoten], kind: XmlKnoten) -> Result<(), HldImportfehler> {
    let parent = stack
        .last_mut()
        .ok_or_else(|| HldImportfehler::XmlUngueltig("Knoten ohne Elternelement".to_owned()))?;
    if let XmlKnoteninhalt::Element { kinder, .. } = &mut parent.inhalt {
        kinder.push(kind);
        Ok(())
    } else {
        Err(HldImportfehler::XmlUngueltig(
            "ungültiger XML-Baum".to_owned(),
        ))
    }
}
fn fuege_text(
    stack: &mut [XmlKnoten],
    path: &[usize],
    inhalt: XmlKnoteninhalt,
    count: &mut usize,
) -> Result<(), HldImportfehler> {
    *count += 1;
    if *count > MAX_XML_KNOTEN {
        return Err(HldImportfehler::XmlGrenzeUeberschritten(
            "100.000 Knoten".to_owned(),
        ));
    }
    let mut p = path.to_vec();
    p.push(stack.last().and_then(kinder_len).unwrap_or(0));
    fuege_kind_an(
        stack,
        XmlKnoten {
            id: node_id(&p, "text"),
            inhalt,
        },
    )
}
fn pruefe_text_import(wert: &str) -> Result<(), HldImportfehler> {
    if wert.len() > MAX_TEXT_BYTES {
        Err(HldImportfehler::XmlGrenzeUeberschritten(
            "Textwert 1 MiB".to_owned(),
        ))
    } else {
        Ok(())
    }
}
fn pruefe_text(wert: &str) -> Result<(), HldAenderungsfehler> {
    if wert.len() > MAX_TEXT_BYTES {
        Err(HldAenderungsfehler::GrenzeUeberschritten)
    } else {
        Ok(())
    }
}
fn bericht(
    code: &str,
    pfad: &str,
    wert: Option<String>,
    meldung: &str,
) -> HldImportberichtseintrag {
    HldImportberichtseintrag {
        code: code.to_owned(),
        schweregrad: HldBerichtsschweregrad::Warnung,
        xml_pfad: pfad.to_owned(),
        quellwert: wert,
        meldung: meldung.to_owned(),
    }
}
fn sammle_generische_werte(
    knoten: &XmlKnoten,
    pfad: &str,
    bericht: &mut Vec<HldImportberichtseintrag>,
) {
    const BEKANNT: &[&str] = &[
        "held",
        "basis",
        "ausbildung",
        "ausbildungen",
        "eigenschaft",
        "eigenschaften",
        "vt",
        "vorteil",
        "nachteil",
        "sf",
        "sonderfertigkeit",
        "talentliste",
        "talent",
        "zauberliste",
        "zauber",
        "kampf",
        "kampfwerte",
        "ausruestung",
        "equipment",
        "gegenstand",
        "notiz",
        "notizen",
        "ereignis",
        "ereignisse",
        "event",
        "events",
        "settings",
        "setting",
        "rasse",
        "kultur",
        "profession",
        "geschlecht",
        "haarfarbe",
        "augenfarbe",
        "groesse",
        "gewicht",
        "geld",
        "ap",
        "name",
    ];
    let XmlKnoteninhalt::Element {
        name,
        attribute,
        kinder,
    } = &knoten.inhalt
    else {
        return;
    };
    let aktuell = if pfad == "/held" && name.lokal.eq_ignore_ascii_case("held") {
        pfad.to_owned()
    } else {
        format!("{pfad}/{}", name.lokal)
    };
    if !BEKANNT
        .iter()
        .any(|bekannt| name.lokal.eq_ignore_ascii_case(bekannt))
    {
        let quellwert = attribute
            .iter()
            .find(|wert| matches!(wert.name.lokal.as_str(), "name" | "value" | "wert"))
            .map(|wert| wert.wert.clone());
        bericht.push(HldImportberichtseintrag {
            code: "GENERISCH_ERHALTEN".to_owned(),
            schweregrad: HldBerichtsschweregrad::Hinweis,
            xml_pfad: aktuell.clone(),
            quellwert,
            meldung: "Unbekannte Struktur bleibt vollständig im technischen Baum editierbar."
                .to_owned(),
        });
    }
    for kind in kinder {
        sammle_generische_werte(kind, &aktuell, bericht);
    }
}
fn sammle_attribute(k: &XmlKnoten) -> BTreeMap<String, String> {
    match &k.inhalt {
        XmlKnoteninhalt::Element { attribute, .. } => attribute
            .iter()
            .map(|a| (a.name.lokal.clone(), a.wert.clone()))
            .collect(),
        _ => BTreeMap::new(),
    }
}
fn finde_attributwert(k: &XmlKnoten, namen: &[&str]) -> Option<String> {
    if let XmlKnoteninhalt::Element {
        attribute, kinder, ..
    } = &k.inhalt
    {
        for a in attribute {
            if namen.iter().any(|n| a.name.lokal.eq_ignore_ascii_case(n)) {
                return Some(a.wert.clone());
            }
        }
        for kind in kinder {
            if let Some(v) = finde_attributwert(kind, namen) {
                return Some(v);
            }
        }
    }
    None
}
fn sammle_regelsysteme(k: &XmlKnoten) -> Vec<String> {
    let mut out = Vec::new();
    sammle_regelsysteme_in(k, &mut out);
    out
}
fn sammle_regelsysteme_in(k: &XmlKnoten, out: &mut Vec<String>) {
    if let XmlKnoteninhalt::Element {
        name,
        attribute,
        kinder,
    } = &k.inhalt
    {
        if name.lokal.eq_ignore_ascii_case("setting") || name.lokal.eq_ignore_ascii_case("settings")
        {
            out.extend(
                attribute
                    .iter()
                    .map(|a| a.wert.clone())
                    .filter(|v| !v.trim().is_empty()),
            );
        }
        for c in kinder {
            sammle_regelsysteme_in(c, out)
        }
    }
}
fn projiziere_bereiche(root: &XmlKnoten) -> Vec<HldSemantischerBereich> {
    let definitionen = [
        ("stammdaten", "Stammdaten", ["basis"].as_slice()),
        (
            "ausbildungen",
            "Ausbildungen",
            ["ausbildungen", "ausbildung"].as_slice(),
        ),
        (
            "eigenschaften-ap",
            "Eigenschaften und AP",
            ["eigenschaften", "eigenschaft"].as_slice(),
        ),
        (
            "vor-nachteile",
            "Vor- und Nachteile",
            ["vt", "vorteile", "nachteile"].as_slice(),
        ),
        (
            "sonderfertigkeiten",
            "Sonderfertigkeiten",
            ["sf", "sonderfertigkeiten"].as_slice(),
        ),
        ("talente", "Talente", ["talentliste", "talente"].as_slice()),
        ("zauber", "Zauber", ["zauberliste", "zauber"].as_slice()),
        ("kampf", "Kampf", ["kampf"].as_slice()),
        (
            "ausruestung",
            "Ausrüstung",
            ["ausruestung", "equipment"].as_slice(),
        ),
        ("notizen", "Notizen", ["notiz", "notizen"].as_slice()),
        (
            "ereignisse",
            "Ereignisse",
            ["ereignisse", "events"].as_slice(),
        ),
    ];
    definitionen
        .into_iter()
        .map(|(id, titel, namen)| {
            let mut ids = Vec::new();
            sammle_namen(root, namen, &mut ids);
            HldSemantischerBereich {
                id: id.to_owned(),
                titel: titel.to_owned(),
                knoten_ids: ids,
            }
        })
        .collect()
}
fn sammle_namen(k: &XmlKnoten, namen: &[&str], out: &mut Vec<String>) {
    if let XmlKnoteninhalt::Element { name, kinder, .. } = &k.inhalt {
        if namen.iter().any(|n| name.lokal.eq_ignore_ascii_case(n)) {
            out.push(k.id.clone())
        }
        for c in kinder {
            sammle_namen(c, namen, out)
        }
    }
}
fn finde<'a>(k: &'a XmlKnoten, id: &str) -> Option<&'a XmlKnoten> {
    if k.id == id {
        return Some(k);
    }
    if let XmlKnoteninhalt::Element { kinder, .. } = &k.inhalt {
        for c in kinder {
            if let Some(v) = finde(c, id) {
                return Some(v);
            }
        }
    }
    None
}
fn finde_mut<'a>(k: &'a mut XmlKnoten, id: &str) -> Option<&'a mut XmlKnoten> {
    if k.id == id {
        return Some(k);
    }
    if let XmlKnoteninhalt::Element { kinder, .. } = &mut k.inhalt {
        for c in kinder {
            if let Some(v) = finde_mut(c, id) {
                return Some(v);
            }
        }
    }
    None
}
fn entferne_knoten(k: &mut XmlKnoten, id: &str) -> Option<XmlKnoten> {
    if let XmlKnoteninhalt::Element { kinder, .. } = &mut k.inhalt {
        if let Some(i) = kinder.iter().position(|c| c.id == id) {
            return Some(kinder.remove(i));
        }
        for c in kinder {
            if let Some(v) = entferne_knoten(c, id) {
                return Some(v);
            }
        }
    }
    None
}
fn pruefe_neuen_knoten(root: &XmlKnoten, neu: &XmlKnoten) -> Result<(), HldAenderungsfehler> {
    let mut ids = BTreeSet::new();
    sammle_ids(neu, &mut ids)?;
    if ids.iter().any(|id| finde(root, id).is_some()) {
        return Err(HldAenderungsfehler::DoppelteKnotenId);
    }
    Ok(())
}
fn sammle_ids(k: &XmlKnoten, ids: &mut BTreeSet<String>) -> Result<(), HldAenderungsfehler> {
    if !ids.insert(k.id.clone()) {
        return Err(HldAenderungsfehler::DoppelteKnotenId);
    }
    if let XmlKnoteninhalt::Element { kinder, .. } = &k.inhalt {
        for c in kinder {
            sammle_ids(c, ids)?
        }
    }
    Ok(())
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn archiv(eintraege: &[(&str, &[u8])]) -> Vec<u8> {
        let cursor = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(cursor);
        for (name, bytes) in eintraege {
            writer
                .start_file(
                    *name,
                    zip::write::SimpleFileOptions::default()
                        .compression_method(CompressionMethod::Deflated),
                )
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn analysiert_und_importiert_deterministisch() {
        let bytes=archiv(&[("held.xml",br#"<held Version="5.5.3" key="abc" name="Alrik"><basis><settings name="DSA 4.1"/></basis><talentliste><talent name="Klettern"/></talentliste></held>"#)]);
        let analyse = analysiere_hld_archiv(&bytes).unwrap();
        assert_eq!(analyse.eintraege.len(), 1);
        assert!(analyse.eintraege[0].importierbar);
        let auswahl = HldEintragsauswahl {
            archivdateiname: "helden.zip.hld".into(),
            archiv_pruefsumme: analyse.archiv_pruefsumme.clone(),
            eintragsname: "held.xml".into(),
            eintrag_pruefsumme: analyse.eintraege[0].eintrag_pruefsumme.clone(),
        };
        let a = importiere_hld_eintrag(&bytes, &auswahl).unwrap();
        let b = importiere_hld_eintrag(&bytes, &auswahl).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.herkunft.legacy_key, "abc");
    }

    #[test]
    fn defekter_held_verdeckt_gueltigen_nicht() {
        let bytes = archiv(&[
            ("kaputt.xml", b"<held>"),
            ("gut.xml", b"<held Version=\"9\" key=\"x\"/>"),
        ]);
        let analyse = analysiere_hld_archiv(&bytes).unwrap();
        assert_eq!(
            analyse.eintraege.iter().filter(|e| e.importierbar).count(),
            1
        );
    }

    #[test]
    fn lehnt_doctype_und_pfadtraversal_ab() {
        let bytes = archiv(&[("held.xml", b"<!DOCTYPE held><held/>")]);
        assert!(!analysiere_hld_archiv(&bytes).unwrap().eintraege[0].importierbar);
        let bytes = archiv(&[("../held.xml", b"<held/>")]);
        assert!(matches!(
            analysiere_hld_archiv(&bytes),
            Err(HldImportfehler::UnsichererEintragsname(_))
        ));
    }

    #[test]
    fn aenderungen_sind_transaktional_und_wurzel_bleibt() {
        let bytes = archiv(&[("held.xml", b"<held key=\"x\"><basis name=\"Alt\"/></held>")]);
        let analyse = analysiere_hld_archiv(&bytes).unwrap();
        let auswahl = HldEintragsauswahl {
            archivdateiname: "x.hld".into(),
            archiv_pruefsumme: analyse.archiv_pruefsumme,
            eintragsname: "held.xml".into(),
            eintrag_pruefsumme: analyse.eintraege[0].eintrag_pruefsumme.clone(),
        };
        let alt = importiere_hld_eintrag(&bytes, &auswahl).unwrap();
        assert!(matches!(
            wende_hld_aenderung_an(
                &alt,
                HldAenderung::KnotenEntfernen {
                    knoten_id: alt.xml_baum.id.clone()
                }
            ),
            Err(HldAenderungsfehler::WurzelUnveraenderlich)
        ));
        assert_eq!(alt.herkunft.legacy_key, "x");
    }

    #[test]
    fn erkennt_archiv_und_eintragsaenderungen() {
        let erste = archiv(&[("held.xml", b"<held key=\"eins\"/>")]);
        let analyse = analysiere_hld_archiv(&erste).unwrap();
        let mut auswahl = HldEintragsauswahl {
            archivdateiname: "helden.zip.hld".into(),
            archiv_pruefsumme: analyse.archiv_pruefsumme,
            eintragsname: "held.xml".into(),
            eintrag_pruefsumme: analyse.eintraege[0].eintrag_pruefsumme.clone(),
        };
        let zweite = archiv(&[("held.xml", b"<held key=\"zwei\"/>")]);
        assert!(matches!(
            importiere_hld_eintrag(&zweite, &auswahl),
            Err(HldImportfehler::ArchivGeaendert)
        ));
        auswahl.archiv_pruefsumme = HldSha256Pruefsumme::aus_bytes(&zweite);
        assert!(matches!(
            importiere_hld_eintrag(&zweite, &auswahl),
            Err(HldImportfehler::EintragGeaendert)
        ));
    }

    #[test]
    fn lehnt_doppelte_namen_unbekannte_entitaeten_und_tiefe_ab() {
        let doppelt = archiv(&[("Held.xml", b"<held/>"), ("held.xml", b"<held/>")]);
        assert!(matches!(
            analysiere_hld_archiv(&doppelt),
            Err(HldImportfehler::DoppelterEintragsname(_))
        ));

        let entitaet = archiv(&[("held.xml", b"<held>&extern;</held>")]);
        assert!(!analysiere_hld_archiv(&entitaet).unwrap().eintraege[0].importierbar);

        let tief = format!("<held>{}{}</held>", "<x>".repeat(33), "</x>".repeat(33));
        let tief = archiv(&[("held.xml", tief.as_bytes())]);
        assert!(!analysiere_hld_archiv(&tief).unwrap().eintraege[0].importierbar);
    }

    #[test]
    fn editor_aendert_attribute_text_und_struktur_ohne_herkunft() {
        let bytes = archiv(&[(
            "held.xml",
            b"<held key=\"x\"><basis name=\"Alt\">Text</basis><notiz/></held>",
        )]);
        let analyse = analysiere_hld_archiv(&bytes).unwrap();
        let auswahl = HldEintragsauswahl {
            archivdateiname: "x.hld".into(),
            archiv_pruefsumme: analyse.archiv_pruefsumme,
            eintragsname: "held.xml".into(),
            eintrag_pruefsumme: analyse.eintraege[0].eintrag_pruefsumme.clone(),
        };
        let alt = importiere_hld_eintrag(&bytes, &auswahl).unwrap();
        let herkunft = alt.herkunft.clone();
        let XmlKnoteninhalt::Element { kinder, .. } = &alt.xml_baum.inhalt else {
            panic!("Wurzel muss Element sein")
        };
        let basis = kinder[0].clone();
        let XmlKnoteninhalt::Element { kinder, .. } = &basis.inhalt else {
            panic!("Basis muss Element sein")
        };
        let text_id = kinder[0].id.clone();
        let geaendert = wende_hld_aenderung_an(
            &alt,
            HldAenderung::TextAendern {
                knoten_id: text_id,
                wert: "Neu".into(),
            },
        )
        .unwrap();
        let geaendert = wende_hld_aenderung_an(
            &geaendert,
            HldAenderung::AttributAendern {
                knoten_id: basis.id,
                name: XmlName {
                    lokal: "name".into(),
                    namensraum: None,
                },
                wert: "Neu".into(),
            },
        )
        .unwrap();
        assert_eq!(geaendert.herkunft, herkunft);
        assert_eq!(geaendert.importbericht, alt.importbericht);
    }
}
