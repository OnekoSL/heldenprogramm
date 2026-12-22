mod aussehen;
pub use aussehen::{aussehenswuerfe, Aussehenswurfanfrage};
mod ausdruck;
mod besonderer_besitz;
mod ersatzverbilligung;
mod erschaffungsgrenzen;
pub use ersatzverbilligung::{ersatzverbilligungsangebote, ist_ersatzverbilligungswahl};
pub use erschaffungsgrenzen::aktive_erschaffungsgrenzen;
mod freigaben;
mod gaben;
mod gedaechtnis;
mod historische_ausbildung;
pub use historische_ausbildung::{
    im_selbststudium, lehrzauber_maximum, lehrzauber_vorschau,
    profil as historische_ausbildung_im_pfad, Lehrzauber,
};
/// Erschöpfungsschwelle mit dem gewählten Ausdauervorteil oder -nachteil.
/// Sie wird aus dem aktuellen Entwurf berechnet und nicht separat gespeichert.
pub fn erschoepfungsschwelle(
    held: &Heldenentwurf,
    wahl: &Merkmalswahl,
    merkmal: &Merkmalseintrag,
) -> Option<i32> {
    let Merkmalsauspraegung::Integer(punkte) = wahl.auspraegung else {
        return None;
    };
    if !wahl.voraussetzungen_erfuellt || heldenreferenz_id(&wahl.katalog) != Some(&merkmal.id) {
        return None;
    }
    let ab = merkmal.wirkungen.iter().find_map(|w| match w {
        Merkmalswirkung::AusdauerProPunkt {
            erschoepfung_ab, ..
        } => Some(i32::from(*erschoepfung_ab)),
        _ => None,
    })?;
    let ko = held
        .eigenschaften
        .as_ref()?
        .get(&Eigenschaft::Konstitution)?
        .endwert
        .wert() as i32;
    let stufen = punkte.saturating_sub(ab - 1).max(0);
    Some(ko.saturating_add(if merkmal.art == Merkmalsart::Nachteil {
        -stufen
    } else {
        stufen
    }))
}

mod akademie;
pub use akademie::{
    aufnahmeausschluesse, aufnahmeausschluss_gilt, ausbildungsmerkmal, magiernachlass,
    meisterhandwerk, merkmale_regulaerer_lehre, merkmalsoptionen, vorurteilsgruppen,
    AUSBILDUNGSMERKMALE, MERKMALE_REGULAERER_LEHRE,
};
mod konzil;
pub use konzil::{konzilsmerkmal, ritualunterricht, KONZILSMERKMALE};
mod magiermerkmale;
mod magische_ausbildung;
mod merkmalbindungen;
mod merkmalsdetails;
mod merkmalskenntnisse;
pub use magiermerkmale::{magiermerkmale_aktiv, MAGIERMERKMALE};
pub use schmerzschule::SCHMERZSCHULMERKMALE;
mod grundausruestung;
mod kampf;
mod kontextregeln;
mod kulturvarianten;
mod talentbegabung;
mod talentvoraussetzungen;
pub use talentvoraussetzungen::{neues_talent, talentgrundlagen};
mod viertelzauberer;
pub use kulturvarianten::kulturmerkmalshinweise;
mod liturgiepaket;
pub use besonderer_besitz::{
    besitzstufe, besitzwahl_angebot, besitzwahl_basis, besitzwahl_verfuegbar,
    gewaehlter_besitzgegenstand, ist_besitzwahl,
};
pub use freigaben::{entscheidung_gilt, freigabekontext};
pub use kampf::kampfangebote;
pub use liturgiepaket::{paketliturgien, Paketliturgie};
mod output;
mod professionspfad;
mod professionszauber;
pub use professionspfad::{ist_gebundene_professionsvariante, professionspaketpfad};
pub use professionszauber::startzauber_vorschau;
mod pakete;
mod paketwechsel;
pub use paketwechsel::berechne_regelpaketwechsel;
mod paket_sf_alternativen;
mod paket_sf_aufloesung;
use heldenprogramm_rule_data::Sonderfertigkeitsalternative;
pub use paket_sf_alternativen::{
    paketsonderfertigkeitsalternativen, waehle_paketsonderfertigkeitsalternative,
    Paketsonderfertigkeitsalternative,
};
mod paket_sonderfertigkeiten;
pub use paket_sonderfertigkeiten::{paketsonderfertigkeitswahlen, Paketsonderfertigkeitswahl};
mod punktmerkmale;
mod reconciliation;
mod regionale_sprachschriftwahl;
mod sonderfertigkeiten;
mod sprachbegabung;
pub use sprachbegabung::sprachbegabung_gewaehlt;
mod sprachrollen;
pub use sprachrollen::{gewaehlte_lehrsprachen, kultursprachrolle};
mod namenslehre;
pub use namenslehre::namen_mit_integra;
mod schmerzschule;
mod sprachschriftwahl;
mod talentkosten;
mod talentumverteilung;
mod verwandtschaft;
mod voraussetzungen;
mod wandelschule;
pub use wandelschule::tiergestalt_maximum;
mod weihe;
mod zugang;
pub use output::{werte_heldenentwurf_mit_nachweis_aus, Ausgabenachweis, Nachweisstatus};
pub use sonderfertigkeiten::{
    ausweichbonus, enthaltene_ortskenntnis, proben_erleichterung, proben_erleichterung_im_gelaende,
    sonderfertigkeitswirkungen, waffenlose_stilboni, AngewandteSonderfertigkeitswirkung,
};
pub use voraussetzungen::{
    eigenschaftsstartwerte, erstellungsvorgaben, gewaehlter_professionspfad,
    professionsanforderungen, professionsanforderungen_im_pfad, sozialstatusrahmen,
    zustand_vor_profession, Anforderungsstatus, Erstellungsvorgaben, Professionsanforderung,
};
pub use weihe::paketweihe;
pub use zugang::{
    ausdruecklicher_kulturunterpfad, rkp_auswahlprofil, rkp_zugangshinweise, RkpZugangshinweis,
    RkpZugangsstatus,
};

pub use reconciliation::{
    aktive_paketwahlgruppen, ausgeschlossene_paketwahloptionen,
    gleiche_heldenentwurf_nach_aenderung_ab, Entwurfsabgleich, Erstellungsschritt,
    Folgeentscheidungsart, Paketwahlangebot, Verwerfungsgrund, VerworfeneFolgeentscheidung,
};

use std::{collections::BTreeMap, fmt};

use ausdruck::{
    pruefe_bedingung, werte_ausdruck_aus, Ausdrucksfehler, Ausdruckswert, Auswertungskontext,
};
use heldenprogramm_domain::*;
use heldenprogramm_rule_data::*;
use talentkosten::{aktivierungskosten, steigerungskosten};

const RASSE_REGEL: &str = "gen-schritt-02-rasse";
const KULTUR_REGEL: &str = "gen-schritt-03-kultur";
const PROFESSION_REGEL: &str = "gen-schritt-04-profession";
const EIGENSCHAFTEN_REGEL: &str = "gen-eigenschaften";
const SO_REGEL: &str = "gen-sozialstatus";
const MERKMAL_REGEL: &str = "gen-merkmalskatalog";
const NACHTEILE_REGEL: &str = "gen-nachteilsgrenzen";
const SF_REGEL: &str = "gen-sf-kauf";
const AP_REGEL: &str = "gen-start-ap";
const TALENT_REGEL: &str = "gen-talent-aktivierung";
const ALTER_REGEL: &str = "gen-startalter";
const KAMPF_REGEL: &str = "gen-at-pa-verteilung";
const AUSRUESTUNG_REGEL: &str = "gen-startkapital";
const ABSCHLUSS_REGEL: &str = "gen-schritt-12-abschluss";

pub const EIGENSCHAFT_BASIS_MINIMUM: i32 = 8;
pub const EIGENSCHAFT_BASIS_MAXIMUM: i32 = 14;
pub const EIGENSCHAFTSSUMME_MAXIMUM: i32 = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Regelenginefehler {
    RegelversionWiderspruch {
        held: Regelversion,
        regelpaket: Regelversion,
    },
    Paketinkonsistent {
        detail: String,
    },
    Invariante {
        detail: String,
    },
}

impl fmt::Display for Regelenginefehler {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RegelversionWiderspruch { held, regelpaket } => write!(
                formatter,
                "Regelversion des Helden ({}) widerspricht dem Regelpaket ({})",
                held.as_str(),
                regelpaket.as_str()
            ),
            Self::Paketinkonsistent { detail } => {
                write!(formatter, "Regelpaket ist intern inkonsistent: {detail}")
            }
            Self::Invariante { detail } => {
                write!(formatter, "Regel-Engine-Invariante verletzt: {detail}")
            }
        }
    }
}

impl std::error::Error for Regelenginefehler {}

pub fn werte_heldenentwurf_aus(
    entwurf: &Heldenentwurf,
    regelpaket: &Regelpaket,
) -> Result<Heldenentwurf, Regelenginefehler> {
    Ok(werte_intern(entwurf, regelpaket, false)?.held)
}

/// Feste und gewählte Ritualvergaben aus der aktuellen Professionsauswertung.
/// Die enthaltenen Rituale werden aus den gespeicherten Paketwahlen abgeleitet.
pub fn enthaltene_professionsrituale(
    entwurf: &Heldenentwurf,
    regelpaket: &Regelpaket,
) -> Result<Vec<Katalogreferenz>, Regelenginefehler> {
    Ok(professionsrituale(entwurf, regelpaket)?.enthalten)
}

#[derive(Debug, Clone)]
pub struct Professionsrituale {
    pub enthalten: Vec<Katalogreferenz>,
    pub verbilligt: Vec<Katalogreferenz>,
}

/// Ausgewertete Paketentscheidungen, jeweils nur einmal je Ritual.
pub fn professionsrituale(
    entwurf: &Heldenentwurf,
    regelpaket: &Regelpaket,
) -> Result<Professionsrituale, Regelenginefehler> {
    Ok(werte_intern(entwurf, regelpaket, false)?.ritualangebote())
}

fn werte_intern(
    entwurf: &Heldenentwurf,
    regelpaket: &Regelpaket,
    fuer_ausgabe: bool,
) -> Result<Auswertung, Regelenginefehler> {
    pruefe_auswertungseingabe(entwurf, regelpaket)?;
    werte_geprueftes_paket_aus(entwurf, regelpaket, fuer_ausgabe)
}

fn pruefe_auswertungseingabe(
    entwurf: &Heldenentwurf,
    regelpaket: &Regelpaket,
) -> Result<(), Regelenginefehler> {
    if entwurf.regelversion != regelpaket.manifest.regelversion {
        return Err(Regelenginefehler::RegelversionWiderspruch {
            held: entwurf.regelversion.clone(),
            regelpaket: regelpaket.manifest.regelversion.clone(),
        });
    }
    if let Some(problem) = pruefe_regeldaten(regelpaket).into_iter().next() {
        return Err(Regelenginefehler::Paketinkonsistent {
            detail: format!(
                "{} an {}: {}",
                problem.code.as_str(),
                problem.pfad.as_str(),
                problem.meldung
            ),
        });
    }
    pruefe_paket(regelpaket)?;

    Ok(())
}

fn werte_geprueftes_paket_aus(
    entwurf: &Heldenentwurf,
    regelpaket: &Regelpaket,
    fuer_ausgabe: bool,
) -> Result<Auswertung, Regelenginefehler> {
    let mut auswertung = Auswertung::neu(entwurf.clone());
    auswertung.setze_merkmalgebundene_gaben_zurueck(regelpaket);
    if regelpaket.manifest.schema_version.wert() >= 24 {
        auswertung.entferne_berechnete_ritualkenntnisse();
    }
    auswertung.bereinige_paketzauber(regelpaket);
    auswertung.bereinige_pakettalente(regelpaket);
    auswertung.kanonisiere_berechnete_felder();
    let originale_professionsvarianten =
        professionspfad::pruefe_gebundene_professionsvarianten(&mut auswertung, regelpaket)?;
    if fuer_ausgabe {
        // Nur die Auswertungskopie ergänzen; vorhandene Spielstände bleiben unverändert.
        if let Some(werte) = &mut auswertung.held.abgeleitete_werte {
            werte.karmaenergie = None;
        }
        for (id, definition) in &regelpaket.kataloge.fertigkeit {
            if matches!(definition, Fertigkeitseintrag::Talent { .. })
                && definition.basis_talent()
                && !auswertung
                    .held
                    .weitere_fertigkeiten
                    .iter()
                    .any(|t| t.aktiviert && heldenreferenz_id(&t.katalog) == Some(id))
            {
                auswertung.fuege_fertigkeitswert_hinzu(id, 0, false, regelpaket);
            }
        }
    }
    // Wahlkenntnisse stehen in der Ausbildungsreihenfolge vor den
    // zusätzlich fest vergebenen Kenntnissen derselben Ausbildung.
    auswertung.vergebe_merkmalskenntnisse(regelpaket);
    auswertung.werte_pakete_aus(regelpaket)?;
    auswertung.werte_kataloginhalte_aus(regelpaket);
    auswertung.werte_lehrsprachen_aus(regelpaket)?;
    auswertung.wende_talentmodifikatoren_an(regelpaket);
    auswertung.werte_talentumverteilungen_aus(regelpaket);
    auswertung.werte_sprachschriftwahlen_aus(regelpaket);
    auswertung.werte_regionale_sprachschriftwahlen_aus(regelpaket);
    auswertung.werte_grundausruestung_aus(regelpaket);
    auswertung.werte_aussehen_aus(regelpaket);
    auswertung.bereinige_viertelzauberer_grundlage(regelpaket);
    auswertung.werte_wandelschule_aus(regelpaket);
    auswertung.werte_merkmale_aus(regelpaket);
    auswertung.ergaenze_begrenzte_basistalente(regelpaket);
    let zusatz = akademie::asp(&auswertung.held, regelpaket);
    if zusatz != 0 {
        *auswertung
            .grundwert_modifikatoren
            .entry("astralenergie".into())
            .or_default() += zusatz;
    }
    auswertung.werte_viertelzauberer_grundlage_aus(regelpaket);
    auswertung.werte_talentbegabungen_aus(regelpaket);
    auswertung.werte_gruppenunfaehigkeiten_aus(regelpaket);
    auswertung.werte_besonderen_besitz_aus(regelpaket);
    auswertung.werte_abgeleitete_werte_aus(false);
    auswertung.werte_magierbasis_aus(regelpaket);
    // Bis Schema 33 behält auch die Buchungsreihenfolge ihre alte Form.
    // Die Zauberkosten ab Schema 34 benötigen die wirksamen Kenntnisse.
    let mit_kenntnissen = regelpaket.manifest.schema_version.wert() >= 34;
    if !mit_kenntnissen {
        auswertung.werte_merkmalbindungen_aus(regelpaket);
    }
    auswertung.werte_steigerungen_aus(regelpaket);
    auswertung.pruefe_talentvoraussetzungen(regelpaket);
    auswertung.pruefe_erschaffungsgrenzen(regelpaket);
    if !mit_kenntnissen {
        auswertung.werte_zaubersteigerungen_aus(regelpaket);
    }
    auswertung.pruefe_fremdformeln(regelpaket);
    auswertung.werte_sonderfertigkeiten_aus(regelpaket);
    auswertung.wende_magische_ausbildung_an(regelpaket);
    auswertung.entferne_genutzten_ritualrabatt(regelpaket);
    if mit_kenntnissen {
        auswertung.werte_merkmalbindungen_aus(regelpaket);
        auswertung.werte_zaubersteigerungen_aus(regelpaket);
    }
    konzil::koerperwerte(&mut auswertung.held, regelpaket);
    auswertung.werte_gp_aus();
    let gebunden = auswertung.bildungsbudget(regelpaket);
    auswertung.werte_ap_konto_aus(gebunden);
    auswertung.pruefe_sprachschriftmaxima(regelpaket);
    auswertung.pruefe_regionale_sprachschriftmaxima(regelpaket);
    auswertung.werte_kampf_aus(regelpaket);
    auswertung.werte_alter_und_ausruestung_aus(regelpaket);
    auswertung.pruefe_spruchmerkmale(regelpaket);
    auswertung.pruefe_ausbildungszeit(regelpaket);
    if let Some(varianten) = originale_professionsvarianten {
        auswertung
            .held
            .auswahlen
            .as_mut()
            .expect("vorhandene Auswahl")
            .professionsvarianten = varianten;
    }
    auswertung.pruefe_alle_heldenreferenzen(regelpaket);
    auswertung.leite_status_ab();
    auswertung.sortiere_pruefergebnisse();
    Ok(auswertung)
}

struct Auswertung {
    berechnet: std::collections::BTreeSet<&'static str>,
    held: Heldenentwurf,
    enthaltene_rituale: BTreeMap<KatalogId, Katalogreferenz>,
    verbilligte_rituale: BTreeMap<KatalogId, Katalogreferenz>,
    paket_sf_eingaben: Vec<Sonderfertigkeitszustand>,
    paket_sf_alternativen: BTreeMap<String, Paketsonderfertigkeitsalternative>,
    ersatzverbilligungsangebote: Vec<Paketwahlangebot>,
    sf_eingabereihenfolge: BTreeMap<String, usize>,
    paket_sf_bindungen: BTreeMap<String, paket_sonderfertigkeiten::PaketSfBindung>,
    ungueltige_paket_sf: std::collections::BTreeSet<String>,
    paket_sf_aufhebbar: BTreeMap<String, paket_sf_aufloesung::PaketSfVergabe>,
    paket_sf_kontextableitungen: BTreeMap<String, Vec<paket_sf_aufloesung::PaketSfVergabe>>,
    gp_buchungen: Vec<Buchung>,
    ap_buchungen: Vec<Buchung>,
    buchungsordinal: usize,
    sl_ausnahme_verwendet: bool,
    eingaben_vollstaendig: bool,
    gp_eingaben_vollstaendig: bool,
    grundwert_modifikatoren: BTreeMap<String, i32>,
    talentmodifikatoren: BTreeMap<KatalogId, i32>,
    regionaler_sprachschriftbonus: std::collections::BTreeSet<KatalogId>,
    startkapital_faktor: f64,
    ausruestungsbudget_pro_so: i32,
    altersmodifikator: f64,
    geschwindigkeitsmodifikator: i32,
    talent_aktivierungslimit: usize,
    zauber_aktivierungslimit: usize,
}

impl Auswertung {
    fn wende_talentmodifikatoren_an(&mut self, paket: &Regelpaket) {
        // Paketwerte müssen vor SF-Voraussetzungen sichtbar sein, auch bei
        // erstmals aktivierten Talenten. Sie werden genau einmal addiert.
        for (id, wert) in std::mem::take(&mut self.talentmodifikatoren) {
            self.fuege_fertigkeitswert_hinzu(&id, wert, false, paket);
        }
        // Feste Boni aus Kultursprachen und Profession treffen auf
        // unterschiedlichen Wegen ein. Erst die gemeinsame Summe begrenzen,
        // noch vor freien Zuteilungen und bezahlten Steigerungen.
        if paket.manifest.schema_version.wert() >= 59 {
            self.begrenze_schriftboni(paket);
        }
    }

    fn begrenze_schriftboni(&mut self, paket: &Regelpaket) {
        let Some(talente) = &mut self.held.talente else {
            return;
        };
        for (id, talent) in talente {
            let Some(Fertigkeitseintrag::Talent {
                probe: heldenprogramm_rule_data::Talentprobe::Schrift { komplexitaet, .. },
                ..
            }) = paket.kataloge.fertigkeit.get(id)
            else {
                continue;
            };
            let grenze = i32::from(*komplexitaet);
            let Some(wert) = talent.startwert_aus_paketen.filter(|w| *w > grenze) else {
                continue;
            };
            talent.startwert_aus_paketen = Some(grenze);
            talent.endwert = grenze;
            self.held.pruefergebnisse.push(Pruefergebnis {
                regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                code: Pruefcode::neu("SCHRIFT_PAKETWERT_BEGRENZT").unwrap(),
                schweregrad: Pruefschweregrad::Hinweis,
                pfad: Pruefpfad::neu(format!("/talente/{}/startwert_aus_paketen",id.as_str())).unwrap(),
                meldung: format!("Die festen Schriftboni ergeben {wert} Punkte. Die Komplexität begrenzt den Startwert auf {grenze}."),
                quelle: quelle_fuer(TALENT_REGEL),
            });
        }
    }

    // Nur bezahlte Aktivierungen überleben einen Paketwechsel aus eigener Kraft.
    // Aktuelle Paketwerte aktivieren die Fertigkeiten anschließend erneut.
    fn bereinige_pakettalente(&mut self, paket: &Regelpaket) {
        if paket.manifest.schema_version.wert() < 33 {
            return;
        }
        if let Some(talente) = &mut self.held.talente {
            talente.retain(|id, t| {
                let spezial = paket.manifest.schema_version.wert() >= 42
                    && matches!(
                        paket.kataloge.fertigkeit.get(id),
                        Some(Fertigkeitseintrag::Talent {
                            aktivierung: Talentaktivierung::Spezial,
                            ..
                        })
                    );
                if t.startwert_aus_paketen.unwrap_or_default() <= 0
                    || !(spezial || sprachrollen::ist_sprache(paket, id))
                {
                    return true;
                }
                t.aktiviert = t
                    .steigerungen
                    .iter()
                    .any(|s| s.grund == Steigerungsgrund::Aktivierung);
                !t.steigerungen.is_empty()
            });
        }
    }

    fn entferne_berechnete_ritualkenntnisse(&mut self) {
        if let Some(talente) = &mut self.held.talente {
            talente.retain(|_, talent| {
                talent.art != Fertigkeitsart::Ritualkenntnis
                    || !talent.steigerungen.is_empty()
                    || talent.startwert_aus_paketen.is_none_or(|wert| wert == 0)
            });
        }
    }

    fn neu(held: Heldenentwurf) -> Self {
        let eingaben_vollstaendig = vollstaendige_eingaben(&held);
        let gp_eingaben_vollstaendig = vollstaendige_gp_eingaben(&held);
        Self {
            berechnet: Default::default(),
            paket_sf_eingaben: held
                .sonderfertigkeiten
                .iter()
                .filter(|sf| sf.herkunft != Sonderfertigkeitsherkunft::Gekauft)
                .cloned()
                .collect(),
            sf_eingabereihenfolge: held
                .sonderfertigkeiten
                .iter()
                .enumerate()
                .map(|(i, sf)| (sf.instanz_id.as_str().to_owned(), i))
                .collect(),
            paket_sf_bindungen: BTreeMap::new(),
            paket_sf_alternativen: BTreeMap::new(),
            ersatzverbilligungsangebote: Vec::new(),
            ungueltige_paket_sf: Default::default(),
            paket_sf_aufhebbar: BTreeMap::new(),
            paket_sf_kontextableitungen: BTreeMap::new(),
            held,
            enthaltene_rituale: BTreeMap::new(),
            verbilligte_rituale: BTreeMap::new(),
            gp_buchungen: Vec::new(),
            ap_buchungen: Vec::new(),
            buchungsordinal: 0,
            sl_ausnahme_verwendet: false,
            eingaben_vollstaendig,
            gp_eingaben_vollstaendig,
            grundwert_modifikatoren: BTreeMap::new(),
            talentmodifikatoren: BTreeMap::new(),
            regionaler_sprachschriftbonus: Default::default(),
            startkapital_faktor: 1.0,
            ausruestungsbudget_pro_so: 0,
            altersmodifikator: 0.0,
            geschwindigkeitsmodifikator: 0,
            talent_aktivierungslimit: 5,
            zauber_aktivierungslimit: 0,
        }
    }

    fn kanonisiere_berechnete_felder(&mut self) {
        if let Some(ausruestung) = &mut self.held.ausruestung {
            // Paketgegenstände sind abgeleitet; eigene Käufe und besondere
            // Besitzangaben bleiben erhalten. Wiederöffnung vervielfacht nichts.
            ausruestung.professionspaket.clear();
        }
        self.held.status = Heldenstatus::Entwurf;
        self.held.pruefergebnisse.clear();
        self.held.gp_konto = Punktekonto::gp_startkonto();
        self.held.vorteile = self
            .held
            .vorteile
            .take()
            .map(|werte| werte.into_iter().filter(|wert| !wert.automatisch).collect());
        self.held.nachteile = self
            .held
            .nachteile
            .take()
            .map(|werte| werte.into_iter().filter(|wert| !wert.automatisch).collect());
        self.held
            .sonderfertigkeiten
            .retain(|wert| wert.herkunft == Sonderfertigkeitsherkunft::Gekauft);
        for wert in &mut self.held.sonderfertigkeiten {
            wert.listenpreis_ap = None;
            wert.rabattquellen.clear();
            wert.effektive_ap_kosten = 0;
            wert.effektive_gp_kosten = None;
            wert.voraussetzungen_erfuellt = false;
            wert.einsetzbar = false;
        }
        if let Some(werte) = &mut self.held.eigenschaften {
            for wert in werte.values_mut() {
                wert.modifikatoren.clear();
                wert.endwert = wert.basiswert;
            }
        }
        if let Some(so) = &mut self.held.sozialstatus {
            so.gp_kosten = 0;
            so.effektives_maximum = so.profession_maximum;
        }
        if let Some(aussehen) = &mut self.held.aussehen {
            aussehen.tabellenwerte.clear();
            aussehen.groesse_cm = None;
            aussehen.gewicht_stein = None;
        }
        if let Some(alter) = &mut self.held.alter {
            alter.modifikatoren.clear();
            alter.endalter = Fachzahl::neu(0.0).expect("endlich");
        }
        if let Some(konto) = &mut self.held.ap_konto {
            self.ap_buchungen = konto
                .buchungen
                .iter()
                .filter(|buchung| {
                    buchung.zahlungsart == Zahlungsart::Gewaehlt
                        || (buchung.betrag > 0 && buchung.zweckbindung.is_some())
                })
                .cloned()
                .collect();
            konto.buchungen.clear();
            konto.saldo = konto.startwert;
        }
        for fertigkeit in self
            .held
            .talente
            .iter_mut()
            .flat_map(|werte| werte.values_mut())
            .chain(self.held.weitere_fertigkeiten.iter_mut())
        {
            // Paketwerte sind berechnet und werden bei jeder Auswertung aus den
            // aktuellen Auswahlen neu aufgebaut. Nur die Benutzereingaben in
            // `steigerungen` bleiben erhalten.
            fertigkeit.startwert_aus_paketen = Some(0);
            fertigkeit.endwert = 0;
            for steigerung in &mut fertigkeit.steigerungen {
                steigerung.ap_kosten = 0;
            }
        }
        for zauber in self
            .held
            .zauber
            .iter_mut()
            .flat_map(|werte| werte.values_mut())
        {
            zauber.startwert_aus_paketen = Some(0);
            zauber.endwert = 0;
            for steigerung in &mut zauber.steigerungen {
                steigerung.ap_kosten = 0;
            }
        }
    }

