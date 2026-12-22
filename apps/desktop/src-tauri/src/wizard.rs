use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub(crate) mod paketwechsel;

use heldenprogramm_contracts::{
    HeldendateiaktionDto, HeldendateiaktionsfehlerDto, Heldendateiaktionsfehlercode,
    HeldendateisitzungDto, WizardAenderungDto, WizardAenderungsantwortDto,
    WizardAenderungsfehlerDto, WizardAenderungsfehlercode, WizardInitialisierungDto,
    WizardInitialisierungsfehlerDto, WizardInitialisierungsfehlercode, WizardSnapshotDto,
    WizardVorschauAntwortDto,
};
use heldenprogramm_domain::{Heldenentwurf, Regelprofil, RegelprofilId};
use heldenprogramm_hero_file::{Heldendatei, Heldendateifehler, Migrationsschritt};
use heldenprogramm_hero_storage::{
    lade_heldendatei_von_pfad, lade_sicherung_von_pfad, sicherungspfad,
    speichere_heldendatei_atomar, Dateifingerabdruck, GeleseneHeldendatei, Heldenspeicherfehler,
};
use heldenprogramm_rule_data::{pruefe_regelpaket_bytes, Regelpaket, Regelpaketprueffehler};
use heldenprogramm_rule_engine::{werte_heldenentwurf_aus, Regelenginefehler};
use heldenprogramm_wizard::{
    projiziere_wizard, pruefe_unterstuetzungsprofil, wende_wizardaenderung_an,
};
#[cfg(feature = "private-release")]
use tauri::{path::BaseDirectory, Manager};

const RULEPACK_ENV: &str = "HELDENPROGRAMM_RULEPACK";
#[cfg(feature = "private-release")]
const PRIVATE_RULEPACK_RESOURCE: &str = "regeldaten/dsa-4.1-wdh3-0.2.0-alpha.112.rulepack.json";
const MAX_RULEPACK_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dateiquelle {
    Hauptdatei,
    Sicherung,
}

pub struct WizardSitzung {
    zustand: Mutex<Option<Sitzungszustand>>,
}

#[derive(Clone)]
struct Dateibindung {
    pfad: PathBuf,
    fingerabdruck: Dateifingerabdruck,
}

#[derive(Clone)]
struct Sitzungszustand {
    revision: u64,
    paket: Arc<Regelpaket>,
    paketverzeichnis: Option<PathBuf>,
    snapshot: WizardSnapshotDto,
    bindung: Option<Dateibindung>,
    ungespeichert: bool,
    aus_sicherung: bool,
    migrationen: Vec<Migrationsschritt>,
}

impl Default for WizardSitzung {
    fn default() -> Self {
        Self {
            zustand: Mutex::new(None),
        }
    }
}

