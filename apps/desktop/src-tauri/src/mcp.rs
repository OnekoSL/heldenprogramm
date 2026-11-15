//! Authenticated local bridge for the bundled MCP stdio adapter.
//! All hero operations use the live WizardSitzung and its existing rule engine.
use std::{
    collections::VecDeque,
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use heldenprogramm_contracts::{
    McpPruefungseingabeDto, McpStatusDto, McpUebernahmeeingabeDto, WizardAenderungDto,
    WizardAenderungsantwortDto,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{path::BaseDirectory, Emitter, Manager};

use crate::{legacy::LegacySitzung, wizard::WizardSitzung};

#[cfg(test)]
mod tests;

const MAX_REQUEST_BYTES: u64 = 512 * 1024;
const MAX_PRUEFUNGEN: usize = 16;

#[derive(Default)]
pub struct McpSteuerung {
    laufend: Mutex<Option<LaufendeVerbindung>>,
}

struct LaufendeVerbindung {
    verbindung: Arc<Verbindung>,
    status: McpStatusDto,
    thread: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct Verbindung {
    beendet: AtomicBool,
    // Revocation waits for an in-flight operation to finish before returning.
    zugriff: Mutex<()>,
    pruefungen: Mutex<VecDeque<GepruefteAenderung>>,
}

struct GepruefteAenderung {
    id: String,
    basisrevision: String,
    aenderung: WizardAenderungDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Anfrage {
    token: String,
    methode: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    argumente: Value,
}

impl McpSteuerung {
    fn status(&self) -> McpStatusDto {
        self.laufend
            .lock()
            .expect("MCP-Steuerung vergiftet")
            .as_ref()
            .map(|v| v.status.clone())
            .unwrap_or(McpStatusDto {
                aktiv: false,
                konfiguration: None,
            })
    }

    pub(crate) fn trennen(&self) {
        if let Some(mut laufend) = self.laufend.lock().expect("MCP-Steuerung vergiftet").take() {
            laufend.verbindung.beendet.store(true, Ordering::Release);
            {
                let _zugriff = laufend
                    .verbindung
                    .zugriff
                    .lock()
                    .expect("MCP-Zugriff vergiftet");
                laufend
                    .verbindung
                    .pruefungen
                    .lock()
                    .expect("MCP-Prüfungen vergiftet")
                    .clear();
            }
            if let Some(thread) = laufend.thread.take() {
                let _ = thread.join();
            }
        }
    }

    fn starten(&self, app: tauri::AppHandle) -> Result<McpStatusDto, String> {
        let mut guard = self.laufend.lock().expect("MCP-Steuerung vergiftet");
        if let Some(laufend) = guard.as_ref() {
            return Ok(laufend.status.clone());
        }
        if app.state::<LegacySitzung>().aktiv()
            || app.state::<WizardSitzung>().druckrevision().is_none()
        {
            return Err("Bitte zuerst einen Helden im Erstellungsassistenten öffnen.".into());
        }
        let bridge = if cfg!(debug_assertions) {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("mcp-resources/heldenprogramm-mcp.cjs")
        } else {
            app.path()
                .resolve("mcp/heldenprogramm-mcp.cjs", BaseDirectory::Resource)
                .map_err(|_| "Die MCP-Anwendungsressource fehlt.".to_owned())?
        };
        if !bridge.is_file() {
            return Err("Der MCP-Adapter fehlt. Bitte die Anwendung vollständig bauen.".into());
        }
        // Tauri returns verbatim Windows paths; Node's script loader needs the
        // conventional path spelling for ordinary local installation paths.
        let bridge = dunce::simplified(&bridge);
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
            .map_err(|_| "Die lokale KI-Verbindung konnte nicht geöffnet werden.".to_owned())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let token = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        let status = McpStatusDto {
            aktiv: true,
            konfiguration: Some(
                serde_json::to_string_pretty(&json!({
                    "mcpServers": { "heldenprogramm": {
                        "command": "node",
                        "args": [bridge],
                        "env": {
                            "HELDENPROGRAMM_MCP_PORT": port.to_string(),
                            "HELDENPROGRAMM_MCP_TOKEN": token
                        }
                    }}
                }))
                .map_err(|e| e.to_string())?,
            ),
        };
        let verbindung = Arc::new(Verbindung::default());
        let laufend = verbindung.clone();
        let thread = thread::Builder::new()
            .name("heldenprogramm-mcp".into())
            .spawn(move || lauschen(listener, &token, &laufend, &app))
            .map_err(|_| "Die KI-Verbindung konnte nicht gestartet werden.".to_owned())?;
        *guard = Some(LaufendeVerbindung {
            verbindung,
            status: status.clone(),
            thread: Some(thread),
        });
        Ok(status)
    }
}

impl Drop for McpSteuerung {
    fn drop(&mut self) {
        self.trennen();
    }
}

#[tauri::command]
pub fn mcp_status(steuerung: tauri::State<'_, McpSteuerung>) -> McpStatusDto {
    steuerung.status()
}

#[tauri::command]
pub fn mcp_starten(
    app: tauri::AppHandle,
    steuerung: tauri::State<'_, McpSteuerung>,
) -> Result<McpStatusDto, String> {
    steuerung.starten(app)
}

#[tauri::command]
pub fn mcp_trennen(app: tauri::AppHandle) -> McpStatusDto {
    trenne_mcp(&app);
    app.state::<McpSteuerung>().status()
}

pub(crate) fn trenne_mcp(app: &tauri::AppHandle) {
    app.state::<McpSteuerung>().trennen();
    let _ = app.emit("mcp-status-geaendert", app.state::<McpSteuerung>().status());
}

fn lauschen(
    listener: TcpListener,
    token: &str,
    verbindung: &Arc<Verbindung>,
    app: &tauri::AppHandle,
) {
    let offen = Arc::new(AtomicUsize::new(0));
    while !verbindung.beendet.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _)) => {
                if offen.load(Ordering::Acquire) >= 8 {
                    continue;
                }
                offen.fetch_add(1, Ordering::AcqRel);
                let (offen, verbindung, app, token) = (
                    offen.clone(),
                    verbindung.clone(),
                    app.clone(),
                    token.to_owned(),
                );
                thread::spawn(move || {
                    let _ = verbindung_bearbeiten(stream, &token, &verbindung, |anfrage| {
                        if anfrage.methode == "werkzeuge" {
                            return werkzeuge();
                        }
                        if app.state::<LegacySitzung>().aktiv() {
                            return fehler("altbestand-aktiv", "Die KI-Verbindung bearbeitet nur den aktuellen Erstellungsassistenten.");
                        }
                        let antwort = verbindung.aufrufen(
                            &app.state::<WizardSitzung>(),
                            &anfrage.name,
                            anfrage.argumente,
                        );
                        if anfrage.name == "aenderung_uebernehmen" && antwort["isError"] == false {
                            // Notify only after the transaction committed; preview never emits.
                            let _ = app.emit("mcp-held-geaendert", &antwort["structuredContent"]);
                        }
                        antwort
                    });
                    offen.fetch_sub(1, Ordering::AcqRel);
                });
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(30))
            }
            Err(_) => break,
        }
    }
}