    fn werte_kataloginhalte_aus(&mut self, paket: &Regelpaket) {
        for (id, talent) in self.held.talente.iter_mut().flat_map(|t| t.iter_mut()) {
            if let Some(definition) = paket.kataloge.fertigkeit.get(id) {
                talent.steigerungsspalte = definition.steigerungsspalte();
            }
        }
        let Some(auswahlen) = self.held.auswahlen.clone() else {
            return;
        };
        if let Some(rasse) = auswahlen
            .rasse
            .as_ref()
            .and_then(heldenreferenz_id)
            .and_then(|id| paket.kataloge.rasse.get(id))
            .cloned()
        {
            for referenz in &rasse.sonderfertigkeiten {
                self.fuege_automatische_sf_hinzu(referenz, Sonderfertigkeitsherkunft::Rasse, paket);
            }
            for referenz in &rasse.verbilligte_sonderfertigkeiten {
                self.fuege_verbilligte_sf_hinzu(
                    referenz,
                    Sonderfertigkeitsherkunft::Rasse,
                    None,
                    paket,
                );
            }
        }
        if let Some(kultur) = auswahlen
            .kultur
            .as_ref()
            .and_then(heldenreferenz_id)
            .and_then(|id| paket.kataloge.kultur.get(id))
            .cloned()
        {
            let rollen = self.kultursprachen(paket);
            let profil = rollen.as_ref().ok().copied().flatten();
            if matches!(rollen, Ok(None)) {
                for sprache in &kultur.sprachwerte {
                    let Some(id) = regeldatenreferenz_id(&sprache.sprache) else {
                        continue;
                    };
                    let kontext = self.kontext(paket);
                    match werte_ausdruck_aus(&sprache.wert, &kontext) {
                        Ok(Ausdruckswert::Zahl(wert)) => {
                            self.fuege_fertigkeitswert_hinzu(
                                id,
                                echt_runden(wert) as i32,
                                true,
                                paket,
                            );
                        }
                        Ok(_) => self.fehler(
                            KULTUR_REGEL,
                            "KULTUR_SPRACHWERT_UNGUELTIG",
                            "/talente",
                            "Ein Sprachwert ist keine Zahl.",
                        ),
                        Err(fehler) => self.ausdrucksfehler(KULTUR_REGEL, "/talente", fehler),
                    }
                }
            }
            for wert in &kultur.talentwerte {
                if profil.is_some_and(|p| sprachrollen::entfaellt(p, wert)) {
                    continue;
                }
                match wert {
                    WertOderWahlgruppe::Wert { vergabe } => {
                        if let Some(id) = regeldatenreferenz_id(&vergabe.referenz) {
                            let kontext = self.kontext(paket);
                            if let Ok(Ausdruckswert::Zahl(wert)) =
                                werte_ausdruck_aus(&vergabe.wert, &kontext)
                            {
                                self.fuege_fertigkeitswert_hinzu(
                                    id,
                                    echt_runden(wert) as i32,
                                    false,
                                    paket,
                                );
                            }
                        }
                    }
                    WertOderWahlgruppe::Wahl { gruppe } => {
                        let held = self.held.clone();
                        let Some(gruppe) = kulturvarianten::kulturwahlgruppe(&held, paket, gruppe)
                        else {
                            self.fehler(
                                KULTUR_REGEL,
                                "KULTUR_WAHLGRUPPE_UNGUELTIG",
                                "/auswahlen/kulturvarianten",
                                "Mehrere aktive Varianten ersetzen dieselbe Kulturwahl.",
                            );
                            continue;
                        };
                        if kulturvarianten::wahl_entfaellt(&held, paket, &kultur.id, gruppe) {
                            continue;
                        }
                        self.werte_wahlgruppe_aus(
                            &kultur.id,
                            gruppe,
                            paket,
                            KULTUR_REGEL,
                            "KULTUR_WAHLGRUPPE_UNGUELTIG",
                        );
                    }
                }
            }
            for referenz in &kultur.sonderfertigkeiten {
                self.fuege_automatische_sf_hinzu(
                    referenz,
                    Sonderfertigkeitsherkunft::Kultur,
                    paket,
                );
            }
            for referenz in &kultur.verbilligte_sonderfertigkeiten {
                self.fuege_verbilligte_sf_hinzu(
                    referenz,
                    Sonderfertigkeitsherkunft::Kultur,
                    None,
                    paket,
                );
            }
            if let Some(magiepaket) = &kultur.magiepaket {
                self.pruefe_magieauswahlen(&kultur.id, magiepaket, paket, KULTUR_REGEL);
            }
            self.uebernehme_referenzwaehler(
                &kultur.id,
                &kultur.ausruestung,
                paket,
                false,
                KULTUR_REGEL,
            );
            self.uebernehme_referenzwaehler(
                &kultur.id,
                &kultur.besonderer_besitz,
                paket,
                true,
                KULTUR_REGEL,
            );
        }

        for angebot in kulturvarianten::talentwahlen(&self.held, paket) {
            let ursprung =
                heldenreferenz_id(&angebot.ursprung).expect("Geprüfter Variantenursprung");
            let wahlen = self
                .held
                .auswahlen
                .as_ref()
                .unwrap()
                .paketwahlen
                .iter()
                .filter(|w| {
                    heldenreferenz_id(&w.ursprung) == Some(ursprung)
                        && w.wahlgruppen_id == angebot.gruppe.id
                })
                .collect::<Vec<_>>();
            if wahlen.len() > 1
                || wahlen.iter().any(|w| {
                    !matches!(
                        &w.ursprung,
                        Katalogreferenz::Aufgeloest {
                            katalogart: Katalogart::Kulturvariante,
                            ..
                        }
                    )
                })
            {
                self.fehler(KULTUR_REGEL, "KULTUR_WAHLGRUPPE_UNGUELTIG", "/auswahlen/paketwahlen",
                    "Eine Variantenwahl benötigt genau eine Eingabe am richtigen Kulturvariantenursprung.");
                continue;
            }
            self.werte_wahlgruppe_aus(
                ursprung,
                &angebot.gruppe,
                paket,
                KULTUR_REGEL,
                "KULTUR_WAHLGRUPPE_UNGUELTIG",
            );
        }

        let mut professionen = Vec::new();
        if let Some(id) = auswahlen.profession.as_ref().and_then(heldenreferenz_id) {
            if let Some(eintrag) = paket.kataloge.profession.get(id) {
                professionen.push(eintrag.clone());
            }
        }
        for referenz in
            &professionspfad::sortierte_professionsvarianten(&auswahlen.professionsvarianten, paket)
        {
            if let Some(eintrag) = heldenreferenz_id(referenz)
                .and_then(|id| paket.kataloge.professionsvariante.get(id))
            {
                professionen.push(eintrag.clone());
            }
        }
        for profession in professionen {
            for gruppe in &profession.wahlgruppen {
                let mut auswahl =
                    sprachschriftwahl::professionswahl(&self.held, paket, &profession, gruppe);
                // Nur die Wahl dieses Pakets bestimmt den Bonus. Das gleiche
                // Talent kann zusätzlich aus der Kultur stammen.
                if let Some(boni) = profession.talentboni(&gruppe.id) {
                    if let Some(wahl) = self.finde_paketwahl(&profession.id, &gruppe.id) {
                        if let Some(wert) = wahl
                            .gewaehlt
                            .first()
                            .and_then(heldenreferenz_id)
                            .and_then(|id| boni.get(id))
                        {
                            auswahl.to_mut().wert_je_wahl = Wertausdruck::Ganzzahl {
                                wert: i32::from(*wert),
                            };
                        }
                    }
                }
                self.werte_wahlgruppe_aus(
                    &profession.id,
                    &auswahl,
                    paket,
                    PROFESSION_REGEL,
                    "PROFESSION_WAHL_UNVOLLSTAENDIG",
                );
            }
            self.uebernehme_referenzwaehler(
                &profession.id,
                &profession.ausruestung,
                paket,
                false,
                PROFESSION_REGEL,
            );
            if ![Katalogart::Profession, Katalogart::Professionsvariante]
                .into_iter()
                .any(|art| besitzwahl_ursprung(paket, art, &profession.id))
            {
                self.uebernehme_referenzwaehler(
                    &profession.id,
                    &profession.besonderer_besitz,
                    paket,
                    true,
                    PROFESSION_REGEL,
                );
            }
            if let Some(magie) = &profession.magiepaket {
                self.uebernehme_professionsmagie(&profession.id, magie, paket);
            }
            if let Some(liturgie) = &profession.liturgiepaket {
                self.uebernehme_liturgiepaket(&profession.id, liturgie, paket);
            }
            if let Some(ritual) = &profession.ritualpaket {
                self.uebernehme_ritualpaket(&profession.id, ritual, paket);
            }
        }
    }

    fn finde_paketwahl(&self, ursprung: &KatalogId, gruppe: &KatalogId) -> Option<Paketwahl> {
        self.held
            .auswahlen
            .as_ref()?
            .paketwahlen
            .iter()
            .find(|wahl| {
                heldenreferenz_id(&wahl.ursprung) == Some(ursprung)
                    && wahl.wahlgruppen_id == *gruppe
            })
            .cloned()
    }

    fn pruefe_wahloptionen(
        &mut self,
        ursprung: &KatalogId,
        gruppe: &Wahlgruppe,
        paket: &Regelpaket,
        regel: &str,
        code: &str,
        wahl: Option<&Paketwahl>,
    ) -> bool {
        let gewaehlt = wahl.map_or(&[][..], |wahl| wahl.gewaehlt.as_slice());
        let eindeutige = gewaehlt
            .iter()
            .filter_map(heldenreferenz_id)
            .collect::<std::collections::BTreeSet<_>>();
        let optionen = gruppe
            .optionen
            .iter()
            .filter_map(regeldatenreferenz_id)
            .collect::<std::collections::BTreeSet<_>>();
        let gueltig = wahl
            .as_ref()
            .is_none_or(|w| w.sonderfertigkeitsvariante.is_none())
            && gewaehlt.len() >= usize::from(gruppe.minimum)
            && gewaehlt.len() <= usize::from(gruppe.maximum)
            && (!gruppe.verschieden || eindeutige.len() == gewaehlt.len())
            && eindeutige.iter().all(|id| optionen.contains(id))
            && gewaehlt.iter().all(|referenz| {
                gruppe.optionen.iter().any(|option| {
                    matches!((referenz, option), (
                        Katalogreferenz::Aufgeloest { katalogart: art, id, .. },
                        RegeldatenKatalogreferenz::Aufgeloest { katalogart: zielart, id: ziel }
                    ) if art == zielart && id == ziel)
                })
            });
        if !gueltig {
            self.fehler(
                regel,
                code,
                "/auswahlen/paketwahlen",
                &format!(
                    "Die Paketwahl „{}“ erfüllt ihre Kardinalität oder Optionsmenge nicht.",
                    gruppe.id.as_str()
                ),
            );
            return false;
        }
        let gesperrt = ausgeschlossene_paketwahloptionen(
            &self.held,
            &aktive_paketwahlgruppen(&self.held, paket),
            ursprung,
            gruppe,
        );
        if eindeutige.iter().any(|id| gesperrt.contains(*id)) {
            self.fehler(
                regel,
                "PAKETWAHL_AUSSCHLUSS",
                "/auswahlen/paketwahlen",
                &format!(
                    "Die Paketwahl „{}“ enthält ein ausgeschlossenes oder bereits in einer anderen Wahlgruppe verwendetes Ziel.",
                    gruppe.id.as_str()
                ),
            );
            return false;
        }
        true
    }

    fn werte_wahlgruppe_aus(
        &mut self,
        ursprung: &KatalogId,
        gruppe: &Wahlgruppe,
        paket: &Regelpaket,
        regel: &str,
        code: &str,
    ) {
        let wahl = self.finde_paketwahl(ursprung, &gruppe.id);
        let gewaehlt = wahl
            .as_ref()
            .map_or(&[][..], |wahl| wahl.gewaehlt.as_slice());
        if !self.pruefe_wahloptionen(ursprung, gruppe, paket, regel, code, wahl.as_ref()) {
            return;
        }
        let eindeutige = gewaehlt
            .iter()
            .filter_map(heldenreferenz_id)
            .collect::<std::collections::BTreeSet<_>>();
        let kontext_held = self.held.clone();
        let kontext = Auswertungskontext {
            held: &kontext_held,
            gewaehlt: ausgewaehlte_ids(&kontext_held),
            magiestatus: magiestatus(paket, &kontext_held),
        };
        let wert_je_wahl = match werte_ausdruck_aus(&gruppe.wert_je_wahl, &kontext) {
            Ok(Ausdruckswert::Zahl(wert)) => echt_runden(wert) as i32,
            _ => 0,
        };
        let ziel_ist_aktiv = |id: &KatalogId| {
            self.held
                .talente
                .as_ref()
                .and_then(|talente| talente.get(id))
                .is_some_and(|fertigkeit| fertigkeit.aktiviert)
                || self.held.weitere_fertigkeiten.iter().any(|fertigkeit| {
                    heldenreferenz_id(&fertigkeit.katalog) == Some(id) && fertigkeit.aktiviert
                })
        };
        if let Some(verteilung) = wahl
            .as_ref()
            .and_then(|wahl| wahl.punkteverteilung.as_ref())
        {
            let summe = verteilung
                .values()
                .map(|wert| i64::from(*wert))
                .sum::<i64>();
            let budget_ok = gruppe
                .punktebudget
                .is_some_and(|budget| summe == i64::from(budget));
            let schluessel_ok =
                verteilung.keys().collect::<std::collections::BTreeSet<_>>() == eindeutige;
            let nichtnegativ = verteilung.values().all(|wert| *wert >= 0);
            let max_ok = gruppe
                .maximum_pro_option
                .is_none_or(|maximum| verteilung.values().all(|wert| *wert <= i32::from(maximum)));
            if !budget_ok || !max_ok || !schluessel_ok || !nichtnegativ {
                self.fehler(
                    regel,
                    code,
                    "/auswahlen/paketwahlen",
                    "Die Punkteverteilung der Paketwahl ist ungültig.",
                );
                return;
            }
            if gruppe.ziel_muss_aktiv_sein && verteilung.keys().any(|id| !ziel_ist_aktiv(id)) {
                self.fehler(
                    regel,
                    "SCHRIFTPUNKTE_UNGUELTIG",
                    "/auswahlen/paketwahlen",
                    "Punkte dürfen nur auf bereits aktive Schriften verteilt werden.",
                );
                return;
            }
            for (id, wert) in verteilung {
                self.fuege_fertigkeitswert_hinzu(id, *wert, false, paket);
            }
        } else {
            if gruppe.punktebudget.is_some() {
                self.fehler(
                    regel,
                    code,
                    "/auswahlen/paketwahlen",
                    "Für diese Paketwahl fehlt die erforderliche Punkteverteilung.",
                );
                return;
            }
            if gruppe.ziel_muss_aktiv_sein
                && gewaehlt
                    .iter()
                    .filter_map(heldenreferenz_id)
                    .any(|id| !ziel_ist_aktiv(id))
            {
                self.fehler(
                    regel,
                    "SCHRIFTPUNKTE_UNGUELTIG",
                    "/auswahlen/paketwahlen",
                    "Punkte dürfen nur auf bereits aktive Schriften verteilt werden.",
                );
                return;
            }
            for referenz in gewaehlt {
                if let Some(id) = heldenreferenz_id(referenz) {
                    self.fuege_fertigkeitswert_hinzu(id, wert_je_wahl, false, paket);
                }
            }
        }
    }

    fn fuege_fertigkeitswert_hinzu(
        &mut self,
        id: &KatalogId,
        wert: i32,
        sprachkombination: bool,
        paket: &Regelpaket,
    ) {
        let Some(definition) = paket.kataloge.fertigkeit.get(id) else {
            return;
        };
        let Some(referenz) = heldenreferenz_aus_index(paket, Katalogart::Fertigkeit, id) else {
            return;
        };
        let talente = self.held.talente.get_or_insert_with(BTreeMap::new);
        // Ältere/importierte Zustände können eine Gabe in der zusätzlichen
        // Fertigkeitsliste führen. Deren Eingaben am vorhandenen Ort erneuern.
        let weitere_gabe = self.held.weitere_fertigkeiten.iter_mut().find(|f| {
            matches!(definition, Fertigkeitseintrag::Gabe { .. })
                && !talente.contains_key(id)
                && heldenreferenz_id(&f.katalog) == Some(id)
        });
        let eintrag = if let Some(gabe) = weitere_gabe {
            gabe
        } else {
            talente
                .entry(id.clone())
                .or_insert_with(|| talentvoraussetzungen::fertigkeitszustand(definition, referenz))
        };
        let vorher = eintrag.startwert_aus_paketen.unwrap_or(0);
        let neu = if sprachkombination && vorher != 0 {
            vorher.max(wert) + vorher.min(wert) / 2
        } else {
            vorher + wert
        };
        if wert > 0
            && (sprachrollen::ist_sprache(paket, id)
                || matches!(
                    definition,
                    Fertigkeitseintrag::Talent {
                        aktivierung: Talentaktivierung::Spezial,
                        ..
                    } | Fertigkeitseintrag::Gabe { .. }
                ))
        {
            eintrag.aktiviert = true;
        }
        eintrag.startwert_aus_paketen = Some(neu);
        eintrag.endwert = neu;
    }

    fn fuege_automatische_sf_hinzu(
        &mut self,
        referenz: &RegeldatenKatalogreferenz,
        herkunft: Sonderfertigkeitsherkunft,
        paket: &Regelpaket,
    ) {
        let Some(id) = regeldatenreferenz_id(referenz) else {
            return;
        };
        let Some(katalog) = heldenreferenz_aus_index(paket, Katalogart::Sonderfertigkeit, id)
        else {
            return;
        };
        // Ein aus einem Vorteil abgeleiteter Erwerb ersetzt keinen bezahlten
        // Besitz, der bei der Bewertung des Vorteils bereits berücksichtigt ist.
        if self.held.sonderfertigkeiten.iter().any(|wert| {
            heldenreferenz_id(&wert.katalog) == Some(id)
                && wert.erworben
                && (wert.zahlungswaehrung == Zahlungswaehrung::Enthalten
                    || herkunft == Sonderfertigkeitsherkunft::Ersatzwahl)
                && wert.variante.is_none()
                && wert.freie_auspraegung.is_none()
        }) {
            return;
        }
        self.held.sonderfertigkeiten.push(Sonderfertigkeitszustand {
            freie_auspraegung: None,
            katalog,
            instanz_id: InstanzId::neu(format!("paket-sf:{}", id.as_str())).unwrap(),
            variante: None,
            lernbeleg: None,
            herkunft,
            zahlungswaehrung: Zahlungswaehrung::Enthalten,
            listenpreis_ap: None,
            rabattquellen: Vec::new(),
            effektive_ap_kosten: 0,
            effektive_gp_kosten: None,
            verbreitung: Verbreitung::Variantenabhaengig,
            voraussetzungen_erfuellt: false,
            erworben: true,
            einsetzbar: false,
        });
    }

    fn fuege_verbilligte_sf_hinzu(
        &mut self,
        referenz: &RegeldatenKatalogreferenz,
        herkunft: Sonderfertigkeitsherkunft,
        ursprung: Option<&str>,
        paket: &Regelpaket,
    ) {
        let Some(id) = regeldatenreferenz_id(referenz) else {
            return;
        };
        let Some(katalog) = heldenreferenz_aus_index(paket, Katalogart::Sonderfertigkeit, id)
        else {
            return;
        };
        let instanz_id = InstanzId::neu(ursprung.map_or_else(
            || format!("paket-rabatt:{}", id.as_str()),
            |ursprung| format!("paket-rabatt:{ursprung}:{}", id.as_str()),
        ))
        .expect("stabile ID für Paketverbilligung");
        if ursprung.is_some()
            && self
                .held
                .sonderfertigkeiten
                .iter()
                .any(|s| s.instanz_id == instanz_id)
        {
            return;
        }
        self.held.sonderfertigkeiten.push(Sonderfertigkeitszustand {
            freie_auspraegung: None,
            katalog,
            instanz_id,
            variante: None,
            lernbeleg: None,
            herkunft,
            zahlungswaehrung: Zahlungswaehrung::Gp,
            listenpreis_ap: None,
            rabattquellen: vec![Rabattbeleg::neu("paketverbilligung").unwrap()],
            effektive_ap_kosten: 0,
            effektive_gp_kosten: None,
            verbreitung: Verbreitung::Variantenabhaengig,
            voraussetzungen_erfuellt: false,
            erworben: false,
            einsetzbar: false,
        });
    }

    fn uebernehme_referenzwaehler(
        &mut self,
        ursprung: &KatalogId,
        werte: &[ReferenzOderWahlgruppe],
        paket: &Regelpaket,
        besonderer_besitz: bool,
        regel: &str,
    ) {
        for wert in werte {
            match wert {
                ReferenzOderWahlgruppe::Referenz { referenz } => {
                    if let Some(id) = regeldatenreferenz_id(referenz) {
                        self.fuege_ausruestung_hinzu(id, paket, besonderer_besitz, 1);
                    }
                }
                ReferenzOderWahlgruppe::Wahl { gruppe } => {
                    let wahl = self.finde_paketwahl(ursprung, &gruppe.id);
                    let gewaehlt = wahl
                        .as_ref()
                        .map_or(&[][..], |wahl| wahl.gewaehlt.as_slice());
                    let gueltig = gewaehlt.len() >= usize::from(gruppe.minimum)
                        && gewaehlt.len() <= usize::from(gruppe.maximum)
                        && gewaehlt.iter().all(|referenz| {
                            heldenreferenz_id(referenz).is_some_and(|id| {
                                gruppe
                                    .optionen
                                    .iter()
                                    .filter_map(regeldatenreferenz_id)
                                    .any(|option| option == id)
                            })
                        });
                    if !gueltig {
                        let code = if regel == KULTUR_REGEL {
                            if besonderer_besitz {
                                "KULTUR_BESONDERER_BESITZ_UNGUELTIG"
                            } else {
                                "KULTUR_AUSRUESTUNGSWAHL_UNVOLLSTAENDIG"
                            }
                        } else {
                            "PROFESSION_WAHL_UNVOLLSTAENDIG"
                        };
                        self.fehler(
                            regel,
                            code,
                            "/auswahlen/paketwahlen",
                            "Eine Ausrüstungs- oder Besitzwahl ist unvollständig.",
                        );
                    } else {
                        for referenz in gewaehlt {
                            if let Some(id) = heldenreferenz_id(referenz) {
                                self.fuege_ausruestung_hinzu(id, paket, besonderer_besitz, 1);
                            }
                        }
                    }
                }
            }
        }
    }

    fn fuege_ausruestung_hinzu(
        &mut self,
        id: &KatalogId,
        paket: &Regelpaket,
        besonderer_besitz: bool,
        anzahl: u16,
    ) {
        let Some(referenz) = heldenreferenz_aus_index(paket, Katalogart::Ausruestung, id) else {
            return;
        };
        let ausruestung = self.held.ausruestung.get_or_insert_with(|| Ausruestung {
            professionspaket: Vec::new(),
            startkapital_silbertaler: 0,
            zusatzbudget_silbertaler: 0,
            kauefe: Vec::new(),
            restgeld_silbertaler: Fachzahl::neu(0.0).unwrap(),
            besonderer_besitz: Vec::new(),
        });
        if besonderer_besitz {
            ausruestung
                .besonderer_besitz
                .push(BesondererBesitz::Gegenstand { katalog: referenz });
        } else {
            ausruestung.professionspaket.extend(std::iter::repeat_n(
                Ausruestungsreferenz { katalog: referenz },
                usize::from(anzahl),
            ));
        }
    }

    fn pruefe_magieauswahlen(
        &mut self,
        ursprung: &KatalogId,
        magie: &Magiepaket,
        paket: &Regelpaket,
        regel: &str,
    ) {
        for gruppe in &magie.hauszauber_wahlen {
            if !self.wahlgruppe_hat_gueltige_anzahl(ursprung, gruppe) {
                self.fehler(
                    regel,
                    "KULTUR_HAUSZAUBERWAHL_UNVOLLSTAENDIG",
                    "/auswahlen/paketwahlen",
                    "Die Hauszauberwahl ist unvollständig.",
                );
            }
        }
        for gruppe in &magie.leittalent_wahlen {
            if !self.wahlgruppe_hat_gueltige_anzahl(ursprung, gruppe) {
                self.fehler(
                    regel,
                    "KULTUR_LEITTALENTWAHL_UNGUELTIG",
                    "/auswahlen/paketwahlen",
                    "Die Leittalentwahl ist ungültig.",
                );
            }
        }
        for referenz in &magie.magische_sonderfertigkeiten {
            let vorhanden = regeldatenreferenz_id(referenz).is_some_and(|id| {
                self.held
                    .sonderfertigkeiten
                    .iter()
                    .any(|wert| heldenreferenz_id(&wert.katalog) == Some(id))
            });
            if !vorhanden {
                self.fehler(
                    regel,
                    "KULTUR_MAGISCHE_SF_FEHLT",
                    "/sonderfertigkeiten",
                    "Eine vorgeschriebene magische Sonderfertigkeit fehlt.",
                );
            }
            self.fuege_automatische_sf_hinzu(referenz, Sonderfertigkeitsherkunft::Kultur, paket);
        }
        self.uebernehme_referenzwaehler(ursprung, &magie.ausruestung, paket, false, regel);
        self.uebernehme_referenzwaehler(ursprung, &magie.besonderer_besitz, paket, true, regel);
    }

