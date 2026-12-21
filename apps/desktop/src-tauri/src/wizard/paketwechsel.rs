use super::*;
use heldenprogramm_contracts::{
    RegelpaketdifferenzDto, RegelpaketoptionDto, Regelpaketreferenz, RegelpaketwechselDto,
};
use heldenprogramm_hero_storage::speichere_neue_heldendatei_atomar;
use heldenprogramm_rule_engine::berechne_regelpaketwechsel;

fn sitzungsfehler() -> HeldendateiaktionsfehlerDto {
    dateiaktionsfehler(
        Heldendateiaktionsfehlercode::SitzungNichtBereit,
        "Der Wizard ist noch nicht initialisiert.",
        None,
    )
}

fn pruefe_revision(
    alt: &Sitzungszustand,
    revision: &str,
) -> Result<(), HeldendateiaktionsfehlerDto> {
    if revision != alt.revision.to_string() {
        return Err(dateiaktionsfehler(
            Heldendateiaktionsfehlercode::VeralteteRevision,
            "Der Entwurf hat sich geändert. Bitte die Vergleichsvorschau erneut öffnen.",
            None,
        ));
    }
    Ok(())
}

fn paketpfad(alt: &Sitzungszustand, name: &str) -> Result<PathBuf, HeldendateiaktionsfehlerDto> {
    if name.contains(['/', '\\', ':']) || !name.ends_with(".rulepack.json") {
        return Err(dateiaktionsfehler(
            Heldendateiaktionsfehlercode::PfadUngueltig,
            "Bitte ein Regelpaket aus dem eingerichteten Paketverzeichnis wählen.",
            None,
        ));
    }
    alt.paketverzeichnis
        .as_ref()
        .map(|dir| dir.join(name))
        .ok_or_else(|| {
            dateiaktionsfehler(
                Heldendateiaktionsfehlercode::PfadUngueltig,
                "Es ist kein Regelpaketverzeichnis eingerichtet.",
                None,
            )
        })
}

#[tauri::command]
pub fn regelpaketoptionen(
    sitzung: tauri::State<'_, WizardSitzung>,
) -> Result<Vec<RegelpaketoptionDto>, HeldendateiaktionsfehlerDto> {
    let guard = sitzung.zustand.lock().expect("Wizard-Sitzung vergiftet");
    optionen(guard.as_ref().ok_or_else(sitzungsfehler)?)
}

fn optionen(
    alt: &Sitzungszustand,
) -> Result<Vec<RegelpaketoptionDto>, HeldendateiaktionsfehlerDto> {
    let dir = alt.paketverzeichnis.as_ref().ok_or_else(sitzungsfehler)?;
    let mut ergebnis = Vec::new();
    for eintrag in fs::read_dir(dir).map_err(|e| {
        dateiaktionsfehler(
            Heldendateiaktionsfehlercode::DateiNichtLesbar,
            e.to_string(),
            Some(dir),
        )
    })? {
        let eintrag = eintrag.map_err(|e| {
            dateiaktionsfehler(
                Heldendateiaktionsfehlercode::DateiNichtLesbar,
                e.to_string(),
                Some(dir),
            )
        })?;
        let dateiname = eintrag.file_name().to_string_lossy().into_owned();
        if !dateiname.ends_with(".rulepack.json") {
            continue;
        }
        // Defekte Dateien sind keine wählbaren Pakete. Beim Übernehmen werden
        // Datei und Fingerabdruck erneut geprüft.
        let Ok(paket) = lade_paket(Some(&eintrag.path())) else {
            continue;
        };
        if paket.manifest.regelversion == alt.paket.manifest.regelversion
            && paket.manifest.pruefsumme != alt.paket.manifest.pruefsumme
        {
            ergebnis.push(RegelpaketoptionDto {
                dateiname,
                referenz: Regelpaketreferenz::aus_manifest(&paket.manifest),
            });
        }
    }
    ergebnis.sort_by(|a, b| a.dateiname.cmp(&b.dateiname));
    Ok(ergebnis)
}

