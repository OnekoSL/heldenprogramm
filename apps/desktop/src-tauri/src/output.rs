//! Session-owned immutable output. The UI supplies options and opaque handles only.
use crate::{legacy::LegacySitzung, wizard::WizardSitzung};
use heldenprogramm_contracts::*;
use heldenprogramm_hero_pdf::{rendere_heldendokument_auswahl_pdf, PdfAbbruchsignal, PdfArtefakt};
use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
};
use tauri::{Manager, State};
type Fehler = AusgabefehlerDto;

#[derive(Default)]
pub(crate) struct Ausgabesitzung(Mutex<Option<Auftrag>>);
struct Auftrag {
    id: String,
    revision: String,
    status: AusgabestatusDto,
    abbruch: PdfAbbruchsignal,
    druck: Option<PdfAbbruchsignal>,
    artefakt: Option<Arc<PdfArtefakt>>,
    bilder: VecDeque<(u32, u32, Vec<u8>)>,
    ziel: Option<Ziel>,
}
struct Ziel {
    token: String,
    pfad: PathBuf,
    erwartet: Option<String>,
}
impl Drop for Auftrag {
    fn drop(&mut self) {
        self.abbruch.abbrechen();
        if let Some(d) = &self.druck {
            d.abbrechen();
        }
    }
}
fn id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed).to_string()
}
fn aktuell(app: &tauri::AppHandle, revision: &str) -> Result<(), Fehler> {
    if app.state::<LegacySitzung>().aktiv() {
        return Err(Fehler::SitzungNichtBereit);
    }
    if app.state::<WizardSitzung>().druckrevision().as_deref() != Some(revision) {
        return Err(Fehler::Veraltet);
    }
    Ok(())
}
fn auftrag<'a>(
    slot: &'a mut Option<Auftrag>,
    id: &str,
    app: &tauri::AppHandle,
) -> Result<&'a mut Auftrag, Fehler> {
    let a = slot
        .as_mut()
        .filter(|a| a.id == id)
        .ok_or(Fehler::AuftragFehlt)?;
    aktuell(app, &a.revision)?;
    Ok(a)
}
fn name(d: &Heldendatei) -> String {
    let name = d
        .heldenentwurf()
        .and_then(|h| h.biografie.as_ref())
        .map(|b| b.name.as_str())
        .unwrap_or("Heldendokument");
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .take(80)
        .collect();
    let clean = clean.trim().trim_matches('.');
    format!(
        "Held-{}.pdf",
        if clean.is_empty() { "Entwurf" } else { clean }
    )
}

#[tauri::command]
pub(crate) fn starte_ausgabe(
    app: tauri::AppHandle,
    optionen: AusgabeoptionenDto,
) -> Result<String, Fehler> {
    optionen.pruefe()?;
    if app.state::<LegacySitzung>().aktiv() {
        return Err(Fehler::SitzungNichtBereit);
    }
    let (revision, datei, paket) = app.state::<WizardSitzung>().druckeingabe()?;
    let kennung = id();
    let abbruch = PdfAbbruchsignal::default();
    *app.state::<Ausgabesitzung>().0.lock().unwrap() = Some(Auftrag {
        id: kennung.clone(),
        revision: revision.clone(),
        status: AusgabestatusDto::Laeuft {
            id: kennung.clone(),
            phase: "Druckdaten und PDF werden erzeugt.".into(),
        },
        abbruch: abbruch.clone(),
        druck: None,
        artefakt: None,
        bilder: VecDeque::new(),
        ziel: None,
    });
    let result_id = kennung.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let run = || -> Result<(PdfArtefakt, AusgabeauftragDto), Fehler> {
            let dokument = heldenprogramm_hero_document::projiziere_heldendokument(
                &datei,
                &paket,
                &optionen.dokument,
            )
            .map_err(|fehler| Fehler::Projektion { fehler })?;
            let ressourcen =
                crate::pdf::rendererressourcen(&app).map_err(|fehler| Fehler::Pdf { fehler })?;
            let artefakt = rendere_heldendokument_auswahl_pdf(
                &dokument,
                &optionen.pdf,
                &optionen.abschnitte,
                &ressourcen,
                &abbruch,
            )
            .map_err(|fehler| Fehler::Pdf { fehler })?;
            let seiten = heldenprogramm_hero_print::seiten(&artefakt.bytes)?;
            if abbruch.abgebrochen() {
                return Err(Fehler::Abgebrochen);
            }
            aktuell(&app, &revision)?;
            let dto = AusgabeauftragDto {
                id: kennung.clone(),
                revision: revision.clone(),
                optionen,
                dateiname: name(&datei),
                pdf_sha256: artefakt.nachweis.pdf_sha256.clone(),
                seiten,
            };
            Ok((artefakt, dto))
        };
        let result = run();
        let state = app.state::<Ausgabesitzung>();
        let mut guard = state.0.lock().unwrap();
        if let Some(a) = guard.as_mut().filter(|a| a.id == kennung) {
            match result {
                Ok((pdf, dto)) => {
                    a.artefakt = Some(Arc::new(pdf));
                    a.status = AusgabestatusDto::Bereit { auftrag: dto };
                }
                Err(fehler) => {
                    a.status = AusgabestatusDto::Fehler {
                        id: kennung,
                        fehler,
                    }
                }
            }
        }
    });
    Ok(result_id)
}