    fn wahlgruppe_hat_gueltige_anzahl(&self, ursprung: &KatalogId, gruppe: &Wahlgruppe) -> bool {
        self.finde_paketwahl(ursprung, &gruppe.id)
            .is_some_and(|wahl| {
                wahl.gewaehlt.len() >= usize::from(gruppe.minimum)
                    && wahl.gewaehlt.len() <= usize::from(gruppe.maximum)
            })
    }

    fn uebernehme_professionsmagie(
        &mut self,
        ursprung: &KatalogId,
        magie: &ProfessionsMagiepaket,
        paket: &Regelpaket,
    ) {
        if let Some(asp) = magie.asp_modifikation {
            *self
                .grundwert_modifikatoren
                .entry("astralenergie".to_owned())
                .or_default() += i32::from(asp);
        }
        if let Some(ritualkenntnis) = &magie.ritualkenntnis {
            if let Some(id) = regeldatenreferenz_id(&ritualkenntnis.referenz) {
                let kontext = self.kontext(paket);
                if let Ok(Ausdruckswert::Zahl(wert)) =
                    werte_ausdruck_aus(&ritualkenntnis.wert, &kontext)
                {
                    self.fuege_fertigkeitswert_hinzu(id, echt_runden(wert) as i32, false, paket);
                }
            }
        }
        for wert in &magie.sonderfertigkeiten {
            match wert {
                ReferenzOderWahlgruppe::Referenz { referenz } => self.fuege_automatische_sf_hinzu(
                    referenz,
                    Sonderfertigkeitsherkunft::Profession,
                    paket,
                ),
                ReferenzOderWahlgruppe::Wahl { gruppe } => {
                    if !self.wahlgruppe_hat_gueltige_anzahl(ursprung, gruppe) {
                        self.fehler(
                            PROFESSION_REGEL,
                            "PROFESSION_WAHL_UNVOLLSTAENDIG",
                            "/auswahlen/paketwahlen",
                            "Eine magische Pflichtwahl ist unvollständig.",
                        );
                    }
                }
            }
        }
        if self.uebernehme_paketzauber(ursprung, magie, paket) {
            return;
        }
        for wert in &magie.hauszauber {
            if let ReferenzOderWahlgruppe::Wahl { gruppe } = wert {
                if !self.wahlgruppe_hat_gueltige_anzahl(ursprung, gruppe) {
                    self.fehler(
                        PROFESSION_REGEL,
                        "PROFESSION_WAHL_UNVOLLSTAENDIG",
                        "/auswahlen/paketwahlen",
                        "Die Hauszauberwahl ist unvollständig.",
                    );
                }
            }
        }
        for wert in &magie.zauber {
            if let WertOderWahlgruppe::Wahl { gruppe } = wert {
                if !self.wahlgruppe_hat_gueltige_anzahl(ursprung, gruppe) {
                    self.fehler(
                        PROFESSION_REGEL,
                        "PROFESSION_WAHL_UNVOLLSTAENDIG",
                        "/auswahlen/paketwahlen",
                        "Eine Zauberwahl ist unvollständig.",
                    );
                }
            }
        }
    }

    fn uebernehme_liturgiepaket(
        &mut self,
        ursprung: &KatalogId,
        liturgie: &Liturgiepaket,
        paket: &Regelpaket,
    ) {
        if let Some(kap) = liturgie.kap_modifikation {
            *self
                .grundwert_modifikatoren
                .entry("karmaenergie".to_owned())
                .or_default() += i32::from(kap);
        }
        if let Some(id) = regeldatenreferenz_id(&liturgie.liturgiekenntnis.referenz) {
            let kontext = self.kontext(paket);
            if let Ok(Ausdruckswert::Zahl(wert)) =
                werte_ausdruck_aus(&liturgie.liturgiekenntnis.wert, &kontext)
            {
                self.fuege_fertigkeitswert_hinzu(id, echt_runden(wert) as i32, false, paket);
            }
        }
        let weihe =
            regeldatenreferenz_id(&liturgie.weihe).and_then(|id| paket.kataloge.weihe.get(id));
        if !weihe.is_some_and(|weihe| {
            regeldatenreferenz_id(&liturgie.liturgiekenntnis.referenz).is_some()
                && regeldatenreferenz_id(&weihe.liturgiekenntnis)
                    == regeldatenreferenz_id(&liturgie.liturgiekenntnis.referenz)
        }) {
            self.fehler(
                PROFESSION_REGEL,
                "PROFESSIONSDATEN_UNVOLLSTAENDIG",
                "/auswahlen/profession/liturgiepaket/liturgiekenntnis",
                "Die vergebene Kenntnis passt nicht zur Weihe des Pakets.",
            );
        }
        for wert in liturgie
            .liturgien
            .iter()
            .chain(&liturgie.verbilligte_liturgien)
        {
            match liturgiepaket::liturgie_ids(wert, |gruppe| self.finde_paketwahl(ursprung, gruppe))
            {
                Ok(ids) => {
                    for id in ids {
                        if !liturgiepaket::zugelassen(paket, &id, weihe) {
                            self.fehler(
                                PROFESSION_REGEL,
                                "PROFESSIONSDATEN_UNVOLLSTAENDIG",
                                "/auswahlen/profession/liturgiepaket",
                                "Eine Liturgie fehlt im Katalog oder passt nicht zur Weihe des Pakets.",
                            );
                        }
                    }
                }
                Err(liturgiepaket::Liturgiewahlfehler::Referenz) => self.fehler(
                    PROFESSION_REGEL,
                    "PROFESSIONSDATEN_UNVOLLSTAENDIG",
                    "/auswahlen/profession/liturgiepaket",
                    "Eine Liturgievergabe benötigt eine aufgelöste Liturgiereferenz.",
                ),
                Err(liturgiepaket::Liturgiewahlfehler::Wahl) => self.fehler(
                    PROFESSION_REGEL,
                    "PROFESSION_WAHL_UNVOLLSTAENDIG",
                    "/auswahlen/paketwahlen",
                    "Eine Liturgiewahl fehlt oder enthält nicht erlaubte Optionen.",
                ),
            }
        }
    }

    fn ritualangebote(&self) -> Professionsrituale {
        Professionsrituale {
            enthalten: self.enthaltene_rituale.values().cloned().collect(),
            verbilligt: self
                .verbilligte_rituale
                .iter()
                .filter(|(id, _)| !self.enthaltene_rituale.contains_key(*id))
                .map(|(_, r)| r.clone())
                .collect(),
        }
    }