fn verbindung_bearbeiten(
    mut stream: TcpStream,
    token: &str,
    verbindung: &Verbindung,
    aufruf: impl FnOnce(Anfrage) -> Value,
) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut bytes = Vec::new();
    BufReader::new((&stream).take(MAX_REQUEST_BYTES + 1)).read_until(b'\n', &mut bytes)?;
    let antwort = if bytes.len() as u64 > MAX_REQUEST_BYTES || bytes.last() != Some(&b'\n') {
        fehler(
            "anfrage-ungueltig",
            "Die Anfrage ist unvollständig oder zu groß.",
        )
    } else if let Ok(anfrage) = serde_json::from_slice::<Anfrage>(&bytes) {
        let _zugriff = verbindung.zugriff.lock().expect("MCP-Zugriff vergiftet");
        if anfrage.token != token || verbindung.beendet.load(Ordering::Acquire) {
            fehler(
                "verbindung-getrennt",
                "Die KI-Verbindung ist getrennt oder nicht berechtigt.",
            )
        } else if anfrage.methode != "werkzeuge" && anfrage.methode != "aufruf" {
            fehler("anfrage-ungueltig", "Unbekannte lokale Anfrage.")
        } else {
            aufruf(anfrage)
        }
    } else {
        fehler("anfrage-ungueltig", "Die lokale Anfrage ist ungültig.")
    };
    serde_json::to_writer(&mut stream, &antwort)?;
    stream.write_all(b"\n")?;
    stream.shutdown(std::net::Shutdown::Write)?;

    // Unread oversized input can otherwise reset the Windows socket and truncate
    // the response. Drain after sending FIN, bounded by both bytes and time.
    let ende = Instant::now() + Duration::from_secs(1);
    let mut verbleibend = MAX_REQUEST_BYTES as usize;
    let mut rest = [0_u8; 8192];
    while verbleibend > 0 {
        let wartezeit = ende.saturating_duration_since(Instant::now());
        if wartezeit.is_zero() {
            break;
        }
        stream.set_read_timeout(Some(wartezeit))?;
        let laenge = verbleibend.min(rest.len());
        match stream.read(&mut rest[..laenge]) {
            Ok(0) => break,
            Ok(gelesen) => verbleibend -= gelesen,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    Ok(())
}

impl Verbindung {
    fn aufrufen(&self, sitzung: &WizardSitzung, name: &str, argumente: Value) -> Value {
        match name {
            "held_lesen" => {
                if argumente != json!({}) {
                    return fehler("eingabe-ungueltig", "held_lesen erwartet keine Parameter.");
                }
                ergebnis(sitzung.mcp_lesen())
            }
            "aenderung_pruefen" => {
                let eingabe = match serde_json::from_value::<McpPruefungseingabeDto>(argumente) {
                    Ok(e) => e,
                    Err(e) => return fehler("eingabe-ungueltig", &e.to_string()),
                };
                let antwort =
                    sitzung.mcp_aendern(eingabe.aenderung.clone(), &eingabe.basisrevision, true);
                if matches!(antwort, WizardAenderungsantwortDto::Fehler { .. }) {
                    return ergebnis(antwort);
                }
                let id = uuid::Uuid::now_v7().to_string();
                let mut pruefungen = self.pruefungen.lock().expect("MCP-Prüfungen vergiftet");
                pruefungen.retain(|p| p.basisrevision == eingabe.basisrevision);
                while pruefungen.len() >= MAX_PRUEFUNGEN {
                    pruefungen.pop_front();
                }
                pruefungen.push_back(GepruefteAenderung {
                    id: id.clone(),
                    basisrevision: eingabe.basisrevision.clone(),
                    aenderung: eingabe.aenderung,
                });
                let mut wert =
                    serde_json::to_value(antwort).expect("Wizard-Antwort serialisierbar");
                wert["pruefung_id"] = json!(id);
                wert["basisrevision"] = json!(eingabe.basisrevision);
                tool_ergebnis(wert, false)
            }
            "aenderung_uebernehmen" => {
                let eingabe = match serde_json::from_value::<McpUebernahmeeingabeDto>(argumente) {
                    Ok(e) => e,
                    Err(e) => return fehler("eingabe-ungueltig", &e.to_string()),
                };
                let mut pruefungen = self.pruefungen.lock().expect("MCP-Prüfungen vergiftet");
                let Some(index) = pruefungen.iter().position(|p| p.id == eingabe.pruefung_id)
                else {
                    return fehler("pruefung-fehlt", "Diese Prüfung fehlt, wurde bereits verwendet oder ist abgelaufen. Bitte erneut prüfen.");
                };
                let pruefung = pruefungen.remove(index).expect("Prüfung vorhanden");
                drop(pruefungen);
                ergebnis(sitzung.mcp_aendern(pruefung.aenderung, &pruefung.basisrevision, false))
            }
            _ => fehler("werkzeug-unbekannt", "Unbekanntes MCP-Werkzeug."),
        }
    }
}

fn ergebnis(antwort: WizardAenderungsantwortDto) -> Value {
    let ist_fehler = matches!(antwort, WizardAenderungsantwortDto::Fehler { .. });
    tool_ergebnis(
        serde_json::to_value(antwort).expect("Wizard-Antwort serialisierbar"),
        ist_fehler,
    )
}

fn tool_ergebnis(wert: Value, ist_fehler: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": wert.to_string() }], "structuredContent": wert, "isError": ist_fehler })
}

fn fehler(code: &str, meldung: &str) -> Value {
    tool_ergebnis(
        json!({ "status": "fehler", "fehler": { "code": code, "meldung": meldung } }),
        true,
    )
}

fn werkzeuge() -> Value {
    json!({ "tools": [
        {
            "name": "held_lesen", "title": "Held lesen",
            "description": "Liest den aktuellen Helden samt Sitzungsrevision, verfügbaren Formularoptionen, Punktesalden, offenen Entscheidungen und Regelmeldungen. Formularfelder sind vollständige Eingaben, keine Patches. Es werden keine Dateien geöffnet oder gespeichert.",
            "inputSchema": { "type": "object", "additionalProperties": false },
            "annotations": { "readOnlyHint": true, "idempotentHint": true, "openWorldHint": false }
        },
        {
            "name": "aenderung_pruefen", "title": "Änderung prüfen",
            "description": "Prüft die vollständige Änderung eines Schritts mit dem vorhandenen Regelkern, ohne den Helden zu verändern. Liefert eine einmalige pruefung_id, den vorausberechneten Helden und verworfene Folgeentscheidungen. basisrevision stammt aus held_lesen. Beachte die fachlichen Prüfmeldungen; bereit bedeutet keine Regelfreigabe. Nur explizit vorgegebene Würfelwerte und SL-Entscheidungen verwenden.",
            "inputSchema": schemars::schema_for!(McpPruefungseingabeDto),
            "annotations": { "readOnlyHint": true, "openWorldHint": false }
        },
        {
            "name": "aenderung_uebernehmen", "title": "Änderung übernehmen",
            "description": "Übernimmt genau die zuvor geprüfte Änderung in die laufende Anwendung. Die pruefung_id ist einmalig und an den geprüften Bearbeitungsstand gebunden. Bei zwischenzeitlichen Änderungen erneut lesen und prüfen. Die Oberfläche wird aktualisiert; die Heldendatei wird nicht gespeichert.",
            "inputSchema": schemars::schema_for!(McpUebernahmeeingabeDto),
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false }
        }
    ] })
}