#[tauri::command]
pub(crate) fn ausgabestatus(
    app: tauri::AppHandle,
    id: String,
    state: State<'_, Ausgabesitzung>,
) -> Result<AusgabestatusDto, Fehler> {
    Ok(auftrag(&mut state.0.lock().unwrap(), &id, &app)?
        .status
        .clone())
}
#[tauri::command]
pub(crate) fn abbrechen_ausgabe(id: String, state: State<'_, Ausgabesitzung>) {
    if let Some(a) = state.0.lock().unwrap().as_mut().filter(|a| a.id == id) {
        if let Some(d) = &a.druck {
            d.abbrechen();
        } else if a.artefakt.is_none() {
            a.abbruch.abbrechen();
        }
    }
}
#[tauri::command]
pub(crate) fn freigeben_ausgabe(id: String, state: State<'_, Ausgabesitzung>) {
    let mut s = state.0.lock().unwrap();
    if s.as_ref().is_some_and(|a| a.id == id) {
        *s = None;
    }
}
#[tauri::command]
pub(crate) async fn ausgabeseite(
    app: tauri::AppHandle,
    id: String,
    nummer: u32,
    breite: u32,
) -> Result<tauri::ipc::Response, Fehler> {
    let pdf = {
        let state = app.state::<Ausgabesitzung>();
        let mut guard = state.0.lock().unwrap();
        let a = auftrag(&mut guard, &id, &app)?;
        if let Some((_, _, b)) = a
            .bilder
            .iter()
            .find(|(n, w, _)| *n == nummer && *w == breite)
        {
            return Ok(tauri::ipc::Response::new(b.clone()));
        }
        a.artefakt.clone().ok_or(Fehler::AuftragFehlt)?
    };
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        heldenprogramm_hero_print::seitenbild(&pdf.bytes, nummer, breite)
    })
    .await
    .map_err(|_| Fehler::Abgebrochen)??;
    let state = app.state::<Ausgabesitzung>();
    let mut guard = state.0.lock().unwrap();
    let a = auftrag(&mut guard, &id, &app)?;
    while !a.bilder.is_empty()
        && (a.bilder.len() >= 12
            || a.bilder.iter().map(|(_, _, b)| b.len()).sum::<usize>() + bytes.len()
                > 32 * 1024 * 1024)
    {
        a.bilder.pop_front();
    }
    a.bilder.push_back((nummer, breite, bytes.clone()));
    Ok(tauri::ipc::Response::new(bytes))
}
#[tauri::command]
pub(crate) fn pdf_speicherziel(
    app: tauri::AppHandle,
    id: String,
    pfad: String,
    state: State<'_, Ausgabesitzung>,
) -> Result<PdfSpeicherzielDto, Fehler> {
    let mut guard = state.0.lock().unwrap();
    let a = auftrag(&mut guard, &id, &app)?;
    let pfad = PathBuf::from(pfad);
    if !pfad.is_absolute()
        || pfad
            .extension()
            .is_none_or(|e| !e.eq_ignore_ascii_case("pdf"))
    {
        return Err(Fehler::Datei {
            meldung: "Bitte einen absoluten PDF-Zielpfad wählen.".into(),
        });
    }
    let erwartet = heldenprogramm_hero_print::fingerabdruck(&pfad)?;
    let token = super::output::id();
    let dto = PdfSpeicherzielDto {
        token: token.clone(),
        vorhanden: erwartet.is_some(),
    };
    a.ziel = Some(Ziel {
        token,
        pfad,
        erwartet,
    });
    Ok(dto)
}
#[tauri::command]
pub(crate) fn pdf_speichern(
    app: tauri::AppHandle,
    id: String,
    token: String,
    ueberschreiben: bool,
    state: State<'_, Ausgabesitzung>,
) -> Result<AusgabeaktionDto, Fehler> {
    let mut guard = state.0.lock().unwrap();
    let a = auftrag(&mut guard, &id, &app)?;
    let ziel = a
        .ziel
        .take()
        .filter(|z| z.token == token)
        .ok_or(Fehler::AuftragFehlt)?;
    if ziel.erwartet.is_some() && !ueberschreiben {
        return Ok(AusgabeaktionDto::Abgebrochen);
    }
    let pdf = a.artefakt.as_ref().ok_or(Fehler::AuftragFehlt)?;
    heldenprogramm_hero_print::speichere_pdf(&ziel.pfad, &pdf.bytes, &ziel.erwartet)?;
    Ok(AusgabeaktionDto::Gespeichert)
}
#[tauri::command]
pub(crate) async fn pdf_drucken(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    id: String,
) -> Result<AusgabeaktionDto, Fehler> {
    let (pdf, cancel, profil, revision) = {
        let state = app.state::<Ausgabesitzung>();
        let mut guard = state.0.lock().unwrap();
        let a = auftrag(&mut guard, &id, &app)?;
        if a.druck.is_some() {
            return Err(Fehler::Optionen {
                meldung: "Ein Druckauftrag läuft bereits.".into(),
            });
        }
        let pdf = a.artefakt.clone().ok_or(Fehler::AuftragFehlt)?;
        let cancel = PdfAbbruchsignal::default();
        a.druck = Some(cancel.clone());
        let profil = pdf.nachweis.optionen.seitenprofil;
        (pdf, cancel, profil, a.revision.clone())
    };
    #[cfg(windows)]
    let result = async {
        let owner = window
            .hwnd()
            .map_err(|e| Fehler::Windows {
                meldung: e.to_string(),
            })?
            .0 as isize;
        let print_app = app.clone();
        let print_id = id.clone();
        tauri::async_runtime::spawn_blocking(move || {
            heldenprogramm_hero_print::drucke(pdf.bytes.clone(), owner, profil, cancel, move || {
                aktuell(&print_app, &revision).is_ok()
                    && print_app
                        .state::<Ausgabesitzung>()
                        .0
                        .lock()
                        .unwrap()
                        .as_ref()
                        .is_some_and(|a| a.id == print_id)
            })
        })
        .await
        .map_err(|_| Fehler::Abgebrochen)?
    }
    .await;
    #[cfg(not(windows))]
    let result = {
        let _ = (window, pdf, cancel, profil, revision);
        Err(Fehler::Windows {
            meldung: "Nativer Druck benötigt Windows.".into(),
        })
    };
    if let Some(a) = app
        .state::<Ausgabesitzung>()
        .0
        .lock()
        .unwrap()
        .as_mut()
        .filter(|a| a.id == id)
    {
        a.druck = None;
    }
    result
}