fn naechste_revision() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl WizardSitzung {
    pub(crate) fn mcp_lesen(&self) -> WizardAenderungsantwortDto {
        let guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        match guard.as_ref() {
            Some(zustand) => WizardAenderungsantwortDto::Bereit {
                snapshot: Box::new(snapshot_mit_revision(zustand)),
                datei: dateisitzung(zustand),
            },
            None => WizardAenderungsantwortDto::Fehler {
                fehler: WizardAenderungsfehlerDto {
                    code: WizardAenderungsfehlercode::SitzungNichtBereit,
                    meldung: "Der Wizard ist noch nicht initialisiert.".into(),
                    feldpfad: None,
                },
            },
        }
    }

    pub(crate) fn mcp_aendern(
        &self,
        aenderung: WizardAenderungDto,
        basisrevision: &str,
        vorschau: bool,
    ) -> WizardAenderungsantwortDto {
        self.aendern(aenderung, Some(basisrevision), vorschau)
    }

    pub(crate) fn druckeingabe(
        &self,
    ) -> Result<(String, Heldendatei, Arc<Regelpaket>), heldenprogramm_contracts::AusgabefehlerDto>
    {
        let guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let s = guard
            .as_ref()
            .ok_or(heldenprogramm_contracts::AusgabefehlerDto::SitzungNichtBereit)?;
        let datei = Heldendatei::neu(s.snapshot.heldenentwurf.clone(), &s.paket.manifest)
            .map_err(|_| heldenprogramm_contracts::AusgabefehlerDto::SitzungNichtBereit)?;
        Ok((s.revision.to_string(), datei, s.paket.clone()))
    }
    pub(crate) fn druckrevision(&self) -> Option<String> {
        self.zustand
            .lock()
            .expect("Wizard-Sitzung vergiftet")
            .as_ref()
            .map(|s| s.revision.to_string())
    }

    fn initialisiere(&self, pfad: Option<PathBuf>) -> WizardInitialisierungDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        if let Some(zustand) = guard.as_ref() {
            return WizardInitialisierungDto::Bereit {
                snapshot: Box::new(snapshot_mit_revision(zustand)),
                datei: dateisitzung(zustand),
            };
        }

        match lade_paket(pfad.as_deref()).and_then(neuer_zustand) {
            Ok(mut zustand) => {
                zustand.paketverzeichnis = pfad
                    .as_deref()
                    .and_then(Path::parent)
                    .map(Path::to_path_buf);
                let snapshot = snapshot_mit_revision(&zustand);
                let datei = dateisitzung(&zustand);
                *guard = Some(zustand);
                WizardInitialisierungDto::Bereit {
                    snapshot: Box::new(snapshot),
                    datei,
                }
            }
            Err(fehler) => WizardInitialisierungDto::Fehler { fehler },
        }
    }

    fn neuer_held(&self) -> HeldendateiaktionDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let Some(alt) = guard.as_ref() else {
            return aktionsfehler(
                Heldendateiaktionsfehlercode::SitzungNichtBereit,
                "Der Wizard ist noch nicht initialisiert.",
                None,
            );
        };
        match neuer_zustand(alt.paket.clone()) {
            Ok(mut neu) => {
                neu.paketverzeichnis = alt.paketverzeichnis.clone();
                let antwort = bereit(&neu);
                *guard = Some(neu);
                antwort
            }
            Err(error) => aktionsfehler(
                Heldendateiaktionsfehlercode::Enginefehler,
                error.meldung,
                error.pfaddetail,
            ),
        }
    }

    fn oeffnen(
        &self,
        legacy: &crate::legacy::LegacySitzung,
        pfad: PathBuf,
        quelle: Dateiquelle,
    ) -> HeldendateiaktionDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let gelesen = match quelle {
            Dateiquelle::Hauptdatei => lade_heldendatei_von_pfad(&pfad),
            Dateiquelle::Sicherung => lade_sicherung_von_pfad(&pfad),
        };
        let gelesen = match gelesen {
            Ok(datei) => datei,
            Err(error) if quelle == Dateiquelle::Sicherung => {
                return HeldendateiaktionDto::Fehler {
                    fehler: speicherfehler(&error, Some(&sicherungspfad(&pfad))),
                };
            }
            Err(error) => {
                let fehler = speicherfehler(&error, Some(&pfad));
                // Ein Angebot darf keine der beiden laufenden Sitzungen ersetzen.
                let verfuegbar = lade_sicherung_von_pfad(&pfad).is_ok_and(|sicherung| {
                    sicherung.geladen.dokument.hld_altbestand().is_some()
                        || guard.as_ref().is_some_and(|alt| {
                            zustand_aus_gebundener_datei(alt, sicherung, None, true).is_ok()
                        })
                });
                return if verfuegbar {
                    HeldendateiaktionDto::WiederherstellungVerfuegbar {
                        fehler,
                        sicherungsname: dateiname(&sicherungspfad(&pfad)),
                    }
                } else {
                    HeldendateiaktionDto::Fehler { fehler }
                };
            }
        };
        let bindung = (quelle == Dateiquelle::Hauptdatei).then_some(pfad);
        if let heldenprogramm_hero_file::Heldendateiinhalt::HldAltbestand { altbestand } =
            gelesen.geladen.dokument.inhalt
        {
            return legacy.uebernehmen(
                *altbestand,
                bindung.map(|p| (p, gelesen.fingerabdruck)),
                gelesen.geladen.migrationen,
            );
        }
        let Some(alt) = guard.as_ref() else {
            return aktionsfehler(
                Heldendateiaktionsfehlercode::SitzungNichtBereit,
                "Der Wizard ist noch nicht initialisiert.",
                None,
            );
        };
        match zustand_aus_gebundener_datei(alt, gelesen, bindung, quelle == Dateiquelle::Sicherung)
        {
            Ok(neu) => {
                let antwort = bereit(&neu);
                *guard = Some(neu);
                legacy.leeren();
                antwort
            }
            Err(fehler) => HeldendateiaktionDto::Fehler { fehler },
        }
    }

    fn speichern(&self, neuer_pfad: Option<PathBuf>) -> HeldendateiaktionDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let Some(alt) = guard.as_mut() else {
            return aktionsfehler(
                Heldendateiaktionsfehlercode::SitzungNichtBereit,
                "Der Wizard ist noch nicht initialisiert.",
                None,
            );
        };
        let (pfad, erwartet) = if let Some(pfad) = neuer_pfad {
            (pfad, None)
        } else if let Some(bindung) = &alt.bindung {
            (bindung.pfad.clone(), Some(&bindung.fingerabdruck))
        } else {
            return aktionsfehler(
                Heldendateiaktionsfehlercode::SpeicherpfadFehlt,
                "Der Entwurf besitzt noch keinen Speicherpfad.",
                None,
            );
        };
        let dokument =
            match Heldendatei::neu(alt.snapshot.heldenentwurf.clone(), &alt.paket.manifest) {
                Ok(dokument) => dokument,
                Err(error) => {
                    return heldendateifehler(error, Some(&pfad));
                }
            };
        match speichere_heldendatei_atomar(&pfad, &dokument, erwartet) {
            Ok(ergebnis) => {
                alt.bindung = Some(Dateibindung {
                    pfad,
                    fingerabdruck: ergebnis.fingerabdruck,
                });
                alt.ungespeichert = false;
                alt.aus_sicherung = false;
                alt.migrationen.clear();
                bereit(alt)
            }
            Err(error) => HeldendateiaktionDto::Fehler {
                fehler: speicherfehler(&error, Some(&pfad)),
            },
        }
    }

    #[cfg(test)]
    fn aktualisieren(&self, aenderung: WizardAenderungDto) -> WizardAenderungsantwortDto {
        self.aendern(aenderung, None, false)
    }

    fn aendern(
        &self,
        aenderung: WizardAenderungDto,
        basisrevision: Option<&str>,
        vorschau: bool,
    ) -> WizardAenderungsantwortDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let Some(alt) = guard.as_mut() else {
            return WizardAenderungsantwortDto::Fehler {
                fehler: WizardAenderungsfehlerDto {
                    code: WizardAenderungsfehlercode::SitzungNichtBereit,
                    meldung: "Der Wizard ist noch nicht initialisiert.".to_owned(),
                    feldpfad: None,
                },
            };
        };
        let paketauswahl = match &aenderung {
            WizardAenderungDto::Paketauswahl { auswahl }
            | WizardAenderungDto::Professionszeit { auswahl, .. } => {
                Some((auswahl.bereich, auswahl.eintrag.clone()))
            }
            _ => None,
        };
        if basisrevision.is_some_and(|revision| revision != alt.revision.to_string())
            || (basisrevision.is_none()
                && (paketauswahl.is_some()
                    || matches!(
                        aenderung,
                        WizardAenderungDto::TiergestaltenSteigern { .. }
                            | WizardAenderungDto::LehrzauberSteigern { .. }
                            | WizardAenderungDto::SpezialisierungSteigern { .. }
                    )))
        {
            return WizardAenderungsantwortDto::Fehler {
                fehler: WizardAenderungsfehlerDto {
                    code: WizardAenderungsfehlercode::VeralteteRevision,
                    meldung:
                        "Der Entwurf hat sich inzwischen geändert. Bitte die Auswahl erneut öffnen."
                            .into(),
                    feldpfad: None,
                },
            };
        }
        match wende_wizardaenderung_an(&alt.snapshot.heldenentwurf, &alt.paket, aenderung) {
            Ok(ergebnis) => {
                let mut snapshot = projiziere_wizard(
                    &ergebnis.heldenentwurf,
                    &alt.paket,
                    ergebnis.verworfene_folgeentscheidungen,
                );
                if !vorschau {
                    if let Some((bereich, Some(key))) = &paketauswahl {
                        if let Some(heldenprogramm_contracts::WizardFormularDto::Paketauswahl {
                            formular,
                        }) = snapshot
                            .schritte
                            .iter()
                            .find(|s| s.schritt == bereich.schritt())
                            .map(|s| &s.formular)
                        {
                            if let Some(option) = formular.optionen.iter().chain(&formular.varianten).find(|o| {
                                (o.schluessel == *key || formular.aktuelle_auswahl.varianten.contains(&o.schluessel))
                                    && o.status
                                        == heldenprogramm_contracts::WizardAuswahlstatus::Gesperrt
                            }) {
                                return WizardAenderungsantwortDto::Fehler {
                                    fehler: WizardAenderungsfehlerDto {
                                        code: WizardAenderungsfehlercode::AuswahlGesperrt,
                                        meldung: option.gruende.join(" "),
                                        feldpfad: Some("/auswahlen".into()),
                                    },
                                };
                            }
                        }
                    }
                }
                if !vorschau && ergebnis.geaendert {
                    alt.revision = naechste_revision();
                    alt.ungespeichert = true;
                }
                if !vorschau {
                    alt.snapshot = snapshot.clone();
                }
                snapshot.sitzungsrevision = Some(alt.revision.to_string());
                WizardAenderungsantwortDto::Bereit {
                    snapshot: Box::new(snapshot),
                    datei: dateisitzung(alt),
                }
            }
            Err(error) => WizardAenderungsantwortDto::Fehler {
                fehler: WizardAenderungsfehlerDto {
                    code: error.code,
                    meldung: error.meldung,
                    feldpfad: error.feldpfad,
                },
            },
        }
    }
}

#[tauri::command]
pub fn initialisiere_wizard(
    app: tauri::AppHandle,
    sitzung: tauri::State<'_, WizardSitzung>,
) -> WizardInitialisierungDto {
    let umgebungsvariable = env::var_os(RULEPACK_ENV).map(PathBuf::from);
    let eingebettete_ressource = private_rulepack_resource(&app);
    let pfad = waehle_regelpaketpfad(umgebungsvariable, eingebettete_ressource);
    match sitzung.initialisiere(pfad) {
        WizardInitialisierungDto::Fehler { fehler } => WizardInitialisierungDto::Eingeschraenkt {
            grund: fehler.meldung,
            datei: HeldendateisitzungDto {
                dateiname: None,
                gebunden: false,
                ungespeichert: false,
                aus_sicherung: false,
                migrationen: Vec::new(),
            },
        },
        antwort => antwort,
    }
}

fn waehle_regelpaketpfad(
    umgebungsvariable: Option<PathBuf>,
    eingebettete_ressource: Option<PathBuf>,
) -> Option<PathBuf> {
    umgebungsvariable.or(eingebettete_ressource)
}