fn vorbereiten(
    alt: &Sitzungszustand,
    ziel: &RegelpaketoptionDto,
    revision: &str,
) -> Result<(Sitzungszustand, RegelpaketwechselDto), HeldendateiaktionsfehlerDto> {
    pruefe_revision(alt, revision)?;
    let pfad = paketpfad(alt, &ziel.dateiname)?;
    let paket = lade_paket(Some(&pfad)).map_err(|e| {
        dateiaktionsfehler(
            Heldendateiaktionsfehlercode::DateiUngueltig,
            e.meldung,
            Some(&pfad),
        )
    })?;
    if ziel.referenz != Regelpaketreferenz::aus_manifest(&paket.manifest)
        || paket.manifest.pruefsumme == alt.paket.manifest.pruefsumme
    {
        return Err(dateiaktionsfehler(Heldendateiaktionsfehlercode::RegelpaketAbweichend,
            "Das ausgewählte Paket wurde verändert oder ist bereits aktiv. Bitte die Paketliste neu laden.", Some(&pfad)));
    }
    let abgleich =
        berechne_regelpaketwechsel(&alt.snapshot.heldenentwurf, &paket).map_err(|e| {
            dateiaktionsfehler(
                Heldendateiaktionsfehlercode::Enginefehler,
                e.to_string(),
                None,
            )
        })?;
    let neu = Sitzungszustand {
        revision: alt.revision,
        paketverzeichnis: alt.paketverzeichnis.clone(),
        snapshot: projiziere_wizard(
            &abgleich.heldenentwurf,
            &paket,
            abgleich.verworfene_folgeentscheidungen,
        ),
        paket,
        bindung: None,
        ungespeichert: true,
        aus_sicherung: false,
        migrationen: Vec::new(),
    };
    let vorschau = RegelpaketwechselDto {
        basisrevision: revision.to_owned(),
        ziel: ziel.clone(),
        bisher: Regelpaketreferenz::aus_manifest(&alt.paket.manifest),
        differenzen: differenzen(&alt.snapshot.heldenentwurf, &neu.snapshot.heldenentwurf),
        erneute_freigaben: alt
            .snapshot
            .heldenentwurf
            .regelprofil
            .spielleiterentscheidungen
            .len(),
        snapshot: Box::new(snapshot_mit_revision(&neu)),
    };
    Ok((neu, vorschau))
}

fn differenzen(alt: &Heldenentwurf, neu: &Heldenentwurf) -> Vec<RegelpaketdifferenzDto> {
    let vorher = serde_json::to_value(alt).expect("Heldenentwurf ist serialisierbar");
    let nachher = serde_json::to_value(neu).expect("Heldenentwurf ist serialisierbar");
    vorher
        .as_object()
        .expect("Heldenentwurf ist ein Objekt")
        .iter()
        .filter(|(name, wert)| **wert != nachher[*name])
        .map(|(name, wert)| RegelpaketdifferenzDto {
            bereich: bezeichnung(name),
            vorher: lesbarer_wert(wert, 0),
            nachher: lesbarer_wert(&nachher[name], 0),
        })
        .collect()
}

fn bezeichnung(name: &str) -> String {
    match name {
        "auswahlen" => "Paketentscheidungen",
        "gp_konto" => "Generierungspunkte",
        "ap_konto" => "Abenteuerpunkte",
        "pruefergebnisse" => "Regelprüfung",
        "regelprofil" => "Regeln und aktive Freigaben",
        "entscheidungen" => "Freigabeprotokoll",
        "anzeig_name" => "Name",
        "katalogversion" => "Paketversion",
        "katalogart" => "Art",
        "ursprung_id" => "Herkunft",
        "regel_id" => "Regel",
        "quelle_id" => "Quelle",
        "gp_kosten" => "GP-Kosten",
        "saldo" => "Verbleibend",
        "spielleiterentscheidungen" => "Aktive Freigaben",
        "pruefbar" => "Prüfbar",
        "regelkonform" => "Regelkonform",
        "freigabe-erforderlich" => "Freigabe erforderlich",
        _ => return name.replace('_', " "),
    }
    .to_owned()
}

fn lesbarer_wert(wert: &serde_json::Value, tiefe: usize) -> String {
    let einzug = "  ".repeat(tiefe);
    match wert {
        serde_json::Value::Null => "nicht festgelegt".into(),
        serde_json::Value::Bool(wert) => if *wert { "ja" } else { "nein" }.into(),
        serde_json::Value::String(wert) => bezeichnung(wert),
        serde_json::Value::Number(wert) => wert.to_string(),
        serde_json::Value::Array(werte) if werte.is_empty() => "keine".into(),
        serde_json::Value::Array(werte) => werte
            .iter()
            .map(|wert| format!("\n{einzug}• {}", lesbarer_wert(wert, tiefe + 1)))
            .collect(),
        serde_json::Value::Object(felder) if felder.is_empty() => "keine".into(),
        serde_json::Value::Object(felder) => felder
            .iter()
            .map(|(name, wert)| {
                format!(
                    "\n{einzug}{}: {}",
                    bezeichnung(name),
                    lesbarer_wert(wert, tiefe + 1)
                )
            })
            .collect(),
    }
}