    fn uebernehme_ritualpaket(
        &mut self,
        ursprung: &KatalogId,
        ritual: &Ritualpaket,
        paket: &Regelpaket,
    ) {
        let kontext_held = self.held.clone();
        let kontext = Auswertungskontext {
            held: &kontext_held,
            gewaehlt: ausgewaehlte_ids(&kontext_held),
            magiestatus: magiestatus(paket, &kontext_held),
        };
        if !ritual
            .bedingungen
            .iter()
            .all(|b| matches!(pruefe_bedingung(b, &kontext), Ok(true)))
        {
            self.fehler(
                PROFESSION_REGEL,
                "PROFESSION_VORAUSSETZUNG_NICHT_ERFUELLT",
                "/auswahlen/profession/ritualpaket",
                "Eine Voraussetzung des Ritualpakets ist nicht erfüllt.",
            );
            return;
        }
        for kenntnis in &ritual.ritualkenntnisse {
            if let Some(id) = regeldatenreferenz_id(&kenntnis.referenz) {
                if paket
                    .kataloge
                    .fertigkeit
                    .get(id)
                    .is_some_and(|f| f.art() == Fertigkeitsart::Ritualkenntnis)
                {
                    if let Ok(Ausdruckswert::Zahl(wert)) =
                        werte_ausdruck_aus(&kenntnis.wert, &kontext)
                    {
                        self.fuege_fertigkeitswert_hinzu(
                            id,
                            echt_runden(wert) as i32,
                            false,
                            paket,
                        );
                    }
                } else {
                    self.fehler(PROFESSION_REGEL, "PROFESSIONSDATEN_UNVOLLSTAENDIG",
                        "/auswahlen/profession/ritualpaket/ritualkenntnisse", "Eine vergebene Ritualkenntnis fehlt oder besitzt die falsche Fertigkeitsart.");
                }
            }
        }
        let mut vergaben = ritual
            .rituale
            .iter()
            .map(|vergabe| (vergabe, true))
            .chain(
                ritual
                    .verbilligte_rituale
                    .iter()
                    .map(|vergabe| (vergabe, false)),
            )
            .collect::<Vec<_>>();
        for bedingt in &ritual.bedingte_rituale {
            match bedingt.bedingungen.iter().try_fold(true, |erfuellt, b| {
                pruefe_bedingung(b, &kontext).map(|wert| erfuellt && wert)
            }) {
                Ok(true) => {
                    vergaben.extend(bedingt.rituale.iter().map(|vergabe| (vergabe, true)));
                    vergaben.extend(
                        bedingt
                            .verbilligte_rituale
                            .iter()
                            .map(|vergabe| (vergabe, false)),
                    );
                }
                Ok(false) => {}
                Err(_) => self.fehler(
                    PROFESSION_REGEL,
                    "PROFESSIONSDATEN_UNVOLLSTAENDIG",
                    "/auswahlen/profession/ritualpaket/bedingte_rituale",
                    "Eine bedingte Ritualvergabe kann nicht ausgewertet werden.",
                ),
            }
        }
        for (vergabe, enthalten) in vergaben {
            let ids = match vergabe {
                ReferenzOderWahlgruppe::Referenz {
                    referenz:
                        RegeldatenKatalogreferenz::Aufgeloest {
                            katalogart: Katalogart::Ritual,
                            id,
                        },
                } => vec![id.clone()],
                ReferenzOderWahlgruppe::Referenz { .. } => {
                    self.fehler(
                        PROFESSION_REGEL,
                        "PROFESSIONSDATEN_UNVOLLSTAENDIG",
                        "/auswahlen/profession/ritualpaket",
                        "Eine Ritualvergabe benötigt eine aufgelöste Ritualreferenz.",
                    );
                    Vec::new()
                }
                ReferenzOderWahlgruppe::Wahl { gruppe } => {
                    let wahl = self.finde_paketwahl(ursprung, &gruppe.id);
                    let gewaehlt = wahl.as_ref().map_or(&[][..], |w| w.gewaehlt.as_slice());
                    let ids = gewaehlt
                        .iter()
                        .filter_map(|referenz| match referenz {
                            Katalogreferenz::Aufgeloest {
                                katalogart: Katalogart::Ritual,
                                id,
                                ..
                            } => Some(id.clone()),
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    let gueltig = ids.len() == gewaehlt.len()
                        && ids.len() >= usize::from(gruppe.minimum)
                        && ids.len() <= usize::from(gruppe.maximum)
                        && (!gruppe.verschieden || ids.iter().collect::<std::collections::BTreeSet<_>>().len() == ids.len())
                        && ids.iter().all(|id| gruppe.optionen.iter().any(|option| matches!(option,
                            RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Ritual, id: option_id } if option_id == id)));
                    if gueltig {
                        ids
                    } else {
                        self.fehler(
                            PROFESSION_REGEL,
                            "PROFESSION_WAHL_UNVOLLSTAENDIG",
                            "/auswahlen/paketwahlen",
                            "Eine Ritualwahl fehlt oder enthält nicht erlaubte Optionen.",
                        );
                        Vec::new()
                    }
                }
            };
            for id in ids {
                if !paket.kataloge.ritual.get(&id).is_some_and(|eintrag| {
                    regeldatenreferenz_id(&ritual.tradition)
                        .is_some_and(|t| eintrag.zugang.erlaubt_fuer(t))
                }) {
                    self.fehler(PROFESSION_REGEL, "PROFESSIONSDATEN_UNVOLLSTAENDIG",
                        "/auswahlen/profession/ritualpaket", "Eine Ritualvergabe fehlt im Katalog oder passt nicht zur Tradition des Pakets.");
                } else if let Some(referenz) =
                    heldenreferenz_aus_index(paket, Katalogart::Ritual, &id)
                {
                    if enthalten {
                        self.enthaltene_rituale.insert(id, referenz);
                    } else {
                        self.verbilligte_rituale.insert(id, referenz);
                    }
                }
            }
        }
        self.uebernehme_referenzwaehler(
            ursprung,
            &ritual.ritualgegenstaende,
            paket,
            false,
            PROFESSION_REGEL,
        );
    }

    fn werte_aussehen_aus(&mut self, paket: &Regelpaket) {
        let Some(mut aussehen) = self.held.aussehen.take() else {
            return;
        };
        let rassen_id = self
            .held
            .auswahlen
            .as_ref()
            .and_then(|auswahlen| auswahlen.rasse.as_ref())
            .and_then(heldenreferenz_id)
            .cloned();
        let Some(rasse) = rassen_id
            .as_ref()
            .and_then(|id| paket.kataloge.rasse.get(id))
        else {
            self.held.aussehen = Some(aussehen);
            return;
        };

        let (effektives_aussehen, feste_werte, fehler) =
            aussehen::aufloesen(&self.held, paket, rasse);
        aussehen.tabellenwerte.extend(feste_werte);
        for fehler in fehler {
            self.ausdrucksfehler(RASSE_REGEL, "/aussehen", fehler);
        }

        for tabelle in &effektives_aussehen.wuerfeltabellen {
            if let Some(bedingung) = &tabelle.bedingung {
                let kontext = self.kontext(paket);
                if matches!(pruefe_bedingung(bedingung, &kontext), Ok(false)) {
                    continue;
                }
            }
            let Some(wurf) = aussehen
                .wuerfe
                .iter()
                .find(|wurf| wurf.tabelle_id == tabelle.id)
            else {
                self.fehler(
                    RASSE_REGEL,
                    "AUSSEHENSWURF_FEHLT",
                    "/aussehen/wuerfe",
                    &format!("Für {} fehlt ein Würfelergebnis.", tabelle.id.as_str()),
                );
                continue;
            };
            let gruppengroesse = usize::from(tabelle.wurf.anzahl);
            let erwartete_anzahl = gruppengroesse * usize::from(tabelle.anzahl_wuerfe);
            if wurf.ergebnisse.len() != erwartete_anzahl
                || wurf
                    .ergebnisse
                    .iter()
                    .any(|wert| *wert == 0 || *wert > tabelle.wurf.seiten)
            {
                self.fehler(
                    RASSE_REGEL,
                    "AUSSEHENSWURF_UNGUELTIG",
                    "/aussehen/wuerfe",
                    &format!("Der Würfelwurf für {} ist ungültig.", tabelle.id.as_str()),
                );
                continue;
            }
            let werte = wurf
                .ergebnisse
                .chunks(gruppengroesse)
                .filter_map(|gruppe| {
                    let summe = gruppe.iter().map(|wert| i32::from(*wert)).sum::<i32>()
                        + i32::from(tabelle.wurf.bonus);
                    tabelle
                        .eintraege
                        .iter()
                        .find(|eintrag| {
                            summe >= i32::from(eintrag.von) && summe <= i32::from(eintrag.bis)
                        })
                        .map(|eintrag| eintrag.anzeig_name.clone())
                })
                .collect::<Vec<_>>();
            if werte.len() == usize::from(tabelle.anzahl_wuerfe) {
                let wert = if tabelle.auswertung == Wuerfelauswertungsart::ZweiWuerfeGleichheit
                    && werte.len() == 2
                    && werte[0] == werte[1]
                {
                    werte[0].clone()
                } else {
                    werte.join(", ")
                };
                aussehen.tabellenwerte.insert(tabelle.id.clone(), wert);
            }
        }

        let groessen_id = KatalogId::neu("groesse").expect("stabile ID");
        if let Some(wurf) = aussehen
            .wuerfe
            .iter()
            .find(|wurf| wurf.tabelle_id == groessen_id)
        {
            let formel = &effektives_aussehen.groesse;
            let mut erwartete_wuerfe = vec![formel.wurf.clone()];
            for bedingt in &formel.zusaetzliche_wuerfe {
                let kontext = self.kontext(paket);
                if matches!(pruefe_bedingung(&bedingt.wenn, &kontext), Ok(true)) {
                    erwartete_wuerfe.push(bedingt.wurf.clone());
                }
            }
            let erwartete_anzahl = erwartete_wuerfe
                .iter()
                .map(|wert| usize::from(wert.anzahl))
                .sum::<usize>();
            let mut offset = 0;
            let gueltig = wurf.ergebnisse.len() == erwartete_anzahl
                && erwartete_wuerfe.iter().all(|ausdruck| {
                    let ende = offset + usize::from(ausdruck.anzahl);
                    let ok = wurf.ergebnisse[offset..ende]
                        .iter()
                        .all(|wert| *wert > 0 && *wert <= ausdruck.seiten);
                    offset = ende;
                    ok
                });
            if gueltig {
                let groesse = i32::from(formel.konstante_cm)
                    + wurf
                        .ergebnisse
                        .iter()
                        .map(|wert| i32::from(*wert))
                        .sum::<i32>()
                    + erwartete_wuerfe
                        .iter()
                        .map(|wert| i32::from(wert.bonus))
                        .sum::<i32>();
                aussehen.groesse_cm = Some(groesse);
                aussehen.gewicht_stein = Fachzahl::neu(f64::from(
                    groesse + i32::from(effektives_aussehen.gewicht.offset_stein),
                ))
                .ok();
            } else {
                self.fehler(
                    RASSE_REGEL,
                    "GROESSENWURF_UNGUELTIG",
                    "/aussehen/wuerfe",
                    "Der Größenwurf ist ungültig.",
                );
            }
        } else {
            self.fehler(
                RASSE_REGEL,
                "GROESSENWURF_FEHLT",
                "/aussehen/wuerfe",
                "Der Größenwurf fehlt.",
            );
        }
        self.held.aussehen = Some(aussehen);
    }

    fn wende_operationen_an(
        &mut self,
        operationen: &[(Paketoperation, String, Quellenreferenz, Katalogart)],
        eigenschaftsmods: &mut BTreeMap<Eigenschaft, Vec<Wertbeitrag>>,
        so_minimum: &mut i32,
        so_maxima: &mut Vec<i32>,
        paket: &Regelpaket,
    ) -> Result<(), Regelenginefehler> {
        self.loese_paket_sf_operationen_auf(operationen, paket);
        self.vergebe_punktmerkmale(operationen, paket);
        self.vergebe_weihemerkmale(paket);
        let mut ersetzungen = BTreeMap::<String, String>::new();
        for ersetzend in [true, false] {
            for (operation, ursprung, quelle, art) in operationen {
                let ist_ersetzend = matches!(
                    operation,
                    Paketoperation::WertErsetzen { .. }
                        | Paketoperation::ReferenzEntfernen { .. }
                        | Paketoperation::SammlungErsetzen { .. }
                        | Paketoperation::EigenschaftsmodifikatorenErsetzen { .. }
                        | Paketoperation::GrundwertmodifikatorenErsetzen { .. }
                        | Paketoperation::TalentmodifikatorenErsetzen { .. }
                        | Paketoperation::WuerfeltabelleErsetzen { .. }
                        | Paketoperation::WuerfeltabelleEntfernen { .. }
                        | Paketoperation::AussehenswertFestsetzen { .. }
                        | Paketoperation::GroessenformelErsetzen { .. }
                        | Paketoperation::GewichtsformelErsetzen { .. }
                );
                if ist_ersetzend != ersetzend {
                    continue;
                }
                match operation {
                    Paketoperation::MerkmalVergeben { .. }
                    | Paketoperation::WeiheVergeben { .. }
                    | Paketoperation::TalentwahlUmverteilung { .. }
                    | Paketoperation::SprachSchriftwahl { .. }
                    | Paketoperation::RegionaleSprachSchriftwahl { .. }
                    | Paketoperation::RegionalerSprachSchriftzusatz { .. }
                    | Paketoperation::Grundausruestung { .. }
                    | Paketoperation::BesondererBesitzErsetzen { .. }
                    | Paketoperation::SonderfertigkeitVergeben { .. }
                    | Paketoperation::SonderfertigkeitAlternative { .. }
                    | Paketoperation::SonderfertigkeitErsetzen { .. }
                    | Paketoperation::SonderfertigkeitEntfernen { .. } => {}
                    Paketoperation::WertAddieren { ziel, wert }
                    | Paketoperation::WertErsetzen { ziel, wert } => {
                        let kontext = self.kontext(paket);
                        let wert =
                            match werte_ausdruck_aus(wert, &kontext).and_then(|wert| match wert {
                                Ausdruckswert::Zahl(wert) => Ok(wert),
                                _ => Err(Ausdrucksfehler::Typkonflikt("Zahl erwartet")),
                            }) {
                                Ok(wert) => wert,
                                Err(fehler) => {
                                    self.ausdrucksfehler(PROFESSION_REGEL, "/auswahlen", fehler);
                                    continue;
                                }
                            };
                        let schluessel = wertziel_schluessel(ziel);
                        if matches!(operation, Paketoperation::WertErsetzen { .. }) {
                            if let Some(vorher) =
                                ersetzungen.insert(schluessel.clone(), ursprung.clone())
                            {
                                if vorher != *ursprung {
                                    self.fehler(
                                        PROFESSION_REGEL,
                                        "PAKETOPERATION_KONFLIKT",
                                        "/auswahlen",
                                        &format!("Widersprüchliche Ersetzungen für {schluessel}."),
                                    );
                                    continue;
                                }
                            }
                        }
                        let ersetze = matches!(operation, Paketoperation::WertErsetzen { .. });
                        match ziel.art {
                            Wertzielart::Eigenschaft => {
                                if let Some(eigenschaft) = ziel.eigenschaft {
                                    if ersetze {
                                        eigenschaftsmods
                                            .insert(regel_eigenschaft(eigenschaft), Vec::new());
                                    }
                                    fuege_eigenschaftsmodifikation_hinzu(
                                        eigenschaftsmods,
                                        eigenschaft,
                                        wert_als_i32(wert)?,
                                        Wertbeitragsart::Regel,
                                        &KatalogId::neu(ursprung.clone()).map_err(|error| {
                                            Regelenginefehler::Invariante {
                                                detail: error.to_string(),
                                            }
                                        })?,
                                        quelle,
                                    )?;
                                }
                            }
                            Wertzielart::SozialstatusMinimum => {
                                if ersetze {
                                    *so_minimum = wert_als_i32(wert)?;
                                } else {
                                    *so_minimum += wert_als_i32(wert)?;
                                }
                            }
                            Wertzielart::SozialstatusMaximum => {
                                if ersetze {
                                    so_maxima.clear();
                                }
                                so_maxima.push(wert_als_i32(wert)?);
                            }
                            Wertzielart::Grundwert => {
                                if let Some(id) = &ziel.id {
                                    let eintrag = self
                                        .grundwert_modifikatoren
                                        .entry(id.as_str().to_owned())
                                        .or_default();
                                    if ersetze {
                                        *eintrag = wert_als_i32(wert)?;
                                    } else {
                                        *eintrag += wert_als_i32(wert)?;
                                    }
                                }
                            }
                            Wertzielart::Talentwert | Wertzielart::Sprachwert => {
                                if let Some(id) = &ziel.id {
                                    self.fuege_fertigkeitswert_hinzu(id, 0, false, paket);
                                    let eintrag =
                                        self.talentmodifikatoren.entry(id.clone()).or_default();
                                    if ersetze {
                                        *eintrag = wert_als_i32(wert)?;
                                    } else {
                                        *eintrag += wert_als_i32(wert)?;
                                    }
                                }
                            }
                            Wertzielart::Asp => {
                                let eintrag = self
                                    .grundwert_modifikatoren
                                    .entry("astralenergie".to_owned())
                                    .or_default();
                                if ersetze {
                                    *eintrag = wert_als_i32(wert)?;
                                } else {
                                    *eintrag += wert_als_i32(wert)?;
                                }
                            }
                            Wertzielart::Kap => {
                                let eintrag = self
                                    .grundwert_modifikatoren
                                    .entry("karmaenergie".to_owned())
                                    .or_default();
                                if ersetze {
                                    *eintrag = wert_als_i32(wert)?;
                                } else {
                                    *eintrag += wert_als_i32(wert)?;
                                }
                            }
                        }
                    }
                    Paketoperation::ReferenzHinzufuegen { ziel, referenz }
                        if matches!(
                            ziel,
                            Sammlungsziel::Sonderfertigkeiten
                                | Sammlungsziel::VerbilligteSonderfertigkeiten
                        ) =>
                    {
                        self.pruefe_regeldatenreferenzen(
                            std::iter::once(referenz),
                            paket,
                            PROFESSION_REGEL,
                            "/auswahlen",
                        );
                        let id = KatalogId::neu(ursprung.clone()).expect("Katalog-ID");
                        let herkunft = if paket.kataloge.rasse.contains_key(&id)
                            || paket.kataloge.rassenvariante.contains_key(&id)
                        {
                            Sonderfertigkeitsherkunft::Rasse
                        } else if paket.kataloge.kultur.contains_key(&id)
                            || paket.kataloge.kulturvariante.contains_key(&id)
                        {
                            Sonderfertigkeitsherkunft::Kultur
                        } else {
                            Sonderfertigkeitsherkunft::Profession
                        };
                        if *ziel == Sammlungsziel::Sonderfertigkeiten {
                            self.fuege_automatische_sf_hinzu(referenz, herkunft, paket);
                        } else {
                            let rabattursprung = (herkunft
                                == Sonderfertigkeitsherkunft::Profession
                                && paketursprung_ab_schema_24(paket, *art, &id))
                            .then_some(ursprung.as_str());
                            self.fuege_verbilligte_sf_hinzu(
                                referenz,
                                herkunft,
                                rabattursprung,
                                paket,
                            );
                        }
                    }

                    Paketoperation::ReferenzHinzufuegen {
                        ziel,
                        referenz:
                            RegeldatenKatalogreferenz::Ausstehend {
                                katalogart: Katalogart::Merkmal,
                                erwartete_id: Some(_),
                                anzeig_name: name,
                                ..
                            },
                    } if ziel.ist_merkmalshinweis()
                        && !name.trim().is_empty()
                        && KatalogId::neu(ursprung.clone())
                            .is_ok_and(|id| merkmalshinweis_ursprung(paket, *art, &id)) => {}
                    Paketoperation::ReferenzHinzufuegen { ziel, referenz }
                        if matches!(ziel, Sammlungsziel::Vorteile | Sammlungsziel::Nachteile)
                            && matches!(
                                art,
                                Katalogart::Kultur
                                    | Katalogart::Kulturvariante
                                    | Katalogart::Profession
                                    | Katalogart::Professionsvariante
                            )
                            && KatalogId::neu(ursprung.clone())
                                .is_ok_and(|id| paketursprung_ab_schema_24(paket, *art, &id)) =>
                    {
                        let herkunft =
                            if matches!(art, Katalogart::Kultur | Katalogart::Kulturvariante) {
                                Merkmalsherkunft::Kultur
                            } else {
                                Merkmalsherkunft::Profession
                            };
                        self.vergebe_binaeres_paketmerkmal(
                            referenz,
                            paket,
                            herkunft,
                            *ziel == Sammlungsziel::Vorteile,
                        );
                    }
                    Paketoperation::ReferenzHinzufuegen { ziel, referenz }
                        if ziel.ist_merkmalshinweis()
                            && KatalogId::neu(ursprung.clone()).is_ok_and(|id| {
                                kulturvarianten::gepruefter_kulturursprung(paket, *art, &id)
                            })
                            && matches!(referenz, RegeldatenKatalogreferenz::Ausstehend {
                                katalogart: Katalogart::Merkmal, erwartete_id: Some(_), anzeig_name, ..
                            } if !anzeig_name.trim().is_empty()) => {}
                    Paketoperation::ReferenzHinzufuegen {
                        ziel: Sammlungsziel::Ausruestung,
                        referenz:
                            RegeldatenKatalogreferenz::Aufgeloest {
                                katalogart: Katalogart::Ausruestung,
                                id,
                            },
                    } if *art == Katalogart::Professionsvariante
                        && paket.manifest.schema_version.wert() >= 40
                        && KatalogId::neu(ursprung.clone()).is_ok_and(|u| {
                            indexeintrag(paket, *art, &u)
                                .and_then(|e| e.ursprungs_schema_version)
                                .is_some_and(|v| v.wert() >= 40)
                        }) =>
                    {
                        self.fuege_ausruestung_hinzu(id, paket, false, 1)
                    }
                    Paketoperation::ReferenzHinzufuegen { referenz, .. }
                    | Paketoperation::ReferenzEntfernen { referenz, .. } => self
                        .pruefe_regeldatenreferenzen(
                            std::iter::once(referenz),
                            paket,
                            PROFESSION_REGEL,
                            "/auswahlen",
                        ),
                    Paketoperation::SammlungErsetzen { referenzen, .. } => self
                        .pruefe_regeldatenreferenzen(
                            referenzen.iter(),
                            paket,
                            PROFESSION_REGEL,
                            "/auswahlen",
                        ),
                    Paketoperation::EigenschaftsmodifikatorenErsetzen { werte } => {
                        eigenschaftsmods.clear();
                        for (eigenschaft, wert) in werte {
                            fuege_eigenschaftsmodifikation_hinzu(
                                eigenschaftsmods,
                                *eigenschaft,
                                i32::from(*wert),
                                Wertbeitragsart::Regel,
                                &KatalogId::neu(ursprung.clone()).map_err(|error| {
                                    Regelenginefehler::Invariante {
                                        detail: error.to_string(),
                                    }
                                })?,
                                quelle,
                            )?;
                        }
                    }
                    Paketoperation::GrundwertmodifikatorenErsetzen { werte } => {
                        self.grundwert_modifikatoren = werte
                            .iter()
                            .map(|(id, wert)| (id.as_str().to_owned(), i32::from(*wert)))
                            .collect();
                    }
                    Paketoperation::TalentmodifikatorenErsetzen { werte } => {
                        self.talentmodifikatoren = werte
                            .iter()
                            .map(|(id, wert)| (id.clone(), i32::from(*wert)))
                            .collect();
                    }
                    Paketoperation::WuerfeltabelleErsetzen { .. }
                    | Paketoperation::WuerfeltabelleEntfernen { .. }
                    | Paketoperation::AussehenswertFestsetzen { .. }
                    | Paketoperation::GroessenformelErsetzen { .. }
                    | Paketoperation::GewichtsformelErsetzen { .. } => {
                        // DATA-004 formalisiert diese verlustfreien Paketoperationen.
                        // Ihre fachliche Auswertung wird durch die fallgenauen
                        // QA-001-Szenarien vervollständigt.
                    }
                    Paketoperation::Ausstehend { detail, quelle, .. } => self.blocker_mit_quelle(
                        PROFESSION_REGEL,
                        "REGEL_AUSSTEHEND",
                        "/auswahlen",
                        detail,
                        quelle.clone(),
                    ),
                }
            }
        }
        Ok(())
    }

    fn wende_eigenschaftsmodifikationen_an(
        &mut self,
        modifikationen: BTreeMap<Eigenschaft, Vec<Wertbeitrag>>,
    ) {
        {
            let Some(werte) = &mut self.held.eigenschaften else {
                return;
            };
            for (eigenschaft, beitraege) in modifikationen {
                if let Some(wert) = werte.get_mut(&eigenschaft) {
                    let summe: f64 = beitraege.iter().map(|beitrag| beitrag.wert.wert()).sum();
                    wert.modifikatoren = beitraege;
                    wert.endwert =
                        Fachzahl::neu(wert.basiswert.wert() + summe).expect("endliche Summanden");
                }
            }
        }
        let werte = self.held.eigenschaften.as_ref().expect("oben geprüft");
        let mut basis_summe = 0.0;
        let mut meldungen = Vec::new();
        for eigenschaft in alle_eigenschaften() {
            match werte.get(&eigenschaft) {
                Some(wert) => {
                    basis_summe += wert.basiswert.wert();
                    if wert.basiswert.wert() < f64::from(EIGENSCHAFT_BASIS_MINIMUM) {
                        meldungen.push((
                            "EIGENSCHAFT_UNTER_8",
                            format!("/eigenschaften/{}", eigenschaft_code(eigenschaft)),
                            "Ein Eigenschaftsbasiswert liegt unter 8.",
                        ));
                    } else if wert.basiswert.wert() > f64::from(EIGENSCHAFT_BASIS_MAXIMUM) {
                        meldungen.push((
                            "EIGENSCHAFT_UEBER_14",
                            format!("/eigenschaften/{}", eigenschaft_code(eigenschaft)),
                            "Ein Eigenschaftsbasiswert liegt über 14.",
                        ));
                    }
                }
                None => meldungen.push((
                    "EIGENSCHAFT_FEHLT",
                    "/eigenschaften".to_owned(),
                    "Nicht alle acht Eigenschaften sind vorhanden.",
                )),
            }
        }
        for (code, pfad, meldung) in meldungen {
            self.fehler(EIGENSCHAFTEN_REGEL, code, &pfad, meldung);
        }
        if basis_summe > f64::from(EIGENSCHAFTSSUMME_MAXIMUM) {
            self.fehler(
                EIGENSCHAFTEN_REGEL,
                "EIGENSCHAFTSSUMME_UEBER_100",
                "/eigenschaften",
                "Die Summe der Eigenschaftsbasiswerte liegt über 100.",
            );
        }
        let gp = basis_summe.round() as i32;
        if gp != 0 {
            self.gp_buchung(
                EIGENSCHAFTEN_REGEL,
                "eigenschaftssumme",
                -gp,
                "eigenschaften",
                &quelle_fuer(EIGENSCHAFTEN_REGEL),
                None,
            );
        }
    }

    fn werte_so_aus(&mut self, minimum: i32, maxima: Vec<i32>) {
        let Some(so) = &mut self.held.sozialstatus else {
            return;
        };
        let maximum = maxima.into_iter().min().unwrap_or(so.profession_maximum);
        so.profession_minimum = minimum;
        so.kultur_maximum = Some(maximum);
        so.profession_maximum = maximum;
        so.effektives_maximum = maximum;
        so.gp_kosten = (so.gewaehlt - minimum).max(0);
        let gewaehlt = so.gewaehlt;
        let kosten = so.gp_kosten;
        if minimum > maximum {
            self.fehler(
                KULTUR_REGEL,
                "KULTUR_SO_UNZULAESSIG",
                "/sozialstatus",
                &format!("Professionsminimum {minimum} liegt über dem Kulturmaximum {maximum}."),
            );
        }
        if gewaehlt < minimum {
            self.fehler(
                SO_REGEL,
                "SO_UNTER_MINIMUM",
                "/sozialstatus/gewaehlt",
                "Der gewählte Sozialstatus liegt unter dem wirksamen Minimum.",
            );
        } else if gewaehlt > maximum {
            self.fehler(
                SO_REGEL,
                "SO_UEBER_MAXIMUM",
                "/sozialstatus/gewaehlt",
                "Der gewählte Sozialstatus liegt über dem wirksamen Maximum.",
            );
        }
        if kosten != 0 {
            self.gp_buchung(
                SO_REGEL,
                "sozialstatus",
                -kosten,
                "sozialstatus",
                &quelle_fuer(SO_REGEL),
                None,
            );
        }
    }

    fn werte_merkmale_aus(&mut self, paket: &Regelpaket) {
        let mut nachteil_summe = 0;
        let mut schlechte_summe = 0;
        let mut vergebene_gaben = std::collections::BTreeSet::new();
        let mut freiwillige_unfaehigkeit = false;
        let mut kontext_held = self.held.clone();
        // Eine unzulässige freie Wahl darf andere Voraussetzungen und
        // Preisstufen nicht erfüllen. Am Entwurf bleibt sie korrigierbar.
        if magiermerkmale_aktiv(paket) {
            for liste in kontext_held
                .vorteile
                .iter_mut()
                .chain(&mut kontext_held.nachteile)
            {
                liste.retain(|m| magiermerkmale::status_belegt(paket, m));
            }
        }
        let hat_sprachbegabung = sprachbegabung_gewaehlt(&kontext_held, paket);
        let mut ersetzte_merkmale = std::collections::BTreeSet::new();
        for merkmal in kontext_held
            .vorteile
            .iter()
            .chain(kontext_held.nachteile.iter())
            .flatten()
        {
            if let Some(definition) =
                heldenreferenz_id(&merkmal.katalog).and_then(|id| paket.kataloge.merkmal.get(id))
            {
                if !merkmal.automatisch
                    && weihe::paketmerkmal_ist_nicht_frei_waehlbar(paket, definition)
                {
                    continue;
                }
                let kontext = Auswertungskontext {
                    held: &kontext_held,
                    gewaehlt: ausgewaehlte_ids(&kontext_held),
                    magiestatus: magiestatus(paket, &kontext_held),
                };
                if definition
                    .voraussetzungen
                    .iter()
                    .all(|b| matches!(pruefe_bedingung(b, &kontext), Ok(true)))
                {
                    for wirkung in &definition.wirkungen {
                        if let Merkmalswirkung::MerkmalErsetzen { merkmal } = wirkung {
                            ersetzte_merkmale.insert(merkmal.clone());
                        }
                    }
                }
            }
        }
        let listen = [
            (true, self.held.vorteile.take()),
            (false, self.held.nachteile.take()),
        ];
        for (ist_vorteil, mut werte) in listen {
            let Some(liste) = werte.as_mut() else {
                if ist_vorteil {
                    self.held.vorteile = None;
                } else {
                    self.held.nachteile = None;
                }
                continue;
            };
            for (ordinal, wahl) in liste.iter_mut().enumerate() {
                let Some(id) = heldenreferenz_id(&wahl.katalog).cloned() else {
                    continue;
                };
                let Some(definition) = paket.kataloge.merkmal.get(&id) else {
                    continue;
                };
                if paket.manifest.schema_version.wert() >= 44
                    && !wahl.automatisch
                    && id.as_str() == "gebildet"
                    && (!ist_vorteil
                        || !matches!(
                            wahl.auspraegung,
                            Merkmalsauspraegung::Stufe(1..=5) | Merkmalsauspraegung::Integer(1..=5)
                        )
                        || kontext_held
                            .vorteile
                            .iter()
                            .flatten()
                            .filter(|w| heldenreferenz_id(&w.katalog) == Some(&id))
                            .count()
                            != 1)
                {
                    wahl.gp_wert_effektiv = 0;
                    wahl.voraussetzungen_erfuellt = false;
                    self.fehler(
                        MERKMAL_REGEL,
                        "MERKMAL_AUSWAHL_UNGUELTIG",
                        &format!("/vorteile/{ordinal}"),
                        "Gebildet ist einmal für 1 bis 5 GP möglich.",
                    );
                    continue;
                }
                if definition.marker.gabe
                    && (!ist_vorteil || wahl.auspraegung != Merkmalsauspraegung::Boolean(true))
                {
                    wahl.gp_wert_effektiv = 0;
                    wahl.voraussetzungen_erfuellt = false;
                    self.fehler(
                        MERKMAL_REGEL,
                        "GABE_VORTEIL_UNGUELTIG",
                        &format!("/{}/{ordinal}", if ist_vorteil { "vorteile" } else { "nachteile" }),
                        "Eine Gabe benötigt den aktiv gewählten oder automatisch vergebenen Vorteil.",
                    );
                    continue;
                }
                if wahl.automatisch && ersetzte_merkmale.contains(&id) {
                    continue;
                }
                // Der alte Katalogeintrag bleibt auch mit der Ausnahme beim
                // Privatlehrer für alle übrigen Profile paketgebunden.
                let akademisch =
                    paket.manifest.schema_version.wert() >= 44 && id.as_str() == akademie::VORTEIL;
                let zukauf = akademisch
                    && !wahl.automatisch
                    && ausbildungsmerkmal(&kontext_held, paket, id.as_str()).is_some();
                if !wahl.automatisch
                    && !zukauf
                    && (akademisch
                        || weihe::paketmerkmal_ist_nicht_frei_waehlbar(paket, definition))
                {
                    wahl.gp_wert_effektiv = 0;
                    wahl.voraussetzungen_erfuellt = false;
                    wahl.marker.clear();
                    wahl.zaehlt_zum_nachteil_limit = false;
                    wahl.zaehlt_zum_schlechte_eigenschaft_limit = false;
                    self.fehler(
                        MERKMAL_REGEL,
                        "MERKMAL_NICHT_FREI_WAEHLBAR",
                        &format!(
                            "/{}/{ordinal}",
                            if ist_vorteil { "vorteile" } else { "nachteile" }
                        ),
                        "Das Merkmal darf nur aus einem Paket stammen.",
                    );
                    continue;
                }
                if sprachbegabung(paket).is_some() {
                    let ungueltig = match id.as_str() {
                        SPRACHBEGABUNG_ID => !ist_vorteil || !hat_sprachbegabung,
                        "begabung-fertigkeit" => {
                            sprachbegabung::ist_einzelspezialisierung(wahl, paket)
                        }
                        _ => false,
                    };
                    if ungueltig {
                        wahl.gp_wert_effektiv = 0;
                        wahl.voraussetzungen_erfuellt = false;
                        wahl.zaehlt_zum_nachteil_limit = false;
                        wahl.zaehlt_zum_schlechte_eigenschaft_limit = false;
                        self.meldung(
                            MERKMAL_REGEL, "SPRACHBEGABUNG_WAHL_UNGUELTIG", Pruefschweregrad::Fehler,
                            &format!("/{}/{ordinal}", if ist_vorteil { "vorteile" } else { "nachteile" }),
                            "Sprach- und Schriftbegabung ist nur einmal als Vorteil für die gesamte Gruppe wählbar.",
                            definition.quelle.clone(),
                        );
                        continue;
                    }
                }
                if id.as_str() == BESITZVORTEIL_ID
                    && besitzvorteil(paket).is_some()
                    && (!ist_vorteil || besitzstufe(&kontext_held).is_none())
                {
                    wahl.gp_wert_effektiv = 0;
                    wahl.voraussetzungen_erfuellt = false;
                    self.meldung(
                        MERKMAL_REGEL, "BESONDERER_BESITZ_STUFE_UNGUELTIG", Pruefschweregrad::Fehler,
                        &format!("/{}/{ordinal}", if ist_vorteil { "vorteile" } else { "nachteile" }),
                        "Besonderer Besitz benötigt genau einen Vorteil mit einer Stufe von 1 bis 5.",
                        definition.quelle.clone(),
                    );
                    continue;
                }
                let kontext = Auswertungskontext {
                    held: &kontext_held,
                    gewaehlt: ausgewaehlte_ids(&kontext_held),
                    magiestatus: magiestatus(paket, &kontext_held),
                };
                let pfad = format!(
                    "/{}/{ordinal}",
                    if ist_vorteil { "vorteile" } else { "nachteile" }
                );
                let freie_wahl = !wahl.automatisch
                    && definition.punktebereich.is_none()
                    && (definition.vereinbarte_gp().is_some()
                        || definition.doppelte_lernkosten().is_some()
                        || definition.erschaffungsgrenzen().is_some()
                        || (konzil::frei(paket, id.as_str()) && magiermerkmale_aktiv(paket)));
                let mut sonderpreis = None;
                if freie_wahl {
                    wahl.gp_wert_effektiv = 0;
                    wahl.voraussetzungen_erfuellt = false;
                    wahl.marker.clear();
                    wahl.zaehlt_zum_nachteil_limit = false;
                    wahl.zaehlt_zum_schlechte_eigenschaft_limit = false;
                    match self.pruefe_magiermerkmal(
                        &kontext_held,
                        paket,
                        wahl,
                        definition,
                        ist_vorteil,
                    ) {
                        Ok(preis) => sonderpreis = preis,
                        Err(text) => {
                            self.meldung(
                                MERKMAL_REGEL,
                                "MERKMAL_AUSWAHL_UNGUELTIG",
                                Pruefschweregrad::Fehler,
                                &pfad,
                                &text,
                                definition.quelle.clone(),
                            );
                            continue;
                        }
                    }
                }
                // Die GP-Formel sieht bei Punktbeiträgen ausschließlich den
                // eigenen Anteil, während Voraussetzungen den Gesamtwert sehen.
                let mut beitragsheld = kontext_held.clone();
                if definition.punktebereich.is_some() {
                    wahl.gp_wert_effektiv = 0;
                    wahl.zaehlt_zum_nachteil_limit = false;
                    wahl.zaehlt_zum_schlechte_eigenschaft_limit = false;
                    if ist_vorteil
                        || !punktmerkmale::freiwilliger_beitrag_gueltig(
                            &kontext_held,
                            paket,
                            wahl,
                            definition,
                        )
                    {
                        self.fehler(MERKMAL_REGEL, "PUNKTMERKMAL_BEITRAG_UNGUELTIG", &format!("/nachteile/{ordinal}"),
                            "Die eigenen Punkte müssen mit den Paketanteilen im zulässigen Bereich liegen; automatische Doppelvergaben dürfen darüber liegen.");
                        wahl.voraussetzungen_erfuellt = false;
                        continue;
                    }
                    beitragsheld.nachteile = Some(vec![wahl.clone()]);
                }
                let gp_kontext = Auswertungskontext {
                    held: &beitragsheld,
                    gewaehlt: kontext.gewaehlt.clone(),
                    magiestatus: kontext.magiestatus,
                };
                let gp = if (definition.punktebereich.is_some() && wahl.automatisch)
                    || weihe::ist_automatisches_weihemerkmal(wahl)
                {
                    0
                } else if let Some(preis) = sonderpreis {
                    preis
                } else {
                    match werte_ausdruck_aus(&definition.gp_berechnung, &gp_kontext) {
                        Ok(Ausdruckswert::Zahl(wert)) if wert.is_finite() => wert.round() as i32,
                        Ok(_) => {
                            self.fehler(
                                MERKMAL_REGEL,
                                "MERKMAL_FORMEL_TYPFEHLER",
                                &format!(
                                    "/{}/{ordinal}",
                                    if ist_vorteil { "vorteile" } else { "nachteile" }
                                ),
                                "Die GP-Formel des Merkmals ergibt keine Zahl.",
                            );
                            continue;
                        }
                        Err(fehler) => {
                            self.ausdrucksfehler(
                                MERKMAL_REGEL,
                                &format!(
                                    "/{}/{ordinal}",
                                    if ist_vorteil { "vorteile" } else { "nachteile" }
                                ),
                                fehler,
                            );
                            continue;
                        }
                    }
                };
                // Der Katalogpreis gilt je einzeln geprüftem Talent.
                let gp = if freie_wahl && id.as_str() == "meisterhandwerk" {
                    let anzahl =
                        merkmalsdetails::parameter(wahl).map_or(0, |s| s.lines().count() as i32);
                    gp.saturating_mul(anzahl)
                } else {
                    gp
                };
                let mut voraussetzungen_erfuellt = true;
                for bedingung in &definition.voraussetzungen {
                    match pruefe_bedingung(bedingung, &kontext) {
                        Ok(erfuellt) => voraussetzungen_erfuellt &= erfuellt,
                        Err(fehler) => {
                            self.ausdrucksfehler(MERKMAL_REGEL, &pfad, fehler);
                            voraussetzungen_erfuellt = false;
                        }
                    }
                }
                wahl.voraussetzungen_erfuellt = voraussetzungen_erfuellt;
                if !voraussetzungen_erfuellt {
                    self.fehler(
                        MERKMAL_REGEL,
                        "MERKMAL_VORAUSSETZUNG_NICHT_ERFUELLT",
                        &pfad,
                        "Die Voraussetzungen des gewählten Merkmals sind nicht erfüllt.",
                    );
                }
                let hinweis = (!wahl.automatisch)
                    .then(|| ausbildungsmerkmal(&kontext_held, paket, id.as_str()))
                    .flatten();
                if freie_wahl || hinweis.is_some() {
                    if !voraussetzungen_erfuellt {
                        continue;
                    }
                    let freigabe = if aufnahmeausschluesse(&kontext_held, paket)
                        .any(|(m, _, _)| aufnahmeausschluss_gilt(paket, m, &id))
                    {
                        None
                    } else if definition.vereinbarte_gp().is_some() {
                        merkmalsdetails::vereinbarung(wahl, gp)
                    } else if hinweis == Some(Sammlungsziel::UngeeigneteMerkmale) {
                        let mut text =
                            konzil::freigabetext(wahl, paket.manifest.schema_version.wert() >= 44);
                        if id.as_str() == "eigene-vorurteile"
                            && paket.manifest.schema_version.wert() >= 61
                        {
                            if let (Some(t), Some(preis)) =
                                (&mut text, merkmalsdetails::freigabe(&kontext_held, wahl))
                            {
                                t.push(' ');
                                t.push_str(&preis);
                            }
                        }
                        text
                    } else {
                        merkmalsdetails::freigabe(&kontext_held, wahl)
                    };
                    if let Some(text) = freigabe {
                        self.meldung(
                            MERKMAL_REGEL,
                            "MERKMAL_FREIGABE_ERFORDERLICH",
                            Pruefschweregrad::FreigabeErforderlich,
                            &pfad,
                            &text,
                            definition.quelle.clone(),
                        );
                    }
                }
                wahl.gp_wert_effektiv = gp.abs();
                wahl.marker = merkmalsmarker(&definition.marker);
                wahl.zaehlt_zum_nachteil_limit = !ist_vorteil && !wahl.automatisch;
                wahl.zaehlt_zum_schlechte_eigenschaft_limit =
                    !ist_vorteil && definition.marker.schlechte_eigenschaft && !wahl.automatisch;
                if definition.unvereinbar_mit.iter().any(|unvereinbar| {
                    kontext
                        .gewaehlt
                        .contains(&(Katalogart::Merkmal, unvereinbar.clone()))
                        && !(ersetzte_merkmale.contains(unvereinbar)
                            && kontext_held
                                .vorteile
                                .iter()
                                .chain(kontext_held.nachteile.iter())
                                .flatten()
                                .any(|m| {
                                    m.automatisch
                                        && heldenreferenz_id(&m.katalog) == Some(unvereinbar)
                                }))
                }) {
                    self.fehler(
                        MERKMAL_REGEL,
                        "MERKMAL_UNVEREINBAR",
                        &pfad,
                        "Das Merkmal ist mit einem weiteren gewählten Merkmal unvereinbar.",
                    );
                }
                for wirkung in &definition.wirkungen {
                    match wirkung {
                        Merkmalswirkung::SonderfertigkeitEnthalten { sonderfertigkeit }
                            if voraussetzungen_erfuellt =>
                        {
                            self.fuege_automatische_sf_hinzu(
                                sonderfertigkeit,
                                Sonderfertigkeitsherkunft::Ersatzwahl,
                                paket,
                            );
                        }
                        Merkmalswirkung::Talentmodifikation {
                            fertigkeiten,
                            wert,
                            spaltenverschiebung,
                        } if voraussetzungen_erfuellt => {
                            for referenz in fertigkeiten {
                                if let Some(fertigkeit_id) = regeldatenreferenz_id(referenz) {
                                    // Dieselbe Gabe beginnt auch bei mehreren Quellen
                                    // desselben Vorteils nur einmal mit ihrem Startwert.
                                    if definition.marker.gabe
                                        && matches!(
                                            paket.kataloge.fertigkeit.get(fertigkeit_id),
                                            Some(Fertigkeitseintrag::Gabe { .. })
                                        )
                                        && !vergebene_gaben
                                            .insert((id.clone(), fertigkeit_id.clone()))
                                    {
                                        continue;
                                    }
                                    let id = fertigkeit_id;
                                    self.fuege_fertigkeitswert_hinzu(
                                        id,
                                        i32::from(*wert),
                                        false,
                                        paket,
                                    );
                                    if let Some(modifikator) = self.talentmodifikatoren.get_mut(id)
                                    {
                                        *modifikator += i32::from(*wert);
                                    }
                                    if let Some(talent) = self
                                        .held
                                        .talente
                                        .as_mut()
                                        .and_then(|t| t.get_mut(id))
                                        .or_else(|| {
                                            self.held.weitere_fertigkeiten.iter_mut().find(|f| {
                                                f.art == Fertigkeitsart::Gabe
                                                    && heldenreferenz_id(&f.katalog) == Some(id)
                                            })
                                        })
                                    {
                                        talent.steigerungsspalte =
                                            sonderfertigkeiten::verschiebe_spalte(
                                                talent.steigerungsspalte,
                                                *spaltenverschiebung,
                                            );
                                    }
                                }
                            }
                        }
                        Merkmalswirkung::Talentgruppenunfaehigkeit { .. } if !wahl.automatisch => {
                            if freiwillige_unfaehigkeit {
                                self.fehler(MERKMAL_REGEL,"UNFAEHIGKEIT_MEHRFACH",&pfad,"Nur eine freiwillige Unfähigkeit für eine Talentgruppe ist zulässig.");
                            } else {
                                self.meldung(
                                    MERKMAL_REGEL,
                                    "UNFAEHIGKEIT_FREIGABE",
                                    Pruefschweregrad::FreigabeErforderlich,
                                    &pfad,
                                    freigaben::TALENTGRUPPE,
                                    definition.quelle.clone(),
                                );
                            }
                            freiwillige_unfaehigkeit = true;
                        }
                        Merkmalswirkung::StartapProGp { faktor } => self.ap_buchung(
                            AP_REGEL,
                            id.as_str(),
                            gp.abs() * faktor,
                            "start-ap-merkmal",
                            &definition.quelle,
                            None,
                        ),
                        Merkmalswirkung::AktivierungslimitTalent { maximum } => {
                            self.talent_aktivierungslimit =
                                self.talent_aktivierungslimit.max(usize::from(*maximum));
                        }
                        Merkmalswirkung::AktivierungslimitZauber { maximum } => {
                            self.zauber_aktivierungslimit =
                                self.zauber_aktivierungslimit.max(usize::from(*maximum));
                        }
                        Merkmalswirkung::Ausruestungsbudget {
                            silbertaler_pro_gp_und_so,
                        } => {
                            if voraussetzungen_erfuellt && ist_vorteil {
                                self.ausruestungsbudget_pro_so =
                                    self.ausruestungsbudget_pro_so.saturating_add(
                                        gp.max(0)
                                            .saturating_mul(i32::from(*silbertaler_pro_gp_und_so)),
                                    );
                            }
                        }
                        Merkmalswirkung::StartkapitalFaktor { faktor } => {
                            self.startkapital_faktor *= *faktor;
                        }
                        Merkmalswirkung::AltersmodifikatorFest { jahre } => {
                            self.altersmodifikator += *jahre;
                        }
                        Merkmalswirkung::AltersmodifikatorProGp { jahre } => {
                            self.altersmodifikator += *jahre * f64::from(gp.abs());
                        }
                        Merkmalswirkung::LebensenergieProPunkt { wert }
                        | Merkmalswirkung::AusdauerProPunkt { wert, .. } => {
                            if let Merkmalsauspraegung::Integer(punkte) = wahl.auspraegung {
                                if voraussetzungen_erfuellt {
                                    let ziel = if matches!(
                                        wirkung,
                                        Merkmalswirkung::AusdauerProPunkt { .. }
                                    ) {
                                        "ausdauer"
                                    } else {
                                        "lebensenergie"
                                    };
                                    let bonus = self
                                        .grundwert_modifikatoren
                                        .entry(ziel.into())
                                        .or_default();
                                    let delta = punkte.saturating_mul(i32::from(*wert));
                                    *bonus = if definition.art == Merkmalsart::Nachteil {
                                        bonus.saturating_sub(delta)
                                    } else {
                                        bonus.saturating_add(delta)
                                    };
                                }
                            }
                        }
                        Merkmalswirkung::Wundschwellenmodifikator { wert } => {
                            if voraussetzungen_erfuellt {
                                *self
                                    .grundwert_modifikatoren
                                    .entry("wundschwelle".into())
                                    .or_default() += i32::from(*wert);
                            }
                        }
                        Merkmalswirkung::Geschwindigkeitsmodifikator { wert } => {
                            self.geschwindigkeitsmodifikator += i32::from(*wert);
                        }
                        Merkmalswirkung::FreieWahlVerboten | Merkmalswirkung::Paketgebunden
                            if wahl.herkunft == Merkmalsherkunft::Gewaehlt && !zukauf =>
                        {
                            self.fehler(
                                MERKMAL_REGEL,
                                "MERKMAL_NICHT_FREI_WAEHLBAR",
                                &pfad,
                                "Das Merkmal darf nur aus einem Paket stammen.",
                            );
                        }
                        Merkmalswirkung::Ausstehend { detail, quelle, .. } => {
                            self.blocker_mit_quelle(
                                MERKMAL_REGEL,
                                "REGEL_AUSSTEHEND",
                                &pfad,
                                detail,
                                quelle.clone(),
                            );
                        }
                        Merkmalswirkung::Talentbegabung { .. }
                        | Merkmalswirkung::Spruchmerkmal { .. }
                        | Merkmalswirkung::Talentgruppenunfaehigkeit { .. }
                        | Merkmalswirkung::VereinbarterGpWert { .. }
                        | Merkmalswirkung::DoppelteLernkosten { .. }
                        | Merkmalswirkung::Erschaffungsgrenzen { .. }
                        | Merkmalswirkung::ViertelzaubererGrundlage { .. }
                        | Merkmalswirkung::FertigkeitsmaximumBonus { .. }
                        | Merkmalswirkung::WeitereProfession { .. }
                        | Merkmalswirkung::FreieWahlVerboten
                        | Merkmalswirkung::Paketgebunden
                        | Merkmalswirkung::MagiestatusSetzen { .. }
                        | Merkmalswirkung::SonderfertigkeitEnthalten { .. }
                        | Merkmalswirkung::Talentmodifikation { .. }
                        | Merkmalswirkung::ProbenErleichterung { .. }
                        | Merkmalswirkung::Eigenschaftsmodifikator { .. }
                        | Merkmalswirkung::Kurzregel { .. }
                        | Merkmalswirkung::Sprachschriftbegabung => {}
                        Merkmalswirkung::MerkmalErsetzen { .. } => {}
                    }
                }
                if !wahl.automatisch {
                    let betrag = if ist_vorteil { -gp.abs() } else { gp.abs() };
                    self.gp_buchung(
                        MERKMAL_REGEL,
                        id.as_str(),
                        betrag,
                        if ist_vorteil { "vorteil" } else { "nachteil" },
                        &definition.quelle,
                        None,
                    );
                    if !ist_vorteil {
                        nachteil_summe += gp.abs();
                        if definition.marker.schlechte_eigenschaft {
                            schlechte_summe += gp.abs();
                        }
                    }
                }
            }
            if let Some(liste) = werte.as_mut() {
                liste.retain(|m| {
                    !m.automatisch
                        || !heldenreferenz_id(&m.katalog)
                            .is_some_and(|id| ersetzte_merkmale.contains(id))
                });
            }
            if ist_vorteil {
                self.held.vorteile = werte;
            } else {
                self.held.nachteile = werte;
            }
        }
        if nachteil_summe > 50 {
            self.fehler(
                NACHTEILE_REGEL,
                "NACHTEIL_GP_UEBER_50",
                "/nachteile",
                "Freiwillige Nachteile überschreiten 50 GP.",
            );
        }
        if schlechte_summe > 30 {
            self.fehler(
                NACHTEILE_REGEL,
                "SCHLECHTE_EIGENSCHAFT_GP_UEBER_30",
                "/nachteile",
                "Schlechte Eigenschaften überschreiten 30 GP.",
            );
        }
    }

    fn werte_sonderfertigkeiten_aus(&mut self, paket: &Regelpaket) {
        self.rekonstruiere_paket_sf_eingaben(paket);
        let mut kontext_held = self.held.clone();
        // Schon bei der SF-Wahl wird die PA-Basis benötigt. Der eigene
        // Wizard-Schritt für die abgeleiteten Werte bleibt dabei offen.
        if paket.manifest.schema_version.wert() >= 75 && kontext_held.abgeleitete_werte.is_none() {
            kontext_held.abgeleitete_werte = self.abgeleitete_werte(false);
        }
        if magiermerkmale_aktiv(paket) {
            for liste in kontext_held
                .vorteile
                .iter_mut()
                .chain(&mut kontext_held.nachteile)
            {
                liste.retain(|m| {
                    m.voraussetzungen_erfuellt
                        || !heldenreferenz_id(&m.katalog)
                            .is_some_and(|id| konzil::frei(paket, id.as_str()))
                });
            }
        }
        for sf in &mut kontext_held.sonderfertigkeiten {
            if self.ungueltige_paket_sf.contains(sf.instanz_id.as_str()) {
                sf.erworben = false;
            }
        }
        magische_ausbildung::vorbereiten(&mut kontext_held, paket);
        magische_ausbildung::einsatz(&mut kontext_held, paket);
        let mut gesehen = std::collections::BTreeSet::new();
        let mut staffel = std::collections::BTreeSet::new();
        let mut enthaltene = std::collections::BTreeSet::new();
        // Enthaltene Kenntnisse bestehen bereits vor den freien Käufen.
        for sf in &kontext_held.sonderfertigkeiten {
            if sf.erworben && sf.zahlungswaehrung == Zahlungswaehrung::Enthalten {
                if let Some(id) = heldenreferenz_id(&sf.katalog) {
                    if sf.variante.is_some() || sf.freie_auspraegung.is_some() {
                        staffel.insert(id.clone());
                    }
                    enthaltene.insert((
                        id.clone(),
                        paket
                            .kataloge
                            .sonderfertigkeit
                            .get(id)
                            .map(|d| sonderfertigkeiten::auspraegungsschluessel(sf, d))
                            .unwrap_or_default(),
                    ));
                }
            }
        }
        self.uebertrage_ersatzverbilligungen(&mut kontext_held, &enthaltene, paket);
        let mut sonderfertigkeiten = std::mem::take(&mut self.held.sonderfertigkeiten);
        for (ordinal, sf) in sonderfertigkeiten.iter_mut().enumerate() {
            if self.ungueltige_paket_sf.contains(sf.instanz_id.as_str()) {
                continue;
            }
            let Some(id) = heldenreferenz_id(&sf.katalog).cloned() else {
                continue;
            };
            let Some(definition) = paket.kataloge.sonderfertigkeit.get(&id) else {
                continue;
            };
            let variante = sf.variante.as_ref().and_then(heldenreferenz_id);
            let variantenprofil =
                variante.and_then(|id| definition.varianten.iter().find(|v| &v.id == id));
            if !sonderfertigkeiten::variantenreferenz_genuegt(sf, paket) {
                sf.einsetzbar = false;
                self.fehler(
                    SF_REGEL,
                    "SF_VARIANTENREFERENZ_UNGUELTIG",
                    &format!("/sonderfertigkeiten/{ordinal}/variante"),
                    "Die Variantenreferenz besitzt eine falsche Katalogart oder Paketversion.",
                );
                continue;
            }
            if sf.erworben && !sonderfertigkeiten::auspraegung_genuegt(sf, definition) {
                sf.einsetzbar = false;
                self.fehler(
                    SF_REGEL,
                    "SF_VARIANTE_UNGUELTIG",
                    &format!("/sonderfertigkeiten/{ordinal}/variante"),
                    "Eine gültige Variante der Sonderfertigkeit ist erforderlich.",
                );
                continue;
            }
            let auspraegung = sonderfertigkeiten::auspraegungsschluessel(sf, definition);
            let schluessel = (id.clone(), auspraegung.clone());
            if sf.erworben
                && definition.exklusive_variantenwahl
                && kontext_held
                    .sonderfertigkeiten
                    .iter()
                    .enumerate()
                    .any(|(i, andere)| {
                        i != ordinal
                            && andere.erworben
                            && heldenreferenz_id(&andere.katalog) == Some(&id)
                            && ((sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
                                && andere.zahlungswaehrung == Zahlungswaehrung::Enthalten)
                                || (i < ordinal
                                    && andere.variante.as_ref().and_then(heldenreferenz_id)
                                        != variante))
                    })
            {
                sf.einsetzbar = false;
                self.fehler(SF_REGEL, "SF_DOPPELT", &format!("/sonderfertigkeiten/{ordinal}"),
                    "Diese Sonderfertigkeit kann nur einmal mit einer ausdrücklich festgelegten Variante erworben werden.");
                continue;
            }
            if !sf.erworben
                && sf.herkunft != Sonderfertigkeitsherkunft::Gekauft
                && sf
                    .rabattquellen
                    .iter()
                    .any(|r| r.as_str() == "paketverbilligung")
                && enthaltene.contains(&schluessel)
                && definition.ersatzverbilligung_uebertragbar
                && paketursprung_ab_schema_24(paket, Katalogart::Sonderfertigkeit, &id)
            {
                self.blocker_mit_quelle(
                    SF_REGEL,
                    "SF_ERSATZVERBILLIGUNG_AUSSTEHEND",
                    &format!("/sonderfertigkeiten/{ordinal}"),
                    &format!(
                        "{} ist bereits enthalten. Für die Paketverbilligung ist eine passende gleichwertige Sonderfertigkeit festzulegen.",
                        definition.anzeig_name
                    ),
                    quelle_fuer(SF_REGEL),
                );
                continue;
            }
            if sf.erworben
                && sf.zahlungswaehrung == Zahlungswaehrung::Enthalten
                && !gesehen.insert(schluessel.clone())
            {
                // Mehrere Paketquellen sind mehrere Belege derselben Kenntnis.
                sf.einsetzbar = kontext_held.sonderfertigkeiten[ordinal].einsetzbar;
                sf.voraussetzungen_erfuellt = sf.einsetzbar;
                sf.effektive_gp_kosten = Some(0);
                continue;
            }
            if sf.erworben
                && sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
                && (enthaltene.contains(&schluessel) || !gesehen.insert(schluessel))
            {
                sf.einsetzbar = false;
                self.fehler(
                    SF_REGEL,
                    "SF_DOPPELT",
                    &format!("/sonderfertigkeiten/{ordinal}"),
                    "Dieselbe Sonderfertigkeit mit derselben Variante wurde mehrfach erworben.",
                );
                continue;
            }
            let kosten = variantenprofil
                .and_then(|v| v.kosten.as_ref())
                .unwrap_or(&definition.kosten);
            let weitere = kosten
                .erwerbsstaffel
                .as_ref()
                .filter(|_| sf.erworben && staffel.contains(&id));
            if sf.erworben {
                staffel.insert(id.clone());
            }
            let paket_rabattquellen = kontext_held
                .sonderfertigkeiten
                .iter()
                .filter(|s| {
                    sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
                        && heldenreferenz_id(&s.katalog) == Some(&id)
                        && (!s.erworben
                            || self
                                .paket_sf_bindungen
                                .get(s.instanz_id.as_str())
                                .is_some_and(|bindung| {
                                    bindung.vergabe == Sonderfertigkeitsvergabeart::Verbilligt
                                }))
                        && !self.ungueltige_paket_sf.contains(s.instanz_id.as_str())
                        && s.herkunft != Sonderfertigkeitsherkunft::Gekauft
                        && sonderfertigkeiten::auspraegungsschluessel(s, definition) == auspraegung
                        && s.rabattquellen
                            .iter()
                            .any(|r| r.as_str() == "paketverbilligung")
                })
                .collect::<Vec<_>>();
            let paket_rabatte = paket_rabattquellen.len();
            if sf.erworben
                && (variante.is_some() || sf.freie_auspraegung.is_some())
                && kontext_held.sonderfertigkeiten.iter().any(|s| {
                    heldenreferenz_id(&s.katalog) == Some(&id)
                        && !s.erworben
                        && s.variante.is_none()
                        && s.freie_auspraegung.is_none()
                        && !sonderfertigkeiten::auspraegung_genuegt(s, definition)
                        && s.herkunft != Sonderfertigkeitsherkunft::Gekauft
                })
            {
                self.fehler(SF_REGEL, "SF_RABATTVARIANTE_FEHLT", &format!("/sonderfertigkeiten/{ordinal}/variante"), "Das parametrisierte Paketangebot besitzt keine belegte Zuordnung zur erworbenen Variante.");
            }
            let paketverbilligt = paket_rabatte > 0;
            sf.rabattquellen
                .retain(|r| r.as_str() != "paketverbilligung");
            for quelle in paket_rabattquellen {
                sf.rabattquellen.push(
                    Rabattbeleg::neu(format!("paketverbilligung:{}", quelle.instanz_id.as_str()))
                        .unwrap(),
                );
            }
            let kontext = Auswertungskontext {
                held: &kontext_held,
                gewaehlt: sonderfertigkeiten::einsetzbare_auswahl(&kontext_held),
                magiestatus: magiestatus(paket, &kontext_held),
            };
            let mut voraussetzungen = true;
            for bedingung in &definition.voraussetzungen {
                match pruefe_bedingung(bedingung, &kontext) {
                    Ok(erfuellt) => voraussetzungen &= erfuellt,
                    Err(Ausdrucksfehler::FehlenderWert("Fertigkeit")) => voraussetzungen = false,
                    Err(fehler) => {
                        self.ausdrucksfehler(
                            SF_REGEL,
                            &format!("/sonderfertigkeiten/{ordinal}"),
                            fehler,
                        );
                        voraussetzungen = false;
                    }
                }
            }
            let ausbildung = definition.magische_ausbildung.as_ref().map(|r| r.art);
            let hindernis =
                merkmalskenntnisse::hindernis(ordinal, &kontext_held, paket).or_else(|| {
                    magische_ausbildung::hindernis(ordinal, &kontext_held, paket).map(str::to_owned)
                });
            // Ein reiner Lehrnachweis erlaubt den ruhenden Kauf. Bei einer
            // Ausbildung mit Mindestdauer sind auch die Werte Erwerbsbedingungen.
            let belegpflicht = ausbildung
                .and_then(MagischeAusbildungsart::lernmonate)
                .is_some_and(|monate| monate > 0 || hindernis.is_some());
            voraussetzungen &= hindernis.is_none()
                && (kontext_held.sonderfertigkeiten[ordinal].einsetzbar || !sf.erworben);
            if sf.erworben
                && definition.aufenthalt_monate.is_some()
                && !sonderfertigkeiten::lernbeleg_genuegt(sf, definition)
            {
                self.fehler(SF_REGEL, "SF_AUFENTHALT_NICHT_BELEGT", &format!("/sonderfertigkeiten/{ordinal}/lernbeleg"), "Der erforderliche Aufenthalt ist nicht ausreichend belegt oder anerkannte längere Unterbrechungen sind nicht begründet.");
            }
            let listenpreis = match weitere
                .map(|s| s.weitere_ap)
                .or_else(|| self.kreis_einzelpreis(paket, &id))
                .map(|preis| Ok(Ausdruckswert::Zahl(f64::from(preis))))
                .unwrap_or_else(|| werte_ausdruck_aus(&kosten.ap_berechnung, &kontext))
            {
                Ok(Ausdruckswert::Zahl(wert)) => wert,
                Ok(_) => {
                    self.fehler(
                        SF_REGEL,
                        "SF_KOSTEN_FALSCH",
                        &format!("/sonderfertigkeiten/{ordinal}"),
                        "Der SF-Listenpreis ist keine Zahl.",
                    );
                    continue;
                }
                Err(fehler) => {
                    self.ausdrucksfehler(
                        SF_REGEL,
                        &format!("/sonderfertigkeiten/{ordinal}"),
                        fehler,
                    );
                    continue;
                }
            };
            let listenpreis = magische_ausbildung::listenpreis(ausbildung, listenpreis, &kontext);
            let mut effektiv = listenpreis * 0.5_f64.powi(paket_rabatte as i32);
            // Nur den Erwerbspreis verändern. Die Gleichwertigkeit für
            // Ersatzverbilligungen bezieht sich weiter auf den Listenpreis.
            if sonderfertigkeiten::doppelte_lernkosten(&kontext_held, paket, &id) {
                effektiv *= 2.0;
            }
            if ausbildung == Some(MagischeAusbildungsart::Matrixverstaendnis)
                && magische_ausbildung::matrixrabatt(&kontext_held, paket)
            {
                effektiv *= 0.5;
                sf.rabattquellen
                    .push(Rabattbeleg::neu("matrixverstaendnis:0.5").unwrap());
            }
            for rabatt in &kosten.rabattregeln {
                match pruefe_bedingung(&rabatt.wenn, &kontext) {
                    Ok(true) => match werte_ausdruck_aus(&rabatt.faktor, &kontext) {
                        Ok(Ausdruckswert::Zahl(faktor)) => {
                            effektiv *= faktor;
                            sf.rabattquellen.push(
                                Rabattbeleg::neu(format!("{}:{faktor}", id.as_str()))
                                    .expect("nicht leer"),
                            );
                        }
                        Ok(_) => self.fehler(
                            SF_REGEL,
                            "SF_RABATT_TYPFEHLER",
                            &format!("/sonderfertigkeiten/{ordinal}"),
                            "Ein SF-Rabattfaktor ist keine Zahl.",
                        ),
                        Err(fehler) => self.ausdrucksfehler(
                            SF_REGEL,
                            &format!("/sonderfertigkeiten/{ordinal}"),
                            fehler,
                        ),
                    },
                    Ok(false) => {}
                    Err(fehler) => self.ausdrucksfehler(
                        SF_REGEL,
                        &format!("/sonderfertigkeiten/{ordinal}"),
                        fehler,
                    ),
                }
            }
            sf.listenpreis_ap = Some(ListenpreisAp::Fest(listenpreis.round() as i32));
            sf.effektive_ap_kosten = effektiv.round() as i32;
            sf.effektive_gp_kosten = match weitere
                .map(|s| Ok(Ausdruckswert::Zahl(f64::from(s.weitere_gp))))
                .unwrap_or_else(|| werte_ausdruck_aus(&kosten.gp_bei_generierung, &kontext))
            {
                Ok(Ausdruckswert::Zahl(wert))
                    if !belegpflicht && (effektiv - listenpreis).abs() < f64::EPSILON =>
                {
                    Some(wert.round().max(1.0) as i32)
                }
                _ => Some(((effektiv / 50.0) + 0.5).floor().max(1.0) as i32),
            };
            sf.voraussetzungen_erfuellt = voraussetzungen;
            sf.einsetzbar = sf.erworben && voraussetzungen;
            if let Some(wert) = verbreitung(&definition.verbreitung) {
                sf.verbreitung = wert;
            } else if ausbildung == Some(MagischeAusbildungsart::Lernnachweis) {
                // Spezielle Lehre ohne feste Zahl. Der Zugang bleibt an
                // das Paket gebunden, die Einzelregel steht im Katalog.
                sf.verbreitung = Verbreitung::Variantenabhaengig;
            } else {
                sf.einsetzbar = false;
                self.fehler(SF_REGEL, "SF_VERBREITUNG_NICHT_NUMERISCH",
                    &format!("/sonderfertigkeiten/{ordinal}"),
                    "Die rein beschreibende Verbreitung dieser Sonderfertigkeit kann nicht in den bisherigen Heldenzustand übernommen werden.");
            }
            let verbreitung_genuegt = match definition.verbreitung {
                Regelverbreitung::Fest { wert } => wert >= 4,
                Regelverbreitung::Bereich { maximum, .. } => maximum >= 4,
                Regelverbreitung::Variantenabhaengig | Regelverbreitung::Speziell { .. } => false,
            };
            let paketberechtigt =
                paketverbilligt || sf.herkunft != Sonderfertigkeitsherkunft::Gekauft;
            if sf.erworben
                && ((!definition.bei_generierung_waehlbar || !verbreitung_genuegt)
                    && !paketberechtigt)
            {
                sf.einsetzbar = false;
                self.fehler(
                    SF_REGEL,
                    "SF_NICHT_VERFUEGBAR",
                    &format!("/sonderfertigkeiten/{ordinal}"),
                    "Die Sonderfertigkeit ist bei der Generierung nicht verfügbar.",
                );
            }
            if sf.erworben && !voraussetzungen {
                let text = hindernis.as_deref().unwrap_or("Die Sonderfertigkeit ist erworben, aber wegen fehlender Voraussetzungen nicht einsetzbar.");
                if sf.herkunft == Sonderfertigkeitsherkunft::Gekauft && belegpflicht {
                    self.fehler(
                        SF_REGEL,
                        "SF_MAGISCH_ERWERB_UNZULAESSIG",
                        &format!("/sonderfertigkeiten/{ordinal}"),
                        hindernis.as_deref().unwrap_or(
                            "Für die magische Ausbildung fehlen Erwerbsvoraussetzungen.",
                        ),
                    );
                } else if sf.herkunft == Sonderfertigkeitsherkunft::Gekauft
                    && definition.merkmalskenntnis.is_some()
                {
                    self.fehler(
                        SF_REGEL,
                        "MERKMALSKENNTNIS_ERWERB_UNZULAESSIG",
                        &format!("/sonderfertigkeiten/{ordinal}"),
                        hindernis.as_deref().unwrap_or(
                            "Für den Erwerb dieser Merkmalskenntnis fehlen Voraussetzungen.",
                        ),
                    );
                } else {
                    self.hinweis(
                        SF_REGEL,
                        "SF_NICHT_EINSETZBAR",
                        &format!("/sonderfertigkeiten/{ordinal}/einsetzbar"),
                        text,
                    );
                }
            }
            if (definition.merkmalskenntnis.is_some() || belegpflicht)
                && sf.herkunft == Sonderfertigkeitsherkunft::Gekauft
                && !sf.einsetzbar
            {
                sf.effektive_ap_kosten = 0;
                sf.effektive_gp_kosten = None;
                continue;
            }
            let enthalten = sf.zahlungswaehrung == Zahlungswaehrung::Enthalten;
            if enthalten {
                sf.effektive_ap_kosten = 0;
                sf.effektive_gp_kosten = Some(0);
            }
            match sf.zahlungswaehrung {
                Zahlungswaehrung::Gp if sf.erworben && !enthalten => self.gp_buchung(
                    SF_REGEL,
                    id.as_str(),
                    -sf.effektive_gp_kosten.unwrap_or(0),
                    "sonderfertigkeit",
                    &definition.quelle,
                    None,
                ),
                Zahlungswaehrung::Ap if sf.erworben && !enthalten => self.ap_buchung(
                    SF_REGEL,
                    id.as_str(),
                    -sf.effektive_ap_kosten,
                    "sonderfertigkeit",
                    &definition.quelle,
                    None,
                ),
                _ => {}
            }
        }
        self.held.sonderfertigkeiten = sonderfertigkeiten;
    }

    fn werte_gp_aus(&mut self) {
        self.gp_buchungen
            .sort_by(|links, rechts| links.id.cmp(&rechts.id));
        let saldo = 110
            + self
                .gp_buchungen
                .iter()
                .map(|buchung| buchung.betrag)
                .sum::<i32>();
        self.held.gp_konto = Punktekonto {
            waehrung: Waehrung::Gp,
            startwert: 110,
            buchungen: std::mem::take(&mut self.gp_buchungen),
            saldo,
        };
        if saldo != 0 && self.eingaben_vollstaendig_bis_gp() {
            self.fehler(
                ABSCHLUSS_REGEL,
                "GP_SALDO_NICHT_NULL",
                "/gp_konto/saldo",
                &format!("Das GP-Konto weist einen Saldo von {saldo} GP auf."),
            );
        }
    }

    fn werte_steigerungen_aus(&mut self, paket: &Regelpaket) {
        let quelle = quelle_fuer(AP_REGEL);
        let talentaktivierungen = self
            .held
            .talente
            .iter()
            .flat_map(|werte| werte.values())
            .chain(self.held.weitere_fertigkeiten.iter())
            .flat_map(|wert| wert.steigerungen.iter())
            .filter(|wert| wert.grund == Steigerungsgrund::Aktivierung)
            .count();
        if talentaktivierungen > self.talent_aktivierungslimit {
            self.fehler(
                TALENT_REGEL,
                "TALENT_AKTIVIERUNGSLIMIT",
                "/talente",
                "Es wurden zu viele Talente bei der Generierung aktiviert.",
            );
        }
        let zauberaktivierungen = self
            .held
            .zauber
            .iter()
            .flat_map(|werte| werte.values())
            .flat_map(|wert| wert.steigerungen.iter())
            .filter(|wert| wert.grund == Steigerungsgrund::Aktivierung)
            .count();
        if zauberaktivierungen > self.zauber_aktivierungslimit {
            self.fehler(
                TALENT_REGEL,
                "ZAUBER_AKTIVIERUNGSLIMIT",
                "/zauber",
                "Es wurden zu viele Zauber bei der Generierung aktiviert.",
            );
        }
        let mut ausgaben = Vec::new();
        let sprachbegabung = sprachbegabung::Sprachfertigkeitsauswertung::neu(&self.held, paket);
        let gedaechtnis = gedaechtnis::aktiv(&self.held, paket);
        let unterricht = ritualunterricht(&self.held, paket);
        let akademie = akademie::Lernvorteil::neu(&self.held, paket);
        let gabenmaxima = gaben::maxima(&self.held, paket);
        let begabungsmaxima = talentbegabung::maxima(&self.held, paket);
        let runen = magische_ausbildung::runenkenntnis(paket);
        if let Some(talente) = &mut self.held.talente {
            for (id, talent) in talente {
                if Some(id) == runen && talent.startwert_aus_paketen.unwrap_or_default() == 0 {
                    // Erst die ausgewertete Runenkunde kann diese Kenntnis verleihen.
                    continue;
                }
                if paket.manifest.schema_version.wert() >= 42
                    && !talent.aktiviert
                    && !talent.steigerungen.is_empty()
                    && matches!(
                        paket.kataloge.fertigkeit.get(id),
                        Some(Fertigkeitseintrag::Talent {
                            aktivierung: Talentaktivierung::Spezial,
                            ..
                        })
                    )
                {
                    self.held.pruefergebnisse.push(Pruefergebnis {
                        regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                        code: Pruefcode::neu("TALENT_AKTIVIERUNG_FEHLT").unwrap(),
                        schweregrad: Pruefschweregrad::Fehler,
                        pfad: Pruefpfad::neu(format!("/talente/{}/steigerungen", id.as_str())).unwrap(),
                        meldung: "Das Spezialtalent ist in der aktuellen Auswahl nicht mehr aktiviert. Prüfe die gespeicherten Steigerungen.".into(),
                        quelle: quelle.clone(),
                    });
                    continue;
                }
                let ritualmaximum = unterricht
                    .filter(|(kenntnis, _)| *kenntnis == id)
                    .map(|(_, max)| max);
                if ritualmaximum.is_some() {
                    let mut stand = talent.startwert_aus_paketen.unwrap_or_default();
                    if talent.steigerungen.iter().any(|s| {
                        let falsch = !talent.aktiviert
                            || stand <= 0
                            || s.grund != Steigerungsgrund::Wertsteigerung
                            || s.von.is_some_and(|v| v != stand)
                            || s.auf <= stand
                            || s.auf > 20;
                        stand = s.auf;
                        falsch
                    }) {
                        self.held.pruefergebnisse.push(Pruefergebnis{
                            regel_id:RegelId::neu(TALENT_REGEL).unwrap(),code:Pruefcode::neu("RITUALKENNTNIS_STEIGERUNG_UNGUELTIG").unwrap(),
                            schweregrad:Pruefschweregrad::Fehler,pfad:Pruefpfad::neu(format!("/talente/{}/steigerungen",id.as_str())).unwrap(),
                            meldung:"Die Ritualkenntnis muss lückenlos vom Paketwert aus gesteigert werden.".into(),quelle:quelle.clone()
                        });
                        talent.endwert = talent.startwert_aus_paketen.unwrap_or_default();
                        continue;
                    }
                }
                let maximum = ritualmaximum
                    .or_else(|| gabenmaxima.get(id).copied())
                    .or_else(|| begabungsmaxima.get(id).copied())
                    .or_else(|| sprachbegabung.werte_aus(id, talent, false));
                berechne_steigerungen(
                    id,
                    talent,
                    Lernregeln {
                        maximum,
                        verlauf: akademie.verlauf(paket, id, talent).as_ref(),
                        sprachwert_pruefen: sprachrollen::ist_sprache(paket, id),
                        gedaechtnis: (gedaechtnis && gedaechtnis::beguenstigt(paket, id)).into(),
                    },
                    &mut ausgaben,
                    &quelle,
                    &mut self.buchungsordinal,
                    &mut self.held.pruefergebnisse,
                );
            }
        }
        for (ordinal, talent) in self.held.weitere_fertigkeiten.iter_mut().enumerate() {
            let id = heldenreferenz_id(&talent.katalog)
                .cloned()
                .unwrap_or_else(|| {
                    KatalogId::neu(format!("ausstehend-{ordinal}")).expect("gültige ID")
                });
            let maximum = gabenmaxima
                .get(&id)
                .copied()
                .or_else(|| sprachbegabung.werte_aus(&id, talent, true));
            berechne_steigerungen(
                &id,
                talent,
                Lernregeln {
                    maximum,
                    verlauf: akademie.verlauf(paket, &id, talent).as_ref(),
                    sprachwert_pruefen: sprachrollen::ist_sprache(paket, &id),
                    gedaechtnis: (gedaechtnis && gedaechtnis::beguenstigt(paket, &id)).into(),
                },
                &mut ausgaben,
                &quelle,
                &mut self.buchungsordinal,
                &mut self.held.pruefergebnisse,
            );
        }
        self.ap_buchungen.extend(ausgaben);
    }

    fn werte_zaubersteigerungen_aus(&mut self, paket: &Regelpaket) {
        let quelle = quelle_fuer(AP_REGEL);
        let mut ausgaben = Vec::new();
        let gedaechtnis = gedaechtnis::aktiv(&self.held, paket);
        let mit_ausbildung = magische_ausbildung::mit_ausbildung(&self.held, paket);
        let verlauf = verwandtschaft::kostenverlauf(&self.held, paket);
        if let Some(zauber) = &mut self.held.zauber {
            for (id, zauber) in zauber {
                if paket.manifest.schema_version.wert() >= 32
                    && !zauber.aktiviert
                    && !zauber.steigerungen.is_empty()
                {
                    self.held.pruefergebnisse.push(Pruefergebnis {
                        regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                        code: Pruefcode::neu("ZAUBER_AKTIVIERUNG_FEHLT").unwrap(),
                        schweregrad: Pruefschweregrad::Fehler,
                        pfad: Pruefpfad::neu(format!("/zauber/{}/steigerungen", id.as_str()))
                            .unwrap(),
                        meldung: "Für die gespeicherten Steigerungen fehlt ein aktiver Zauber."
                            .into(),
                        quelle: quelle.clone(),
                    });
                    continue;
                }
                if (mit_ausbildung || wandelschule::reserviert(paket, id))
                    && magische_ausbildung::zauberziel(zauber).is_none()
                {
                    self.held.pruefergebnisse.push(Pruefergebnis {
                        regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                        code: Pruefcode::neu("ZAUBER_STEIGERUNG_UNGUELTIG").unwrap(),
                        schweregrad: Pruefschweregrad::Fehler,
                        pfad: Pruefpfad::neu(format!("/zauber/{}/steigerungen",id.as_str())).unwrap(),
                        meldung: "Die Steigerungen passen nicht zum Startwert oder überschreiten die Tabelle.".into(),
                        quelle: quelle.clone(),
                    });
                    zauber.endwert = zauber.startwert_aus_paketen.unwrap_or_default();
                    continue;
                }
                let mut zustand = Fertigkeitszustand {
                    katalog: zauber.katalog.clone(),
                    art: Fertigkeitsart::Talent,
                    basis_talent: false,
                    aktiviert: zauber.aktiviert,
                    startwert_aus_paketen: zauber.startwert_aus_paketen,
                    steigerungen: std::mem::take(&mut zauber.steigerungen),
                    endwert: zauber.endwert,
                    steigerungsspalte: zauber.effektive_steigerungsspalte,
                    eigenschaftsprobe: Vec::new(),
                    begabung: zauber.begabung_zauber,
                };
                let maximum = if paket.manifest.schema_version.wert() >= 37
                    && zauber.eigene_repraesentation
                {
                    historische_ausbildung::eigenes_maximum(
                        paket,
                        self.held.eigenschaften.as_ref(),
                        id,
                        zauber,
                    )
                } else {
                    None
                };
                berechne_steigerungen(
                    id,
                    &mut zustand,
                    Lernregeln {
                        maximum,
                        verlauf: verlauf.get(id),
                        sprachwert_pruefen: false,
                        gedaechtnis: gedaechtnis::zauberrabatt(gedaechtnis, zauber),
                    },
                    &mut ausgaben,
                    &quelle,
                    &mut self.buchungsordinal,
                    &mut self.held.pruefergebnisse,
                );
                zauber.steigerungen = zustand.steigerungen;
                zauber.endwert = zustand.endwert;
                if let Some(k) = verlauf.get(id) {
                    zauber.effektive_steigerungsspalte = k.naechste;
                }
                if zauber.eigene_repraesentation || !zauber.aktiviert {
                    continue;
                }
                let maximum =
                    magische_ausbildung::fremdmaximum(paket, self.held.eigenschaften.as_ref(), id);
                let (code, meldung) = match maximum {
                    Some(grenze) if zauber.endwert <= grenze => continue,
                    Some(grenze) => ("FERTIGKEITSWERT_UEBER_MAXIMUM",
                        format!("Der Zauber in fremder Repräsentation überschreitet den Höchstwert {grenze}.")),
                    None => ("FREMDZAUBER_MAXIMUM_UNKLAR",
                        "Für den Höchstwert fehlen die vollständigen Probeneigenschaften.".to_owned()),
                };
                self.held.pruefergebnisse.push(Pruefergebnis {
                    regel_id: RegelId::neu("gen-zauber-steigerungsspalte").unwrap(),
                    code: Pruefcode::neu(code).unwrap(),
                    schweregrad: Pruefschweregrad::Fehler,
                    pfad: Pruefpfad::neu(format!("/zauber/{}/endwert", id.as_str())).unwrap(),
                    meldung,
                    quelle: quelle.clone(),
                });
            }
        }
        self.ap_buchungen.extend(ausgaben);
    }

    fn werte_ap_konto_aus(&mut self, gebunden: i32) {
        if self.eigenschaftswert(Eigenschaft::Klugheit).is_some()
            && self.eigenschaftswert(Eigenschaft::Intuition).is_some()
        {
            self.berechnet.insert("ap_konto");
        }
        let start = self
            .eigenschaftswert(Eigenschaft::Klugheit)
            .zip(self.eigenschaftswert(Eigenschaft::Intuition))
            .map(|(kl, intuition)| ((kl + intuition) * 20.0).round() as i32)
            .unwrap_or(0);
        let unzulaessige_ausgabe = self.ap_buchungen.iter().any(|buchung| {
            buchung.betrag < 0
                && buchung.zahlungsart == Zahlungsart::Gewaehlt
                && ap_kategorie(&buchung.kategorie).is_none()
        });
        if unzulaessige_ausgabe {
            self.fehler(
                AP_REGEL,
                "AP_AUSGABE_NICHT_ZULAESSIG",
                "/ap_konto/buchungen",
                "Start-AP dürfen nur für Fertigkeiten, Zauber und Sonderfertigkeiten ausgegeben werden.",
            );
        }
        self.ap_buchungen
            .sort_by(|links, rechts| links.id.cmp(&rechts.id));
        self.pruefe_ap_zweckbindungen(start - gebunden);
        let saldo = start
            + self
                .ap_buchungen
                .iter()
                .map(|buchung| buchung.betrag)
                .sum::<i32>();
        self.held.ap_konto = self.held.ap_konto.as_ref().map(|_| Punktekonto {
            waehrung: Waehrung::Ap,
            startwert: start,
            buchungen: std::mem::take(&mut self.ap_buchungen),
            saldo,
        });
        if saldo < 0 {
            self.fehler(
                AP_REGEL,
                "AP_SALDO_NEGATIV",
                "/ap_konto/saldo",
                "Das AP-Konto ist überzogen.",
            );
        }
    }

    fn pruefe_ap_zweckbindungen(&mut self, start: i32) {
        let ungebunden = start
            + self
                .ap_buchungen
                .iter()
                .filter(|buchung| buchung.betrag > 0 && buchung.zweckbindung.is_none())
                .map(|buchung| buchung.betrag)
                .sum::<i32>();
        let ausgaben = self
            .ap_buchungen
            .iter()
            .filter(|buchung| buchung.betrag < 0)
            .collect::<Vec<_>>();
        let gesamt = ausgaben.iter().map(|buchung| -buchung.betrag).sum::<i32>();
        let benoetigt = (gesamt - ungebunden).max(0);
        let nutzbare_zweckbindung = self
            .ap_buchungen
            .iter()
            .filter(|buchung| buchung.betrag > 0)
            .filter_map(|buchung| {
                let bindung = buchung.zweckbindung.as_ref()?;
                ausgaben
                    .iter()
                    .any(|ausgabe| {
                        ap_kategorie(&ausgabe.kategorie).is_some_and(|kategorie| {
                            let id = KatalogId::neu(ausgabe.ursprung_id.as_str()).ok();
                            bindung.erlaubt(kategorie, id.as_ref())
                        })
                    })
                    .then_some(buchung.betrag)
            })
            .sum::<i32>();
        if nutzbare_zweckbindung < benoetigt {
            self.fehler(
                AP_REGEL,
                "AP_ZWECKBINDUNG_VERLETZT",
                "/ap_konto/buchungen",
                "Die AP-Ausgaben können nicht aus ungebundenen und passenden zweckgebundenen Gutschriften gedeckt werden.",
            );
        }
    }

    fn werte_abgeleitete_werte_aus(&mut self, gefaess: bool) {
        let Some(_) = &self.held.abgeleitete_werte else {
            return;
        };
        if let Some(werte) = self.abgeleitete_werte(gefaess) {
            self.held.abgeleitete_werte = Some(werte);
            self.berechnet.insert("abgeleitete_werte");
        }
    }

    fn abgeleitete_werte(&self, gefaess: bool) -> Option<AbgeleiteteWerte> {
        let mu = self.eigenschaftswert(Eigenschaft::Mut)?;
        let kl = self.eigenschaftswert(Eigenschaft::Klugheit)?;
        let inn = self.eigenschaftswert(Eigenschaft::Intuition)?;
        let ch = self.eigenschaftswert(Eigenschaft::Charisma)?;
        let ff = self.eigenschaftswert(Eigenschaft::Fingerfertigkeit)?;
        let ge = self.eigenschaftswert(Eigenschaft::Gewandtheit)?;
        let ko = self.eigenschaftswert(Eigenschaft::Konstitution)?;
        let kk = self.eigenschaftswert(Eigenschaft::Koerperkraft)?;
        let wert = |basis: f64, id: &str| {
            let basis = echt_runden(basis);
            let modifikation = f64::from(
                *self.grundwert_modifikatoren.get(id).unwrap_or(&0)
                    + if id == "geschwindigkeit" {
                        self.geschwindigkeitsmodifikator
                    } else {
                        0
                    },
            );
            Wertzustand {
                basiswert: Fachzahl::neu(basis).expect("endlich"),
                modifikatoren: if modifikation == 0.0 {
                    Vec::new()
                } else {
                    vec![Wertbeitrag {
                        wert: Fachzahl::neu(modifikation).expect("endlich"),
                        art: Wertbeitragsart::Regel,
                        ursprung_id: UrsprungId::neu(id).expect("nicht leer"),
                        quelle: quelle_fuer("gen-schritt-08-abgeleitete-werte"),
                    }]
                },
                endwert: Fachzahl::neu(if id == "geschwindigkeit" {
                    (basis + modifikation).max(1.0)
                } else {
                    basis + modifikation
                })
                .expect("endlich"),
            }
        };
        let magisch = self
            .held
            .vorteile
            .iter()
            .flatten()
            .any(|wahl| wahl.marker.contains(&Merkmalsmarker::M))
            || self.grundwert_modifikatoren.contains_key("astralenergie");
        let karma = self
            .held
            .abgeleitete_werte
            .as_ref()
            .and_then(|werte| werte.karmaenergie.clone());
        Some(AbgeleiteteWerte {
            lebensenergie: wert((ko + ko + kk) / 2.0, "lebensenergie"),
            ausdauer: wert((mu + ko + ge) / 2.0, "ausdauer"),
            wundschwelle: wert(ko / 2.0, "wundschwelle"),
            astralenergie: magisch.then(|| {
                wert(
                    (mu + inn + ch + if gefaess { ch } else { 0.0 }) / 2.0,
                    "astralenergie",
                )
            }),
            karmaenergie: karma.or_else(|| {
                self.grundwert_modifikatoren
                    .contains_key("karmaenergie")
                    .then(|| wert(0.0, "karmaenergie"))
            }),
            at_basis: wert((mu + ge + kk) / 5.0, "at-basis"),
            pa_basis: wert((inn + ge + kk) / 5.0, "pa-basis"),
            fk_basis: wert((inn + ff + kk) / 5.0, "fk-basis"),
            ini_basis: wert((mu + mu + inn + ge) / 5.0, "ini-basis"),
            magieresistenz: wert(
                magiermerkmale::magieresistenz_basis(mu, kl, ko),
                "magieresistenz",
            ),
            geschwindigkeit: wert(
                8.0 + if ge >= 16.0 {
                    1.0
                } else if ge <= 10.0 {
                    -1.0
                } else {
                    0.0
                },
                "geschwindigkeit",
            ),
        })
    }

    fn werte_alter_und_ausruestung_aus(&mut self, paket: &Regelpaket) {
        if let Some(mut alter) = self.held.alter.take() {
            let gruppen_id = heldenreferenz_id(&alter.grundgruppe);
            let gruppe = gruppen_id.and_then(|id| paket.kataloge.altersgrundgruppe.get(id));
            let mut wurf_ungueltig = false;
            let grundalter = match &alter.wahl {
                Alterswahl::Frei { alter } => alter.wert(),
                Alterswahl::Gewuerfelt { ergebnisse } => {
                    let bonus = gruppe.map_or(0, |gruppe| gruppe.zufallsformel.bonus);
                    if let Some(gruppe) = gruppe.filter(|_| {
                        paket.manifest.schema_version.wert() >= 25
                            && gruppen_id
                                .and_then(|id| paket.referenzindex.altersgrundgruppe.get(id))
                                .and_then(|index| index.ursprungs_schema_version)
                                .is_some_and(|version| version.wert() >= 25)
                    }) {
                        let wurf = &gruppe.zufallsformel;
                        wurf_ungueltig = ergebnisse.len() != usize::from(wurf.anzahl)
                            || ergebnisse
                                .iter()
                                .any(|wert| *wert == 0 || *wert > wurf.seiten);
                    }
                    ergebnisse.iter().map(|wert| f64::from(*wert)).sum::<f64>() + f64::from(bonus)
                }
            };
            let zeitaufwendig = self
                .held
                .auswahlen
                .as_ref()
                .into_iter()
                .flat_map(|auswahlen| {
                    auswahlen
                        .profession
                        .iter()
                        .chain(auswahlen.professionsvarianten.iter())
                })
                .filter_map(heldenreferenz_id)
                .filter_map(|id| {
                    paket
                        .kataloge
                        .profession
                        .get(id)
                        .or_else(|| paket.kataloge.professionsvariante.get(id))
                })
                .any(|eintrag| eintrag.zeitaufwendig);
            let allgemeiner_aufschlag =
                gruppe.is_some_and(|gruppe| gruppe.allgemeiner_professionsaufschlag_enthalten);
            let professionsaufschlag = if zeitaufwendig && allgemeiner_aufschlag {
                3.0
            } else {
                0.0
            };
            if self.altersmodifikator != 0.0 {
                alter.modifikatoren.push(Wertbeitrag {
                    wert: Fachzahl::neu(self.altersmodifikator).expect("endlich"),
                    art: Wertbeitragsart::Regel,
                    ursprung_id: UrsprungId::neu("merkmalswirkungen").unwrap(),
                    quelle: quelle_fuer(ALTER_REGEL),
                });
            }
            if professionsaufschlag != 0.0 {
                alter.modifikatoren.push(Wertbeitrag {
                    wert: Fachzahl::neu(professionsaufschlag).expect("endlich"),
                    art: Wertbeitragsart::Profession,
                    ursprung_id: UrsprungId::neu("zeitaufwendig").unwrap(),
                    quelle: quelle_fuer(ALTER_REGEL),
                });
            }
            alter.endalter = Fachzahl::neu(
                grundalter
                    + alter
                        .modifikatoren
                        .iter()
                        .map(|wert| wert.wert.wert())
                        .sum::<f64>(),
            )
            .expect("endlich");
            let freies_alter_ohne_obergrenze = matches!(alter.wahl, Alterswahl::Frei { .. })
                && gruppe.is_some_and(|gruppe| gruppe.freies_alter_ohne_obergrenze);
            if wurf_ungueltig {
                self.fehler(
                    ALTER_REGEL,
                    "STARTALTER_WURF_UNGUELTIG",
                    "/alter/wahl/ergebnisse",
                    "Die Würfelergebnisse entsprechen nicht der Zufallsformel der Altersgruppe.",
                );
            } else if grundalter < alter.minimum.wert() {
                self.fehler(
                    ALTER_REGEL,
                    "STARTALTER_UNTER_MINIMUM",
                    "/alter/wahl",
                    "Das gewählte Startalter liegt unter dem zulässigen Minimum.",
                );
            } else if !freies_alter_ohne_obergrenze && grundalter > alter.maximum.wert() {
                self.fehler(
                    ALTER_REGEL,
                    "STARTALTER_UEBER_MAXIMUM",
                    "/alter/wahl",
                    "Das gewählte Startalter liegt über dem zulässigen Maximum.",
                );
            }
            self.pruefe_einzelne_heldenreferenz(
                &alter.grundgruppe,
                paket,
                "/alter/grundgruppe",
                ALTER_REGEL,
            );
            self.held.alter = Some(alter);
            self.berechnet.insert("alter");
        }
        let besonderer_besitz_als_geld =
            self.held.ausruestung.as_ref().is_some_and(|ausruestung| {
                ausruestung
                    .besonderer_besitz
                    .iter()
                    .any(|wert| matches!(wert, BesondererBesitz::Bargeld { .. }))
            });
        let kauefe_ohne_preis = self
            .held
            .ausruestung
            .iter()
            .flat_map(|a| a.kauefe.iter().enumerate())
            .filter(|(_, kauf)| {
                heldenreferenz_id(&kauf.katalog)
                    .and_then(|id| paket.kataloge.ausruestung.get(id))
                    .is_some_and(|gegenstand| gegenstand.preis_silbertaler.is_none())
            })
            .map(|(ordinal, _)| ordinal)
            .collect::<Vec<_>>();
        for ordinal in kauefe_ohne_preis {
            self.fehler(
                AUSRUESTUNG_REGEL,
                "AUSRUESTUNG_KAUFPREIS_UNBEKANNT",
                &format!("/ausruestung/kauefe/{ordinal}"),
                "Für diesen Gegenstand ist kein Kaufpreis belegt. Er kann nur als ausdrücklich enthaltene Paketausrüstung vergeben werden.",
            );
        }
        if let Some(ausruestung) = &mut self.held.ausruestung {
            if self.held.sozialstatus.is_some() {
                self.berechnet.insert("ausruestung");
            }
            let so = self
                .held
                .sozialstatus
                .as_ref()
                .map_or(0, |wert| wert.gewaehlt);
            ausruestung.startkapital_silbertaler =
                (f64::from(so * so) * self.startkapital_faktor).round() as i32;
            let mut ausgaben = 0.0;
            let mut sachkaeufe = 0.0;
            for kauf in &ausruestung.kauefe {
                let preis = kauf.gesamtpreis_silbertaler.wert();
                ausgaben += preis;
                if heldenreferenz_id(&kauf.katalog)
                    .and_then(|id| paket.kataloge.ausruestung.get(id))
                    .is_some_and(|e| e.art == heldenprogramm_rule_data::Ausruestungsart::Gegenstand)
                {
                    sachkaeufe += preis;
                }
            }
            // Erst den zweckgebundenen Betrag für Gegenstände verbrauchen.
            // Ungenutzte Mittel dürfen weder als Handgeld noch bei Abwahl fortbestehen.
            let anrechenbar = if paket.manifest.schema_version.wert() >= 55 {
                ausruestung.zusatzbudget_silbertaler =
                    self.ausruestungsbudget_pro_so.saturating_mul(so);
                sachkaeufe.min(f64::from(ausruestung.zusatzbudget_silbertaler))
            } else {
                f64::from(ausruestung.zusatzbudget_silbertaler)
            };
            let paketgegenstaende = ausruestung
                .professionspaket
                .iter()
                .filter_map(|position| heldenreferenz_id(&position.katalog))
                .collect::<std::collections::BTreeSet<_>>();
            // Ein fester Geldbetrag aus der Grundausrüstung kommt einmal
            // zum SO-abhängigen Betrag hinzu. Faktoren verändern nur diesen.
            if paket.manifest.schema_version.wert() >= 64 {
                for betrag in paketgegenstaende
                    .iter()
                    .filter_map(|id| paket.kataloge.ausruestung.get(*id)?.paketgeld_silbertaler)
                {
                    ausruestung.startkapital_silbertaler = ausruestung
                        .startkapital_silbertaler
                        .saturating_add(i32::from(betrag));
                }
            }
            let grundausruestung_berechnet = ausruestung.kauefe.iter().any(|kauf| {
                heldenreferenz_id(&kauf.katalog).is_some_and(|id| paketgegenstaende.contains(id))
            });
            ausruestung.restgeld_silbertaler = Fachzahl::neu(
                f64::from(ausruestung.startkapital_silbertaler) + anrechenbar - ausgaben,
            )
            .expect("endlich");
            if ausruestung.restgeld_silbertaler.wert() < 0.0 {
                self.fehler(
                    AUSRUESTUNG_REGEL,
                    "AUSRUESTUNG_UEBER_BUDGET",
                    "/ausruestung/restgeld_silbertaler",
                    "Die Ausrüstung überschreitet das Startbudget.",
                );
            }
            if grundausruestung_berechnet {
                self.fehler(
                    AUSRUESTUNG_REGEL,
                    "STARTKAPITAL_FALSCH",
                    "/ausruestung/kauefe",
                    "Professionsausrüstung darf nicht erneut vom Startkapital abgezogen werden.",
                );
            }
        }
        if besonderer_besitz_als_geld {
            self.fehler(
                AUSRUESTUNG_REGEL,
                "BESONDERER_BESITZ_ALS_GELD",
                "/ausruestung/besonderer_besitz",
                "Besonderer Besitz darf nicht als frei verfügbares Bargeld gewählt werden.",
            );
        }
        if self
            .held
            .biografie
            .as_ref()
            .is_some_and(|biografie| biografie.name.trim().is_empty())
        {
            self.fehler(
                ABSCHLUSS_REGEL,
                "NAME_FEHLT",
                "/biografie/name",
                "Zum Abschluss muss ein Name angegeben sein.",
            );
        }
    }

    fn leite_status_ab(&mut self) {
        let vollstaendig = self.ist_vollstaendig();
        // Die Ausgabe kann den Status innerhalb derselben Auswertung erneut
        // ableiten. Akzeptierte Ausnahmen sind dann schon Hinweise. Jede
        // Neuberechnung beginnt mit einer neuen Auswertung ohne Ausnahme.
        let mut verwendet = self.sl_ausnahme_verwendet;
        let vorher = self.held.clone();
        for ergebnis in &mut self.held.pruefergebnisse {
            if ergebnis.schweregrad == Pruefschweregrad::FreigabeErforderlich {
                let akzeptiert = vorher
                    .entscheidungen
                    .iter()
                    .any(|entscheidung| entscheidung_gilt(&vorher, entscheidung, ergebnis));
                if akzeptiert {
                    ergebnis.schweregrad = Pruefschweregrad::Hinweis;
                    ergebnis.meldung = format!("Akzeptierte SL-Entscheidung: {}", ergebnis.meldung);
                    verwendet = true;
                }
            }
        }
        self.sl_ausnahme_verwendet = verwendet;
        let blockiert = self.held.pruefergebnisse.iter().any(|ergebnis| {
            matches!(
                ergebnis.schweregrad,
                Pruefschweregrad::Fehler | Pruefschweregrad::FreigabeErforderlich
            )
        });
        self.held.status = if !vollstaendig {
            Heldenstatus::Entwurf
        } else if blockiert {
            Heldenstatus::Pruefbar
        } else if verwendet {
            Heldenstatus::Freigegeben
        } else {
            Heldenstatus::Regelkonform
        };
    }

    fn ist_vollstaendig(&self) -> bool {
        self.eingaben_vollstaendig
    }

    fn eingaben_vollstaendig_bis_gp(&self) -> bool {
        self.gp_eingaben_vollstaendig
    }

    fn sortiere_pruefergebnisse(&mut self) {
        self.held.pruefergebnisse.sort_by(|links, rechts| {
            links
                .pfad
                .as_str()
                .cmp(rechts.pfad.as_str())
                .then_with(|| links.code.as_str().cmp(rechts.code.as_str()))
                .then_with(|| links.regel_id.as_str().cmp(rechts.regel_id.as_str()))
                .then_with(|| links.meldung.cmp(&rechts.meldung))
        });
        self.held.pruefergebnisse.dedup();
    }

    fn kontext<'a>(&'a self, paket: &Regelpaket) -> Auswertungskontext<'a> {
        Auswertungskontext {
            held: &self.held,
            gewaehlt: kulturvarianten::wirksame_auswahl(&self.held, paket),
            magiestatus: magiestatus(paket, &self.held),
        }
    }

    fn eigenschaftswert(&self, eigenschaft: Eigenschaft) -> Option<f64> {
        self.held
            .eigenschaften
            .as_ref()?
            .get(&eigenschaft)
            .map(|wert| wert.endwert.wert())
    }

    fn gp_paketbuchung(
        &mut self,
        regel: &str,
        id: &KatalogId,
        betrag: i32,
        kategorie: &str,
        quelle: &Quellenreferenz,
    ) {
        self.gp_buchung(regel, id.as_str(), betrag, kategorie, quelle, None);
    }

    fn gp_buchung(
        &mut self,
        regel: &str,
        ursprung: &str,
        betrag: i32,
        kategorie: &str,
        quelle: &Quellenreferenz,
        zweckbindung: Option<ApZweckbindung>,
    ) {
        self.gp_buchungen.push(neue_buchung(
            regel,
            ursprung,
            betrag,
            kategorie,
            quelle,
            zweckbindung,
            self.buchungsordinal,
        ));
        self.buchungsordinal += 1;
    }

    fn ap_buchung(
        &mut self,
        regel: &str,
        ursprung: &str,
        betrag: i32,
        kategorie: &str,
        quelle: &Quellenreferenz,
        zweckbindung: Option<ApZweckbindung>,
    ) {
        self.ap_buchungen.push(neue_buchung(
            regel,
            ursprung,
            betrag,
            kategorie,
            quelle,
            zweckbindung,
            self.buchungsordinal,
        ));
        self.buchungsordinal += 1;
    }

    fn fehler(&mut self, regel: &str, code: &str, pfad: &str, meldung: &str) {
        self.meldung(
            regel,
            code,
            Pruefschweregrad::Fehler,
            pfad,
            meldung,
            quelle_fuer(regel),
        );
    }
    fn hinweis(&mut self, regel: &str, code: &str, pfad: &str, meldung: &str) {
        self.meldung(
            regel,
            code,
            Pruefschweregrad::Hinweis,
            pfad,
            meldung,
            quelle_fuer(regel),
        );
    }
    fn freigabe(&mut self, regel: &str, code: &str, pfad: &str, meldung: &str) {
        self.meldung(
            regel,
            code,
            Pruefschweregrad::FreigabeErforderlich,
            pfad,
            meldung,
            quelle_fuer(regel),
        );
    }
    fn blocker_mit_quelle(
        &mut self,
        regel: &str,
        code: &str,
        pfad: &str,
        meldung: &str,
        quelle: Quellenreferenz,
    ) {
        self.meldung(regel, code, Pruefschweregrad::Fehler, pfad, meldung, quelle);
    }
    fn meldung(
        &mut self,
        regel: &str,
        code: &str,
        schweregrad: Pruefschweregrad,
        pfad: &str,
        meldung: &str,
        quelle: Quellenreferenz,
    ) {
        self.held.pruefergebnisse.push(Pruefergebnis {
            regel_id: RegelId::neu(regel).expect("statische Regel-ID"),
            code: Pruefcode::neu(code).expect("nicht leer"),
            schweregrad,
            pfad: Pruefpfad::neu(pfad).expect("JSON-Pointer"),
            meldung: meldung.to_owned(),
            quelle,
        });
    }

    fn ausdrucksfehler(&mut self, regel: &str, pfad: &str, fehler: Ausdrucksfehler) {
        let (code, meldung, quelle) = match fehler {
            Ausdrucksfehler::FehlenderWert(wert) => (
                "AUSDRUCK_WERT_FEHLT",
                format!("Für den Ausdruck fehlt der Wert {wert}."),
                None,
            ),
            Ausdrucksfehler::Typkonflikt(detail) => {
                ("AUSDRUCK_TYPKONFLIKT", detail.to_owned(), None)
            }
            Ausdrucksfehler::DivisionDurchNull => (
                "AUSDRUCK_DIVISION_DURCH_NULL",
                "Division durch null im Regelausdruck.".to_owned(),
                None,
            ),
            Ausdrucksfehler::LeereWertemenge => (
                "AUSDRUCK_LEERE_WERTEMENGE",
                "Minimum oder Maximum besitzt keine Werte.".to_owned(),
                None,
            ),
            Ausdrucksfehler::NichtEndlichesErgebnis => (
                "AUSDRUCK_NICHT_ENDLICH",
                "Der Regelausdruck erzeugt kein endliches Ergebnis.".to_owned(),
                None,
            ),
            Ausdrucksfehler::NegativeRundung => (
                "AUSDRUCK_NEGATIVE_RUNDUNG",
                "Echte Rundung ist nur für nichtnegative Werte definiert.".to_owned(),
                None,
            ),
            Ausdrucksfehler::Ausstehend {
                grund,
                detail,
                quelle,
            } => (
                "REGEL_AUSSTEHEND",
                format!("Ausstehender Regelausdruck ({grund:?}): {detail}"),
                quelle,
            ),
        };
        self.meldung(
            regel,
            code,
            Pruefschweregrad::Fehler,
            pfad,
            &meldung,
            quelle.unwrap_or_else(|| quelle_fuer(regel)),
        );
    }
}

