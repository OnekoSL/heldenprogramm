use super::*;
use heldenprogramm_contracts::{
    RegelpaketdifferenzDto, RegelpaketoptionDto, Regelpaketreferenz, RegelpaketwechselDto,
};
use heldenprogramm_hero_storage::speichere_neue_heldendatei_atomar;
use heldenprogramm_rule_data::Regelpaketmanifest;
use heldenprogramm_rule_engine::berechne_regelpaketwechsel;
use std::io::{Read, Seek, SeekFrom};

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

// Nur zur Vorauswahl. Vor Vorschau, Übernahme und Öffnen prüft lade_paket
// weiterhin die vollständige Datei einschließlich der Prüfsumme.
pub(super) fn lese_manifest(pfad: &Path) -> Option<Regelpaketmanifest> {
    #[derive(serde::Deserialize)]
    struct Paketkopf {
        manifest: Regelpaketmanifest,
    }

    let mut datei = fs::File::open(pfad).ok()?;
    let meta = datei.metadata().ok()?;
    if !meta.is_file() || meta.len() > MAX_RULEPACK_BYTES {
        return None;
    }
    // Beim lokalen Paketbau steht das Manifest zwischen den großen Katalogen
    // und dem Referenzindex. Das Dateiende reicht im Normalfall aus.
    const ENDE: u64 = 2 * 1024 * 1024;
    if meta.len() > ENDE {
        datei.seek(SeekFrom::Start(meta.len() - ENDE)).ok()?;
        let mut ende = vec![0; ENDE as usize];
        datei.read_exact(&mut ende).ok()?;
        if let Some((_, rest)) = String::from_utf8_lossy(&ende).split_once("\n  \"manifest\": ") {
            if let Some(Ok(manifest)) = serde_json::Deserializer::from_str(rest)
                .into_iter::<Regelpaketmanifest>()
                .next()
            {
                return Some(manifest);
            }
        }
        datei.rewind().ok()?;
    }
    // Andere Reihenfolgen, kompakte Dateien und größere Referenzindizes.
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    datei
        .take(MAX_RULEPACK_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    serde_json::from_slice::<Paketkopf>(&bytes)
        .ok()
        .map(|kopf| kopf.manifest)
}

#[tauri::command(async)]
pub fn regelpaketoptionen(
    sitzung: tauri::State<'_, WizardSitzung>,
    fortschritt: tauri::ipc::Channel<(usize, usize)>,
) -> Result<Vec<RegelpaketoptionDto>, HeldendateiaktionsfehlerDto> {
    optionen(&sitzung, |stand| {
        let _ = fortschritt.send(stand);
    })
}

fn optionen(
    sitzung: &WizardSitzung,
    mut fortschritt: impl FnMut((usize, usize)),
) -> Result<Vec<RegelpaketoptionDto>, HeldendateiaktionsfehlerDto> {
    let (dir, aktiv) = {
        let guard = sitzung.zustand.lock().expect("Wizard-Sitzung vergiftet");
        let alt = guard.as_ref().ok_or_else(sitzungsfehler)?;
        (
            alt.paketverzeichnis.clone().ok_or_else(sitzungsfehler)?,
            alt.paket.manifest.clone(),
        )
    };
    let lesefehler = |e: std::io::Error| {
        dateiaktionsfehler(
            Heldendateiaktionsfehlercode::DateiNichtLesbar,
            e.to_string(),
            Some(&dir),
        )
    };
    let mut dateien = Vec::new();
    for eintrag in fs::read_dir(&dir).map_err(lesefehler)? {
        let eintrag = eintrag.map_err(lesefehler)?;
        if eintrag
            .file_name()
            .to_string_lossy()
            .ends_with(".rulepack.json")
        {
            dateien.push(eintrag);
        }
    }
    let anzahl = dateien.len();
    let mut ergebnis = Vec::new();
    for (index, eintrag) in dateien.into_iter().enumerate() {
        fortschritt((index + 1, anzahl));
        let Some(manifest) = lese_manifest(&eintrag.path()) else {
            continue;
        };
        if manifest.regelversion == aktiv.regelversion && manifest.pruefsumme != aktiv.pruefsumme {
            ergebnis.push(RegelpaketoptionDto {
                dateiname: eintrag.file_name().to_string_lossy().into_owned(),
                referenz: Regelpaketreferenz::aus_manifest(&manifest),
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
        || paket.manifest.regelversion != alt.paket.manifest.regelversion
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

#[tauri::command(async)]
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

#[tauri::command(async)]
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
        let ziel = optionen(&sitzung, |_| {}).unwrap().remove(0);
        (temp, sitzung, ziel)
    }

    #[test]
    fn paketliste_liest_manifest_ohne_kataloge_zu_laden_und_prueft_die_auswahl() {
        let (temp, sitzung, ziel) = vorbereitet();
        let pfad = temp.path().join(&ziel.dateiname);
        let mut paket: serde_json::Value =
            serde_json::from_slice(&fs::read(&pfad).unwrap()).unwrap();
        // Geänderter Inhalt mit unverändertem Manifest darf nie übernommen werden.
        paket["kataloge"]["rasse"]["mittellaender"]["anzeig_name"] =
            serde_json::json!("X".repeat(2 * 1024 * 1024));
        fs::write(&pfad, serde_json::to_vec_pretty(&paket).unwrap()).unwrap();
        fs::write(temp.path().join("defekt.rulepack.json"), b"kein JSON").unwrap();
        fs::write(
            temp.path().join("falsch.json"),
            serde_json::to_vec(&paket).unwrap(),
        )
        .unwrap();
        let mut stand = Vec::new();
        let liste = optionen(&sitzung, |s| {
            assert!(sitzung.zustand.try_lock().is_ok());
            stand.push(s);
        })
        .unwrap();
        assert_eq!(stand, [(1, 3), (2, 3), (3, 3)]);
        assert_eq!(liste.as_slice(), std::slice::from_ref(&ziel));
        let alt = sitzung.zustand.lock().unwrap().as_ref().unwrap().clone();
        assert!(vorbereiten(&alt, &ziel, &alt.revision.to_string()).is_err());
        assert_eq!(
            sitzung.zustand.lock().unwrap().as_ref().unwrap().snapshot,
            alt.snapshot
        );

        fs::write(&pfad, serde_json::to_vec(&paket).unwrap()).unwrap();
        assert_eq!(optionen(&sitzung, |_| {}).unwrap(), [ziel]);
        fs::File::create(&pfad)
            .unwrap()
            .set_len(MAX_RULEPACK_BYTES + 1)
            .unwrap();
        assert!(optionen(&sitzung, |_| {}).unwrap().is_empty());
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