#[cfg(feature = "private-release")]
fn private_rulepack_resource(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .resolve(PRIVATE_RULEPACK_RESOURCE, BaseDirectory::Resource)
        .ok()
}

#[cfg(not(feature = "private-release"))]
fn private_rulepack_resource(_app: &tauri::AppHandle) -> Option<PathBuf> {
    None
}

#[tauri::command]
pub fn erstelle_neuen_heldenentwurf(
    app: tauri::AppHandle,
    sitzung: tauri::State<'_, WizardSitzung>,
    legacy: tauri::State<'_, crate::legacy::LegacySitzung>,
) -> HeldendateiaktionDto {
    crate::mcp::trenne_mcp(&app);
    let antwort = sitzung.neuer_held();
    if matches!(antwort, HeldendateiaktionDto::Bereit { .. }) {
        legacy.leeren();
    }
    antwort
}

#[tauri::command(async)]
pub fn oeffne_heldendatei(
    app: tauri::AppHandle,
    sitzung: tauri::State<'_, WizardSitzung>,
    legacy: tauri::State<'_, crate::legacy::LegacySitzung>,
    pfad: String,
) -> HeldendateiaktionDto {
    crate::mcp::trenne_mcp(&app);
    sitzung.oeffnen(&legacy, PathBuf::from(pfad), Dateiquelle::Hauptdatei)
}

#[tauri::command(async)]
pub fn oeffne_heldendatei_sicherung(
    app: tauri::AppHandle,
    sitzung: tauri::State<'_, WizardSitzung>,
    legacy: tauri::State<'_, crate::legacy::LegacySitzung>,
    ursprungspfad: String,
) -> HeldendateiaktionDto {
    crate::mcp::trenne_mcp(&app);
    sitzung.oeffnen(
        &legacy,
        PathBuf::from(ursprungspfad),
        Dateiquelle::Sicherung,
    )
}

#[tauri::command]
pub fn speichere_heldendatei(
    sitzung: tauri::State<'_, WizardSitzung>,
    legacy: tauri::State<'_, crate::legacy::LegacySitzung>,
) -> HeldendateiaktionDto {
    if let Some(antwort) = legacy.speichern(None) {
        return antwort;
    }
    sitzung.speichern(None)
}

#[tauri::command]
pub fn speichere_heldendatei_unter(
    sitzung: tauri::State<'_, WizardSitzung>,
    legacy: tauri::State<'_, crate::legacy::LegacySitzung>,
    pfad: String,
) -> HeldendateiaktionDto {
    let pfad = PathBuf::from(pfad);
    if let Some(antwort) = legacy.speichern(Some(pfad.clone())) {
        return antwort;
    }
    sitzung.speichern(Some(pfad))
}

#[tauri::command]
pub fn aktualisiere_wizard(
    sitzung: tauri::State<'_, WizardSitzung>,
    aenderung: WizardAenderungDto,
    basisrevision: Option<String>,
) -> WizardAenderungsantwortDto {
    sitzung.aendern(aenderung, basisrevision.as_deref(), false)
}

#[tauri::command]
pub fn vorschau_wizard(
    sitzung: tauri::State<'_, WizardSitzung>,
    aenderung: WizardAenderungDto,
    basisrevision: String,
) -> WizardVorschauAntwortDto {
    match sitzung.aendern(aenderung, Some(&basisrevision), true) {
        WizardAenderungsantwortDto::Bereit { snapshot, .. } => WizardVorschauAntwortDto::Bereit {
            basisrevision,
            snapshot,
        },
        WizardAenderungsantwortDto::Fehler { fehler } => {
            WizardVorschauAntwortDto::Fehler { fehler }
        }
    }
}

fn snapshot_mit_revision(zustand: &Sitzungszustand) -> WizardSnapshotDto {
    let mut snapshot = zustand.snapshot.clone();
    snapshot.sitzungsrevision = Some(zustand.revision.to_string());
    snapshot
}

fn lade_paket(pfad: Option<&Path>) -> Result<Arc<Regelpaket>, WizardInitialisierungsfehlerDto> {
    let pfad = pfad.ok_or_else(|| fehler(
        WizardInitialisierungsfehlercode::UmgebungsvariableFehlt,
        "Der Regelpaketpfad ist noch nicht eingerichtet. Setze HELDENPROGRAMM_RULEPACK oder starte die Anwendung über die Start-BAT.",
        None,
    ))?;
    let detail = Some(pfad.display().to_string());
    if !pfad.is_absolute() {
        return Err(fehler(
            WizardInitialisierungsfehlercode::PfadUngueltig,
            "HELDENPROGRAMM_RULEPACK muss einen absoluten Dateipfad enthalten.",
            detail,
        ));
    }

    let metadata = fs::metadata(pfad).map_err(|error| {
        let code = if error.kind() == std::io::ErrorKind::NotFound {
            WizardInitialisierungsfehlercode::DateiFehlt
        } else {
            WizardInitialisierungsfehlercode::DateiNichtLesbar
        };
        fehler(
            code,
            "Das konfigurierte Regelpaket konnte nicht gelesen werden.",
            detail.clone(),
        )
    })?;
    if !metadata.is_file() {
        return Err(fehler(
            WizardInitialisierungsfehlercode::PfadUngueltig,
            "Der konfigurierte Regelpaketpfad verweist nicht auf eine Datei.",
            detail,
        ));
    }
    if metadata.len() > MAX_RULEPACK_BYTES {
        return Err(fehler(
            WizardInitialisierungsfehlercode::DateiZuGross,
            "Das Regelpaket überschreitet die zulässige Größe von 64 MiB.",
            detail,
        ));
    }

    let bytes = fs::read(pfad).map_err(|_| {
        fehler(
            WizardInitialisierungsfehlercode::DateiNichtLesbar,
            "Das konfigurierte Regelpaket konnte nicht gelesen werden.",
            detail.clone(),
        )
    })?;
    if bytes.len() as u64 > MAX_RULEPACK_BYTES {
        return Err(fehler(
            WizardInitialisierungsfehlercode::DateiZuGross,
            "Das Regelpaket überschreitet die zulässige Größe von 64 MiB.",
            detail,
        ));
    }

    pruefe_regelpaket_bytes(&bytes)
        .map(Arc::new)
        .map_err(|error| paketfehler(error, detail))
}

#[cfg(test)]
fn lade_snapshot(
    pfad: Option<&Path>,
) -> Result<WizardSnapshotDto, WizardInitialisierungsfehlerDto> {
    lade_paket(pfad)
        .and_then(neuer_zustand)
        .map(|zustand| zustand.snapshot)
}

fn neuer_zustand(
    paket: Arc<Regelpaket>,
) -> Result<Sitzungszustand, WizardInitialisierungsfehlerDto> {
    pruefe_unterstuetzungsprofil(&paket).map_err(|error| {
        fehler(
            WizardInitialisierungsfehlercode::ReferenzpfadNichtVerfuegbar,
            error.meldung,
            error.feldpfad,
        )
    })?;
    let regelprofil = Regelprofil {
        id: RegelprofilId::neu("standard").expect("statische Regelprofil-ID ist gültig"),
        standardregeln_aktiv: true,
        optionale_regeln: Default::default(),
        spielleiterentscheidungen: Default::default(),
    };
    let entwurf = Heldenentwurf::neu(paket.manifest.regelversion.clone(), regelprofil);
    let entwurf = werte_heldenentwurf_aus(&entwurf, &paket).map_err(enginefehler)?;

    Ok(Sitzungszustand {
        revision: naechste_revision(),
        snapshot: projiziere_wizard(&entwurf, &paket, Vec::new()),
        paket,
        paketverzeichnis: None,
        bindung: None,
        ungespeichert: false,
        aus_sicherung: false,
        migrationen: Vec::new(),
    })
}

