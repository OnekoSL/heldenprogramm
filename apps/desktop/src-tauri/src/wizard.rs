use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use heldenprogramm_contracts::{
    HeldendateiaktionDto, HeldendateiaktionsfehlerDto, Heldendateiaktionsfehlercode,
    HeldendateisitzungDto, WizardInitialisierungDto, WizardInitialisierungsfehlerDto,
    WizardInitialisierungsfehlercode, WizardPruefergebnisDto, WizardSchrittDto,
    WizardSchrittstatus, WizardSnapshotDto,
};
use heldenprogramm_domain::{
    Heldenentwurf, Pruefergebnis, Pruefschweregrad, Regelprofil, RegelprofilId,
};
use heldenprogramm_hero_file::{Heldendatei, Heldendateifehler, Migrationsschritt};
use heldenprogramm_hero_storage::{
    lade_heldendatei_von_pfad, lade_sicherung_von_pfad, sicherungspfad,
    speichere_heldendatei_atomar, Dateifingerabdruck, GeleseneHeldendatei, Heldenspeicherfehler,
};
use heldenprogramm_rule_data::{pruefe_regelpaket_bytes, Regelpaket, Regelpaketprueffehler};
use heldenprogramm_rule_engine::{werte_heldenentwurf_aus, Erstellungsschritt, Regelenginefehler};

const RULEPACK_ENV: &str = "HELDENPROGRAMM_RULEPACK";
const MAX_RULEPACK_BYTES: u64 = 64 * 1024 * 1024;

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
    paket: Regelpaket,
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

impl WizardSitzung {
    fn initialisiere(&self, pfad: Option<PathBuf>) -> WizardInitialisierungDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        if let Some(zustand) = guard.as_ref() {
            return WizardInitialisierungDto::Bereit {
                snapshot: Box::new(zustand.snapshot.clone()),
                datei: dateisitzung(zustand),
            };
        }

        match lade_paket(pfad.as_deref()).and_then(neuer_zustand) {
            Ok(zustand) => {
                let snapshot = zustand.snapshot.clone();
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
            Ok(neu) => {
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

    fn oeffnen(&self, pfad: PathBuf) -> HeldendateiaktionDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let Some(alt) = guard.as_ref() else {
            return aktionsfehler(
                Heldendateiaktionsfehlercode::SitzungNichtBereit,
                "Der Wizard ist noch nicht initialisiert.",
                None,
            );
        };
        match lade_heldendatei_von_pfad(&pfad) {
            Ok(gelesen) => {
                match zustand_aus_datei(&alt.paket, gelesen, Some(pfad.clone()), false) {
                    Ok(neu) => {
                        let antwort = bereit(&neu);
                        *guard = Some(neu);
                        antwort
                    }
                    Err(fehler) => HeldendateiaktionDto::Fehler { fehler },
                }
            }
            Err(error) => {
                let fehler = speicherfehler(&error, Some(&pfad));
                if lade_sicherung_von_pfad(&pfad)
                    .ok()
                    .and_then(|gelesen| zustand_aus_datei(&alt.paket, gelesen, None, true).ok())
                    .is_some()
                {
                    HeldendateiaktionDto::WiederherstellungVerfuegbar {
                        fehler,
                        sicherungsname: dateiname(&sicherungspfad(&pfad)),
                    }
                } else {
                    HeldendateiaktionDto::Fehler { fehler }
                }
            }
        }
    }

    fn sicherung_oeffnen(&self, ursprungspfad: PathBuf) -> HeldendateiaktionDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let Some(alt) = guard.as_ref() else {
            return aktionsfehler(
                Heldendateiaktionsfehlercode::SitzungNichtBereit,
                "Der Wizard ist noch nicht initialisiert.",
                None,
            );
        };
        match lade_sicherung_von_pfad(&ursprungspfad)
            .map_err(|error| speicherfehler(&error, Some(&sicherungspfad(&ursprungspfad))))
            .and_then(|gelesen| zustand_aus_datei(&alt.paket, gelesen, None, true))
        {
            Ok(neu) => {
                let antwort = bereit(&neu);
                *guard = Some(neu);
                antwort
            }
            Err(fehler) => HeldendateiaktionDto::Fehler { fehler },
        }
    }

    fn speichern(&self, neuer_pfad: Option<PathBuf>) -> HeldendateiaktionDto {
        let mut guard = self.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let Some(alt) = guard.as_ref() else {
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
                let mut neu = alt.clone();
                neu.bindung = Some(Dateibindung {
                    pfad,
                    fingerabdruck: ergebnis.fingerabdruck,
                });
                neu.ungespeichert = false;
                neu.aus_sicherung = false;
                neu.migrationen.clear();
                let antwort = bereit(&neu);
                *guard = Some(neu);
                antwort
            }
            Err(error) => HeldendateiaktionDto::Fehler {
                fehler: speicherfehler(&error, Some(&pfad)),
            },
        }
    }
}