#[tauri::command]
pub fn vorschau_regelpaketwechsel(
    sitzung: tauri::State<'_, WizardSitzung>,
    ziel: RegelpaketoptionDto,
    basisrevision: String,
) -> Result<RegelpaketwechselDto, HeldendateiaktionsfehlerDto> {
    let guard = sitzung.zustand.lock().expect("Wizard-Sitzung vergiftet");
    vorbereiten(
        guard.as_ref().ok_or_else(sitzungsfehler)?,
        &ziel,
        &basisrevision,
    )
    .map(|(_, v)| v)
}

#[tauri::command]
pub fn uebernehme_regelpaketwechsel(
    app: tauri::AppHandle,
    sitzung: tauri::State<'_, WizardSitzung>,
    ziel: RegelpaketoptionDto,
    basisrevision: String,
    neuer_pfad: String,
) -> HeldendateiaktionDto {
    crate::mcp::trenne_mcp(&app);
    uebernehmen(&sitzung, &ziel, &basisrevision, Path::new(&neuer_pfad))
}

fn uebernehmen(
    sitzung: &WizardSitzung,
    ziel: &RegelpaketoptionDto,
    revision: &str,
    pfad: &Path,
) -> HeldendateiaktionDto {
    let mut guard = sitzung.zustand.lock().expect("Wizard-Sitzung vergiftet");
    let ausfuehren = || -> Result<Sitzungszustand, HeldendateiaktionsfehlerDto> {
        let alt = guard.as_ref().ok_or_else(sitzungsfehler)?;
        let (mut neu, _) = vorbereiten(alt, ziel, revision)?;
        let datei = Heldendatei::neu(neu.snapshot.heldenentwurf.clone(), &neu.paket.manifest)
            .map_err(|e| dateiaktionsfehler_von_heldendatei(e, Some(pfad)))?;
        let gespeichert = speichere_neue_heldendatei_atomar(pfad, &datei)
            .map_err(|e| speicherfehler(&e, Some(pfad)))?;
        neu.revision = naechste_revision();
        neu.bindung = Some(Dateibindung {
            pfad: pfad.to_owned(),
            fingerabdruck: gespeichert.fingerabdruck,
        });
        neu.ungespeichert = false;
        neu.aus_sicherung = false;
        neu.migrationen.clear();
        Ok(neu)
    };
    match ausfuehren() {
        Ok(neu) => {
            let antwort = bereit(&neu);
            *guard = Some(neu);
            antwort
        }
        Err(fehler) => HeldendateiaktionDto::Fehler { fehler },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use heldenprogramm_domain::KatalogId;

    fn vorbereitet() -> (tempfile::TempDir, WizardSitzung, RegelpaketoptionDto) {
        let temp = tempfile::tempdir().unwrap();
        let bytes = crate::wizard::tests::referenzpfad_testpaket();
        let altpfad = temp.path().join("alt.rulepack.json");
        fs::write(&altpfad, &bytes).unwrap();
        let mut neu: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        neu["manifest"]["paket_version"] = serde_json::json!("0.9.0-test.1");
        for katalog in neu["referenzindex"].as_object_mut().unwrap().values_mut() {
            for eintrag in katalog.as_object_mut().unwrap().values_mut() {
                eintrag["katalogversion"] = serde_json::json!("0.9.0-test.1");
            }
        }
        neu["kataloge"]["rasse"]["mittellaender"]["kosten"]["gp_angabe"] = serde_json::json!(7);
        neu["kataloge"]["rasse"]["mittellaender"]["kosten"]["effektive_gp"] = serde_json::json!(7);
        for variante in neu["kataloge"]["rassenvariante"]
            .as_object_mut()
            .unwrap()
            .values_mut()
        {
            if variante["kostenart"] == "aufschlag" {
                variante["effektive_gp"] =
                    serde_json::json!(7 + variante["gp_angabe"].as_i64().unwrap());
            }
        }
        crate::wizard::tests::signiere(&mut neu);
        fs::write(
            temp.path().join("neu.rulepack.json"),
            serde_json::to_vec(&neu).unwrap(),
        )
        .unwrap();
        lade_paket(Some(&temp.path().join("neu.rulepack.json"))).unwrap();
        let sitzung = WizardSitzung::default();
        assert!(matches!(
            sitzung.initialisiere(Some(altpfad)),
            WizardInitialisierungDto::Bereit { .. }
        ));
        let revision = sitzung
            .zustand
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .revision
            .to_string();
        let antwort = sitzung.aendern(
            WizardAenderungDto::Paketauswahl {
                auswahl: heldenprogramm_contracts::WizardPaketaenderungDto {
                    sonderfertigkeitsalternativen: Default::default(),
                    sonderfertigkeitsbenennungen: Default::default(),
                    bereich: heldenprogramm_contracts::WizardPaketbereich::Rasse,
                    eintrag: Some(heldenprogramm_contracts::WizardKatalogschluesselDto {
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
            },
            Some(&revision),
            false,
        );
        assert!(
            matches!(antwort, WizardAenderungsantwortDto::Bereit { .. }),
            "{antwort:?}"
        );
        let ziel = optionen(sitzung.zustand.lock().unwrap().as_ref().unwrap())
            .unwrap()
            .remove(0);
        (temp, sitzung, ziel)
    }

    #[test]
    fn paketwechsel_vorschau_ist_rein_und_speichert_ausschliesslich_eine_neue_datei() {
        let (temp, sitzung, ziel) = vorbereitet();
        let altpfad = temp.path().join("bisher.held.json");
        assert!(matches!(
            sitzung.speichern(Some(altpfad.clone())),
            HeldendateiaktionDto::Bereit { .. }
        ));
        let altbytes = fs::read(&altpfad).unwrap();
        let alt = sitzung.zustand.lock().unwrap().as_ref().unwrap().clone();
        let revision = alt.revision.to_string();
        let (_, vorschau) = vorbereiten(&alt, &ziel, &revision).unwrap();
        assert_eq!(
            sitzung.zustand.lock().unwrap().as_ref().unwrap().snapshot,
            alt.snapshot
        );
        assert_eq!(
            vorschau.snapshot.heldenentwurf.gp_konto.saldo,
            alt.snapshot.heldenentwurf.gp_konto.saldo - 7
        );
        assert!(vorschau
            .differenzen
            .iter()
            .any(|d| d.bereich == "Generierungspunkte"));
        assert!(
            matches!(uebernehmen(&sitzung, &ziel, &revision, &altpfad), HeldendateiaktionDto::Fehler { fehler } if fehler.code == Heldendateiaktionsfehlercode::ZielExistiert)
        );
        assert_eq!(fs::read(&altpfad).unwrap(), altbytes);
        assert_eq!(
            sitzung.zustand.lock().unwrap().as_ref().unwrap().snapshot,
            alt.snapshot
        );
        let neupfad = temp.path().join("neu.held.json");
        assert!(matches!(
            uebernehmen(&sitzung, &ziel, &revision, &neupfad),
            HeldendateiaktionDto::Bereit { .. }
        ));
        let gelesen = lade_heldendatei_von_pfad(&neupfad).unwrap();
        assert_eq!(gelesen.geladen.dokument.regelpaket(), Some(&ziel.referenz));
        assert_eq!(fs::read(&altpfad).unwrap(), altbytes);
        assert_ne!(
            sitzung
                .zustand
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .revision
                .to_string(),
            revision
        );
        assert!(matches!(
            sitzung.oeffnen(&Default::default(), altpfad, Dateiquelle::Hauptdatei),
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

    #[test]
    fn paketwechsel_weist_veraltete_vorschau_und_ausgetauschte_paketdatei_ab() {
        let (temp, sitzung, ziel) = vorbereitet();
        let alt = sitzung.zustand.lock().unwrap().as_ref().unwrap().clone();
        let revision = alt.revision.to_string();
        let neupfad = temp.path().join("neu.held.json");
        assert!(
            matches!(uebernehmen(&sitzung, &ziel, "veraltet", &neupfad), HeldendateiaktionDto::Fehler { fehler } if fehler.code == Heldendateiaktionsfehlercode::VeralteteRevision)
        );
        let paketpfad = temp.path().join(&ziel.dateiname);
        let mut wert: serde_json::Value =
            serde_json::from_slice(&fs::read(&paketpfad).unwrap()).unwrap();
        wert["kataloge"]["rasse"]["mittellaender"]["anzeig_name"] =
            serde_json::json!("Geänderte Bezeichnung");
        wert["referenzindex"]["rasse"]["mittellaender"]["anzeig_name"] =
            serde_json::json!("Geänderte Bezeichnung");
        crate::wizard::tests::signiere(&mut wert);
        fs::write(paketpfad, serde_json::to_vec(&wert).unwrap()).unwrap();
        assert!(
            matches!(uebernehmen(&sitzung, &ziel, &revision, &neupfad), HeldendateiaktionDto::Fehler { fehler } if fehler.code == Heldendateiaktionsfehlercode::RegelpaketAbweichend)
        );
        assert!(!neupfad.exists());
        assert_eq!(
            sitzung.zustand.lock().unwrap().as_ref().unwrap().snapshot,
            alt.snapshot
        );
    }
}