fn zustand_aus_gebundener_datei(
    alt: &Sitzungszustand,
    gelesen: GeleseneHeldendatei,
    pfad: Option<PathBuf>,
    aus_sicherung: bool,
) -> Result<Sitzungszustand, HeldendateiaktionsfehlerDto> {
    let mut passendes = None;
    if gelesen
        .geladen
        .dokument
        .pruefe_regelpaket(&alt.paket.manifest)
        .is_err()
    {
        if let Some(verzeichnis) = &alt.paketverzeichnis {
            let mut kandidaten = fs::read_dir(verzeichnis)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|s| s.to_str())
                        .is_some_and(|s| s.ends_with(".rulepack.json"))
                })
                .collect::<Vec<_>>();
            kandidaten.sort();
            for kandidat in kandidaten {
                if paketwechsel::lese_manifest(&kandidat)
                    .is_none_or(|m| gelesen.geladen.dokument.pruefe_regelpaket(&m).is_err())
                {
                    continue;
                }
                if let Ok(paket) = lade_paket(Some(&kandidat)) {
                    if gelesen
                        .geladen
                        .dokument
                        .pruefe_regelpaket(&paket.manifest)
                        .is_ok()
                    {
                        passendes = Some(paket);
                        break;
                    }
                }
            }
        }
    }
    let mut neu = zustand_aus_datei(
        passendes.as_ref().unwrap_or(&alt.paket),
        gelesen,
        pfad,
        aus_sicherung,
    )?;
    neu.paketverzeichnis = alt.paketverzeichnis.clone();
    Ok(neu)
}

fn zustand_aus_datei(
    paket: &Arc<Regelpaket>,
    gelesen: GeleseneHeldendatei,
    pfad: Option<PathBuf>,
    aus_sicherung: bool,
) -> Result<Sitzungszustand, HeldendateiaktionsfehlerDto> {
    gelesen
        .geladen
        .dokument
        .pruefe_regelpaket(&paket.manifest)
        .map_err(|error| dateiaktionsfehler_von_heldendatei(error, pfad.as_deref()))?;
    let gespeichert = gelesen
        .geladen
        .dokument
        .heldenentwurf()
        .cloned()
        .ok_or_else(|| {
            dateiaktionsfehler(
                Heldendateiaktionsfehlercode::DateiUngueltig,
                "Die Datei enthält einen HLD-Altbestand und kann nicht im Wizard geöffnet werden.",
                pfad.as_deref(),
            )
        })?;
    let ausgewertet = werte_heldenentwurf_aus(&gespeichert, paket).map_err(|error| {
        dateiaktionsfehler(
            Heldendateiaktionsfehlercode::Enginefehler,
            format!("Der geöffnete Held konnte nicht ausgewertet werden: {error}"),
            pfad.as_deref(),
        )
    })?;
    let ungespeichert =
        aus_sicherung || !gelesen.geladen.migrationen.is_empty() || ausgewertet != gespeichert;
    Ok(Sitzungszustand {
        revision: naechste_revision(),
        snapshot: projiziere_wizard(&ausgewertet, paket, Vec::new()),
        paket: paket.clone(),
        paketverzeichnis: None,
        bindung: pfad.map(|pfad| Dateibindung {
            pfad,
            fingerabdruck: gelesen.fingerabdruck,
        }),
        ungespeichert,
        aus_sicherung,
        migrationen: gelesen.geladen.migrationen,
    })
}

fn bereit(zustand: &Sitzungszustand) -> HeldendateiaktionDto {
    HeldendateiaktionDto::Bereit {
        dokument: heldenprogramm_contracts::DokumentansichtDto::Wizard {
            snapshot: Box::new(snapshot_mit_revision(zustand)),
        },
        datei: dateisitzung(zustand),
    }
}

fn dateisitzung(zustand: &Sitzungszustand) -> HeldendateisitzungDto {
    HeldendateisitzungDto {
        dateiname: zustand
            .bindung
            .as_ref()
            .map(|bindung| dateiname(&bindung.pfad)),
        gebunden: zustand.bindung.is_some(),
        ungespeichert: zustand.ungespeichert,
        aus_sicherung: zustand.aus_sicherung,
        migrationen: zustand.migrationen.clone(),
    }
}

fn dateiname(pfad: &Path) -> String {
    pfad.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| pfad.display().to_string())
}

fn aktionsfehler(
    code: Heldendateiaktionsfehlercode,
    meldung: impl Into<String>,
    pfaddetail: Option<String>,
) -> HeldendateiaktionDto {
    HeldendateiaktionDto::Fehler {
        fehler: HeldendateiaktionsfehlerDto {
            code,
            meldung: meldung.into(),
            pfaddetail,
        },
    }
}

fn dateiaktionsfehler(
    code: Heldendateiaktionsfehlercode,
    meldung: impl Into<String>,
    pfad: Option<&Path>,
) -> HeldendateiaktionsfehlerDto {
    HeldendateiaktionsfehlerDto {
        code,
        meldung: meldung.into(),
        pfaddetail: pfad.map(|pfad| pfad.display().to_string()),
    }
}

fn heldendateifehler(error: Heldendateifehler, pfad: Option<&Path>) -> HeldendateiaktionDto {
    HeldendateiaktionDto::Fehler {
        fehler: dateiaktionsfehler_von_heldendatei(error, pfad),
    }
}

fn dateiaktionsfehler_von_heldendatei(
    error: Heldendateifehler,
    pfad: Option<&Path>,
) -> HeldendateiaktionsfehlerDto {
    let code = if matches!(error, Heldendateifehler::Regelpaketabweichung(_)) {
        Heldendateiaktionsfehlercode::RegelpaketAbweichend
    } else {
        Heldendateiaktionsfehlercode::DateiUngueltig
    };
    dateiaktionsfehler(code, error.to_string(), pfad)
}

pub(crate) fn speicherfehler(
    error: &Heldenspeicherfehler,
    pfad: Option<&Path>,
) -> HeldendateiaktionsfehlerDto {
    let code = match error {
        Heldenspeicherfehler::PfadNichtAbsolut
        | Heldenspeicherfehler::ElternverzeichnisFehlt
        | Heldenspeicherfehler::KeineRegulaereDatei => Heldendateiaktionsfehlercode::PfadUngueltig,
        Heldenspeicherfehler::EndungUngueltig => Heldendateiaktionsfehlercode::EndungUngueltig,
        Heldenspeicherfehler::DateiFehlt => Heldendateiaktionsfehlercode::DateiFehlt,
        Heldenspeicherfehler::ZielExistiert => Heldendateiaktionsfehlercode::ZielExistiert,
        Heldenspeicherfehler::DateiZuGross { .. } => Heldendateiaktionsfehlercode::DateiZuGross,
        Heldenspeicherfehler::Lesen(_) => Heldendateiaktionsfehlercode::DateiNichtLesbar,
        Heldenspeicherfehler::Heldendatei(_) => Heldendateiaktionsfehlercode::DateiUngueltig,
        Heldenspeicherfehler::ZielNichtGueltig(_) => Heldendateiaktionsfehlercode::ZielNichtGueltig,
        Heldenspeicherfehler::ExternGeaendert => Heldendateiaktionsfehlercode::ExternGeaendert,
        Heldenspeicherfehler::AtomarerAustausch(_) => {
            Heldendateiaktionsfehlercode::AtomarerAustauschFehlgeschlagen
        }
        Heldenspeicherfehler::Serialisierung(_)
        | Heldenspeicherfehler::Temporaerdatei(_)
        | Heldenspeicherfehler::Schreiben(_)
        | Heldenspeicherfehler::Synchronisieren(_) => Heldendateiaktionsfehlercode::Schreibfehler,
    };
    dateiaktionsfehler(code, error.to_string(), pfad)
}

