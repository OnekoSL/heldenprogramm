use super::*;

pub const SPRACHBEGABUNG_ID: &str = "begabung-sprachen-und-schriften";

pub fn sprachbegabung(paket: &Regelpaket) -> Option<(&Merkmalseintrag, i32)> {
    let id = KatalogId::neu(SPRACHBEGABUNG_ID).expect("statische Katalog-ID");
    let definition = paket.kataloge.merkmal.get(&id)?;
    let ursprung = paket
        .referenzindex
        .merkmal
        .get(&id)?
        .ursprungs_schema_version?;
    let Wertausdruck::Ganzzahl { wert } = definition.gp_berechnung else {
        return None;
    };
    (paket.manifest.schema_version.wert() >= 20
        && ursprung.wert() >= 20
        && definition.art == Merkmalsart::Vorteil
        && definition.auspraegung == Merkmalsdefinitionauspraegung::Binaer
        && definition.auswahlstatus == Katalogauswahlstatus::Standard
        && definition.punktebereich.is_none()
        && definition.voraussetzungen.is_empty()
        && definition.wirkungen == [Merkmalswirkung::Sprachschriftbegabung]
        && wert > 0)
        .then_some((definition, wert))
}

pub fn merkmalshinweis_ursprung(paket: &Regelpaket, art: Katalogart, id: &KatalogId) -> bool {
    let index = match art {
        Katalogart::Profession => &paket.referenzindex.profession,
        Katalogart::Professionsvariante => &paket.referenzindex.professionsvariante,
        _ => return false,
    };
    index
        .get(id)
        .and_then(|e| e.ursprungs_schema_version)
        .is_some_and(|v| v.wert() >= 20)
}

pub(crate) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    let definition = sprachbegabung(paket).map(|(d, _)| d);
    for merkmal in paket.kataloge.merkmal.values() {
        if (merkmal.id.as_str() == SPRACHBEGABUNG_ID
            || merkmal
                .wirkungen
                .contains(&Merkmalswirkung::Sprachschriftbegabung))
            && definition != Some(merkmal)
        {
            validation::problem(
                probleme,
                "SPRACHBEGABUNG_DEFINITION_UNGUELTIG",
                &format!("/kataloge/merkmal/{}/wirkungen", merkmal.id.as_str()),
                &merkmal.quelle,
                "Die Sprach- und Schriftbegabung benötigt einen binären, frei wählbaren Vorteil mit festem GP-Preis ab Schema 20.",
            );
        }
    }
    for (art, eintraege) in [
        (Katalogart::Profession, &paket.kataloge.profession),
        (
            Katalogart::Professionsvariante,
            &paket.kataloge.professionsvariante,
        ),
    ] {
        for (id, eintrag) in eintraege {
            if !merkmalshinweis_ursprung(paket, art, id) {
                continue;
            }
            let direkte = eintrag
                .operationen
                .iter()
                .enumerate()
                .map(|(i, op)| (format!("operationen/{i}"), op, true));
            let bedingte = eintrag
                .kontextregeln
                .iter()
                .enumerate()
                .flat_map(|(i, regel)| {
                    [("dann", &regel.dann), ("sonst", &regel.sonst)]
                        .into_iter()
                        .flat_map(move |(zweig, ops)| {
                            ops.iter().enumerate().map(move |(j, op)| {
                                (format!("kontextregeln/{i}/{zweig}/{j}"), op, false)
                            })
                        })
                });
            for (pfad, operation, direkt) in direkte.chain(bedingte) {
                let gueltig = match operation {
                    Paketoperation::ReferenzHinzufuegen { ziel, referenz }
                        if ziel.ist_merkmalshinweis() =>
                    {
                        direkt
                            && match referenz {
                                RegeldatenKatalogreferenz::Aufgeloest {
                                    katalogart: Katalogart::Merkmal,
                                    id,
                                } => paket.kataloge.merkmal.contains_key(id),
                                RegeldatenKatalogreferenz::Ausstehend {
                                    katalogart: Katalogart::Merkmal,
                                    erwartete_id: Some(_),
                                    anzeig_name: name,
                                    ..
                                } => !name.trim().is_empty(),
                                _ => false,
                            }
                    }
                    Paketoperation::ReferenzEntfernen { ziel, .. }
                    | Paketoperation::SammlungErsetzen { ziel, .. }
                        if ziel.ist_merkmalshinweis() =>
                    {
                        false
                    }
                    _ => true,
                };
                if !gueltig {
                    let katalog = if art == Katalogart::Profession {
                        "profession"
                    } else {
                        "professionsvariante"
                    };
                    validation::problem(
                        probleme,
                        "MERKMALSHINWEIS_UNGUELTIG",
                        &format!("/kataloge/{katalog}/{}/{pfad}", id.as_str()),
                        &eintrag.quelle,
                        "Ein Merkmalshinweis benötigt eine aufgelöste oder benannte ausstehende Merkmalsreferenz.",
                    );
                }
            }
        }
    }
}

impl Sammlungsziel {
    pub fn ist_merkmalshinweis(self) -> bool {
        matches!(self, Self::EmpfohleneMerkmale | Self::UngeeigneteMerkmale)
    }
}