#[tauri::command]
pub fn initialisiere_wizard(sitzung: tauri::State<'_, WizardSitzung>) -> WizardInitialisierungDto {
    sitzung.initialisiere(env::var_os(RULEPACK_ENV).map(PathBuf::from))
}

#[tauri::command]
pub fn erstelle_neuen_heldenentwurf(
    sitzung: tauri::State<'_, WizardSitzung>,
) -> HeldendateiaktionDto {
    sitzung.neuer_held()
}

#[tauri::command]
pub fn oeffne_heldendatei(
    sitzung: tauri::State<'_, WizardSitzung>,
    pfad: String,
) -> HeldendateiaktionDto {
    sitzung.oeffnen(PathBuf::from(pfad))
}

#[tauri::command]
pub fn oeffne_heldendatei_sicherung(
    sitzung: tauri::State<'_, WizardSitzung>,
    ursprungspfad: String,
) -> HeldendateiaktionDto {
    sitzung.sicherung_oeffnen(PathBuf::from(ursprungspfad))
}

#[tauri::command]
pub fn speichere_heldendatei(sitzung: tauri::State<'_, WizardSitzung>) -> HeldendateiaktionDto {
    sitzung.speichern(None)
}

#[tauri::command]
pub fn speichere_heldendatei_unter(
    sitzung: tauri::State<'_, WizardSitzung>,
    pfad: String,
) -> HeldendateiaktionDto {
    sitzung.speichern(Some(PathBuf::from(pfad)))
}

fn lade_paket(pfad: Option<&Path>) -> Result<Regelpaket, WizardInitialisierungsfehlerDto> {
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

    pruefe_regelpaket_bytes(&bytes).map_err(|error| paketfehler(error, detail))
}

#[cfg(test)]
fn lade_snapshot(
    pfad: Option<&Path>,
) -> Result<WizardSnapshotDto, WizardInitialisierungsfehlerDto> {
    lade_paket(pfad)
        .and_then(neuer_zustand)
        .map(|zustand| zustand.snapshot)
}

fn neuer_zustand(paket: Regelpaket) -> Result<Sitzungszustand, WizardInitialisierungsfehlerDto> {
    let regelprofil = Regelprofil {
        id: RegelprofilId::neu("standard").expect("statische Regelprofil-ID ist gültig"),
        standardregeln_aktiv: true,
        optionale_regeln: Default::default(),
        spielleiterentscheidungen: Default::default(),
    };
    let entwurf = Heldenentwurf::neu(paket.manifest.regelversion.clone(), regelprofil);
    let entwurf = werte_heldenentwurf_aus(&entwurf, &paket).map_err(enginefehler)?;

    Ok(Sitzungszustand {
        snapshot: projiziere_snapshot(entwurf, &paket.manifest),
        paket,
        bindung: None,
        ungespeichert: false,
        aus_sicherung: false,
        migrationen: Vec::new(),
    })
}

