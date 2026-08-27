use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use heldenprogramm_contracts::{
    WizardInitialisierungDto, WizardInitialisierungsfehlerDto, WizardInitialisierungsfehlercode,
    WizardPruefergebnisDto, WizardSchrittDto, WizardSchrittstatus, WizardSnapshotDto,
};
use heldenprogramm_domain::{
    Heldenentwurf, Pruefergebnis, Pruefschweregrad, Regelprofil, RegelprofilId,
};
use heldenprogramm_rule_data::{pruefe_regelpaket_bytes, Regelpaketprueffehler};
use heldenprogramm_rule_engine::{werte_heldenentwurf_aus, Erstellungsschritt, Regelenginefehler};

const RULEPACK_ENV: &str = "HELDENPROGRAMM_RULEPACK";
const MAX_RULEPACK_BYTES: u64 = 64 * 1024 * 1024;

pub struct WizardSitzung {
    snapshot: Mutex<Option<WizardSnapshotDto>>,
}

impl Default for WizardSitzung {
    fn default() -> Self {
        Self {
            snapshot: Mutex::new(None),
        }
    }
}

impl WizardSitzung {
    fn initialisiere(&self, pfad: Option<PathBuf>) -> WizardInitialisierungDto {
        if let Some(snapshot) = self
            .snapshot
            .lock()
            .expect("Wizard-Sitzung vergiftet")
            .clone()
        {
            return WizardInitialisierungDto::Bereit {
                snapshot: Box::new(snapshot),
            };
        }

        match lade_snapshot(pfad.as_deref()) {
            Ok(snapshot) => {
                *self.snapshot.lock().expect("Wizard-Sitzung vergiftet") = Some(snapshot.clone());
                WizardInitialisierungDto::Bereit {
                    snapshot: Box::new(snapshot),
                }
            }
            Err(fehler) => WizardInitialisierungDto::Fehler { fehler },
        }
    }
}

#[tauri::command]
pub fn initialisiere_wizard(sitzung: tauri::State<'_, WizardSitzung>) -> WizardInitialisierungDto {
    sitzung.initialisiere(env::var_os(RULEPACK_ENV).map(PathBuf::from))
}

fn lade_snapshot(
    pfad: Option<&Path>,
) -> Result<WizardSnapshotDto, WizardInitialisierungsfehlerDto> {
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

    let paket = pruefe_regelpaket_bytes(&bytes).map_err(|error| paketfehler(error, detail))?;
    let regelprofil = Regelprofil {
        id: RegelprofilId::neu("standard").expect("statische Regelprofil-ID ist gültig"),
        standardregeln_aktiv: true,
        optionale_regeln: Default::default(),
        spielleiterentscheidungen: Default::default(),
    };
    let entwurf = Heldenentwurf::neu(paket.manifest.regelversion.clone(), regelprofil);
    let entwurf = werte_heldenentwurf_aus(&entwurf, &paket).map_err(enginefehler)?;

    Ok(projiziere_snapshot(entwurf, &paket.manifest))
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
    use sha2::{Digest, Sha256};

    const NEUTRALES_PAKET: &[u8] =
        include_bytes!("../../../../crates/rule-engine/tests/fixtures/neutral.rulepack.json");

    fn paketdatei() -> tempfile::NamedTempFile {
        let datei = tempfile::NamedTempFile::new().unwrap();
        fs::write(datei.path(), NEUTRALES_PAKET).unwrap();
        datei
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
}