// Hilfsfunktionen für Paket- und Referenzprüfung folgen bewusst ohne Seiteneffekte.

impl Auswertung {
    fn pruefe_auswahlreferenz(
        &mut self,
        referenz: Option<&Katalogreferenz>,
        art: Katalogart,
        paket: &Regelpaket,
        pfad: &str,
        regel: &str,
    ) -> Option<KatalogId> {
        let Some(referenz) = referenz else {
            self.fehler(
                regel,
                "AUSWAHL_FEHLT",
                pfad,
                "Die erforderliche Auswahl fehlt.",
            );
            return None;
        };
        if !matches!(referenz, Katalogreferenz::Aufgeloest { katalogart, .. } | Katalogreferenz::Ausstehend { katalogart, .. } if *katalogart == art)
        {
            self.fehler(
                regel,
                "KATALOGART_FALSCH",
                pfad,
                "Die Auswahl besitzt die falsche Katalogart.",
            );
            return None;
        }
        self.pruefe_einzelne_heldenreferenz(referenz, paket, pfad, regel)
    }

    fn pruefe_einzelne_heldenreferenz(
        &mut self,
        referenz: &Katalogreferenz,
        paket: &Regelpaket,
        pfad: &str,
        regel: &str,
    ) -> Option<KatalogId> {
        match referenz {
            Katalogreferenz::Ausstehend { detail, .. } => {
                self.fehler(
                    regel,
                    "REFERENZ_AUSSTEHEND",
                    pfad,
                    detail
                        .as_deref()
                        .unwrap_or("Die Katalogreferenz ist ausstehend."),
                );
                None
            }
            Katalogreferenz::Aufgeloest {
                katalogart,
                id,
                anzeig_name,
                katalogversion,
                quelle,
            } => {
                let Some(index) = indexeintrag(paket, *katalogart, id) else {
                    self.fehler(
                        regel,
                        "KATALOGZIEL_FEHLT",
                        pfad,
                        "Die aufgelöste Referenz besitzt im Regelpaket kein Ziel.",
                    );
                    return None;
                };
                if &index.anzeig_name != anzeig_name
                    || &index.katalogversion != katalogversion
                    || &index.quelle != quelle
                {
                    self.fehler(
                        regel,
                        "KATALOGREFERENZ_ABWEICHEND",
                        pfad,
                        "Anzeigename, Version oder Quelle der Referenz weicht vom Paketindex ab.",
                    );
                    return None;
                }
                Some(id.clone())
            }
        }
    }

