use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use heldenprogramm_contracts::{
    HeldendateiaktionDto, HeldendateiaktionsfehlerDto, Heldendateiaktionsfehlercode,
    HeldendateisitzungDto, HldAenderung, HldAktionsfehlerDto, HldArchivanalyseAntwortDto,
    HldEintragsauswahl,
};
use heldenprogramm_hero_file::{Heldendatei, Migrationsschritt};
use heldenprogramm_hero_storage::{
    lade_heldendatei_von_pfad, lade_sicherung_von_pfad, sicherungspfad,
    speichere_heldendatei_atomar, Dateifingerabdruck,
};
use heldenprogramm_hld_import::{
    analysiere_hld_archiv as analysiere_bytes, importiere_hld_eintrag as importiere_bytes,
    wende_hld_aenderung_an, HldAltbestand, HldImportfehler, MAX_ARCHIV_BYTES,
};

pub struct LegacySitzung {
    zustand: Mutex<Option<LegacyZustand>>,
}

#[derive(Clone)]
struct LegacyZustand {
    altbestand: HldAltbestand,
    bindung: Option<(PathBuf, Dateifingerabdruck)>,
    ungespeichert: bool,
    aus_sicherung: bool,
    migrationen: Vec<Migrationsschritt>,
}

impl Default for LegacySitzung {
    fn default() -> Self {
        Self {
            zustand: Mutex::new(None),
        }
    }
}

impl LegacySitzung {
    pub fn leeren(&self) {
        *self.zustand.lock().expect("Altbestandssitzung vergiftet") = None;
    }

    pub fn oeffnen(&self, pfad: &Path) -> Option<HeldendateiaktionDto> {
        let gelesen = match lade_heldendatei_von_pfad(pfad) {
            Ok(gelesen) => gelesen,
            Err(_) => return None,
        };
        let altbestand = gelesen.geladen.dokument.hld_altbestand().cloned()?;
        let zustand = LegacyZustand {
            altbestand,
            bindung: Some((pfad.to_path_buf(), gelesen.fingerabdruck)),
            ungespeichert: !gelesen.geladen.migrationen.is_empty(),
            aus_sicherung: false,
            migrationen: gelesen.geladen.migrationen,
        };
        let antwort = bereit(&zustand);
        *self.zustand.lock().expect("Altbestandssitzung vergiftet") = Some(zustand);
        Some(antwort)
    }

    pub fn wiederherstellung_anbieten(&self, pfad: &Path) -> Option<HeldendateiaktionDto> {
        if lade_heldendatei_von_pfad(pfad).is_ok() {
            return None;
        }
        let gelesen = lade_sicherung_von_pfad(pfad).ok()?;
        gelesen.geladen.dokument.hld_altbestand()?;
        Some(HeldendateiaktionDto::WiederherstellungVerfuegbar {
            fehler: HeldendateiaktionsfehlerDto {
                code: Heldendateiaktionsfehlercode::DateiUngueltig,
                meldung: "Die Hauptdatei ist nicht lesbar; eine gültige Altbestandssicherung ist verfügbar.".to_owned(),
                pfaddetail: Some(pfad.display().to_string()),
            },
            sicherungsname: sicherungspfad(pfad)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Heldendatei.bak".to_owned()),
        })
    }

    pub fn sicherung_oeffnen(&self, ursprungspfad: &Path) -> Option<HeldendateiaktionDto> {
        let gelesen = lade_sicherung_von_pfad(ursprungspfad).ok()?;
        let altbestand = gelesen.geladen.dokument.hld_altbestand().cloned()?;
        let zustand = LegacyZustand {
            altbestand,
            bindung: None,
            ungespeichert: true,
            aus_sicherung: true,
            migrationen: gelesen.geladen.migrationen,
        };
        let antwort = bereit(&zustand);
        *self.zustand.lock().expect("Altbestandssitzung vergiftet") = Some(zustand);
        Some(antwort)
    }

    pub fn speichern(&self, neuer_pfad: Option<PathBuf>) -> Option<HeldendateiaktionDto> {
        let mut guard = self.zustand.lock().expect("Altbestandssitzung vergiftet");
        let alt = guard.as_ref()?;
        let (pfad, erwartet) = if let Some(pfad) = neuer_pfad {
            (pfad, None)
        } else if let Some((pfad, fingerabdruck)) = &alt.bindung {
            (pfad.clone(), Some(fingerabdruck))
        } else {
            return Some(fehler(
                Heldendateiaktionsfehlercode::SpeicherpfadFehlt,
                "Der importierte Altbestand muss zuerst unter einem neuen Namen gespeichert werden.",
                None,
            ));
        };
        let dokument = Heldendatei::aus_hld_altbestand(alt.altbestand.clone());
        match speichere_heldendatei_atomar(&pfad, &dokument, erwartet) {
            Ok(gespeichert) => {
                let mut neu = alt.clone();
                neu.bindung = Some((pfad, gespeichert.fingerabdruck));
                neu.ungespeichert = false;
                neu.aus_sicherung = false;
                neu.migrationen.clear();
                let antwort = bereit(&neu);
                *guard = Some(neu);
                Some(antwort)
            }
            Err(error) => Some(fehler(
                if matches!(
                    error,
                    heldenprogramm_hero_storage::Heldenspeicherfehler::ExternGeaendert
                ) {
                    Heldendateiaktionsfehlercode::ExternGeaendert
                } else {
                    Heldendateiaktionsfehlercode::Schreibfehler
                },
                error.to_string(),
                Some(pfad.display().to_string()),
            )),
        }
    }

