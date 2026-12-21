use super::*;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Anforderungsstatus {
    Erfuellt,
    Offen,
    NichtErfuellt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Professionsanforderung {
    pub status: Anforderungsstatus,
    pub meldung: String,
    pub eigenschaft: Option<Eigenschaft>,
    pub spaeter_erfuellbar: bool,
}

/// Alle Ergebnisse gelten nur für denselben Entwurf und dieselbe Projektion.
/// Ein fachlicher Fehler in einem Bereich lässt die übrigen Auskünfte verfügbar.
pub struct Erstellungsvorgaben {
    pub vor_profession: Result<Heldenentwurf, Regelenginefehler>,
    pub ohne_freigaben: Result<Vec<Pruefergebnis>, Regelenginefehler>,
    pub sozialstatus: Result<(i32, i32), Regelenginefehler>,
    pub eigenschaften: Result<BTreeMap<Eigenschaft, i32>, Regelenginefehler>,
}

pub fn erstellungsvorgaben(held: &Heldenentwurf, paket: &Regelpaket) -> Erstellungsvorgaben {
    let geprueft = pruefe_auswertungseingabe(held, paket);
    Erstellungsvorgaben {
        vor_profession: geprueft
            .clone()
            .and_then(|()| zustand_vor_profession_geprueft(held, paket)),
        ohne_freigaben: geprueft.clone().and_then(|()| {
            let mut probe = held.clone();
            probe.regelprofil.spielleiterentscheidungen.clear();
            Ok(werte_geprueftes_paket_aus(&probe, paket, false)?
                .held
                .pruefergebnisse)
        }),
        sozialstatus: geprueft
            .clone()
            .and_then(|()| sozialstatusrahmen_geprueft(held, paket)),
        eigenschaften: geprueft.and_then(|()| eigenschaftsstartwerte_geprueft(held, paket)),
    }
}

pub fn eigenschaftsstartwerte(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<BTreeMap<Eigenschaft, i32>, Regelenginefehler> {
    pruefe_auswertungseingabe(held, paket)?;
    eigenschaftsstartwerte_geprueft(held, paket)
}

fn eigenschaftsstartwerte_geprueft(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<BTreeMap<Eigenschaft, i32>, Regelenginefehler> {
    let mut werte = alle_eigenschaften()
        .into_iter()
        .map(|e| (e, EIGENSCHAFT_BASIS_MINIMUM))
        .collect::<BTreeMap<_, _>>();
    if let Some(vorhanden) = &held.eigenschaften {
        for (e, wert) in vorhanden {
            werte.insert(*e, wert.basiswert.wert().round() as i32);
        }
    }
    let pfad = gewaehlter_professionspfad(held, paket);
    let voraussetzungen = voraussetzungen_im_pfad(paket, &pfad);
    for eigenschaft in alle_eigenschaften() {
        if held
            .eigenschaften
            .as_ref()
            .is_some_and(|werte| werte.contains_key(&eigenschaft))
        {
            continue;
        }
        if !voraussetzungen
            .iter()
            .any(|v| v.eigenschaft.map(regel_eigenschaft) == Some(eigenschaft))
        {
            continue;
        }
        for kandidat in EIGENSCHAFT_BASIS_MINIMUM..=EIGENSCHAFT_BASIS_MAXIMUM {
            let mut probe = held.clone();
            probe.eigenschaften = Some(
                werte
                    .iter()
                    .map(|(e, w)| {
                        let wert =
                            Fachzahl::neu(f64::from(if *e == eigenschaft { kandidat } else { *w }))
                                .expect("endlicher Basiswert");
                        (
                            *e,
                            Wertzustand {
                                basiswert: wert,
                                modifikatoren: Vec::new(),
                                endwert: wert,
                            },
                        )
                    })
                    .collect(),
            );
            let vorher = zustand_vor_profession_geprueft(&probe, paket)?;
            if werte_anforderungen(&vorher, paket, voraussetzungen.iter().copied())
                .iter()
                .filter(|a| a.eigenschaft == Some(eigenschaft))
                .all(|a| a.status == Anforderungsstatus::Erfuellt)
            {
                werte.insert(eigenschaft, kandidat);
                break;
            }
        }
    }
    // An impossible package must not manufacture illegal initial inputs. Its
    // unmet prerequisites remain visible in the ordinary requirement checks.
    if werte.values().sum::<i32>() > EIGENSCHAFTSSUMME_MAXIMUM {
        for (eigenschaft, wert) in &mut werte {
            if !held
                .eigenschaften
                .as_ref()
                .is_some_and(|werte| werte.contains_key(eigenschaft))
            {
                *wert = EIGENSCHAFT_BASIS_MINIMUM;
            }
        }
    }
    Ok(werte)
}

pub fn sozialstatusrahmen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<(i32, i32), Regelenginefehler> {
    pruefe_auswertungseingabe(held, paket)?;
    sozialstatusrahmen_geprueft(held, paket)
}

fn sozialstatusrahmen_geprueft(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<(i32, i32), Regelenginefehler> {
    let mut probe = held.clone();
    probe.sozialstatus.get_or_insert(Sozialstatus {
        profession_minimum: 0,
        kultur_maximum: None,
        profession_maximum: 0,
        effektives_maximum: 0,
        gewaehlt: 0,
        gp_kosten: 0,
    });
    let ausgewertet = werte_geprueftes_paket_aus(&probe, paket, false)?.held;
    let so = ausgewertet.sozialstatus.expect("SO gesetzt");
    Ok((so.profession_minimum, so.effektives_maximum))
}

/// Wertet ausschließlich die Pakete vor der Profession aus. Damit werden auch
/// kulturelle und bedingte Modifikatoren über dieselbe Paketlogik berücksichtigt.
pub fn zustand_vor_profession(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Heldenentwurf, Regelenginefehler> {
    pruefe_auswertungseingabe(held, paket)?;
    zustand_vor_profession_geprueft(held, paket)
}

pub(super) fn zustand_vor_profession_geprueft(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Heldenentwurf, Regelenginefehler> {
    let mut vorher = held.clone();
    if let Some(auswahlen) = &mut vorher.auswahlen {
        auswahlen.profession = None;
        auswahlen.professionsvarianten.clear();
        auswahlen.weitere_professionen.clear();
        auswahlen.paketwahlen.retain(|wahl| {
            matches!(
                referenz_katalogart(&wahl.ursprung),
                Katalogart::Rasse
                    | Katalogart::Rassenvariante
                    | Katalogart::Kultur
                    | Katalogart::Kulturvariante
            )
        });
    }
    Ok(werte_geprueftes_paket_aus(&vorher, paket, false)?.held)
}

/// `vorher` stammt aus `zustand_vor_profession`; es kann für die gesamte
/// Optionsliste wiederverwendet werden, ohne jeden Kandidaten neu auszuwerten.
pub fn professionsanforderungen(
    vorher: &Heldenentwurf,
    paket: &Regelpaket,
    profession: &Professionseintrag,
) -> Vec<Professionsanforderung> {
    werte_anforderungen(vorher, paket, profession.voraussetzungen.iter())
}

pub fn professionsanforderungen_im_pfad(
    vorher: &Heldenentwurf,
    paket: &Regelpaket,
    pfad: &[(Katalogart, KatalogId)],
) -> Vec<Professionsanforderung> {
    werte_anforderungen(vorher, paket, voraussetzungen_im_pfad(paket, pfad))
}

pub fn gewaehlter_professionspfad(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Vec<(Katalogart, KatalogId)> {
    let Some(auswahl) = &held.auswahlen else {
        return vec![];
    };
    let Some(basis) = auswahl.profession.as_ref() else {
        return vec![];
    };
    professionspfad_auswahl(basis, &auswahl.professionsvarianten, paket)
}

pub(super) fn professionspfad_auswahl(
    basis: &Katalogreferenz,
    varianten: &[Katalogreferenz],
    paket: &Regelpaket,
) -> Vec<(Katalogart, KatalogId)> {
    let Some(basis) = heldenreferenz_id(basis) else {
        return vec![];
    };
    let mut pfad = vec![(Katalogart::Profession, basis.clone())];
    for referenz in professionspfad::sortierte_professionsvarianten(varianten, paket) {
        let Some(id) = heldenreferenz_id(&referenz) else {
            continue;
        };
        if professionspaketpfad(paket, Katalogart::Professionsvariante, id).is_some_and(|kette| {
            kette[..kette.len() - 1]
                .iter()
                .all(|eltern| pfad.contains(eltern))
        }) {
            pfad.push((Katalogart::Professionsvariante, id.clone()));
        }
    }
    pfad
}

fn voraussetzungen_im_pfad<'a>(
    paket: &'a Regelpaket,
    pfad: &[(Katalogart, KatalogId)],
) -> Vec<&'a Professionsvoraussetzung> {
    let mut voraussetzungen = Vec::<(_, &Professionsvoraussetzung)>::new();
    for (art, id) in pfad {
        let katalog = if *art == Katalogart::Profession {
            &paket.kataloge.profession
        } else {
            &paket.kataloge.professionsvariante
        };
        let Some(profil) = katalog.get(id) else {
            continue;
        };
        if *art == Katalogart::Professionsvariante
            && profil.kostenart == Kostenart::Gesamt
            && paket
                .referenzindex
                .professionsvariante
                .get(id)
                .and_then(|e| e.ursprungs_schema_version)
                .is_some_and(|v| v.wert() >= 24)
        {
            if let Some(kette) = professionspaketpfad(paket, *art, id) {
                voraussetzungen.retain(|(ursprung, alt)| {
                    !kette[..kette.len() - 1].contains(ursprung)
                        || !profil.voraussetzungen.iter().any(|neu| {
                            neu.art == alt.art
                                && neu.eigenschaft == alt.eigenschaft
                                && neu.referenz == alt.referenz
                        })
                });
            }
        }
        voraussetzungen.extend(
            profil
                .voraussetzungen
                .iter()
                .map(|v| ((*art, id.clone()), v)),
        );
    }
    voraussetzungen.into_iter().map(|(_, v)| v).collect()
}

fn werte_anforderungen<'a>(
    vorher: &Heldenentwurf,
    paket: &Regelpaket,
    voraussetzungen: impl IntoIterator<Item = &'a Professionsvoraussetzung>,
) -> Vec<Professionsanforderung> {
    let kontext = Auswertungskontext {
        held: vorher,
        gewaehlt: kulturvarianten::wirksame_auswahl(vorher, paket),
        magiestatus: magiestatus(paket, vorher),
    };
    voraussetzungen
        .into_iter()
        .map(|v| {
            let eigenschaft = v.eigenschaft.map(regel_eigenschaft);
            let titel = match v.art {
                VoraussetzungArt::Eigenschaft => eigenschaft
                    .map(|e| format!("{e:?}"))
                    .unwrap_or_else(|| "Eigenschaft".into()),
                VoraussetzungArt::Sozialstatus => "Sozialstatus".into(),
                VoraussetzungArt::Geschlecht => "Geschlecht".into(),
                VoraussetzungArt::Rasse => "Rasse".into(),
                VoraussetzungArt::Kultur => "Kultur".into(),
                VoraussetzungArt::Vorteil => "Vorteil".into(),
                VoraussetzungArt::Nachteil => "Nachteil".into(),
                VoraussetzungArt::Magiestatus => "Magiestatus".into(),
                VoraussetzungArt::Ausschluss => "Ausschluss".into(),
                VoraussetzungArt::Sonstige => "Weitere Voraussetzung".into(),
            };
            let ergebnis = pruefe(v, &kontext, paket);
            let (status, detail) = match ergebnis {
                Ok((true, detail)) => (Anforderungsstatus::Erfuellt, detail),
                Ok((false, detail)) => (Anforderungsstatus::NichtErfuellt, detail),
                Err(Ausdrucksfehler::FehlenderWert(wert)) => (
                    Anforderungsstatus::Offen,
                    format!("{wert} noch nicht festgelegt"),
                ),
                Err(fehler) => (
                    Anforderungsstatus::NichtErfuellt,
                    format!("nicht auswertbar: {fehler:?}"),
                ),
            };
            Professionsanforderung {
                status,
                meldung: format!("{titel}: {detail}"),
                eigenschaft,
                spaeter_erfuellbar: matches!(
                    v.art,
                    VoraussetzungArt::Eigenschaft
                        | VoraussetzungArt::Sozialstatus
                        | VoraussetzungArt::Vorteil
                        | VoraussetzungArt::Nachteil
                        | VoraussetzungArt::Magiestatus
                ),
            }
        })
        .collect()
}

fn pruefe(
    v: &Professionsvoraussetzung,
    kontext: &Auswertungskontext<'_>,
    paket: &Regelpaket,
) -> Result<(bool, String), Ausdrucksfehler> {
    let soll = werte_ausdruck_aus(&v.sollwert, kontext)?;
    let ist = match v.art {
        VoraussetzungArt::Eigenschaft => werte_ausdruck_aus(
            &Wertausdruck::Eigenschaft {
                eigenschaft: v
                    .eigenschaft
                    .ok_or(Ausdrucksfehler::Typkonflikt("Eigenschaft fehlt"))?,
            },
            kontext,
        )?,
        VoraussetzungArt::Sozialstatus => werte_ausdruck_aus(&Wertausdruck::Sozialstatus, kontext)?,
        VoraussetzungArt::Geschlecht => werte_ausdruck_aus(&Wertausdruck::Geschlecht, kontext)?,
        VoraussetzungArt::Magiestatus => {
            if kontext.magiestatus.is_none() {
                Ausdruckswert::Text("nichtmagisch".into())
            } else {
                werte_ausdruck_aus(&Wertausdruck::Magiestatus, kontext)?
            }
        }
        VoraussetzungArt::Rasse
        | VoraussetzungArt::Kultur
        | VoraussetzungArt::Vorteil
        | VoraussetzungArt::Nachteil
        | VoraussetzungArt::Ausschluss => {
            let referenz = v
                .referenz
                .as_ref()
                .ok_or(Ausdrucksfehler::Typkonflikt("Katalogreferenz fehlt"))?;
            let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = referenz else {
                return Err(Ausdrucksfehler::Typkonflikt(
                    "Katalogreferenz ist nicht aufgelöst",
                ));
            };
            let enthalten =
                if v.art == VoraussetzungArt::Ausschluss && *katalogart == Katalogart::Merkmal {
                    kontext.gewaehlt.iter().any(|(art, wahl)| {
                        *art == *katalogart && aufnahmeausschluss_gilt(paket, id, wahl)
                    })
                } else {
                    kontext.gewaehlt.contains(&(*katalogart, id.clone()))
                };
            if matches!(
                v.operator,
                VoraussetzungOperator::Enthalten | VoraussetzungOperator::NichtEnthalten
            ) {
                let erwartet = v.operator == VoraussetzungOperator::Enthalten;
                return Ok((
                    enthalten == erwartet,
                    format!(
                        "{} {}",
                        id.as_str(),
                        if erwartet {
                            "erforderlich"
                        } else {
                            "nicht zulässig"
                        }
                    ),
                ));
            }
            if matches!(
                v.art,
                VoraussetzungArt::Vorteil | VoraussetzungArt::Nachteil
            ) && enthalten
            {
                werte_ausdruck_aus(
                    &Wertausdruck::Merkmalswert {
                        merkmal: referenz.clone(),
                    },
                    kontext,
                )?
            } else {
                Ausdruckswert::Zahl(f64::from(u8::from(enthalten)))
            }
        }
        VoraussetzungArt::Sonstige => {
            if let Ausdruckswert::Wahrheitswert(erfuellt) = soll {
                let meldung = match (&v.sollwert, erfuellt) {
                    (
                        Wertausdruck::Wenn {
                            bedingung,
                            dann,
                            sonst,
                        },
                        false,
                    ) if matches!(dann.as_ref(), Wertausdruck::Wahrheitswert { wert: true })
                        && matches!(
                            sonst.as_ref(),
                            Wertausdruck::Wahrheitswert { wert: false }
                        ) =>
                    {
                        zugang::beschreibe_bedingung(bedingung, kontext, paket)
                    }
                    _ => "typisierte Bedingung".into(),
                };
                return Ok((erfuellt, meldung));
            }
            return Err(Ausdrucksfehler::Typkonflikt(
                "Sonstige Voraussetzung benötigt einen Wahrheitswert",
            ));
        }
    };
    let erfuellt = match (&ist, &soll) {
        (Ausdruckswert::Zahl(ist), Ausdruckswert::Zahl(soll)) => {
            vergleiche_zahl(*ist, *soll, v.operator)
        }
        (Ausdruckswert::Text(ist), Ausdruckswert::Text(soll)) => match v.operator {
            VoraussetzungOperator::Gleich | VoraussetzungOperator::Enthalten => ist == soll,
            VoraussetzungOperator::NichtEnthalten => ist != soll,
            _ => {
                return Err(Ausdrucksfehler::Typkonflikt(
                    "Textvergleich benötigt Gleich oder Enthalten",
                ))
            }
        },
        _ => {
            return Err(Ausdrucksfehler::Typkonflikt(
                "Voraussetzungswerte haben verschiedene Typen",
            ))
        }
    };
    Ok((
        erfuellt,
        format!(
            "{} {} (aktuell {})",
            operator_text(v.operator),
            wert_text(&soll),
            wert_text(&ist)
        ),
    ))
}

fn wert_text(wert: &Ausdruckswert) -> String {
    match wert {
        Ausdruckswert::Zahl(wert) => wert.to_string(),
        Ausdruckswert::Text(wert) => wert.clone(),
        Ausdruckswert::Wahrheitswert(wert) => wert.to_string(),
    }
}

fn operator_text(operator: VoraussetzungOperator) -> &'static str {
    match operator {
        VoraussetzungOperator::Gleich => "genau",
        VoraussetzungOperator::Mindestens => "mindestens",
        VoraussetzungOperator::Hoechstens => "höchstens",
        VoraussetzungOperator::Enthalten => "enthält",
        VoraussetzungOperator::NichtEnthalten => "enthält nicht",
    }
}

fn referenz_katalogart(referenz: &Katalogreferenz) -> Katalogart {
    match referenz {
        Katalogreferenz::Aufgeloest { katalogart, .. }
        | Katalogreferenz::Ausstehend { katalogart, .. } => *katalogart,
    }
}