    fn pruefe_regeldatenreferenzen<'a>(
        &mut self,
        referenzen: impl Iterator<Item = &'a RegeldatenKatalogreferenz>,
        paket: &Regelpaket,
        regel: &str,
        pfad: &str,
    ) {
        for referenz in referenzen {
            match referenz {
                RegeldatenKatalogreferenz::Aufgeloest { katalogart, id }
                    if indexeintrag(paket, *katalogart, id).is_none() =>
                {
                    self.fehler(
                        regel,
                        "KATALOGZIEL_FEHLT",
                        pfad,
                        "Eine Paketreferenz besitzt kein auflösbares Ziel.",
                    )
                }
                RegeldatenKatalogreferenz::Ausstehend { detail, .. } => self.fehler(
                    regel,
                    "REFERENZ_AUSSTEHEND",
                    pfad,
                    detail
                        .as_deref()
                        .unwrap_or("Eine Paketreferenz ist ausdrücklich ausstehend."),
                ),
                _ => {}
            }
        }
    }

    fn uebernehme_automatische_merkmale(
        &mut self,
        referenzen: &[RegeldatenKatalogreferenz],
        herkunft: Merkmalsherkunft,
        paket: &Regelpaket,
        als_vorteil: bool,
    ) {
        for referenz in referenzen {
            let RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Merkmal,
                id,
            } = referenz
            else {
                self.pruefe_regeldatenreferenzen(
                    std::iter::once(referenz),
                    paket,
                    MERKMAL_REGEL,
                    "/auswahlen",
                );
                continue;
            };
            let Some(definition) = paket.kataloge.merkmal.get(id) else {
                continue;
            };
            let Some(index) = paket.referenzindex.merkmal.get(id) else {
                continue;
            };
            let als_vorteil = if herkunft == Merkmalsherkunft::Kultur {
                definition.art == Merkmalsart::Vorteil
            } else {
                als_vorteil
            };
            let auspraegung = match definition.auspraegung {
                Merkmalsdefinitionauspraegung::Binaer => Merkmalsauspraegung::Boolean(true),
                _ => {
                    self.fehler(MERKMAL_REGEL, "AUTOMATISCHE_AUSPRAEGUNG_FEHLT", "/auswahlen", "Ein automatisches nichtbinäres Merkmal benötigt eine explizite Ausprägung.");
                    continue;
                }
            };
            let wahl = Merkmalswahl {
                katalog: Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Merkmal,
                    id: id.clone(),
                    anzeig_name: index.anzeig_name.clone(),
                    katalogversion: index.katalogversion.clone(),
                    quelle: index.quelle.clone(),
                },
                instanz_id: InstanzId::neu(format!(
                    "auto:{}:{}",
                    id.as_str(),
                    if als_vorteil { "v" } else { "n" }
                ))
                .expect("nicht leer"),
                herkunft,
                auspraegung,
                gp_formel: Formeltext::neu(format!("katalog:{}", id.as_str())).expect("nicht leer"),
                gp_wert_effektiv: 0,
                auswahlstatus: Auswahlstatus::Paketgebunden,
                marker: merkmalsmarker(&definition.marker),
                voraussetzungen_erfuellt: true,
                zaehlt_zum_nachteil_limit: false,
                zaehlt_zum_schlechte_eigenschaft_limit: false,
                automatisch: true,
                quelle: definition.quelle.clone(),
            };
            let ziel = if als_vorteil {
                &mut self.held.vorteile
            } else {
                &mut self.held.nachteile
            };
            ziel.get_or_insert_with(Vec::new).push(wahl);
        }
    }

    fn vergebe_binaeres_paketmerkmal(
        &mut self,
        referenz: &RegeldatenKatalogreferenz,
        paket: &Regelpaket,
        herkunft: Merkmalsherkunft,
        als_vorteil: bool,
    ) {
        let art = if als_vorteil {
            Merkmalsart::Vorteil
        } else {
            Merkmalsart::Nachteil
        };
        let (code, pfad) = if herkunft == Merkmalsherkunft::Rasse {
            (
                "AUTOMATISCHES_RASSENMERKMAL_UNGUELTIG",
                "/auswahlen/rassenvarianten",
            )
        } else if herkunft == Merkmalsherkunft::Kultur {
            ("AUTOMATISCHES_KULTURMERKMAL_UNGUELTIG", "/auswahlen/kultur")
        } else {
            (
                "AUTOMATISCHES_PROFESSIONSMERKMAL_UNGUELTIG",
                "/auswahlen/profession",
            )
        };
        let id = match referenz {
            RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Merkmal,
                id,
            } if paket.kataloge.merkmal.get(id).is_some_and(|m| {
                m.art == art && m.auspraegung == Merkmalsdefinitionauspraegung::Binaer
            }) =>
            {
                id
            }
            _ => {
                self.fehler(MERKMAL_REGEL, code, pfad, "Eine automatische Paketvergabe benötigt ein aufgelöstes binäres Merkmal der passenden Art.");
                return;
            }
        };
        let vorhanden = if als_vorteil {
            &self.held.vorteile
        } else {
            &self.held.nachteile
        };
        if vorhanden
            .iter()
            .flatten()
            .any(|w| w.automatisch && heldenreferenz_id(&w.katalog) == Some(id))
        {
            return;
        }
        self.uebernehme_automatische_merkmale(
            std::slice::from_ref(referenz),
            herkunft,
            paket,
            als_vorteil,
        );
    }

    fn pruefe_professionsvoraussetzungen(&mut self, auswahlen: &Auswahlen, paket: &Regelpaket) {
        let hauptpfad = gewaehlter_professionspfad(&self.held, paket);
        let mut pfade = Vec::new();
        if !hauptpfad.is_empty() {
            pfade.push(("/auswahlen/profession".to_owned(), hauptpfad));
        }
        for (index, zusatz) in auswahlen.weitere_professionen.iter().enumerate() {
            let pfad = voraussetzungen::professionspfad_auswahl(
                &zusatz.profession,
                &zusatz.varianten,
                paket,
            );
            if pfad
                .iter()
                .any(|(art, id)| paketursprung_ab_schema_24(paket, *art, id))
            {
                pfade.push((format!("/auswahlen/weitere_professionen/{index}"), pfad));
            }
        }
        if pfade.is_empty() {
            return;
        }
        let vorher = match voraussetzungen::zustand_vor_profession_geprueft(&self.held, paket) {
            Ok(vorher) => vorher,
            Err(fehler) => {
                self.fehler(
                    PROFESSION_REGEL,
                    "VORAUSSETZUNGSZUSTAND_UNGUELTIG",
                    "/auswahlen/profession",
                    &fehler.to_string(),
                );
                return;
            }
        };
        for (feldpfad, pfad) in pfade {
            for anforderung in professionsanforderungen_im_pfad(&vorher, paket, &pfad) {
                if anforderung.status != Anforderungsstatus::Erfuellt {
                    for code in [
                        "PROFESSIONSVORAUSSETZUNG_NICHT_ERFUELLT",
                        "PROFESSION_VORAUSSETZUNG_NICHT_ERFUELLT",
                    ] {
                        self.fehler(PROFESSION_REGEL, code, &feldpfad, &anforderung.meldung);
                    }
                }
            }
        }
    }
    fn pruefe_magie_liturgie_ritualpakete(
        &mut self,
        eintrag: &Professionseintrag,
        paket: &Regelpaket,
    ) {
        if let Some(magie) = &eintrag.magiepaket {
            let refs = magie
                .repraesentation
                .iter()
                .chain(magie.verbilligte_zauber.iter());
            self.pruefe_regeldatenreferenzen(
                refs,
                paket,
                PROFESSION_REGEL,
                "/auswahlen/profession/magiepaket",
            );
        }
        if let Some(liturgie) = &eintrag.liturgiepaket {
            self.pruefe_regeldatenreferenzen(
                [&liturgie.weihe, &liturgie.moralkodex].into_iter(),
                paket,
                PROFESSION_REGEL,
                "/auswahlen/profession/liturgiepaket",
            );
        }
        if let Some(ritual) = &eintrag.ritualpaket {
            self.pruefe_regeldatenreferenzen(
                std::iter::once(&ritual.tradition)
                    .chain(ritual.ritualkenntnisse.iter().map(|k| &k.referenz)),
                paket,
                PROFESSION_REGEL,
                "/auswahlen/profession/ritualpaket",
            );
        }
    }

    fn pruefe_alle_heldenreferenzen(&mut self, paket: &Regelpaket) {
        let mut referenzen = Vec::<(Katalogreferenz, String, &'static str)>::new();
        if let Some(auswahlen) = &self.held.auswahlen {
            for (ordinal, profession) in auswahlen.weitere_professionen.iter().enumerate() {
                referenzen.push((
                    profession.profession.clone(),
                    format!("/auswahlen/weitere_professionen/{ordinal}/profession"),
                    PROFESSION_REGEL,
                ));
                for (variantenordinal, variante) in profession.varianten.iter().enumerate() {
                    referenzen.push((
                        variante.clone(),
                        format!("/auswahlen/weitere_professionen/{ordinal}/varianten/{variantenordinal}"),
                        PROFESSION_REGEL,
                    ));
                }
            }
            for (ordinal, wahl) in auswahlen.paketwahlen.iter().enumerate() {
                referenzen.push((
                    wahl.ursprung.clone(),
                    format!("/auswahlen/paketwahlen/{ordinal}/ursprung"),
                    PROFESSION_REGEL,
                ));
                for (wahlordinal, gewaehlt) in wahl.gewaehlt.iter().enumerate() {
                    referenzen.push((
                        gewaehlt.clone(),
                        format!("/auswahlen/paketwahlen/{ordinal}/gewaehlt/{wahlordinal}"),
                        PROFESSION_REGEL,
                    ));
                }
            }
        }
        for (ordinal, wert) in self
            .held
            .vorteile
            .iter()
            .chain(self.held.nachteile.iter())
            .flatten()
            .enumerate()
        {
            referenzen.push((
                wert.katalog.clone(),
                format!("/merkmale/{ordinal}/katalog"),
                MERKMAL_REGEL,
            ));
        }
        for (ordinal, wert) in self.held.sonderfertigkeiten.iter().enumerate() {
            referenzen.push((
                wert.katalog.clone(),
                format!("/sonderfertigkeiten/{ordinal}/katalog"),
                SF_REGEL,
            ));
        }
        if let Some(talente) = &self.held.talente {
            for (id, wert) in talente {
                referenzen.push((
                    wert.katalog.clone(),
                    format!("/talente/{}/katalog", id.as_str()),
                    TALENT_REGEL,
                ));
            }
        }
        if let Some(zauber) = &self.held.zauber {
            for (id, wert) in zauber {
                referenzen.push((
                    wert.katalog.clone(),
                    format!("/zauber/{}/katalog", id.as_str()),
                    TALENT_REGEL,
                ));
                referenzen.push((
                    wert.repraesentation.clone(),
                    format!("/zauber/{}/repraesentation", id.as_str()),
                    TALENT_REGEL,
                ));
            }
        }
        if let Some(ausruestung) = &self.held.ausruestung {
            for (ordinal, wert) in ausruestung.kauefe.iter().enumerate() {
                referenzen.push((
                    wert.katalog.clone(),
                    format!("/ausruestung/kauefe/{ordinal}/katalog"),
                    AUSRUESTUNG_REGEL,
                ));
            }
            for (ordinal, wert) in ausruestung.besonderer_besitz.iter().enumerate() {
                if let BesondererBesitz::Gegenstand { katalog } = wert {
                    referenzen.push((
                        katalog.clone(),
                        format!("/ausruestung/besonderer_besitz/{ordinal}/katalog"),
                        AUSRUESTUNG_REGEL,
                    ));
                }
            }
        }
        for (referenz, pfad, regel) in referenzen {
            self.pruefe_einzelne_heldenreferenz(&referenz, paket, &pfad, regel);
        }
    }
}