fn zustand_aus_datei(
    paket: &Regelpaket,
    gelesen: GeleseneHeldendatei,
    pfad: Option<PathBuf>,
    aus_sicherung: bool,
) -> Result<Sitzungszustand, HeldendateiaktionsfehlerDto> {
    gelesen
        .geladen
        .dokument
        .pruefe_regelpaket(&paket.manifest)
        .map_err(|error| dateiaktionsfehler_von_heldendatei(error, pfad.as_deref()))?;
    let gespeichert = gelesen.geladen.dokument.heldenentwurf;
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
        snapshot: projiziere_snapshot(ausgewertet, &paket.manifest),
        paket: paket.clone(),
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
        snapshot: Box::new(zustand.snapshot.clone()),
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

fn speicherfehler(
    error: &Heldenspeicherfehler,
    pfad: Option<&Path>,
) -> HeldendateiaktionsfehlerDto {
    let code = match error {
        Heldenspeicherfehler::PfadNichtAbsolut
        | Heldenspeicherfehler::ElternverzeichnisFehlt
        | Heldenspeicherfehler::KeineRegulaereDatei => Heldendateiaktionsfehlercode::PfadUngueltig,
        Heldenspeicherfehler::EndungUngueltig => Heldendateiaktionsfehlercode::EndungUngueltig,
        Heldenspeicherfehler::DateiFehlt => Heldendateiaktionsfehlercode::DateiFehlt,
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

const SCHRITTE: [(Erstellungsschritt, &str); 12] = [
    (Erstellungsschritt::Konzept, "Konzept"),
    (Erstellungsschritt::Rasse, "Rasse"),
    (Erstellungsschritt::Kultur, "Kultur"),
    (Erstellungsschritt::Profession, "Profession"),
    (
        Erstellungsschritt::EigenschaftenUndSozialstatus,
        "Eigenschaften & Sozialstatus",
    ),
    (
        Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
        "Vor-/Nachteile & Sonderfertigkeiten",
    ),
    (
        Erstellungsschritt::StartApFertigkeitenZauberUndAlter,
        "Start-AP, Fertigkeiten, Zauber & Alter",
    ),
    (Erstellungsschritt::AbgeleiteteWerte, "Abgeleitete Werte"),
    (Erstellungsschritt::Kampfwerte, "Kampfwerte"),
    (Erstellungsschritt::Ausruestung, "Ausrüstung"),
    (Erstellungsschritt::Persoenlichkeit, "Persönlichkeit"),
    (Erstellungsschritt::Abschluss, "Abschluss"),
];

fn projiziere_snapshot(
    entwurf: Heldenentwurf,
    manifest: &heldenprogramm_rule_data::Regelpaketmanifest,
) -> WizardSnapshotDto {
    let pruefergebnisse = entwurf
        .pruefergebnisse
        .iter()
        .cloned()
        .map(|ergebnis| WizardPruefergebnisDto {
            schritt: ordne_pruefergebnis_zu(&ergebnis),
            ergebnis,
        })
        .collect::<Vec<_>>();
    let erster_offener = SCHRITTE
        .iter()
        .map(|(schritt, _)| *schritt)
        .find(|schritt| !ist_schritt_vollstaendig(&entwurf, *schritt));

    let schritte = SCHRITTE
        .iter()
        .enumerate()
        .map(|(index, (schritt, titel))| {
            let zugeordnet = pruefergebnisse
                .iter()
                .filter(|ergebnis| ergebnis.schritt == *schritt)
                .collect::<Vec<_>>();
            let blockierende_anzahl = zugeordnet
                .iter()
                .filter(|ergebnis| {
                    matches!(
                        ergebnis.ergebnis.schweregrad,
                        Pruefschweregrad::Fehler | Pruefschweregrad::FreigabeErforderlich
                    )
                })
                .count() as u16;
            let warnungen_anzahl = zugeordnet
                .iter()
                .filter(|ergebnis| ergebnis.ergebnis.schweregrad == Pruefschweregrad::Warnung)
                .count() as u16;
            let hinweise_anzahl = zugeordnet
                .iter()
                .filter(|ergebnis| ergebnis.ergebnis.schweregrad == Pruefschweregrad::Hinweis)
                .count() as u16;
            let status = if erster_offener == Some(*schritt) {
                WizardSchrittstatus::Aktuell
            } else if blockierende_anzahl > 0 {
                WizardSchrittstatus::Blockiert
            } else if ist_schritt_vollstaendig(&entwurf, *schritt) {
                WizardSchrittstatus::Abgeschlossen
            } else {
                WizardSchrittstatus::Offen
            };
            WizardSchrittDto {
                schritt: *schritt,
                nummer: (index + 1) as u8,
                titel: (*titel).to_owned(),
                status,
                blockierende_anzahl,
                warnungen_anzahl,
                hinweise_anzahl,
            }
        })
        .collect();

    WizardSnapshotDto {
        regelversion: manifest.regelversion.as_str().to_owned(),
        paket_version: manifest.paket_version.as_str().to_owned(),
        schema_version: manifest.schema_version.wert(),
        heldenentwurf: entwurf,
        schritte,
        pruefergebnisse,
    }
}

fn ist_schritt_vollstaendig(entwurf: &Heldenentwurf, schritt: Erstellungsschritt) -> bool {
    match schritt {
        Erstellungsschritt::Konzept => entwurf.konzept.is_some(),
        Erstellungsschritt::Rasse => entwurf
            .auswahlen
            .as_ref()
            .is_some_and(|auswahlen| auswahlen.rasse.is_some()),
        Erstellungsschritt::Kultur => entwurf
            .auswahlen
            .as_ref()
            .is_some_and(|auswahlen| auswahlen.kultur.is_some()),
        Erstellungsschritt::Profession => entwurf
            .auswahlen
            .as_ref()
            .is_some_and(|auswahlen| auswahlen.profession.is_some()),
        Erstellungsschritt::EigenschaftenUndSozialstatus => {
            entwurf.eigenschaften.is_some() && entwurf.sozialstatus.is_some()
        }
        Erstellungsschritt::VorNachteileUndSonderfertigkeiten => {
            entwurf.vorteile.is_some() && entwurf.nachteile.is_some()
        }
        Erstellungsschritt::StartApFertigkeitenZauberUndAlter => {
            entwurf.ap_konto.is_some() && entwurf.alter.is_some()
        }
        Erstellungsschritt::AbgeleiteteWerte => entwurf.abgeleitete_werte.is_some(),
        Erstellungsschritt::Kampfwerte => entwurf.kampfwerte.is_some(),
        Erstellungsschritt::Ausruestung => entwurf.ausruestung.is_some(),
        Erstellungsschritt::Persoenlichkeit => entwurf.biografie.is_some(),
        Erstellungsschritt::Abschluss => matches!(
            entwurf.status,
            heldenprogramm_domain::Heldenstatus::Regelkonform
                | heldenprogramm_domain::Heldenstatus::Freigegeben
        ),
    }
}

fn ordne_pruefergebnis_zu(ergebnis: &Pruefergebnis) -> Erstellungsschritt {
    let pfad = ergebnis.pfad.as_str();
    if pfad.starts_with("/konzept") {
        Erstellungsschritt::Konzept
    } else if pfad.starts_with("/auswahlen/rasse") || pfad.starts_with("/aussehen") {
        Erstellungsschritt::Rasse
    } else if pfad.starts_with("/auswahlen/kultur") {
        Erstellungsschritt::Kultur
    } else if pfad.starts_with("/auswahlen/profession")
        || pfad.starts_with("/auswahlen/weitere_professionen")
    {
        Erstellungsschritt::Profession
    } else if pfad.starts_with("/eigenschaften") || pfad.starts_with("/sozialstatus") {
        Erstellungsschritt::EigenschaftenUndSozialstatus
    } else if pfad.starts_with("/vorteile")
        || pfad.starts_with("/nachteile")
        || pfad.starts_with("/sonderfertigkeiten")
    {
        Erstellungsschritt::VorNachteileUndSonderfertigkeiten
    } else if pfad.starts_with("/ap_konto")
        || pfad.starts_with("/talente")
        || pfad.starts_with("/zauber")
        || pfad.starts_with("/alter")
    {
        Erstellungsschritt::StartApFertigkeitenZauberUndAlter
    } else if pfad.starts_with("/abgeleitete_werte") {
        Erstellungsschritt::AbgeleiteteWerte
    } else if pfad.starts_with("/kampfwerte") {
        Erstellungsschritt::Kampfwerte
    } else if pfad.starts_with("/ausruestung") {
        Erstellungsschritt::Ausruestung
    } else if pfad.starts_with("/biografie") {
        Erstellungsschritt::Persoenlichkeit
    } else {
        ordne_regel_id_zu(ergebnis.regel_id.as_str())
    }
}

fn ordne_regel_id_zu(regel_id: &str) -> Erstellungsschritt {
    if regel_id.contains("rasse") {
        Erstellungsschritt::Rasse
    } else if regel_id.contains("kultur") {
        Erstellungsschritt::Kultur
    } else if regel_id.contains("profession") {
        Erstellungsschritt::Profession
    } else if regel_id.contains("eigenschaft") || regel_id.contains("sozialstatus") {
        Erstellungsschritt::EigenschaftenUndSozialstatus
    } else if regel_id.contains("merkmal")
        || regel_id.contains("nachteil")
        || regel_id.contains("sf-")
    {
        Erstellungsschritt::VorNachteileUndSonderfertigkeiten
    } else if regel_id.contains("start-ap")
        || regel_id.contains("talent")
        || regel_id.contains("zauber")
        || regel_id.contains("alter")
    {
        Erstellungsschritt::StartApFertigkeitenZauberUndAlter
    } else if regel_id.contains("kampf") || regel_id.contains("at-pa") {
        Erstellungsschritt::Kampfwerte
    } else if regel_id.contains("ausruestung") || regel_id.contains("startkapital") {
        Erstellungsschritt::Ausruestung
    } else {
        Erstellungsschritt::Abschluss
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use heldenprogramm_hero_file::{lade_heldendatei, serialisiere_heldendatei};
    use sha2::{Digest, Sha256};

    const NEUTRALES_PAKET: &[u8] =
        include_bytes!("../../../../crates/rule-engine/tests/fixtures/neutral.rulepack.json");

    fn paketdatei() -> tempfile::NamedTempFile {
        let datei = tempfile::NamedTempFile::new().unwrap();
        fs::write(datei.path(), NEUTRALES_PAKET).unwrap();
        datei
    }

    fn initialisierte_sitzung() -> WizardSitzung {
        let datei = paketdatei();
        let sitzung = WizardSitzung::default();
        assert!(matches!(
            sitzung.initialisiere(Some(datei.path().to_path_buf())),
            WizardInitialisierungDto::Bereit { .. }
        ));
        sitzung
    }

    fn signiere(wert: &mut serde_json::Value) {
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
    fn laedt_geprueftes_paket_und_projiziert_zwoelf_schritte() {
        let datei = paketdatei();
        let snapshot = lade_snapshot(Some(datei.path())).unwrap();

        assert_eq!(snapshot.schritte.len(), 12);
        assert_eq!(snapshot.schritte[0].status, WizardSchrittstatus::Aktuell);
        assert_eq!(snapshot.regelversion, "dsa-4.1-wdh3");
        assert_eq!(snapshot.schema_version, 2);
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
    fn unbekannte_meldungen_fallen_auf_den_abschluss_zurueck() {
        assert_eq!(
            ordne_regel_id_zu("vollkommen-unbekannt"),
            Erstellungsschritt::Abschluss
        );
    }

    #[test]
    fn speichert_oeffnet_und_erkennt_externe_aenderungen() {
        let sitzung = initialisierte_sitzung();
        let temp = tempfile::tempdir().unwrap();
        let pfad = temp.path().join("Alrik.held.json");
        let gespeichert = sitzung.speichern(Some(pfad.clone()));
        assert!(matches!(gespeichert, HeldendateiaktionDto::Bereit { .. }));

        let geoeffnet = sitzung.oeffnen(pfad.clone());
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
        dokument.heldenentwurf.gp_konto.saldo -= 1;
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

        match sitzung.oeffnen(pfad.clone()) {
            HeldendateiaktionDto::Bereit { datei, .. } => {
                assert!(datei.gebunden);
                assert!(datei.ungespeichert);
                assert_eq!(
                    datei.migrationen,
                    vec![Migrationsschritt { von: 2, nach: 3 }]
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
            sitzung.oeffnen(pfad.clone()),
            HeldendateiaktionDto::WiederherstellungVerfuegbar { .. }
        ));
        match sitzung.sicherung_oeffnen(pfad) {
            HeldendateiaktionDto::Bereit { datei, .. } => {
                assert!(!datei.gebunden);
                assert!(datei.ungespeichert);
                assert!(datei.aus_sicherung);
            }
            andere => panic!("unerwartete Antwort: {andere:?}"),
        }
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
        match sitzung.oeffnen(pfad) {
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