fn paketfehler(
    error: Regelpaketprueffehler,
    detail: Option<String>,
) -> WizardInitialisierungsfehlerDto {
    let code = match error {
        Regelpaketprueffehler::UngueltigesJson(_)
        | Regelpaketprueffehler::UngueltigePruefsummenstruktur
        | Regelpaketprueffehler::Kanonisierung(_) => {
            WizardInitialisierungsfehlercode::JsonUngueltig
        }
        Regelpaketprueffehler::PruefsummeAbweichend { .. } => {
            WizardInitialisierungsfehlercode::PruefsummeAbweichend
        }
        Regelpaketprueffehler::Regeldaten(_) => {
            WizardInitialisierungsfehlercode::RegeldatenInkonsistent
        }
    };
    fehler(code, error.to_string(), detail)
}

fn enginefehler(error: Regelenginefehler) -> WizardInitialisierungsfehlerDto {
    let code = if matches!(&error, Regelenginefehler::Paketinkonsistent { .. }) {
        WizardInitialisierungsfehlercode::RegeldatenInkonsistent
    } else {
        WizardInitialisierungsfehlercode::Enginefehler
    };
    fehler(
        code,
        format!("Der Heldenentwurf konnte nicht ausgewertet werden: {error}"),
        None,
    )
}