fn pruefe_paket(paket: &Regelpaket) -> Result<(), Regelenginefehler> {
    let zaehler = &paket.manifest.eintragsanzahlen;
    let erwartet = [
        (
            "altersgrundgruppe",
            zaehler.altersgrundgruppe,
            paket.kataloge.altersgrundgruppe.len(),
        ),
        (
            "ausruestung",
            zaehler.ausruestung,
            paket.kataloge.ausruestung.len(),
        ),
        (
            "fertigkeit",
            zaehler.fertigkeit,
            paket.kataloge.fertigkeit.len(),
        ),
        ("rasse", zaehler.rasse, paket.kataloge.rasse.len()),
        (
            "rassenvariante",
            zaehler.rassenvariante,
            paket.kataloge.rassenvariante.len(),
        ),
        ("kultur", zaehler.kultur, paket.kataloge.kultur.len()),
        (
            "kulturvariante",
            zaehler.kulturvariante,
            paket.kataloge.kulturvariante.len(),
        ),
        ("liturgie", zaehler.liturgie, paket.kataloge.liturgie.len()),
        (
            "profession",
            zaehler.profession,
            paket.kataloge.profession.len(),
        ),
        (
            "professionsvariante",
            zaehler.professionsvariante,
            paket.kataloge.professionsvariante.len(),
        ),
        ("merkmal", zaehler.merkmal, paket.kataloge.merkmal.len()),
        (
            "repraesentation",
            zaehler.repraesentation,
            paket.kataloge.repraesentation.len(),
        ),
        ("ritual", zaehler.ritual, paket.kataloge.ritual.len()),
        (
            "sonderfertigkeit",
            zaehler.sonderfertigkeit,
            paket.kataloge.sonderfertigkeit.len(),
        ),
        (
            "tradition",
            zaehler.tradition,
            paket.kataloge.tradition.len(),
        ),
        ("weihe", zaehler.weihe, paket.kataloge.weihe.len()),
        ("zauber", zaehler.zauber, paket.kataloge.zauber.len()),
    ];
    for (name, manifest, tatsaechlich) in erwartet {
        if manifest as usize != tatsaechlich {
            return Err(Regelenginefehler::Paketinkonsistent {
                detail: format!(
                    "Manifestzähler {name} ist {manifest}, Katalog enthält {tatsaechlich}"
                ),
            });
        }
    }
    pruefe_katalogindex(
        &paket.kataloge.altersgrundgruppe,
        &paket.referenzindex.altersgrundgruppe,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "altersgrundgruppe",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.ausruestung,
        &paket.referenzindex.ausruestung,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "ausruestung",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.fertigkeit,
        &paket.referenzindex.fertigkeit,
        &paket.manifest.paket_version,
        |wert| (wert.anzeig_name(), wert.quelle()),
        "fertigkeit",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.rasse,
        &paket.referenzindex.rasse,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "rasse",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.rassenvariante,
        &paket.referenzindex.rassenvariante,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "rassenvariante",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.kultur,
        &paket.referenzindex.kultur,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "kultur",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.kulturvariante,
        &paket.referenzindex.kulturvariante,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "kulturvariante",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.liturgie,
        &paket.referenzindex.liturgie,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "liturgie",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.profession,
        &paket.referenzindex.profession,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "profession",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.professionsvariante,
        &paket.referenzindex.professionsvariante,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "professionsvariante",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.merkmal,
        &paket.referenzindex.merkmal,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "merkmal",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.repraesentation,
        &paket.referenzindex.repraesentation,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "repraesentation",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.ritual,
        &paket.referenzindex.ritual,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "ritual",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.sonderfertigkeit,
        &paket.referenzindex.sonderfertigkeit,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "sonderfertigkeit",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.tradition,
        &paket.referenzindex.tradition,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "tradition",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.weihe,
        &paket.referenzindex.weihe,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "weihe",
    )?;
    pruefe_katalogindex(
        &paket.kataloge.zauber,
        &paket.referenzindex.zauber,
        &paket.manifest.paket_version,
        |wert| (&wert.anzeig_name, &wert.quelle),
        "zauber",
    )?;
    Ok(())
}

