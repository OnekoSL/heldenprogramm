use super::*;

/// Ein ausdrücklicher Paketwechsel bindet bekannte IDs an die neue Version.
/// Historische Freigaben behalten ihren ursprünglichen Kontext im Protokoll.
/// Nicht mehr vorhandene IDs bleiben als Konflikt sichtbar; sie werden niemals
/// durch eine ähnlich benannte Auswahl ersetzt.
pub fn berechne_regelpaketwechsel(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Entwurfsabgleich, Regelenginefehler> {
    pruefe_auswertungseingabe(held, paket)?;
    let mut wert = serde_json::to_value(held).map_err(serialisierungsfehler)?;
    let index = serde_json::to_value(&paket.referenzindex).map_err(serialisierungsfehler)?;
    if let Some(felder) = wert.as_object_mut() {
        for (name, inhalt) in felder {
            if name != "entscheidungen" && name != "pruefergebnisse" {
                binde_referenzen(inhalt, &index);
            }
        }
    }
    let mut neu: Heldenentwurf = serde_json::from_value(wert).map_err(serialisierungsfehler)?;
    for sf in &mut neu.sonderfertigkeiten {
        let Some(id) = heldenreferenz_id(&sf.katalog) else {
            continue;
        };
        let Some(definition) = paket.kataloge.sonderfertigkeit.get(id) else {
            continue;
        };
        let Some(index) = paket.referenzindex.sonderfertigkeit.get(id) else {
            continue;
        };
        if let Some(Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id,
            anzeig_name,
            katalogversion,
            quelle,
        }) = &mut sf.variante
        {
            if let Some(variante) = definition.varianten.iter().find(|v| &v.id == id) {
                *anzeig_name = variante.anzeig_name.clone();
                *katalogversion = index.katalogversion.clone();
                *quelle = variante.quelle.clone();
            }
        }
    }
    if let Some(auswahlen) = &mut neu.auswahlen {
        for wahl in auswahlen
            .paketwahlen
            .iter_mut()
            .filter(|w| ist_ersatzverbilligungswahl(w))
        {
            let [parent] = wahl.gewaehlt.as_slice() else {
                continue;
            };
            let Some(parent) = heldenreferenz_id(parent) else {
                continue;
            };
            let Some(Katalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id,
                ..
            }) = &wahl.sonderfertigkeitsvariante
            else {
                continue;
            };
            if let Some(variante) = paket_sonderfertigkeiten::variantenreferenz(paket, parent, id) {
                wahl.sonderfertigkeitsvariante = Some(variante);
            }
            // Nicht mehr vorhandene Varianten bleiben bis zum Abgleich stehen;
            // dieser meldet den konkreten Verlust der Ersatzwahl.
        }
    }
    neu.sonderfertigkeiten.retain(|sf| {
        !ersatzverbilligung::ist_abgeleiteter_ersatzrabatt(sf, paket, neu.auswahlen.as_ref())
    });
    neu.regelprofil.spielleiterentscheidungen.clear();
    gleiche_heldenentwurf_nach_aenderung_ab(&neu, paket, Erstellungsschritt::Konzept)
}

fn serialisierungsfehler(error: serde_json::Error) -> Regelenginefehler {
    Regelenginefehler::Invariante {
        detail: format!("Paketwechsel konnte den Entwurf nicht übertragen: {error}"),
    }
}

fn binde_referenzen(wert: &mut serde_json::Value, index: &serde_json::Value) {
    if let Ok(Katalogreferenz::Aufgeloest { katalogart, id, .. }) =
        serde_json::from_value::<Katalogreferenz>(wert.clone())
    {
        let art = serde_json::to_value(katalogart).expect("Katalogart ist serialisierbar");
        if let Some(eintrag) = index
            .get(art.as_str().expect("Katalogart ist ein String"))
            .and_then(|katalog| katalog.get(id.as_str()))
        {
            for feld in ["anzeig_name", "katalogversion", "quelle"] {
                wert[feld] = eintrag[feld].clone();
            }
        }
        return;
    }
    match wert {
        serde_json::Value::Object(felder) => {
            for inhalt in felder.values_mut() {
                binde_referenzen(inhalt, index);
            }
        }
        serde_json::Value::Array(eintraege) => {
            for inhalt in eintraege {
                binde_referenzen(inhalt, index);
            }
        }
        _ => {}
    }
}