    fn importieren(&self, bytes: &[u8], auswahl: &HldEintragsauswahl) -> HeldendateiaktionDto {
        match importiere_bytes(bytes, auswahl) {
            Ok(altbestand) => {
                let zustand = LegacyZustand {
                    altbestand,
                    bindung: None,
                    ungespeichert: true,
                    aus_sicherung: false,
                    migrationen: Vec::new(),
                };
                let antwort = bereit(&zustand);
                *self.zustand.lock().expect("Altbestandssitzung vergiftet") = Some(zustand);
                antwort
            }
            Err(error) => importfehler(error, None),
        }
    }

    fn aktualisieren(&self, aenderung: HldAenderung) -> HeldendateiaktionDto {
        let mut guard = self.zustand.lock().expect("Altbestandssitzung vergiftet");
        let Some(alt) = guard.as_ref() else {
            return fehler(
                Heldendateiaktionsfehlercode::SitzungNichtBereit,
                "Es ist kein HLD-Altbestand geöffnet.",
                None,
            );
        };
        match wende_hld_aenderung_an(&alt.altbestand, aenderung) {
            Ok(altbestand) => {
                let mut neu = alt.clone();
                if altbestand != alt.altbestand {
                    neu.ungespeichert = true;
                    neu.altbestand = altbestand;
                }
                let antwort = bereit(&neu);
                *guard = Some(neu);
                antwort
            }
            Err(error) => fehler(
                Heldendateiaktionsfehlercode::DateiUngueltig,
                error.to_string(),
                None,
            ),
        }
    }
}

#[tauri::command]
pub fn analysiere_hld_archiv(pfad: String) -> HldArchivanalyseAntwortDto {
    let pfad = PathBuf::from(pfad);
    match lese_hld(&pfad).and_then(|bytes| {
        analysiere_bytes(&bytes).map_err(|error| (error, Some(pfad.display().to_string())))
    }) {
        Ok(analyse) => HldArchivanalyseAntwortDto::Bereit { analyse },
        Err((error, detail)) => HldArchivanalyseAntwortDto::Fehler {
            fehler: HldAktionsfehlerDto {
                code: hld_fehlercode(&error).to_owned(),
                meldung: error.to_string(),
                pfaddetail: detail,
            },
        },
    }
}

#[tauri::command]
pub fn importiere_hld_eintrag(
    sitzung: tauri::State<'_, LegacySitzung>,
    pfad: String,
    mut auswahl: HldEintragsauswahl,
) -> HeldendateiaktionDto {
    let pfad = PathBuf::from(pfad);
    auswahl.archivdateiname = pfad
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "helden.zip.hld".to_owned());
    match lese_hld(&pfad) {
        Ok(bytes) => sitzung.importieren(&bytes, &auswahl),
        Err((error, _)) => importfehler(error, Some(&pfad)),
    }
}

#[tauri::command]
pub fn aktualisiere_hld_altbestand(
    sitzung: tauri::State<'_, LegacySitzung>,
    aenderung: HldAenderung,
) -> HeldendateiaktionDto {
    sitzung.aktualisieren(aenderung)
}

fn lese_hld(pfad: &Path) -> Result<Vec<u8>, (HldImportfehler, Option<String>)> {
    let detail = Some(pfad.display().to_string());
    if !pfad.is_absolute()
        || !pfad
            .to_string_lossy()
            .to_ascii_lowercase()
            .ends_with(".hld")
    {
        return Err((
            HldImportfehler::ArchivUngueltig(
                "Es ist ein absoluter .hld-Dateipfad erforderlich".to_owned(),
            ),
            detail,
        ));
    }
    let metadata = fs::metadata(pfad).map_err(|e| {
        (
            HldImportfehler::ArchivUngueltig(e.to_string()),
            detail.clone(),
        )
    })?;
    if !metadata.is_file() {
        return Err((
            HldImportfehler::ArchivUngueltig("Quelle ist keine reguläre Datei".to_owned()),
            detail,
        ));
    }
    if metadata.len() > MAX_ARCHIV_BYTES as u64 {
        return Err((HldImportfehler::ArchivZuGross, detail));
    }
    fs::read(pfad).map_err(|e| (HldImportfehler::ArchivUngueltig(e.to_string()), detail))
}

fn bereit(zustand: &LegacyZustand) -> HeldendateiaktionDto {
    HeldendateiaktionDto::Bereit {
        dokument: heldenprogramm_contracts::DokumentansichtDto::HldAltbestand {
            altbestand: Box::new(zustand.altbestand.clone()),
        },
        datei: HeldendateisitzungDto {
            dateiname: zustand
                .bindung
                .as_ref()
                .and_then(|(pfad, _)| pfad.file_name())
                .map(|name| name.to_string_lossy().into_owned()),
            gebunden: zustand.bindung.is_some(),
            ungespeichert: zustand.ungespeichert,
            aus_sicherung: zustand.aus_sicherung,
            migrationen: zustand.migrationen.clone(),
        },
    }
}

fn fehler(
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

fn importfehler(error: HldImportfehler, pfad: Option<&Path>) -> HeldendateiaktionDto {
    fehler(
        Heldendateiaktionsfehlercode::DateiUngueltig,
        error.to_string(),
        pfad.map(|pfad| pfad.display().to_string()),
    )
}

fn hld_fehlercode(error: &HldImportfehler) -> &'static str {
    match error {
        HldImportfehler::ArchivZuGross => "archiv-zu-gross",
        HldImportfehler::ArchivGeaendert => "archiv-geaendert",
        HldImportfehler::EintragGeaendert => "eintrag-geaendert",
        HldImportfehler::DoctypeNichtErlaubt => "doctype-nicht-erlaubt",
        _ => "hld-ungueltig",
    }
}