fn pruefe_katalogindex<'a, T, F>(
    katalog: &'a BTreeMap<KatalogId, T>,
    index: &'a BTreeMap<KatalogId, Katalogindexeintrag>,
    version: &Regelpaketversion,
    metadaten: F,
    name: &str,
) -> Result<(), Regelenginefehler>
where
    F: Fn(&'a T) -> (&'a String, &'a Quellenreferenz),
{
    if katalog.keys().ne(index.keys()) {
        return Err(Regelenginefehler::Paketinkonsistent {
            detail: format!(
                "Katalog und Referenzindex für {name} besitzen verschiedene Identitäten"
            ),
        });
    }
    for (id, eintrag) in katalog {
        let (anzeige, quelle) = metadaten(eintrag);
        let index = &index[id];
        if &index.anzeig_name != anzeige
            || &index.quelle != quelle
            || index.katalogversion.as_str() != version.as_str()
        {
            return Err(Regelenginefehler::Paketinkonsistent {
                detail: format!("Indexmetadaten für {name}/{} weichen ab", id.as_str()),
            });
        }
    }
    Ok(())
}

fn indexeintrag<'a>(
    paket: &'a Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> Option<&'a Katalogindexeintrag> {
    match art {
        Katalogart::Altersgrundgruppe => paket.referenzindex.altersgrundgruppe.get(id),
        Katalogart::Ausruestung => paket.referenzindex.ausruestung.get(id),
        Katalogart::Fertigkeit => paket.referenzindex.fertigkeit.get(id),
        Katalogart::Rasse => paket.referenzindex.rasse.get(id),
        Katalogart::Rassenvariante => paket.referenzindex.rassenvariante.get(id),
        Katalogart::Kultur => paket.referenzindex.kultur.get(id),
        Katalogart::Kulturvariante => paket.referenzindex.kulturvariante.get(id),
        Katalogart::Liturgie => paket.referenzindex.liturgie.get(id),
        Katalogart::Profession => paket.referenzindex.profession.get(id),
        Katalogart::Professionsvariante => paket.referenzindex.professionsvariante.get(id),
        Katalogart::Merkmal => paket.referenzindex.merkmal.get(id),
        Katalogart::Repraesentation => paket.referenzindex.repraesentation.get(id),
        Katalogart::Ritual => paket.referenzindex.ritual.get(id),
        Katalogart::Tier => paket.referenzindex.tier.get(id),
        Katalogart::Tierausbildung => paket.referenzindex.tierausbildung.get(id),
        Katalogart::Tierfaehigkeit => paket.referenzindex.tierfaehigkeit.get(id),
        Katalogart::Vertrautenprofil => paket.referenzindex.vertrautenprofil.get(id),
        Katalogart::Tierregel => paket.referenzindex.tierregel.get(id),

        Katalogart::Sonderfertigkeit => paket.referenzindex.sonderfertigkeit.get(id),
        Katalogart::Tradition => paket.referenzindex.tradition.get(id),
        Katalogart::Weihe => paket.referenzindex.weihe.get(id),
        Katalogart::Zauber => paket.referenzindex.zauber.get(id),
        Katalogart::Professionsgruppe => None,
    }
}

fn neue_buchung(
    regel: &str,
    ursprung: &str,
    betrag: i32,
    kategorie: &str,
    quelle: &Quellenreferenz,
    zweckbindung: Option<ApZweckbindung>,
    ordinal: usize,
) -> Buchung {
    Buchung {
        id: BuchungsId::neu(format!("{regel}:{ursprung}:{ordinal:04}")).expect("nicht leer"),
        betrag,
        kategorie: kategorie.to_owned(),
        ursprung_id: UrsprungId::neu(ursprung).expect("nicht leer"),
        zahlungsart: Zahlungsart::Automatisch,
        quelle: quelle.clone(),
        zweckbindung,
    }
}

fn fuege_eigenschaftsmodifikation_hinzu(
    modifikationen: &mut BTreeMap<Eigenschaft, Vec<Wertbeitrag>>,
    eigenschaft: RegelEigenschaft,
    wert: i32,
    art: Wertbeitragsart,
    ursprung: &KatalogId,
    quelle: &Quellenreferenz,
) -> Result<(), Regelenginefehler> {
    modifikationen
        .entry(regel_eigenschaft(eigenschaft))
        .or_default()
        .push(Wertbeitrag {
            wert: Fachzahl::neu(f64::from(wert)).map_err(|error| {
                Regelenginefehler::Invariante {
                    detail: error.to_string(),
                }
            })?,
            art,
            ursprung_id: UrsprungId::neu(ursprung.as_str()).map_err(|error| {
                Regelenginefehler::Invariante {
                    detail: error.to_string(),
                }
            })?,
            quelle: quelle.clone(),
        });
    Ok(())
}

fn regel_eigenschaft(wert: RegelEigenschaft) -> Eigenschaft {
    match wert {
        RegelEigenschaft::Mu => Eigenschaft::Mut,
        RegelEigenschaft::Kl => Eigenschaft::Klugheit,
        RegelEigenschaft::In => Eigenschaft::Intuition,
        RegelEigenschaft::Ch => Eigenschaft::Charisma,
        RegelEigenschaft::Ff => Eigenschaft::Fingerfertigkeit,
        RegelEigenschaft::Ge => Eigenschaft::Gewandtheit,
        RegelEigenschaft::Ko => Eigenschaft::Konstitution,
        RegelEigenschaft::Kk => Eigenschaft::Koerperkraft,
    }
}
fn alle_eigenschaften() -> [Eigenschaft; 8] {
    [
        Eigenschaft::Mut,
        Eigenschaft::Klugheit,
        Eigenschaft::Intuition,
        Eigenschaft::Charisma,
        Eigenschaft::Fingerfertigkeit,
        Eigenschaft::Gewandtheit,
        Eigenschaft::Konstitution,
        Eigenschaft::Koerperkraft,
    ]
}
fn eigenschaft_code(wert: Eigenschaft) -> &'static str {
    match wert {
        Eigenschaft::Mut => "MU",
        Eigenschaft::Klugheit => "KL",
        Eigenschaft::Intuition => "IN",
        Eigenschaft::Charisma => "CH",
        Eigenschaft::Fingerfertigkeit => "FF",
        Eigenschaft::Gewandtheit => "GE",
        Eigenschaft::Konstitution => "KO",
        Eigenschaft::Koerperkraft => "KK",
    }
}
fn wert_als_i32(wert: f64) -> Result<i32, Regelenginefehler> {
    if wert.fract() == 0.0 && wert >= f64::from(i32::MIN) && wert <= f64::from(i32::MAX) {
        Ok(wert as i32)
    } else {
        Err(Regelenginefehler::Invariante {
            detail: format!("Ganzzahliges Paketziel erhielt {wert}"),
        })
    }
}
fn wertziel_schluessel(ziel: &Wertziel) -> String {
    format!(
        "{:?}:{:?}:{:?}",
        ziel.art,
        ziel.id.as_ref().map(KatalogId::as_str),
        ziel.eigenschaft
    )
}
fn referenz_sortierschluessel(referenz: &Katalogreferenz) -> String {
    heldenreferenz_id(referenz)
        .map_or_else(|| "~ausstehend".to_owned(), |id| id.as_str().to_owned())
}
fn heldenreferenz_id(referenz: &Katalogreferenz) -> Option<&KatalogId> {
    match referenz {
        Katalogreferenz::Aufgeloest { id, .. } => Some(id),
        Katalogreferenz::Ausstehend { .. } => None,
    }
}

fn regeldatenreferenz_id(referenz: &RegeldatenKatalogreferenz) -> Option<&KatalogId> {
    match referenz {
        RegeldatenKatalogreferenz::Aufgeloest { id, .. } => Some(id),
        RegeldatenKatalogreferenz::Ausstehend { .. } => None,
    }
}

fn paketursprung_ab_schema_24(paket: &Regelpaket, art: Katalogart, id: &KatalogId) -> bool {
    paket.manifest.schema_version.wert() >= 24
        && indexeintrag(paket, art, id)
            .and_then(|e| e.ursprungs_schema_version)
            .is_some_and(|v| v.wert() >= 24)
}

fn heldenreferenz_aus_index(
    paket: &Regelpaket,
    katalogart: Katalogart,
    id: &KatalogId,
) -> Option<Katalogreferenz> {
    let index = indexeintrag(paket, katalogart, id)?;
    Some(Katalogreferenz::Aufgeloest {
        katalogart,
        id: id.clone(),
        anzeig_name: index.anzeig_name.clone(),
        katalogversion: index.katalogversion.clone(),
        quelle: index.quelle.clone(),
    })
}

fn ausgewaehlte_ids(held: &Heldenentwurf) -> std::collections::BTreeSet<(Katalogart, KatalogId)> {
    let mut ids = std::collections::BTreeSet::new();
    let mut aufnehmen = |referenz: &Katalogreferenz| {
        if let Katalogreferenz::Aufgeloest { katalogart, id, .. } = referenz {
            ids.insert((*katalogart, id.clone()));
        }
    };
    if let Some(auswahlen) = &held.auswahlen {
        if let Some(wert) = &auswahlen.rasse {
            aufnehmen(wert);
        }
        for wert in &auswahlen.rassenvarianten {
            aufnehmen(wert);
        }
        if let Some(wert) = &auswahlen.kultur {
            aufnehmen(wert);
        }
        for wert in &auswahlen.kulturvarianten {
            aufnehmen(wert);
        }
        if let Some(wert) = &auswahlen.profession {
            aufnehmen(wert);
        }
        for wert in &auswahlen.professionsvarianten {
            aufnehmen(wert);
        }
    }
    for wert in held.vorteile.iter().chain(held.nachteile.iter()).flatten() {
        aufnehmen(&wert.katalog);
    }
    for wert in &held.sonderfertigkeiten {
        aufnehmen(&wert.katalog);
    }
    ids
}

/// Aus den aktuellen Paket- und Merkmalswahlen abgeleiteter Status.
pub fn magiestatus(paket: &Regelpaket, held: &Heldenentwurf) -> Option<Magiestatus> {
    let mut stati = Vec::new();
    let gebunden = magiermerkmale_aktiv(paket);
    let mut merkmale = held
        .vorteile
        .iter()
        .flatten()
        .chain(held.nachteile.iter().flatten())
        .filter(|m| !gebunden || magiermerkmale::status_belegt(paket, m))
        .filter_map(|m| heldenreferenz_id(&m.katalog))
        .cloned()
        .collect::<Vec<_>>();
    if let Some(a) = &held.auswahlen {
        if let Some(rasse) = a
            .rasse
            .as_ref()
            .and_then(heldenreferenz_id)
            .and_then(|id| paket.kataloge.rasse.get(id))
        {
            if let Some(aktiv) = pakete::rassenmerkmale(paket, rasse, a) {
                merkmale.extend(
                    aktiv
                        .into_iter()
                        .flatten()
                        .filter_map(regeldatenreferenz_id)
                        .cloned(),
                );
            } else {
                merkmale.extend(
                    rasse
                        .automatische_vorteile
                        .iter()
                        .chain(&rasse.automatische_nachteile)
                        .filter_map(regeldatenreferenz_id)
                        .cloned(),
                );
            }
        }
        if let Some(kultur) = a
            .kultur
            .as_ref()
            .and_then(heldenreferenz_id)
            .and_then(|id| paket.kataloge.kultur.get(id))
        {
            merkmale.extend(
                kultur
                    .automatische_merkmale
                    .iter()
                    .filter_map(regeldatenreferenz_id)
                    .cloned(),
            );
        }
        for p in a
            .profession
            .iter()
            .chain(&a.professionsvarianten)
            .filter_map(heldenreferenz_id)
            .filter_map(|id| {
                paket
                    .kataloge
                    .profession
                    .get(id)
                    .or_else(|| paket.kataloge.professionsvariante.get(id))
            })
        {
            stati.extend(p.magiepaket.as_ref().and_then(|m| m.magiestatus));
        }
    }
    for m in merkmale
        .iter()
        .filter_map(|id| paket.kataloge.merkmal.get(id))
    {
        if viertelzauberer_modifikation(m, paket).is_some() {
            stati.push(Magiestatus::Viertelzauberer);
        }
        for w in &m.wirkungen {
            if let Merkmalswirkung::MagiestatusSetzen { status } = w {
                stati.push(*status);
            }
        }
    }
    stati.into_iter().max_by_key(|s| match s {
        Magiestatus::Vollzauberer => 3,
        Magiestatus::Halbzauberer => 2,
        Magiestatus::Viertelzauberer => 1,
    })
}

fn vollstaendige_gp_eingaben(held: &Heldenentwurf) -> bool {
    held.geschlecht.is_some()
        && held.aussehen.is_some()
        && held.auswahlen.is_some()
        && held.eigenschaften.is_some()
        && held.sozialstatus.is_some()
        && held.vorteile.is_some()
        && held.nachteile.is_some()
}

fn vollstaendige_eingaben(held: &Heldenentwurf) -> bool {
    vollstaendige_gp_eingaben(held)
        && held
            .konzept
            .as_ref()
            .is_some_and(|wert| !wert.rolle.trim().is_empty())
        && held.auswahlen.as_ref().is_some_and(|wert| {
            wert.rasse.is_some() && wert.kultur.is_some() && wert.profession.is_some()
        })
        && held.eigenschaften.as_ref().is_some_and(|werte| {
            alle_eigenschaften()
                .into_iter()
                .all(|eigenschaft| werte.contains_key(&eigenschaft))
        })
        && held.ap_konto.is_some()
        && held.talente.is_some()
        && held.alter.is_some()
        && held.abgeleitete_werte.is_some()
        && held.kampfwerte.is_some()
        && held.ausruestung.is_some()
        && held
            .biografie
            .as_ref()
            .is_some_and(|wert| !wert.name.trim().is_empty())
}

fn merkmalsmarker(
    marker: &Merkmalsdefinitionsmarker,
) -> std::collections::BTreeSet<Merkmalsmarker> {
    let mut ergebnis = std::collections::BTreeSet::new();
    if marker.magisch {
        ergebnis.insert(Merkmalsmarker::M);
    }
    if marker.schlechte_eigenschaft {
        ergebnis.insert(Merkmalsmarker::Se);
    }
    if marker.gabe {
        ergebnis.insert(Merkmalsmarker::Gabe);
    }
    ergebnis
}
fn verbreitung(wert: &Regelverbreitung) -> Option<Verbreitung> {
    match wert {
        Regelverbreitung::Fest { wert } => Some(Verbreitung::Fest(i32::from(*wert))),
        Regelverbreitung::Bereich { minimum, maximum } => Some(Verbreitung::Bereich(
            Bereichsbeleg::neu(format!("{minimum}-{maximum}")).expect("nicht leer"),
        )),
        Regelverbreitung::Variantenabhaengig => Some(Verbreitung::Variantenabhaengig),
        Regelverbreitung::Speziell { .. } => None,
    }
}
fn echt_runden(wert: f64) -> f64 {
    (wert + 0.5).floor()
}

fn ap_kategorie(kategorie: &str) -> Option<ApAusgabenkategorie> {
    match kategorie {
        "fertigkeit" | "talent" => Some(ApAusgabenkategorie::Talent),
        "zauber" => Some(ApAusgabenkategorie::Zauber),
        "gabe" => Some(ApAusgabenkategorie::Gabe),
        "uebernatuerliche-begabung" => Some(ApAusgabenkategorie::UebernatuerlicheBegabung),
        "liturgiekenntnis" => Some(ApAusgabenkategorie::Liturgiekenntnis),
        "ritualkenntnis" => Some(ApAusgabenkategorie::Ritualkenntnis),
        "sonderfertigkeit" => Some(ApAusgabenkategorie::Sonderfertigkeit),
        _ => None,
    }
}

struct Lernregeln<'a> {
    verlauf: Option<&'a verwandtschaft::Lernverlauf>,
    sprachwert_pruefen: bool,
    maximum: Option<i32>,
    gedaechtnis: gedaechtnis::Rabatt,
}

fn berechne_steigerungen(
    id: &KatalogId,
    zustand: &mut Fertigkeitszustand,
    regeln: Lernregeln<'_>,
    buchungen: &mut Vec<Buchung>,
    quelle: &Quellenreferenz,
    ordinal: &mut usize,
    ergebnisse: &mut Vec<Pruefergebnis>,
) {
    let mut endwert = zustand.startwert_aus_paketen.unwrap_or(0);
    for (index, steigerung) in zustand.steigerungen.iter_mut().enumerate() {
        // Nach einem Rollen- oder KL-Wechsel darf eine alte AP-Eingabe
        // weder den neuen Startwert senken noch eine Stufe überspringen.
        if regeln.sprachwert_pruefen
            && match steigerung.grund {
                Steigerungsgrund::Wertsteigerung => {
                    !zustand.aktiviert
                        || steigerung.auf <= endwert
                        || steigerung.von.is_some_and(|von| von != endwert)
                }
                Steigerungsgrund::Aktivierung | Steigerungsgrund::Negativausgleich => endwert > 0,
            }
        {
            ergebnisse.push(Pruefergebnis {
                regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                code: Pruefcode::neu("SPRACHE_STEIGERUNG_VERALTET").unwrap(),
                schweregrad: Pruefschweregrad::Fehler,
                pfad: Pruefpfad::neu(format!("/talente/{}/steigerungen/{index}", id.as_str())).unwrap(),
                meldung: format!("Die gespeicherte Steigerung passt nicht zum Sprachwert {endwert}. Prüfe die Steigerung nach der Paketwahl."),
                quelle: quelle.clone(),
            });
            break;
        }
        if zustand.art == Fertigkeitsart::Gabe
            && (!zustand.aktiviert || steigerung.grund == Steigerungsgrund::Aktivierung)
        {
            ergebnisse.push(Pruefergebnis {
                regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                code: Pruefcode::neu(if zustand.aktiviert {
                    "GABE_NICHT_AKTIVIERBAR"
                } else {
                    "GABE_VORTEIL_FEHLT"
                })
                .unwrap(),
                schweregrad: Pruefschweregrad::Fehler,
                pfad: Pruefpfad::neu(format!("/talente/{}/{index}", id.as_str())).unwrap(),
                meldung: "Eine Gabe kann nur durch den zugehörigen Vorteil aktiviert werden."
                    .to_owned(),
                quelle: quelle.clone(),
            });
            continue;
        }
        let kosten = match steigerung.grund {
            Steigerungsgrund::Aktivierung | Steigerungsgrund::Negativausgleich => {
                Some(gedaechtnis::kosten(
                    aktivierungskosten(regeln.verlauf.map_or(zustand.steigerungsspalte, |v| {
                        v.spalte(1, zustand.steigerungsspalte)
                    })),
                    regeln.gedaechtnis,
                ))
            }
            Steigerungsgrund::Wertsteigerung => {
                let von = steigerung.von.unwrap_or(endwert);
                ((von + 1)..=steigerung.auf).try_fold(0, |summe, ziel| {
                    let spalte = zustand.steigerungsspalte;
                    steigerungskosten(
                        ziel,
                        regeln.verlauf.map_or(spalte, |g| g.spalte(ziel, spalte)),
                    )
                    .map(|kosten| summe + gedaechtnis::kosten(kosten, regeln.gedaechtnis))
                })
            }
        };
        if let Some(kosten) = kosten {
            steigerung.ap_kosten = kosten;
            endwert = steigerung.auf;
            buchungen.push(neue_buchung(
                TALENT_REGEL,
                id.as_str(),
                -kosten,
                "fertigkeit",
                quelle,
                None,
                *ordinal,
            ));
            *ordinal += 1;
        } else {
            ergebnisse.push(Pruefergebnis {
                regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
                code: Pruefcode::neu("FERTIGKEITSWERT_UEBER_MAXIMUM").unwrap(),
                schweregrad: Pruefschweregrad::Fehler,
                pfad: Pruefpfad::neu(format!("/talente/{}/{index}", id.as_str())).unwrap(),
                meldung: "Die Talentkostentabelle endet bei Zielwert 20.".to_owned(),
                quelle: quelle.clone(),
            });
        }
    }
    let maximum = regeln
        .maximum
        .unwrap_or(if zustand.begabung { 18 } else { 16 });
    if endwert > maximum {
        let katalog = if matches!(
            zustand.katalog,
            Katalogreferenz::Aufgeloest {
                katalogart: Katalogart::Zauber,
                ..
            }
        ) && regeln.maximum.is_some()
        {
            "zauber"
        } else {
            "talente"
        };
        ergebnisse.push(Pruefergebnis {
            regel_id: RegelId::neu(TALENT_REGEL).unwrap(),
            code: Pruefcode::neu("FERTIGKEITSWERT_UEBER_MAXIMUM").unwrap(),
            schweregrad: Pruefschweregrad::Fehler,
            pfad: Pruefpfad::neu(format!("/{katalog}/{}/endwert", id.as_str())).unwrap(),
            meldung: format!("Der Fertigkeitswert {endwert} überschreitet das Maximum {maximum}."),
            quelle: quelle.clone(),
        });
    }
    zustand.endwert = endwert;
}

fn vergleiche_zahl(ist: f64, soll: f64, operator: VoraussetzungOperator) -> bool {
    match operator {
        VoraussetzungOperator::Gleich => ist == soll,
        VoraussetzungOperator::Mindestens => ist >= soll,
        VoraussetzungOperator::Hoechstens => ist <= soll,
        VoraussetzungOperator::Enthalten => ist == soll,
        VoraussetzungOperator::NichtEnthalten => ist != soll,
    }
}

fn quelle_fuer(regel: &str) -> Quellenreferenz {
    let (buch, pdf) = match regel {
        RASSE_REGEL => (7, 8),
        KULTUR_REGEL => (9, 10),
        PROFESSION_REGEL => (10, 11),
        EIGENSCHAFTEN_REGEL | SO_REGEL => (12, 13),
        MERKMAL_REGEL | NACHTEILE_REGEL => (13, 14),
        SF_REGEL => (15, 16),
        AP_REGEL | TALENT_REGEL => (18, 19),
        ALTER_REGEL => (19, 20),
        KAMPF_REGEL | AUSRUESTUNG_REGEL => (21, 22),
        _ => (23, 24),
    };
    Quellenreferenz {
        quelle_id: QuellenId::neu("WdH3").expect("statische Quelle"),
        buchseiten: vec![Seitenbereich::neu(buch, buch).expect("gültig")],
        pdf_seiten: vec![Seitenbereich::neu(pdf, pdf).expect("gültig")],
        hinweis: Some(format!("Engine-Registry: {regel}")),
    }
}

#[cfg(test)]
mod tests;