fn fehler(
    code: WizardInitialisierungsfehlercode,
    meldung: impl Into<String>,
    pfaddetail: Option<String>,
) -> WizardInitialisierungsfehlerDto {
    WizardInitialisierungsfehlerDto {
        code,
        meldung: meldung.into(),
        pfaddetail,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use heldenprogramm_contracts::{WizardAenderungDto, WizardSchrittstatus};
    use heldenprogramm_domain::{Alterswahl, Eigenschaft, Geschlecht, KatalogId};
    use heldenprogramm_hero_file::{lade_heldendatei, serialisiere_heldendatei};
    use sha2::{Digest, Sha256};

    const NEUTRALES_PAKET: &[u8] =
        include_bytes!("../../../../crates/rule-engine/tests/fixtures/neutral.rulepack.json");

    fn paketdatei() -> tempfile::NamedTempFile {
        let datei = tempfile::NamedTempFile::new().unwrap();
        fs::write(datei.path(), referenzpfad_testpaket()).unwrap();
        datei
    }

    pub(super) fn referenzpfad_testpaket() -> Vec<u8> {
        let text = String::from_utf8(NEUTRALES_PAKET.to_vec())
            .unwrap()
            .replace("neutrale-rasse", "mittellaender")
            .replace("neutrale-kultur", "mittellaendische-staedte")
            .replace("neutrale-profession", "handwerker-handwerkerin")
            .replace("neutrale-altersgrundgruppe", "mittellaender")
            .replace("neutrales-merkmal", "veteran")
            .replace("neutrales-talent", "armbrust");
        let mut wert: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut gebildet = wert["kataloge"]["merkmal"]["veteran"].clone();
        gebildet["id"] = serde_json::json!("gebildet");
        gebildet["anzeig_name"] = serde_json::json!("Gebildet");
        gebildet["auspraegung"] = serde_json::json!("punkte");
        gebildet["gp_berechnung"] = serde_json::json!({
            "typ": "merkmalswert",
            "merkmal": {
                "status": "aufgeloest",
                "katalogart": "merkmal",
                "id": "gebildet"
            }
        });
        wert["kataloge"]["merkmal"]["gebildet"] = gebildet;
        let mut index = wert["referenzindex"]["merkmal"]["veteran"].clone();
        index["anzeig_name"] = serde_json::json!("Gebildet");
        wert["referenzindex"]["merkmal"]["gebildet"] = index;
        wert["manifest"]["eintragsanzahlen"]["merkmal"] = serde_json::json!(2);
        wert["kataloge"]["kultur"]["mittellaendische-staedte"]["talentwerte"] = serde_json::json!([{
            "typ": "wahl",
            "gruppe": {
                "id": "fernkampfwahl",
                "minimum": 1,
                "maximum": 1,
                "verschieden": true,
                "optionen": [{ "status": "aufgeloest", "katalogart": "fertigkeit", "id": "armbrust" }],
                "wert_je_wahl": { "typ": "ganzzahl", "wert": 1 },
                "punktebudget": 1,
                "maximum_pro_option": 1,
                "ziel_muss_aktiv_sein": false
            }
        }]);
        wert["kataloge"]["profession"]["handwerker-handwerkerin"]["so_rahmen"] =
            serde_json::json!({ "von": 1, "bis": 12 });
        signiere(&mut wert);
        serde_json::to_vec(&wert).unwrap()
    }

    pub(crate) fn initialisierte_sitzung() -> WizardSitzung {
        let datei = paketdatei();
        let sitzung = WizardSitzung::default();
        assert!(matches!(
            sitzung.initialisiere(Some(datei.path().to_path_buf())),
            WizardInitialisierungDto::Bereit { .. }
        ));
        sitzung
    }

    #[test]
    fn paketvorschau_ist_rein_und_veraltete_revision_wird_abgewiesen() {
        use heldenprogramm_contracts::{
            WizardKatalogschluesselDto, WizardPaketaenderungDto, WizardPaketbereich,
        };
        let sitzung = initialisierte_sitzung();
        let vorher = sitzung.zustand.lock().unwrap().as_ref().unwrap().clone();
        let aenderung = WizardAenderungDto::Paketauswahl {
            auswahl: WizardPaketaenderungDto {
                sonderfertigkeitsalternativen: Default::default(),
                sonderfertigkeitsbenennungen: Default::default(),
                bereich: WizardPaketbereich::Rasse,
                eintrag: Some(WizardKatalogschluesselDto {
                    katalogart: heldenprogramm_domain::Katalogart::Rasse,
                    id: KatalogId::neu("mittellaender").unwrap(),
                }),
                varianten: Vec::new(),
                paketwahlen: Vec::new(),
                wuerfe: Default::default(),
                sonderfertigkeitswahlen: Default::default(),
                sonderfertigkeitsbelege: Default::default(),
                freigaben: Vec::new(),
            },
        };
        let revision = vorher.revision.to_string();
        let WizardAenderungDto::Paketauswahl { auswahl } = &aenderung else {
            unreachable!()
        };
        let zeit = WizardAenderungDto::Professionszeit {
            auswahl: auswahl.clone(),
            zeit: None,
        };
        // Auch die kombinierte Änderung benötigt eine aktuelle Revision.
        // Mit gültiger Revision darf sie keine Rassenauswahl einschleusen.
        for basis in [None, Some("veraltet")] {
            assert!(matches!(
                sitzung.aendern(zeit.clone(), basis, false),
                WizardAenderungsantwortDto::Fehler { fehler }
                    if fehler.code == WizardAenderungsfehlercode::VeralteteRevision
            ));
            let steigerung = WizardAenderungDto::TiergestaltenSteigern {
                alterswahl: Alterswahl::Gewuerfelt {
                    ergebnisse: vec![1],
                },
                ziele: Default::default(),
            };
            assert!(matches!(
                sitzung.aendern(steigerung, basis, false),
                WizardAenderungsantwortDto::Fehler { fehler }
                    if fehler.code == WizardAenderungsfehlercode::VeralteteRevision
            ));
            let talent = WizardAenderungDto::SpezialisierungSteigern {
                alterswahl: Alterswahl::Gewuerfelt {
                    ergebnisse: vec![1],
                },
                talent: KatalogId::neu("neutrales-talent").unwrap(),
                variante: KatalogId::neu("gebiet").unwrap(),
                steigern: true,
            };
            assert!(matches!(
                sitzung.aendern(talent, basis, true),
                WizardAenderungsantwortDto::Fehler { fehler }
                    if fehler.code == WizardAenderungsfehlercode::VeralteteRevision
            ));
            let formeln = WizardAenderungDto::LehrzauberSteigern {
                alterswahl: Alterswahl::Gewuerfelt {
                    ergebnisse: vec![1],
                },
                ziele: Default::default(),
            };
            assert!(matches!(
                sitzung.aendern(formeln, basis, false),
                WizardAenderungsantwortDto::Fehler { fehler }
                    if fehler.code == WizardAenderungsfehlercode::VeralteteRevision
            ));
        }
        assert!(matches!(
            sitzung.aendern(zeit, Some(&revision), true),
            WizardAenderungsantwortDto::Fehler { fehler }
                if fehler.feldpfad.as_deref() == Some("/auswahlen/profession/ausbildungszeit")
        ));
        let vorschau = sitzung.aendern(aenderung.clone(), Some(&revision), true);
        assert!(matches!(
            vorschau,
            WizardAenderungsantwortDto::Bereit { .. }
        ));
        {
            let guard = sitzung.zustand.lock().unwrap();
            let nachher = guard.as_ref().unwrap();
            assert_eq!(vorher.snapshot, nachher.snapshot);
            assert_eq!(vorher.revision, nachher.revision);
            assert_eq!(vorher.ungespeichert, nachher.ungespeichert);
        }
        assert!(matches!(
            sitzung.aendern(aenderung.clone(), Some(&revision), false),
            WizardAenderungsantwortDto::Bereit { .. }
        ));
        let nach_uebernahme = sitzung.zustand.lock().unwrap().as_ref().unwrap().clone();
        assert_ne!(nach_uebernahme.revision, vorher.revision);
        assert!(nach_uebernahme.ungespeichert);
        for vorschau in [true, false] {
            let antwort = sitzung.aendern(aenderung.clone(), Some(&revision), vorschau);
            assert!(
                matches!(antwort, WizardAenderungsantwortDto::Fehler { fehler } if fehler.code == WizardAenderungsfehlercode::VeralteteRevision)
            );
        }
        assert_eq!(
            sitzung.zustand.lock().unwrap().as_ref().unwrap().snapshot,
            nach_uebernahme.snapshot
        );
    }

    #[test]
    fn oeffnen_verwendet_das_exakt_gebundene_aeltere_paket() {
        let temp = tempfile::tempdir().unwrap();
        let altpfad = temp.path().join("alt.rulepack.json");
        let neupfad = temp.path().join("neu.rulepack.json");
        let bytes = referenzpfad_testpaket();
        fs::write(&altpfad, &bytes).unwrap();
        let mut neuer_wert: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        neuer_wert["manifest"]["paket_version"] = serde_json::json!("0.9.0-test.1");
        for katalog in neuer_wert["referenzindex"]
            .as_object_mut()
            .unwrap()
            .values_mut()
        {
            for eintrag in katalog.as_object_mut().unwrap().values_mut() {
                eintrag["katalogversion"] = serde_json::json!("0.9.0-test.1");
            }
        }
        signiere(&mut neuer_wert);
        fs::write(&neupfad, serde_json::to_vec(&neuer_wert).unwrap()).unwrap();
        let alt = neuer_zustand(lade_paket(Some(&altpfad)).unwrap()).unwrap();
        let datei =
            Heldendatei::neu(alt.snapshot.heldenentwurf.clone(), &alt.paket.manifest).unwrap();
        let heldpfad = temp.path().join("Historisch.held.json");
        speichere_heldendatei_atomar(&heldpfad, &datei, None).unwrap();
        let sitzung = WizardSitzung::default();
        let initialisierung = sitzung.initialisiere(Some(neupfad));
        assert!(
            matches!(initialisierung, WizardInitialisierungDto::Bereit { .. }),
            "{initialisierung:?}"
        );
        assert!(matches!(
            sitzung.oeffnen(&Default::default(), heldpfad, Dateiquelle::Hauptdatei),
            HeldendateiaktionDto::Bereit { .. }
        ));
        assert_eq!(
            sitzung
                .zustand
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .paket
                .manifest,
            alt.paket.manifest
        );
    }

    pub(super) fn signiere(wert: &mut serde_json::Value) {
        let mut ohne_pruefsumme = wert.clone();
        ohne_pruefsumme["manifest"]
            .as_object_mut()
            .unwrap()
            .remove("pruefsumme");
        let kanonisch = serde_json_canonicalizer::to_vec(&ohne_pruefsumme).unwrap();
        let digest = format!("{:x}", Sha256::digest(kanonisch));
        wert["manifest"]["pruefsumme"]["wert"] = serde_json::json!(digest);
    }

    #[test]
    fn umgebungsvariable_hat_vorrang_vor_privater_ressource() {
        let konfiguriert = PathBuf::from(r"C:\Regeln\override.rulepack.json");
        let eingebettet = PathBuf::from(r"C:\App\regeldaten\paket.rulepack.json");

        assert_eq!(
            waehle_regelpaketpfad(Some(konfiguriert.clone()), Some(eingebettet)),
            Some(konfiguriert)
        );
    }

    #[test]
    fn private_ressource_wird_nur_ohne_umgebungsvariable_gewaehlt() {
        let eingebettet = PathBuf::from(r"C:\App\regeldaten\paket.rulepack.json");

        assert_eq!(
            waehle_regelpaketpfad(None, Some(eingebettet.clone())),
            Some(eingebettet)
        );
        assert_eq!(waehle_regelpaketpfad(None, None), None);
    }

    #[test]
    fn laedt_geprueftes_paket_und_projiziert_zwoelf_schritte() {
        let datei = paketdatei();
        let snapshot = lade_snapshot(Some(datei.path())).unwrap();

        assert_eq!(snapshot.schritte.len(), 12);
        assert_eq!(snapshot.schritte[0].status, WizardSchrittstatus::Aktuell);
        assert_eq!(snapshot.regelversion, "dsa-4.1-wdh3");
        assert_eq!(snapshot.schema_version, 7);
    }

    #[test]
    fn meldet_fehlende_variable_und_datei_typisiert() {
        assert_eq!(
            lade_snapshot(None).unwrap_err().code,
            WizardInitialisierungsfehlercode::UmgebungsvariableFehlt
        );
        let pfad = std::env::temp_dir().join("heldenprogramm-fehlt.rulepack.json");
        assert_eq!(
            lade_snapshot(Some(&pfad)).unwrap_err().code,
            WizardInitialisierungsfehlercode::DateiFehlt
        );
    }

    #[test]
    fn erkennt_beschaedigtes_json_und_manipulierte_pruefsumme() {
        let kaputt = tempfile::NamedTempFile::new().unwrap();
        fs::write(kaputt.path(), b"{kaputt").unwrap();
        assert_eq!(
            lade_snapshot(Some(kaputt.path())).unwrap_err().code,
            WizardInitialisierungsfehlercode::JsonUngueltig
        );

        let manipuliert = paketdatei();
        let mut wert: serde_json::Value =
            serde_json::from_slice(&fs::read(manipuliert.path()).unwrap()).unwrap();
        wert["manifest"]["regelversion"] = serde_json::json!("dsa-4.1-manipuliert");
        fs::write(manipuliert.path(), serde_json::to_vec(&wert).unwrap()).unwrap();
        assert_eq!(
            lade_snapshot(Some(manipuliert.path())).unwrap_err().code,
            WizardInitialisierungsfehlercode::PruefsummeAbweichend
        );
    }

    #[test]
    fn erkennt_groessenlimit_und_fachlich_inkonsistentes_paket() {
        let zu_gross = tempfile::NamedTempFile::new().unwrap();
        zu_gross.as_file().set_len(MAX_RULEPACK_BYTES + 1).unwrap();
        assert_eq!(
            lade_snapshot(Some(zu_gross.path())).unwrap_err().code,
            WizardInitialisierungsfehlercode::DateiZuGross
        );

        let inkonsistent = paketdatei();
        let mut wert: serde_json::Value =
            serde_json::from_slice(&fs::read(inkonsistent.path()).unwrap()).unwrap();
        wert["manifest"]["eintragsanzahlen"]["rasse"] = serde_json::json!(99);
        signiere(&mut wert);
        fs::write(inkonsistent.path(), serde_json::to_vec(&wert).unwrap()).unwrap();
        assert_eq!(
            lade_snapshot(Some(inkonsistent.path())).unwrap_err().code,
            WizardInitialisierungsfehlercode::RegeldatenInkonsistent
        );
    }

    #[test]
    fn erfolgreiche_sitzung_bleibt_stabil() {
        let datei = paketdatei();
        let sitzung = WizardSitzung::default();
        let erste = sitzung.initialisiere(Some(datei.path().to_path_buf()));
        fs::remove_file(datei.path()).unwrap();
        let zweite = sitzung.initialisiere(None);

        assert_eq!(erste, zweite);
    }

    #[test]
    fn wendet_referenzschritte_transaktional_an() {
        let sitzung = initialisierte_sitzung();
        let vor_fehler = sitzung
            .zustand
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .snapshot
            .clone();
        let fehler = sitzung.aktualisieren(WizardAenderungDto::Rasse {
            id: KatalogId::neu("falsch").unwrap(),
            wuerfe: Default::default(),
        });
        assert!(matches!(fehler, WizardAenderungsantwortDto::Fehler { .. }));
        assert_eq!(
            sitzung.zustand.lock().unwrap().as_ref().unwrap().snapshot,
            vor_fehler
        );

        let anwenden = |aenderung| {
            let antwort = sitzung.aktualisieren(aenderung);
            assert!(matches!(antwort, WizardAenderungsantwortDto::Bereit { .. }));
        };
        anwenden(WizardAenderungDto::Konzept {
            rolle: "Handwerker".to_owned(),
            notizen: None,
            geschlecht: Geschlecht::Divers,
        });
        let wuerfe = {
            let guard = sitzung.zustand.lock().unwrap();
            let zustand = guard.as_ref().unwrap();
            let rasse = &zustand.paket.kataloge.rasse[&KatalogId::neu("mittellaender").unwrap()];
            let mut wuerfe = rasse
                .aussehen
                .wuerfeltabellen
                .iter()
                .map(|t| {
                    (
                        t.id.clone(),
                        vec![1; usize::from(t.wurf.anzahl) * usize::from(t.anzahl_wuerfe)],
                    )
                })
                .collect::<std::collections::BTreeMap<_, _>>();
            wuerfe.insert(
                KatalogId::neu("groesse").unwrap(),
                vec![1; usize::from(rasse.aussehen.groesse.wurf.anzahl)],
            );
            wuerfe
        };
        anwenden(WizardAenderungDto::Rasse {
            id: KatalogId::neu("mittellaender").unwrap(),
            wuerfe,
        });
        anwenden(WizardAenderungDto::Kultur {
            id: KatalogId::neu("mittellaendische-staedte").unwrap(),
            fertigkeit: KatalogId::neu("armbrust").unwrap(),
        });
        anwenden(WizardAenderungDto::Profession {
            id: KatalogId::neu("handwerker-handwerkerin").unwrap(),
        });
        anwenden(WizardAenderungDto::EigenschaftenUndSozialstatus {
            basiswerte: [
                (Eigenschaft::Mut, 12),
                (Eigenschaft::Klugheit, 13),
                (Eigenschaft::Intuition, 12),
                (Eigenschaft::Charisma, 11),
                (Eigenschaft::Fingerfertigkeit, 14),
                (Eigenschaft::Gewandtheit, 12),
                (Eigenschaft::Konstitution, 13),
                (Eigenschaft::Koerperkraft, 13),
            ]
            .into_iter()
            .collect(),
            sozialstatus: 5,
        });
        anwenden(WizardAenderungDto::VorNachteileUndSonderfertigkeiten {
            veteran: true,
            gebildet: Some(6),
            punkte_nachteile: Default::default(),
            besonderer_besitz_stufe: None,
            freie_merkmale: None,
            sprachbegabung: None,
            ersatzverbilligungen: None,
        });
        anwenden(WizardAenderungDto::StartApFertigkeitenZauberUndAlter {
            alterswahl: Alterswahl::Frei {
                alter: heldenprogramm_domain::Fachzahl::neu(16.0).unwrap(),
            },
        });
        anwenden(WizardAenderungDto::AbgeleiteteWerte);
        anwenden(WizardAenderungDto::Kampfwerte);
        anwenden(WizardAenderungDto::Ausruestung { besitzwahl: None });
        anwenden(WizardAenderungDto::Persoenlichkeit {
            name: "Alrik Handwerker".to_owned(),
            aussehen: None,
            hintergrund: None,
            motivation: None,
        });

        let zustand = sitzung.zustand.lock().unwrap();
        let zustand = zustand.as_ref().unwrap();
        assert_eq!(
            zustand
                .snapshot
                .heldenentwurf
                .biografie
                .as_ref()
                .unwrap()
                .name,
            "Alrik Handwerker"
        );
        assert!(zustand.ungespeichert);
        assert_eq!(zustand.snapshot.schritte.len(), 12);
    }

    #[test]
    fn speichert_oeffnet_und_erkennt_externe_aenderungen() {
        let sitzung = initialisierte_sitzung();
        let temp = tempfile::tempdir().unwrap();
        let pfad = temp.path().join("Alrik.held.json");
        let gespeichert = sitzung.speichern(Some(pfad.clone()));
        assert!(matches!(gespeichert, HeldendateiaktionDto::Bereit { .. }));

        let geoeffnet = sitzung.oeffnen(&Default::default(), pfad.clone(), Dateiquelle::Hauptdatei);
        match geoeffnet {
            HeldendateiaktionDto::Bereit { datei, .. } => {
                assert_eq!(datei.dateiname.as_deref(), Some("Alrik.held.json"));
                assert!(datei.gebunden);
                assert!(!datei.ungespeichert);
            }
            andere => panic!("unerwartete Antwort: {andere:?}"),
        }

        let bytes = fs::read(&pfad).unwrap();
        let mut dokument = lade_heldendatei(&bytes).unwrap().dokument;
        dokument.heldenentwurf_mut().unwrap().gp_konto.saldo -= 1;
        fs::write(&pfad, serialisiere_heldendatei(&dokument).unwrap()).unwrap();
        match sitzung.speichern(None) {
            HeldendateiaktionDto::Fehler { fehler } => {
                assert_eq!(fehler.code, Heldendateiaktionsfehlercode::ExternGeaendert)
            }
            andere => panic!("unerwartete Antwort: {andere:?}"),
        }
    }

    #[test]
    fn migrierte_datei_bleibt_bis_zum_speichern_unveraendert() {
        let sitzung = initialisierte_sitzung();
        let temp = tempfile::tempdir().unwrap();
        let pfad = temp.path().join("Historisch.held.json");
        let mut wert: serde_json::Value = serde_json::from_slice(include_bytes!(
            "../../../../crates/hero-file/tests/fixtures/aktuell-v2.held.json"
        ))
        .unwrap();
        let manifest = sitzung
            .zustand
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .paket
            .manifest
            .clone();
        wert["regelpaket"] = serde_json::json!({
            "format_version": manifest.format_version.wert(),
            "regelversion": manifest.regelversion,
            "paket_version": manifest.paket_version,
            "schema_version": manifest.schema_version.wert(),
            "pruefsumme": manifest.pruefsumme,
        });
        let original = serde_json::to_vec_pretty(&wert).unwrap();
        fs::write(&pfad, &original).unwrap();

        match sitzung.oeffnen(&Default::default(), pfad.clone(), Dateiquelle::Hauptdatei) {
            HeldendateiaktionDto::Bereit { datei, .. } => {
                assert!(datei.gebunden);
                assert!(datei.ungespeichert);
                assert_eq!(
                    datei.migrationen,
                    vec![
                        Migrationsschritt { von: 2, nach: 3 },
                        Migrationsschritt { von: 3, nach: 4 },
                        Migrationsschritt { von: 4, nach: 5 },
                        Migrationsschritt { von: 5, nach: 6 }
                    ]
                );
            }
            andere => panic!("unerwartete Antwort: {andere:?}"),
        }
        assert_eq!(fs::read(&pfad).unwrap(), original);

        assert!(matches!(
            sitzung.speichern(None),
            HeldendateiaktionDto::Bereit { .. }
        ));
        assert_eq!(
            fs::read(heldenprogramm_hero_storage::sicherungspfad(&pfad)).unwrap(),
            original
        );
    }

    #[test]
    fn bietet_gueltige_sicherung_an_und_oeffnet_sie_ungebunden() {
        let sitzung = initialisierte_sitzung();
        let temp = tempfile::tempdir().unwrap();
        let pfad = temp.path().join("Rettung.held.json");
        assert!(matches!(
            sitzung.speichern(Some(pfad.clone())),
            HeldendateiaktionDto::Bereit { .. }
        ));
        assert!(matches!(
            sitzung.speichern(None),
            HeldendateiaktionDto::Bereit { .. }
        ));
        fs::write(&pfad, b"kaputt").unwrap();

        assert!(matches!(
            sitzung.oeffnen(&Default::default(), pfad.clone(), Dateiquelle::Hauptdatei),
            HeldendateiaktionDto::WiederherstellungVerfuegbar { .. }
        ));
        match sitzung.oeffnen(&Default::default(), pfad, Dateiquelle::Sicherung) {
            HeldendateiaktionDto::Bereit { datei, .. } => {
                assert!(!datei.gebunden);
                assert!(datei.ungespeichert);
                assert!(datei.aus_sicherung);
            }
            andere => panic!("unerwartete Antwort: {andere:?}"),
        }
    }

    #[test]
    fn sicherungen_wechseln_den_dokumenttyp_erst_nach_bestaetigung() {
        use heldenprogramm_hld_import::{
            analysiere_hld_archiv, importiere_hld_eintrag, HldEintragsauswahl,
        };
        let archiv =
            include_bytes!("../../../../crates/hld-import/tests/fixtures/gueltig-dsa553.hld");
        let analyse = analysiere_hld_archiv(archiv).unwrap();
        let eintrag = &analyse.eintraege[0];
        let auswahl = HldEintragsauswahl {
            archivdateiname: "gueltig-dsa553.hld".into(),
            archiv_pruefsumme: analyse.archiv_pruefsumme,
            eintragsname: eintrag.eintragsname.clone(),
            eintrag_pruefsumme: eintrag.eintrag_pruefsumme.clone(),
        };
        let temp = tempfile::tempdir().unwrap();
        let altpfad = temp.path().join("Altbestand.held.json");
        let dokument =
            Heldendatei::aus_hld_altbestand(importiere_hld_eintrag(archiv, &auswahl).unwrap());
        fs::write(
            sicherungspfad(&altpfad),
            serialisiere_heldendatei(&dokument).unwrap(),
        )
        .unwrap();
        fs::write(&altpfad, b"kaputt").unwrap();
        let legacy = crate::legacy::LegacySitzung::default();
        let ohne_paket = WizardSitzung::default();
        assert!(matches!(
            ohne_paket.oeffnen(&legacy, altpfad.clone(), Dateiquelle::Hauptdatei),
            HeldendateiaktionDto::WiederherstellungVerfuegbar { .. }
        ));
        assert!(!legacy.aktiv());
        let HeldendateiaktionDto::Bereit { datei, .. } =
            ohne_paket.oeffnen(&legacy, altpfad.clone(), Dateiquelle::Sicherung)
        else {
            panic!("Altbestand erwartet")
        };
        assert!(legacy.aktiv() && datei.ungespeichert && datei.aus_sicherung && !datei.gebunden);
        let ziel = temp.path().join("Kopie.held.json");
        assert!(matches!(
            legacy.speichern(Some(ziel.clone())),
            Some(HeldendateiaktionDto::Bereit { .. })
        ));
        assert_eq!(fs::read(&altpfad).unwrap(), b"kaputt");
        legacy.leeren();
        let sitzung = initialisierte_sitzung();
        let pfad = temp.path().join("Wizard.held.json");
        assert!(matches!(
            sitzung.speichern(Some(pfad.clone())),
            HeldendateiaktionDto::Bereit { .. }
        ));
        fs::rename(&pfad, sicherungspfad(&pfad)).unwrap();
        fs::write(&pfad, b"kaputt").unwrap();
        assert!(matches!(
            sitzung.oeffnen(&legacy, ziel, Dateiquelle::Hauptdatei),
            HeldendateiaktionDto::Bereit { .. }
        ));
        assert!(matches!(
            sitzung.oeffnen(&legacy, pfad.clone(), Dateiquelle::Hauptdatei),
            HeldendateiaktionDto::WiederherstellungVerfuegbar { .. }
        ));
        assert!(legacy.aktiv());
        assert!(matches!(
            sitzung.oeffnen(&legacy, pfad.clone(), Dateiquelle::Sicherung),
            HeldendateiaktionDto::Bereit { .. }
        ));
        assert!(legacy.speichern(None).is_none());
        let kopie = temp.path().join("Wizard-Kopie.held.json");
        assert!(matches!(
            sitzung.speichern(Some(kopie.clone())),
            HeldendateiaktionDto::Bereit { .. }
        ));
        assert!(lade_heldendatei_von_pfad(&kopie)
            .unwrap()
            .geladen
            .dokument
            .heldenentwurf()
            .is_some());
        assert_eq!(fs::read(&pfad).unwrap(), b"kaputt");
    }

    #[test]
    fn paketabweichung_veraendert_die_sitzung_nicht() {
        let sitzung = initialisierte_sitzung();
        let vorher = sitzung
            .zustand
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .snapshot
            .clone();
        let temp = tempfile::tempdir().unwrap();
        let pfad = temp.path().join("Fremd.held.json");
        fs::write(
            &pfad,
            include_bytes!("../../../../crates/hero-file/tests/fixtures/aktuell-v3.held.json"),
        )
        .unwrap();
        match sitzung.oeffnen(&Default::default(), pfad, Dateiquelle::Hauptdatei) {
            HeldendateiaktionDto::Fehler { fehler } => assert_eq!(
                fehler.code,
                Heldendateiaktionsfehlercode::RegelpaketAbweichend
            ),
            andere => panic!("unerwartete Antwort: {andere:?}"),
        }
        assert_eq!(
            sitzung.zustand.lock().unwrap().as_ref().unwrap().snapshot,
            vorher
        );
    }
}
