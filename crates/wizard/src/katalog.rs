use super::*;
use heldenprogramm_contracts::*;
use heldenprogramm_domain::{Fertigkeitsart, Sonderfertigkeitsherkunft, Zahlungswaehrung};
use heldenprogramm_rule_engine::{
    aktive_paketwahlgruppen, ausdruecklicher_kulturunterpfad, ausgeschlossene_paketwahloptionen,
    gewaehlter_professionspfad, ist_gebundene_professionsvariante, professionsanforderungen,
    professionsanforderungen_im_pfad, Anforderungsstatus, Professionsanforderung,
};

fn schluessel(art: Katalogart, id: &KatalogId) -> WizardKatalogschluesselDto {
    WizardKatalogschluesselDto {
        katalogart: art,
        id: id.clone(),
    }
}

pub(super) fn ref_schluessel(referenz: &Katalogreferenz) -> Option<WizardKatalogschluesselDto> {
    match referenz {
        Katalogreferenz::Aufgeloest { katalogart, id, .. } => Some(schluessel(*katalogart, id)),
        _ => None,
    }
}

pub(super) fn daten_schluessel(
    referenz: &RegeldatenKatalogreferenz,
) -> Option<WizardKatalogschluesselDto> {
    match referenz {
        RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } => {
            Some(schluessel(*katalogart, id))
        }
        _ => None,
    }
}

fn feste_sonderfertigkeitswirkungen(
    held: &Heldenentwurf,
    bereich: WizardPaketbereich,
) -> impl Iterator<Item = String> + '_ {
    let herkunft = match bereich {
        WizardPaketbereich::Rasse => Sonderfertigkeitsherkunft::Rasse,
        WizardPaketbereich::Kultur => Sonderfertigkeitsherkunft::Kultur,
        WizardPaketbereich::Profession => Sonderfertigkeitsherkunft::Profession,
    };
    held.sonderfertigkeiten
        .iter()
        .enumerate()
        .filter(move |(_, sf)| sf.herkunft == herkunft)
        .filter_map(move |(ordinal, sf)| {
            let Katalogreferenz::Aufgeloest {
                id, anzeig_name, ..
            } = &sf.katalog
            else {
                return None;
            };
            let instanz = sf.instanz_id.as_str();
            match instanz.split_once(':') {
                Some(("paket-sf", vergabe))
                    if (vergabe == id.as_str()
                        || (herkunft == Sonderfertigkeitsherkunft::Profession
                            && sf.variante.is_some()))
                        && sf.erworben
                        && sf.zahlungswaehrung == Zahlungswaehrung::Enthalten =>
                {
                    let variante = match &sf.variante {
                        Some(Katalogreferenz::Aufgeloest { anzeig_name, .. }) => {
                            format!(" ({anzeig_name})")
                        }
                        _ => String::new(),
                    };
                    let status = if sf.einsetzbar {
                        ""
                    } else {
                        " (derzeit nicht einsetzbar)"
                    };
                    Some(format!(
                        "Enthaltene Sonderfertigkeit: {anzeig_name}{variante}{status}"
                    ))
                }
                Some((art @ ("paket-rabatt" | "paket-sf"), _))
                    if !sf.erworben
                        && (art == "paket-rabatt"
                            || (herkunft == Sonderfertigkeitsherkunft::Profession
                                && sf.variante.is_some())) =>
                {
                    let pfad = format!("/sonderfertigkeiten/{ordinal}");
                    if held.pruefergebnisse.iter().any(|ergebnis| {
                        ergebnis.code.as_str() == "SF_ERSATZVERBILLIGUNG_AUSSTEHEND"
                            && ergebnis.pfad.as_str() == pfad
                    }) {
                        return Some(format!("Ersatzverbilligung offen: {anzeig_name}"));
                    }
                    let preis = sf.effektive_gp_kosten.map_or_else(
                        || format!("{} AP", sf.effektive_ap_kosten),
                        |gp| format!("{gp} GP / {} AP", sf.effektive_ap_kosten),
                    );
                    Some(format!(
                        "Verbilligte Sonderfertigkeit: {anzeig_name} ({preis})"
                    ))
                }
                _ => None,
            }
        })
}

pub(super) fn grundoption(
    paket: &Regelpaket,
    key: WizardKatalogschluesselDto,
) -> Option<WizardPaketoptionDto> {
    let index = indexeintrag(paket, key.katalogart, &key.id)?;
    Some(WizardPaketoptionDto {
        profilpfad: Vec::new(),
        startzauber_vorschau: None,
        sonderfertigkeitsvarianten: Vec::new(),
        suchbegriffe: vec![key.id.as_str().replace('-', " ")],
        schluessel: key,
        anzeig_name: index.anzeig_name.clone(),
        kategorie: "Katalog".into(),
        basis_id: None,
        kosten_gp: None,
        status: WizardAuswahlstatus::Passend,
        gruende: Vec::new(),
        quelle: index.quelle.clone(),
    })
}

fn status(option: &mut WizardPaketoptionDto, auswahlstatus: Katalogauswahlstatus) {
    match auswahlstatus {
        Katalogauswahlstatus::Standard => {}
        Katalogauswahlstatus::Spielleiterentscheid | Katalogauswahlstatus::Spielleiterfreigabe => {
            option.status = WizardAuswahlstatus::FreigabeErforderlich;
            option
                .gruende
                .push("Spielleiterfreigabe erforderlich.".into());
        }
        Katalogauswahlstatus::Optional => {
            option.status = WizardAuswahlstatus::Gesperrt;
            option
                .gruende
                .push("Benötigt eine aktivierte optionale Regel.".into());
        }
        Katalogauswahlstatus::Ausstehend => {
            option.status = WizardAuswahlstatus::Gesperrt;
            option
                .gruende
                .push("Die Regeldaten sind noch unvollständig.".into());
        }
    }
}

fn zustand_der_anforderungen(
    option: &mut WizardPaketoptionDto,
    anforderungen: Vec<Professionsanforderung>,
) {
    for anforderung in anforderungen
        .into_iter()
        .filter(|a| a.status != Anforderungsstatus::Erfuellt)
    {
        if anforderung.status == Anforderungsstatus::NichtErfuellt
            && !anforderung.spaeter_erfuellbar
        {
            option.status = WizardAuswahlstatus::Gesperrt;
        } else if option.status == WizardAuswahlstatus::Passend {
            option.status = WizardAuswahlstatus::Offen;
        }
        if !option.gruende.contains(&anforderung.meldung) {
            option.gruende.push(anforderung.meldung);
        }
    }
}

// Noch nicht formalisierte Bedingungen sind bereits vor der Auswahl relevant.
// Ihre fachliche Prüfung und die Abschlussentscheidung bleiben im Fachkern.
fn offene_voraussetzungen(option: &mut WizardPaketoptionDto, beruf: &Professionseintrag) {
    for operation in &beruf.operationen {
        let Paketoperation::Ausstehend { detail, .. } = operation else {
            continue;
        };
        let Some(text) = detail.strip_prefix("Voraussetzungen:").map(str::trim) else {
            continue;
        };
        let hinweis = format!("Ungeprüfte Voraussetzung: {text}");
        if !text.is_empty() && !option.gruende.contains(&hinweis) {
            option.gruende.push(hinweis);
            if option.status == WizardAuswahlstatus::Passend {
                option.status = WizardAuswahlstatus::Offen;
            }
        }
    }
}

fn sf_wahlformular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    bereich: WizardPaketbereich,
) -> Vec<WizardSonderfertigkeitswahlDto> {
    heldenprogramm_rule_engine::paketsonderfertigkeitswahlen(held, paket)
        .unwrap_or_default()
        .into_iter()
        .filter(|w| match bereich {
            WizardPaketbereich::Rasse => w.zustand.herkunft == Sonderfertigkeitsherkunft::Rasse,
            WizardPaketbereich::Kultur => w.zustand.herkunft == Sonderfertigkeitsherkunft::Kultur,
            WizardPaketbereich::Profession => {
                w.zustand.herkunft == Sonderfertigkeitsherkunft::Profession
            }
        })
        .filter_map(|w| {
            let parent = referenz_id(&w.zustand.katalog)?;
            let definition = paket.kataloge.sonderfertigkeit.get(&katalog_id(parent))?;
            let ort_enthalten =
                heldenprogramm_rule_engine::enthaltene_ortskenntnis(&w.zustand, definition);
            Some(WizardSonderfertigkeitswahlDto {
                freie_auspraegung: w
                    .benannt
                    .then(|| {
                        definition.freie_auspraegung.as_ref().map(|hinweis| {
                            w.benennungshinweis
                                .filter(|zusatz| !zusatz.trim().is_empty())
                                .map_or_else(
                                    || hinweis.clone(),
                                    |zusatz| format!("{zusatz} {hinweis}"),
                                )
                        })
                    })
                    .flatten(),
                aktuelle_benennung: w.zustand.freie_auspraegung.clone(),
                reisebeleg_erlaubt: !ort_enthalten && definition.reisebeleg_erlaubt,
                instanz_id: w.zustand.instanz_id,
                titel: definition.anzeig_name.clone(),
                bindung_fest: w.bindung_fest,
                kontext: w.kontext.map(|(beschreibung, optionen)| {
                    WizardSonderfertigkeitskontextDto {
                        beschreibung,
                        optionen: optionen
                            .into_iter()
                            .map(|o| WizardKatalogoptionDto {
                                id: o.variante,
                                anzeig_name: o.bezeichnung,
                                quelle: o.quelle,
                            })
                            .collect(),
                    }
                }),
                vergabe: w.vergabe,
                erworben: w.zustand.erworben,
                aufenthalt_minimum_monate: definition.aufenthalt_monate.filter(|_| !ort_enthalten),
                aktueller_lernbeleg: w.zustand.lernbeleg,
                aktuelle_variante: w
                    .zustand
                    .variante
                    .as_ref()
                    .and_then(referenz_id)
                    .map(katalog_id),
                optionen: definition
                    .varianten
                    .iter()
                    .filter(|v| w.optionen.contains(&v.id))
                    .map(|v| WizardKatalogoptionDto {
                        id: v.id.clone(),
                        anzeig_name: v.anzeig_name.clone(),
                        quelle: v.quelle.clone(),
                    })
                    .collect(),
            })
        })
        .collect()
}

fn sf_alternativenformular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    bereich: WizardPaketbereich,
) -> Vec<WizardSonderfertigkeitsalternativeDto> {
    heldenprogramm_rule_engine::paketsonderfertigkeitsalternativen(held, paket)
        .unwrap_or_default()
        .into_iter()
        .filter(|w| match bereich {
            WizardPaketbereich::Rasse => w.herkunft == Sonderfertigkeitsherkunft::Rasse,
            WizardPaketbereich::Kultur => w.herkunft == Sonderfertigkeitsherkunft::Kultur,
            WizardPaketbereich::Profession => w.herkunft == Sonderfertigkeitsherkunft::Profession,
        })
        .map(|w| WizardSonderfertigkeitsalternativeDto {
            instanz_id: w.instanz_id,
            beschreibung: w.beschreibung,
            vergabe: Some(w.vergabe),
            aktuelle_wahl: w.aktuelle_wahl,
            erworben: w.erworben,
            quelle: w.quelle.clone(),
            optionen: w
                .optionen
                .into_iter()
                .filter_map(|o| {
                    let key = daten_schluessel(&o.sonderfertigkeit)?;
                    let sf = paket.kataloge.sonderfertigkeit.get(&key.id)?;
                    Some(WizardKatalogoptionDto {
                        id: o.id,
                        anzeig_name: sf.anzeig_name.clone(),
                        quelle: w.quelle.clone(),
                    })
                })
                .collect(),
        })
        .collect()
}

// Ein Pflichtprofil kann nach einem Kulturwechsel seinen eigenen
// Listeneintrag verlieren. Der Pfad über die Basis bleibt dann erhalten.
fn direktes_professionsprofil(held: &Heldenentwurf, paket: &Regelpaket, id: &KatalogId) -> bool {
    !ist_gebundene_professionsvariante(paket, id)
        && paket.kataloge.professionsvariante.get(id).is_some_and(|v| {
            v.paketrolle == Paketrolle::Variante
                || (v.paketrolle == Paketrolle::Pflichtprofil
                    && ausdruecklicher_kulturunterpfad(held, paket, id))
        })
}

pub(super) fn aktueller_entwurf(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    bereich: WizardPaketbereich,
) -> WizardPaketaenderungDto {
    let auswahlen = held.auswahlen.clone().unwrap_or_default();
    let (eintrag, varianten) = match bereich {
        WizardPaketbereich::Rasse => (auswahlen.rasse, auswahlen.rassenvarianten),
        WizardPaketbereich::Kultur => (auswahlen.kultur, auswahlen.kulturvarianten),
        WizardPaketbereich::Profession => (auswahlen.profession, auswahlen.professionsvarianten),
    };
    let mut eintrag = eintrag.as_ref().and_then(ref_schluessel);
    let varianten = varianten
        .iter()
        .filter_map(ref_schluessel)
        .collect::<Vec<_>>();
    let urspruenge = eintrag
        .iter()
        .chain(varianten.iter())
        .collect::<BTreeSet<_>>();
    let paketwahlen = auswahlen
        .paketwahlen
        .iter()
        .filter(|wahl| {
            !heldenprogramm_rule_engine::ist_besitzwahl(wahl)
                && !heldenprogramm_rule_engine::ist_ersatzverbilligungswahl(wahl)
        })
        .filter_map(|wahl| {
            let ursprung = ref_schluessel(&wahl.ursprung)?;
            urspruenge
                .contains(&ursprung)
                .then(|| WizardPaketentscheidungDto {
                    sonderfertigkeitsvariante: None,
                    ursprung,
                    wahlgruppen_id: wahl.wahlgruppen_id.clone(),
                    gewaehlt: wahl.gewaehlt.iter().filter_map(ref_schluessel).collect(),
                    punkteverteilung: wahl.punkteverteilung.clone(),
                })
        })
        .collect();
    if bereich == WizardPaketbereich::Rasse {
        if let Some(v) = varianten.iter().find(|v| {
            paket
                .kataloge
                .rassenvariante
                .get(&v.id)
                .is_some_and(|v| v.auswaehlbar_als_eintrag)
        }) {
            eintrag = Some(v.clone());
        }
    }
    if bereich == WizardPaketbereich::Profession {
        if let Some(id) = held
            .auswahlen
            .as_ref()
            .and_then(|a| a.professionshauptvariante.as_ref())
            .filter(|id| direktes_professionsprofil(held, paket, id))
        {
            if let Some(key) = varianten.iter().find(|v| &v.id == id) {
                eintrag = Some(key.clone());
            }
        }
    }
    let sf_angebote = sf_wahlformular(held, paket, bereich);
    WizardPaketaenderungDto {
        sonderfertigkeitsalternativen: sf_alternativenformular(held, paket, bereich)
            .into_iter()
            .map(|w| (w.instanz_id, w.aktuelle_wahl))
            .collect(),
        sonderfertigkeitsbenennungen: sf_angebote
            .clone()
            .into_iter()
            .filter(|w| w.freie_auspraegung.is_some())
            .map(|w| (w.instanz_id, w.aktuelle_benennung))
            .collect(),
        sonderfertigkeitsbelege: sf_angebote
            .clone()
            .into_iter()
            .filter(|w| w.aufenthalt_minimum_monate.is_some())
            .map(|w| (w.instanz_id, w.aktueller_lernbeleg))
            .collect(),
        sonderfertigkeitswahlen: sf_angebote
            .clone()
            .into_iter()
            .filter(|w| !w.bindung_fest && w.freie_auspraegung.is_none())
            .map(|w| (w.instanz_id, w.aktuelle_variante))
            .collect(),
        bereich,
        eintrag,
        varianten,
        paketwahlen,
        freigaben: Vec::new(),
        wuerfe: if bereich == WizardPaketbereich::Rasse {
            held.aussehen
                .iter()
                .flat_map(|a| {
                    a.wuerfe
                        .iter()
                        .map(|w| (w.tabelle_id.clone(), w.ergebnisse.clone()))
                })
                .collect()
        } else {
            BTreeMap::new()
        },
    }
}

#[cfg(test)]
fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    bereich: WizardPaketbereich,
) -> WizardPaketformularDto {
    paketformular(held, paket, bereich, &erstellungsvorgaben(held, paket))
}

fn titel_aus_id(id: &KatalogId) -> String {
    if id.as_str() == "groesse" {
        return "Größe".into();
    }
    let mut titel = id.as_str().replace('-', " ");
    if let Some(anfang) = titel.get_mut(..1) {
        anfang.make_ascii_uppercase();
    }
    titel
}

fn titel_fuer_talentwahl(
    gruppe: &Wahlgruppe,
    paket: &Regelpaket,
    mit_gruppentitel: bool,
) -> Option<String> {
    let Wertausdruck::Ganzzahl { wert } = gruppe.wert_je_wahl else {
        return None;
    };
    if gruppe.minimum != 1 || gruppe.maximum != 1 || gruppe.punktebudget.is_some() || wert <= 0 {
        return None;
    }
    let mut vorher = None;
    let mut gemischt = false;
    for option in &gruppe.optionen {
        let RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Fertigkeit,
            id,
        } = option
        else {
            return None;
        };
        let Fertigkeitseintrag::Talent { gruppe, .. } = paket.kataloge.fertigkeit.get(id)? else {
            return None;
        };
        gemischt |= vorher.replace(gruppe).is_some_and(|alt| alt != gruppe);
    }
    if gemischt {
        return Some(format!("Talent nach Wahl ({wert:+})"));
    }
    if !mit_gruppentitel {
        return None;
    }
    let titel = match vorher? {
        Talentgruppe::Schrift => "Weitere Schrift",
        Talentgruppe::Sprache => "Weitere Sprache",
        Talentgruppe::Handwerk => "Handwerk",
        _ => return None,
    };
    Some(format!("{titel} ({wert:+})"))
}

pub(super) fn paketformular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    bereich: WizardPaketbereich,
    vorgaben: &Erstellungsvorgaben,
) -> WizardPaketformularDto {
    let aktuell = aktueller_entwurf(held, paket, bereich);
    let basis_id = aktuell.eintrag.as_ref().map(|e| {
        if e.katalogart == Katalogart::Rassenvariante {
            paket
                .kataloge
                .rassenvariante
                .get(&e.id)
                .map(|v| v.basis_id.clone())
                .unwrap_or_else(|| e.id.clone())
        } else {
            e.id.clone()
        }
    });
    let mut optionen = Vec::new();
    let mut varianten = Vec::new();
    let mut profilsuche = Vec::new();
    let mut voraussetzungen = Vec::new();
    let vorher = vorgaben.vor_profession.as_ref().unwrap_or(held);
    match bereich {
        WizardPaketbereich::Rasse => {
            for (id, rasse) in &paket.kataloge.rasse {
                let Some(mut o) = grundoption(paket, schluessel(Katalogart::Rasse, id)) else {
                    continue;
                };
                o.kategorie = "Rassen".into();
                o.kosten_gp = Some(i32::from(rasse.kosten.effektive_gp));
                optionen.push(o);
            }
            for (id, variante) in &paket.kataloge.rassenvariante {
                let Some(mut o) = grundoption(paket, schluessel(Katalogart::Rassenvariante, id))
                else {
                    continue;
                };
                o.kategorie = "Rassenvarianten".into();
                o.basis_id = Some(variante.basis_id.clone());
                if variante.auswaehlbar_als_eintrag {
                    o.kosten_gp = Some(i32::from(variante.effektive_gp));
                    optionen.push(o.clone());
                }
                if basis_id.as_ref() == Some(&variante.basis_id) {
                    o.kosten_gp = Some(i32::from(variante.gp_angabe));
                    o.gruende.push(match variante.kostenart {
                        Kostenart::Aufschlag => "Aufschlag".into(),
                        Kostenart::Gesamt | Kostenart::Profilabhaengig => "Gesamtpreis".into(),
                    });
                    varianten.push(o);
                }
            }
        }
        WizardPaketbereich::Kultur => {
            for (id, kultur) in &paket.kataloge.kultur {
                let Some(mut o) = grundoption(paket, schluessel(Katalogart::Kultur, id)) else {
                    continue;
                };
                o.kategorie = "Kulturen".into();
                o.kosten_gp = match (&kultur.gp_kosten, held.geschlecht) {
                    (GpKosten::Fest { wert }, _) => Some(i32::from(*wert)),
                    (
                        GpKosten::Geschlechtsabhaengig {
                            weiblich,
                            maennlich,
                            divers,
                        },
                        Some(g),
                    ) => Some(i32::from(match g {
                        Geschlecht::Weiblich => *weiblich,
                        Geschlecht::Maennlich => *maennlich,
                        Geschlecht::Divers => *divers,
                    })),
                    _ => None,
                };
                optionen.push(o);
            }
            for (id, variante) in &paket.kataloge.kulturvariante {
                if aktuell
                    .eintrag
                    .as_ref()
                    .is_none_or(|e| e.id != variante.basis_id)
                {
                    continue;
                }
                let Some(mut o) = grundoption(paket, schluessel(Katalogart::Kulturvariante, id))
                else {
                    continue;
                };
                o.kategorie = "Kulturvarianten".into();
                o.basis_id = Some(variante.basis_id.clone());
                o.kosten_gp = Some(i32::from(variante.gp_aufschlag));
                varianten.push(o);
            }
        }
        WizardPaketbereich::Profession => {
            for (id, profession) in &paket.kataloge.profession {
                let Some(mut o) = grundoption(paket, schluessel(Katalogart::Profession, id)) else {
                    continue;
                };
                o.kategorie = if profession.magiepaket.is_some() {
                    "Magische Professionen"
                } else if profession.liturgiepaket.is_some() {
                    "Geweihte Professionen"
                } else if profession.ritualpaket.is_some() {
                    "Schamanische Professionen"
                } else {
                    "Weltliche Professionen"
                }
                .into();
                o.kosten_gp = match profession.gp_angabe {
                    GpAngabe::Fest { wert } => Some(i32::from(wert)),
                    _ => None,
                };
                zustand_der_anforderungen(
                    &mut o,
                    professionsanforderungen(vorher, paket, profession),
                );
                optionen.push(o);
            }
            let anzahl_grundoptionen = optionen.len();
            for id in paket.kataloge.professionsvariante.keys() {
                let direkt = direktes_professionsprofil(vorher, paket, id);
                let Some(pfad) = heldenprogramm_rule_engine::professionspaketpfad(
                    paket,
                    Katalogart::Professionsvariante,
                    id,
                ) else {
                    continue;
                };
                let Some(basis) = pfad.first().and_then(|(_, id)| {
                    optionen[..anzahl_grundoptionen]
                        .iter()
                        .find(|o| &o.schluessel.id == id)
                }) else {
                    continue;
                };
                let Some(mut o) =
                    grundoption(paket, schluessel(Katalogart::Professionsvariante, id))
                else {
                    continue;
                };
                o.kategorie = basis.kategorie.clone();
                o.basis_id = Some(basis.schluessel.id.clone());
                let mut kosten = None;
                let mut namen = Vec::new();
                for (art, id) in &pfad {
                    let p = if *art == Katalogart::Profession {
                        &paket.kataloge.profession[id]
                    } else {
                        &paket.kataloge.professionsvariante[id]
                    };
                    namen.push(p.anzeig_name.as_str());
                    if o.status != WizardAuswahlstatus::Gesperrt
                        && (*art != o.schluessel.katalogart || id != &o.schluessel.id)
                    {
                        status(&mut o, p.auswahlstatus);
                    }
                    if let GpAngabe::Fest { wert } = p.gp_angabe {
                        kosten = Some(if p.kostenart == Kostenart::Gesamt {
                            i32::from(wert)
                        } else {
                            kosten.unwrap_or_default() + i32::from(wert)
                        });
                    }
                }
                zustand_der_anforderungen(
                    &mut o,
                    professionsanforderungen_im_pfad(vorher, paket, &pfad),
                );
                o.kosten_gp = kosten;
                let titel = namen.join(" → ");
                if direkt {
                    o.suchbegriffe.push(titel);
                    optionen.push(o);
                } else {
                    // Die Suche nimmt denselben Weg über die Basis wie die
                    // manuelle Wahl, auch bei mehrstufig gebundenen Zweigen.
                    o.anzeig_name = titel;
                    o.profilpfad = pfad.iter().map(|(art, id)| schluessel(*art, id)).collect();
                    profilsuche.push(o);
                }
            }
            for (id, variante) in &paket.kataloge.professionsvariante {
                let basis = variante.basisreferenz.as_ref().and_then(daten_schluessel);
                if !basis.as_ref().is_some_and(|b| {
                    aktuell.eintrag.as_ref().is_some_and(|e| e.id == b.id)
                        || aktuell.varianten.iter().any(|e| e.id == b.id)
                        || held
                            .auswahlen
                            .as_ref()
                            .and_then(|a| a.profession.as_ref())
                            .and_then(ref_schluessel)
                            .is_some_and(|e| e.id == b.id)
                }) {
                    continue;
                }
                let Some(mut o) =
                    grundoption(paket, schluessel(Katalogart::Professionsvariante, id))
                else {
                    continue;
                };
                o.kategorie = if variante.paketrolle == Paketrolle::Pflichtprofil {
                    "Pflichtprofile"
                } else {
                    "Professionsvarianten"
                }
                .into();
                o.basis_id = basis.map(|b| b.id);
                o.kosten_gp = match variante.gp_angabe {
                    GpAngabe::Fest { wert } => Some(i32::from(wert)),
                    _ => None,
                };
                if let Some(pfad) = heldenprogramm_rule_engine::professionspaketpfad(
                    paket,
                    Katalogart::Professionsvariante,
                    id,
                ) {
                    if variante.kostenart == heldenprogramm_rule_data::Kostenart::Gesamt {
                        if let Some((_, rabatt)) = pfad.first().and_then(|(_, basis)| {
                            heldenprogramm_rule_engine::magiernachlass(held, paket, basis)
                        }) {
                            o.kosten_gp = o.kosten_gp.map(|preis| preis - rabatt);
                            o.gruende.push(format!("{rabatt} GP Nachlass für die magische Ausbildung sind berücksichtigt."));
                        }
                    }
                    zustand_der_anforderungen(
                        &mut o,
                        professionsanforderungen_im_pfad(vorher, paket, &pfad),
                    );
                }
                varianten.push(o);
            }
            voraussetzungen = professionsanforderungen_im_pfad(
                vorher,
                paket,
                &gewaehlter_professionspfad(held, paket),
            );
        }
    }
    for o in optionen
        .iter_mut()
        .chain(&mut varianten)
        .chain(&mut profilsuche)
    {
        let art = o.schluessel.katalogart;
        let id = &o.schluessel.id;
        let mut hinweise = heldenprogramm_rule_engine::rkp_zugangshinweise(vorher, paket, art, id);
        // Bei einer eigenständig angebotenen Rassenvariante gehört der Zugang
        // der Basis zur Auswahl. Die eigentliche Freigabe bleibt an die Basis gebunden.
        if let (Katalogart::Rassenvariante, Some(basis)) = (art, &o.basis_id) {
            hinweise.extend(heldenprogramm_rule_engine::rkp_zugangshinweise(
                vorher,
                paket,
                Katalogart::Rasse,
                basis,
            ));
        }
        for hinweis in hinweise {
            use heldenprogramm_rule_engine::RkpZugangsstatus;
            match hinweis.status {
                RkpZugangsstatus::Gesperrt => o.status = WizardAuswahlstatus::Gesperrt,
                RkpZugangsstatus::FreigabeErforderlich
                    if o.status != WizardAuswahlstatus::Gesperrt =>
                {
                    o.status = WizardAuswahlstatus::FreigabeErforderlich
                }
                RkpZugangsstatus::Offen if o.status == WizardAuswahlstatus::Passend => {
                    o.status = WizardAuswahlstatus::Offen
                }
                _ => {}
            }
            if !o.gruende.contains(&hinweis.meldung) {
                o.gruende.push(hinweis.meldung);
            }
        }
        if let (_, Some(m)) = heldenprogramm_rule_engine::rkp_auswahlprofil(paket, art, id) {
            o.kategorie = m.kategorie.clone();
            o.suchbegriffe.extend(m.suchbegriffe.clone());
        }
        let beruf = match art {
            Katalogart::Profession => paket.kataloge.profession.get(id),
            Katalogart::Professionsvariante => paket.kataloge.professionsvariante.get(id),
            _ => None,
        };
        if let Some(beruf) = beruf {
            offene_voraussetzungen(o, beruf);
            if let Some(regel) = &beruf.historische_ausbildung {
                ausbildungszeit::hinweis(o, regel, held);
            }
        }
    }
    fn sortierschluessel(
        o: &WizardPaketoptionDto,
    ) -> (u8, &str, &str, &WizardKatalogschluesselDto) {
        let gruppe = match o.status {
            WizardAuswahlstatus::Passend | WizardAuswahlstatus::FreigabeErforderlich => 0,
            WizardAuswahlstatus::Offen => 1,
            WizardAuswahlstatus::Gesperrt => 2,
        };
        (gruppe, &o.kategorie, &o.anzeig_name, &o.schluessel)
    }
    for liste in [&mut optionen, &mut varianten, &mut profilsuche] {
        liste.sort_by(|a, b| sortierschluessel(a).cmp(&sortierschluessel(b)));
    }
    let angebote = aktive_paketwahlgruppen(held, paket);
    let wahlgruppen = angebote
        .iter()
        .filter_map(|angebot| {
            let ursprung = ref_schluessel(&angebot.ursprung)?;
            if !aktuell
                .eintrag
                .iter()
                .chain(&aktuell.varianten)
                .any(|e| *e == ursprung)
                && held
                    .auswahlen
                    .as_ref()
                    .and_then(|a| match bereich {
                        WizardPaketbereich::Rasse => a.rasse.as_ref(),
                        WizardPaketbereich::Kultur => a.kultur.as_ref(),
                        WizardPaketbereich::Profession => a.profession.as_ref(),
                    })
                    .and_then(ref_schluessel)
                    .is_none_or(|e| e != ursprung)
            {
                return None;
            }
            let gruppe = &angebot.gruppe;
            let gesperrt = if matches!(ursprung.katalogart, Katalogart::Kultur | Katalogart::Kulturvariante)
                || gruppe.optionen.iter().any(|o| matches!(o, RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Zauber | Katalogart::Sonderfertigkeit, .. }))
            {
                ausgeschlossene_paketwahloptionen(held, &angebote, &ursprung.id, gruppe)
            } else {
                BTreeSet::new()
            };
            let aktuelle_wahl = aktuell
                .paketwahlen
                .iter()
                .find(|w| w.ursprung == ursprung && w.wahlgruppen_id == gruppe.id)
                .cloned()
                .unwrap_or_else(|| WizardPaketentscheidungDto {
                    sonderfertigkeitsvariante: None,
                    ursprung: ursprung.clone(),
                    wahlgruppen_id: gruppe.id.clone(),
                    gewaehlt: Vec::new(),
                    punkteverteilung: gruppe.punktebudget.map(|_| BTreeMap::new()),
                });
            let profil=paket.kataloge.professionsvariante.get(&ursprung.id);
            let lehre=profil.and_then(|e|e.historische_ausbildung.as_ref())
                .and_then(|r|r.regulaere_lehre.as_ref());
            // Im Formular auch die Optionen für eine noch nicht übernommene
            // Sprachwahl mitgeben. Die Regel-Engine prüft die fertige Eingabe.
            let schriftwahl=lehre.and_then(|l|l.fremdsprachenwahl.as_ref())
                .and_then(|w|w.passende_schrift.as_ref())
                .filter(|w|w.gruppe==gruppe.id)
                .and_then(|w|profil?.wahlgruppen.iter().find(|g|g.id==w.gruppe));
            let sprachwahl=lehre.and_then(|s|s.sprachwahl())
                .filter(|(id,_)|*id==&gruppe.id);
            let boni=profil.and_then(|e|e.talentboni(&gruppe.id));
            let titel = angebot.titel.clone().unwrap_or_else(|| {
                if boni.is_some(){
                    return "Talent nach Wahl".into();
                }
                if schriftwahl.is_some() {
                    if let Wertausdruck::Ganzzahl {wert}=gruppe.wert_je_wahl{
                        return format!("Passende Schrift zur Fremdsprache ({wert:+})");
                    }
                }
                let paar=lehre.and_then(|l|l.fremdsprachenwahl.as_ref())
                    .and_then(|w|w.zweite_fremdsprache.as_ref());
                if let (Some(zweite),Wertausdruck::Ganzzahl{wert})=(paar,&gruppe.wert_je_wahl) {
                    if sprachwahl.is_some() || &gruppe.id==zweite {
                        return format!("Fremdsprache ({wert:+}, ohne Mutter- und Zweitsprache)");
                    }
                }
                if sprachwahl.is_some() {
                    if let Wertausdruck::Ganzzahl {wert}=gruppe.wert_je_wahl{
                        return format!("Fremdsprache nach Wahl ({wert:+}, ohne Muttersprache)");
                    }
                }
                if ursprung.katalogart == Katalogart::Professionsvariante {
                    if let Some(titel) = titel_fuer_talentwahl(gruppe, paket,paar.is_some()) {
                        return titel;
                    }
                }
                let handwerkswahl = match ursprung.katalogart {
                    Katalogart::Kultur => !gruppe.ausschluss_wahlgruppen.is_empty(),
                    Katalogart::Profession => {
                        gruppe.minimum == 1
                            && gruppe.maximum == 1
                            && gruppe.punktebudget.is_none()
                            && matches!(gruppe.wert_je_wahl, Wertausdruck::Ganzzahl { wert } if wert > 0)
                    }
                    _ => false,
                };
                if handwerkswahl
                    && !gruppe.optionen.is_empty()
                    && gruppe.optionen.iter().all(|option| {
                        let Some(key) = daten_schluessel(option) else {
                            return false;
                        };
                        key.katalogart == Katalogart::Fertigkeit
                            && matches!(
                                paket.kataloge.fertigkeit.get(&key.id),
                                Some(Fertigkeitseintrag::Talent {
                                    gruppe: Talentgruppe::Handwerk,
                                    ..
                                })
                            )
                    })
                {
                    if let Wertausdruck::Ganzzahl { wert } = gruppe.wert_je_wahl {
                        return format!("Handwerk ({wert:+})");
                    }
                }
                titel_aus_id(&gruppe.id)
            });
            Some(WizardPaketwahlgruppeDto {
                titel,
                id: gruppe.id.clone(),
                minimum: gruppe.minimum,
                maximum: gruppe.maximum,
                verschieden: gruppe.verschieden,
                punktebudget: gruppe.punktebudget.map(i32::from),
                maximum_pro_option: gruppe.maximum_pro_option.map(i32::from),
                optionen: schriftwahl.unwrap_or(gruppe)
                    .optionen
                    .iter()
                    .filter_map(daten_schluessel)
                    .filter_map(|key| grundoption(paket, key))
                    .map(|mut option| {
                        if let Some(bonus)=boni.and_then(|b|b.get(&option.schluessel.id)){
                            option.anzeig_name.push_str(&format!(" ({bonus:+})"));
                        }
                        if let Some(hinweis)=sprachwahl.and_then(|(_,bedingungen)|bedingungen.get(&option.schluessel.id)) {
                            option.gruende.push(hinweis.clone());
                        }
                        if option.schluessel.katalogart == Katalogart::Zauber {
                            option.startzauber_vorschau = heldenprogramm_rule_engine::startzauber_vorschau(
                                held,
                                paket,
                                &ursprung.id,
                                gruppe,
                                &option.schluessel.id,
                            ).map(Box::new);
                        }
                        if gesperrt.contains(&option.schluessel.id) {
                            option.status = WizardAuswahlstatus::Gesperrt;
                            option.gruende.push(
                                if gruppe
                                    .ausgeschlossene_optionen
                                    .contains(&option.schluessel.id)
                                {
                                    "Diese Option ist für die Wahl ausgeschlossen."
                                } else {
                                    "Bereits in einer anderen Wahlgruppe gewählt."
                                }
                                .into(),
                            );
                        }
                        option
                    })
                    .collect(),
                ursprung,
                aktuelle_wahl,
            })
        })
        .collect();
    let wuerfe = if bereich == WizardPaketbereich::Rasse {
        heldenprogramm_rule_engine::aussehenswuerfe(held, paket)
            .into_iter()
            .map(|w| WizardWurfanforderungDto {
                id: w.id.clone(),
                titel: titel_aus_id(&w.id),
                anzahl: u8::try_from(w.seiten.len()).unwrap_or(u8::MAX),
                seiten: w.seiten.first().copied().unwrap_or(6),
                bonus: w.bonus,
                seiten_je_wurf: Some(w.seiten),
                aktuelle_ergebnisse: aktuell.wuerfe.get(&w.id).cloned().unwrap_or_default(),
            })
            .collect()
    } else {
        Vec::new()
    };
    let kategorie = match bereich {
        WizardPaketbereich::Rasse => "rasse",
        WizardPaketbereich::Kultur => "kultur",
        WizardPaketbereich::Profession => "profession",
    };
    let gp_kosten = aktuell.eintrag.as_ref().map(|_| {
        -held
            .gp_konto
            .buchungen
            .iter()
            .filter(|b| b.kategorie.starts_with(kategorie))
            .map(|b| b.betrag)
            .sum::<i32>()
    });
    let herkunft = match bereich {
        WizardPaketbereich::Rasse => Merkmalsherkunft::Rasse,
        WizardPaketbereich::Kultur => Merkmalsherkunft::Kultur,
        WizardPaketbereich::Profession => Merkmalsherkunft::Profession,
    };
    let mut wirkungen = held
        .vorteile
        .iter()
        .flatten()
        .chain(held.nachteile.iter().flatten())
        .filter(|m| m.herkunft == herkunft)
        .map(|m| match &m.katalog {
            Katalogreferenz::Aufgeloest { anzeig_name, .. } => {
                format!("Automatisches Merkmal: {anzeig_name}")
            }
            Katalogreferenz::Ausstehend { .. } => {
                "Automatisches Merkmal: Referenz noch offen".into()
            }
        })
        .collect::<Vec<_>>();
    wirkungen.extend(feste_sonderfertigkeitswirkungen(held, bereich));
    if bereich == WizardPaketbereich::Profession && aktuell.eintrag.is_some() {
        let lehrsprachen = heldenprogramm_rule_engine::gewaehlte_lehrsprachen(held, paket);
        for (id, talent) in held.talente.iter().flatten() {
            if talent.art != Fertigkeitsart::Talent {
                continue;
            }
            let Katalogreferenz::Aufgeloest { anzeig_name, .. } = &talent.katalog else {
                continue;
            };
            let startwert_vorher = vorher
                .talente
                .as_ref()
                .and_then(|werte| werte.get(id))
                .and_then(|wert| wert.startwert_aus_paketen)
                .unwrap_or(0);
            let aenderung = talent.startwert_aus_paketen.unwrap_or(0) - startwert_vorher;
            if lehrsprachen.contains(id) {
                let start = talent.startwert_aus_paketen.unwrap_or_default();
                wirkungen.push(format!(
                    "Lehrsprache {anzeig_name} · {startwert_vorher} {aenderung:+} = {start}"
                ));
            } else if aenderung != 0 {
                wirkungen.push(format!("Talent: {anzeig_name} {aenderung:+}"));
            }
        }
    }
    if bereich == WizardPaketbereich::Profession
        && gewaehlter_professionspfad(held, paket)
            .iter()
            .any(|(art, id)| {
                match art {
                    Katalogart::Profession => paket.kataloge.profession.get(id),
                    Katalogart::Professionsvariante => paket.kataloge.professionsvariante.get(id),
                    _ => None,
                }
                .is_some_and(|p| p.ritualpaket.is_some())
            })
    {
        if let Ok(rituale) = heldenprogramm_rule_engine::professionsrituale(held, paket) {
            for (art, angebote) in [
                ("Enthaltenes Ritual", rituale.enthalten),
                ("Verbilligtes Ritual", rituale.verbilligt),
            ] {
                wirkungen.extend(angebote.into_iter().filter_map(|ritual| match ritual {
                    Katalogreferenz::Aufgeloest { anzeig_name, .. } => {
                        Some(format!("{art}: {anzeig_name}"))
                    }
                    _ => None,
                }));
            }
        }
    }
    let ids = aktuell
        .eintrag
        .iter()
        .chain(&aktuell.varianten)
        .map(|e| e.id.as_str())
        .collect::<BTreeSet<_>>();
    for (e, w) in held.eigenschaften.iter().flatten() {
        for m in &w.modifikatoren {
            if ids.contains(m.ursprung_id.as_str()) {
                wirkungen.push(format!("{e:?}: {:+}", m.wert.wert()));
            }
        }
    }
    if let Some(so) = &held.sozialstatus {
        wirkungen.push(format!(
            "Sozialstatus nach gewählten Paketen: {} bis {}",
            so.profession_minimum, so.effektives_maximum
        ));
    }

    let gebundene_varianten = aktuell
        .eintrag
        .as_ref()
        .map(|eintrag| match eintrag.katalogart {
            Katalogart::Rassenvariante => vec![eintrag.clone()],
            Katalogart::Professionsvariante => heldenprogramm_rule_engine::professionspaketpfad(
                paket,
                eintrag.katalogart,
                &eintrag.id,
            )
            .unwrap_or_default()
            .into_iter()
            .skip(1)
            .map(|(art, id)| schluessel(art, &id))
            .collect(),
            _ => Vec::new(),
        })
        .unwrap_or_default();
    WizardPaketformularDto {
        profilsuche,
        historische_ausbildung: (bereich == WizardPaketbereich::Profession)
            .then(|| ausbildungszeit::formular(held, paket)).flatten(),
        sonderfertigkeitsalternativen: sf_alternativenformular(held, paket, bereich),
        sonderfertigkeitswahlen: sf_wahlformular(held, paket, bereich),
        kataloghinweis: (paket.manifest.schema_version.wert() < 8).then(|| "Dieses Regelpaket enthält bisher nur einen Ausschnitt der Rassen, Kulturen und Professionen. Auch die vorhandenen Paketwirkungen sind noch nicht vollständig übertragen.".into()),
        bereich,
        optionen,
        varianten,
        gebundene_varianten,
        wahlgruppen,
        wuerfe,
        voraussetzungen,
        wirkungen,
        gp_kosten,
        aktuelle_auswahl: aktuell,
        freigaben: freigaben_aus_ergebnissen(held, vorgaben.ohne_freigaben.as_deref().unwrap_or_default(), freigabepfad(bereich)),
    }
}

pub(super) fn anwenden(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    mut a: WizardPaketaenderungDto,
) -> Result<(), WizardAenderungsfehler> {
    // Ein regulärer Profilwechsel sendet noch Eingaben der vorherigen Slots.
    // Nur diese tatsächlich angebotenen Ursprünge dürfen dem anschließenden
    // strukturierten Abgleich zur Bestätigung vorgelegt werden.
    let alte_sf_angebote = sf_wahlformular(held, paket, a.bereich);
    let alte_alternativen = sf_alternativenformular(held, paket, a.bereich);
    let alte_sf_zustaende = heldenprogramm_rule_engine::paketsonderfertigkeitswahlen(held, paket)
        .map_err(enginefehler)?
        .into_iter()
        .filter(|w| {
            alte_sf_angebote
                .iter()
                .any(|a| a.instanz_id == w.zustand.instanz_id)
        })
        .map(|w| (w.zustand.instanz_id.clone(), w.zustand))
        .collect::<BTreeMap<_, _>>();
    let alte_paketwahlen = held
        .auswahlen
        .as_ref()
        .map(|a| {
            a.paketwahlen
                .iter()
                .filter(|wahl| !heldenprogramm_rule_engine::ist_ersatzverbilligungswahl(wahl))
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let key = a
        .eintrag
        .as_ref()
        .ok_or_else(|| eingabefehler("Bitte einen Eintrag wählen.", "/auswahlen"))?;
    let (basisart, variantenart) = match a.bereich {
        WizardPaketbereich::Rasse => (Katalogart::Rasse, Katalogart::Rassenvariante),
        WizardPaketbereich::Kultur => (Katalogart::Kultur, Katalogart::Kulturvariante),
        WizardPaketbereich::Profession => (Katalogart::Profession, Katalogart::Professionsvariante),
    };
    let mut varianten = a.varianten.clone();
    if a.bereich == WizardPaketbereich::Profession {
        if let Some(alt) = held
            .auswahlen
            .as_ref()
            .and_then(|a| a.professionshauptvariante.as_ref())
            .filter(|id| direktes_professionsprofil(held, paket, id))
        {
            if key.katalogart != Katalogart::Professionsvariante || &key.id != alt {
                varianten.retain(|v| &v.id != alt);
            }
        }
    }
    let basis = if key.katalogart == Katalogart::Rassenvariante
        && a.bereich == WizardPaketbereich::Rasse
    {
        let v = paket
            .kataloge
            .rassenvariante
            .get(&key.id)
            .filter(|v| v.auswaehlbar_als_eintrag)
            .ok_or_else(|| {
                eingabefehler(
                    "Diese Rassenvariante ist nicht eigenständig auswählbar.",
                    "/auswahlen/rasse",
                )
            })?;
        if !varianten.contains(key) {
            varianten.push(key.clone());
        }
        schluessel(Katalogart::Rasse, &v.basis_id)
    } else if key.katalogart == Katalogart::Professionsvariante
        && a.bereich == WizardPaketbereich::Profession
    {
        if !direktes_professionsprofil(held, paket, &key.id) {
            return Err(eingabefehler(
                "Dieses Profil muss innerhalb seiner Basis gewählt werden.",
                "/auswahlen/profession",
            ));
        }
        let pfad = heldenprogramm_rule_engine::professionspaketpfad(paket, key.katalogart, &key.id)
            .ok_or_else(|| {
                eingabefehler(
                    "Die Professionsvariante besitzt keine gültige Vererbungskette.",
                    "/auswahlen/profession",
                )
            })?;
        for (art, id) in pfad.iter().skip(1) {
            let v = schluessel(*art, id);
            if !varianten.contains(&v) {
                varianten.push(v);
            }
        }
        schluessel(pfad[0].0, &pfad[0].1)
    } else if key.katalogart == basisart {
        key.clone()
    } else {
        return Err(eingabefehler(
            "Der Eintrag gehört nicht zu diesem Auswahlschritt.",
            "/auswahlen",
        ));
    };
    let basisreferenz = referenz(paket, basis.katalogart, basis.id.as_str())?;
    if varianten.iter().any(|v| v.katalogart != variantenart)
        || varianten.iter().collect::<BTreeSet<_>>().len() != varianten.len()
    {
        return Err(eingabefehler(
            "Die Variantenliste enthält falsche Katalogarten oder doppelte Einträge.",
            "/auswahlen",
        ));
    }
    let variantenreferenzen = varianten
        .iter()
        .map(|v| referenz(paket, v.katalogart, v.id.as_str()))
        .collect::<Result<Vec<_>, _>>()?;
    let auswahlen = held.auswahlen.get_or_insert_with(Default::default);
    match a.bereich {
        WizardPaketbereich::Rasse => {
            auswahlen.rasse = Some(basisreferenz);
            auswahlen.rassenvarianten = variantenreferenzen;
        }
        WizardPaketbereich::Kultur => {
            auswahlen.kultur = Some(basisreferenz);
            auswahlen.kulturvarianten = variantenreferenzen;
        }
        WizardPaketbereich::Profession => {
            auswahlen.profession = Some(basisreferenz);
            auswahlen.professionsvarianten = variantenreferenzen;
            auswahlen.professionshauptvariante =
                (key.katalogart == Katalogart::Professionsvariante).then(|| key.id.clone());
        }
    }
    // Abhängige Wahlgruppen müssen gegen die gesamte vorgeschlagene Eingabe
    // geprüft werden, auch wenn Hauptwahl und Umverteilung gemeinsam kommen.
    let mut wahlkontext = held.clone();
    let kontextwahlen = &mut wahlkontext.auswahlen.as_mut().expect("gesetzt").paketwahlen;
    kontextwahlen.retain(|w| {
        !ref_schluessel(&w.ursprung)
            .is_some_and(|u| u.katalogart == basisart || u.katalogart == variantenart)
    });
    for wahl in &a.paketwahlen {
        if wahl.sonderfertigkeitsvariante.is_some() {
            return Err(eingabefehler(
                "Eine Sonderfertigkeitsvariante gehört nur zu einer Ersatzverbilligungswahl.",
                "/auswahlen/paketwahlen",
            ));
        }
        kontextwahlen.push(heldenprogramm_domain::Paketwahl {
            sonderfertigkeitsvariante: None,
            ursprung: referenz(paket, wahl.ursprung.katalogart, wahl.ursprung.id.as_str())?,
            wahlgruppen_id: wahl.wahlgruppen_id.clone(),
            gewaehlt: wahl
                .gewaehlt
                .iter()
                .map(|key| referenz(paket, key.katalogart, key.id.as_str()))
                .collect::<Result<_, _>>()?,
            punkteverteilung: wahl.punkteverteilung.clone(),
        });
    }
    let erlaubte = aktive_paketwahlgruppen(&wahlkontext, paket);
    let mut neu = Vec::new();
    let mut gesehen = BTreeSet::new();
    for wahl in a.paketwahlen {
        if !gesehen.insert((wahl.ursprung.clone(), wahl.wahlgruppen_id.clone())) {
            return Err(eingabefehler(
                "Eine Paketwahl wurde mehrfach angegeben.",
                "/auswahlen/paketwahlen",
            ));
        }
        if wahl.ursprung.katalogart != basisart && wahl.ursprung.katalogart != variantenart {
            return Err(eingabefehler(
                "Die Paketwahl gehört zu einem anderen Schritt.",
                "/auswahlen/paketwahlen",
            ));
        }
        let angebot = erlaubte.iter().find(|w| {
            ref_schluessel(&w.ursprung).as_ref() == Some(&wahl.ursprung)
                && w.gruppe.id == wahl.wahlgruppen_id
        });
        let Some(angebot) = angebot else {
            let alt = alte_paketwahlen.iter().find(|w| {
                ref_schluessel(&w.ursprung).as_ref() == Some(&wahl.ursprung)
                    && w.wahlgruppen_id == wahl.wahlgruppen_id
                    && w.gewaehlt
                        .iter()
                        .filter_map(ref_schluessel)
                        .collect::<Vec<_>>()
                        == wahl.gewaehlt
                    && w.punkteverteilung == wahl.punkteverteilung
            });
            if let Some(alt) = alt {
                neu.push(alt.clone());
                continue;
            }
            return Err(eingabefehler(
                "Die Paketwahl gehört nicht zur aktuellen Auswahl.",
                "/auswahlen/paketwahlen",
            ));
        };
        let unveraendert = alte_paketwahlen.iter().any(|alt| {
            ref_schluessel(&alt.ursprung).as_ref() == Some(&wahl.ursprung)
                && alt.wahlgruppen_id == wahl.wahlgruppen_id
                && alt
                    .gewaehlt
                    .iter()
                    .filter_map(ref_schluessel)
                    .collect::<Vec<_>>()
                    == wahl.gewaehlt
                && alt.punkteverteilung == wahl.punkteverteilung
        });
        // Eine zuvor gültige abhängige Schrift darf nach dem Sprachwechsel
        // zunächst stehen bleiben. Der Abgleich meldet ihren Verlust zur Bestätigung.
        if !unveraendert
            && wahl.gewaehlt.iter().any(|key| {
                !angebot
                    .gruppe
                    .optionen
                    .iter()
                    .filter_map(daten_schluessel)
                    .any(|o| o == *key)
            })
        {
            return Err(eingabefehler(
                "Die gewählte Option gehört nicht zur Wahlgruppe.",
                "/auswahlen/paketwahlen",
            ));
        }
        neu.push(heldenprogramm_domain::Paketwahl {
            sonderfertigkeitsvariante: None,
            ursprung: angebot.ursprung.clone(),
            wahlgruppen_id: wahl.wahlgruppen_id,
            gewaehlt: wahl
                .gewaehlt
                .iter()
                .map(|key| referenz(paket, key.katalogart, key.id.as_str()))
                .collect::<Result<_, _>>()?,
            punkteverteilung: wahl.punkteverteilung,
        });
    }
    let auswahlen = held.auswahlen.as_mut().expect("gesetzt");
    if a.bereich == WizardPaketbereich::Profession {
        neu.extend(
            auswahlen
                .paketwahlen
                .iter()
                .filter(|wahl| heldenprogramm_rule_engine::ist_besitzwahl(wahl))
                .cloned(),
        );
    }
    auswahlen.paketwahlen.retain(|wahl| {
        heldenprogramm_rule_engine::ist_ersatzverbilligungswahl(wahl)
            || !ref_schluessel(&wahl.ursprung)
                .is_some_and(|u| u.katalogart == basisart || u.katalogart == variantenart)
    });
    auswahlen.paketwahlen.extend(neu);
    if a.bereich == WizardPaketbereich::Rasse {
        held.aussehen = Some(Aussehenszustand {
            wuerfe: a
                .wuerfe
                .into_iter()
                .map(|(tabelle_id, ergebnisse)| Aussehenswurf {
                    tabelle_id,
                    ergebnisse,
                })
                .collect(),
            tabellenwerte: BTreeMap::new(),
            groesse_cm: None,
            gewicht_stein: None,
        });
    }
    let alternativen = sf_alternativenformular(held, paket, a.bereich);
    for (instanz, wahl) in &a.sonderfertigkeitsalternativen {
        let alt = alte_alternativen.iter().find(|w| &w.instanz_id == instanz);
        if !alternativen.iter().any(|w| &w.instanz_id == instanz) {
            if alt.is_some_and(|w| &w.aktuelle_wahl == wahl) {
                continue;
            }
            return Err(eingabefehler(
                "Die SF-Alternative gehört nicht zu diesem Paketbereich.",
                "/sonderfertigkeiten",
            ));
        }
        heldenprogramm_rule_engine::waehle_paketsonderfertigkeitsalternative(
            held,
            paket,
            instanz,
            wahl.as_ref(),
        )
        .map_err(|e| eingabefehler(&e, "/sonderfertigkeiten"))?;
        if alt.is_some_and(|w| &w.aktuelle_wahl != wahl && w.aktuelle_wahl.is_some()) {
            if let Some(alt) = alte_sf_angebote.iter().find(|s| &s.instanz_id == instanz) {
                if a.sonderfertigkeitswahlen.get(instanz) == Some(&alt.aktuelle_variante) {
                    a.sonderfertigkeitswahlen.remove(instanz);
                }
                if a.sonderfertigkeitsbenennungen.get(instanz) == Some(&alt.aktuelle_benennung) {
                    a.sonderfertigkeitsbenennungen.remove(instanz);
                }
                if a.sonderfertigkeitsbelege.get(instanz) == Some(&alt.aktueller_lernbeleg) {
                    a.sonderfertigkeitsbelege.remove(instanz);
                }
            }
        }
    }
    let angebote = sf_wahlformular(held, paket, a.bereich);
    // Beim Ortswechsel sendet die Oberfläche auch für belegfreie Plätze
    // ein leeres Feld. Die Änderung der Ausprägung entfernt den alten Beleg.
    a.sonderfertigkeitsbelege.retain(|instanz, beleg| {
        beleg.is_some()
            || !angebote
                .iter()
                .any(|w| w.instanz_id == *instanz && w.aufenthalt_minimum_monate.is_none())
    });
    let mut ausgewertet =
        heldenprogramm_rule_engine::werte_heldenentwurf_aus(held, paket).map_err(enginefehler)?;
    for (instanz, variante) in a.sonderfertigkeitswahlen {
        if variante.is_none()
            && alternativen.iter().any(|w| w.instanz_id == instanz)
            && !angebote.iter().any(|w| w.instanz_id == instanz)
        {
            continue;
        }
        let Some(angebot) = angebote
            .iter()
            .chain(&alte_sf_angebote)
            .find(|w| w.instanz_id == instanz)
        else {
            return Err(eingabefehler(
                "Die Sonderfertigkeitswahl gehört nicht zur aktuellen Paketvergabe.",
                "/sonderfertigkeiten",
            ));
        };
        if angebot.bindung_fest && variante.is_none() {
            return Err(eingabefehler(
                "Die feste Ausprägung der Paketvergabe darf nicht gelöscht werden.",
                "/sonderfertigkeiten",
            ));
        }
        if angebot.freie_auspraegung.is_some() {
            if variante.is_none() {
                continue;
            }
            return Err(eingabefehler(
                "Diese Auswahl verlangt eine benannte Ausprägung.",
                "/sonderfertigkeiten",
            ));
        }
        if !ausgewertet
            .sonderfertigkeiten
            .iter()
            .any(|s| s.instanz_id == instanz)
        {
            if variante.is_none() {
                continue;
            }
            if let Some(alt) = alte_sf_zustaende.get(&instanz) {
                ausgewertet.sonderfertigkeiten.push(alt.clone());
            }
        }
        let referenz = if let Some(id) = variante {
            let option = angebot.optionen.iter().find(|o| o.id == id).or_else(|| {
                // Beim Profilwechsel trägt das Formular noch den zuvor
                // angebotenen Kontext. Die Engine erhält ihn als Konflikt,
                // bis der Nutzer bewusst eine passende Ausprägung wählt.
                angebot.kontext.as_ref().and_then(|_| {
                    alte_sf_angebote
                        .iter()
                        .find(|w| w.instanz_id == instanz && w.kontext.is_some())
                        .and_then(|w| w.optionen.iter().find(|o| o.id == id))
                })
            });
            if let Some(option) = option {
                let sf = ausgewertet
                    .sonderfertigkeiten
                    .iter()
                    .find(|sf| sf.instanz_id == instanz)
                    .expect("projizierte Vergabe");
                let version = match &sf.katalog {
                    Katalogreferenz::Aufgeloest { katalogversion, .. } => katalogversion.clone(),
                    _ => unreachable!(),
                };
                Some(Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Sonderfertigkeit,
                    id,
                    anzeig_name: option.anzeig_name.clone(),
                    katalogversion: version,
                    quelle: option.quelle.clone(),
                })
            } else if let Some(alt) = alte_sf_zustaende
                .get(&instanz)
                .and_then(|s| s.variante.as_ref())
                .filter(|v| angebot.kontext.is_some() && referenz_id(v) == Some(id.as_str()))
            {
                // Auch ein bereits gespeicherter Konflikt muss erneut
                // projizierbar bleiben; neue unangebotene IDs bleiben verboten.
                Some(alt.clone())
            } else {
                return Err(eingabefehler(
                    "Die Variante gehört nicht zur angebotenen Sonderfertigkeitswahl.",
                    "/sonderfertigkeiten",
                ));
            }
        } else {
            None
        };
        let sf = ausgewertet
            .sonderfertigkeiten
            .iter_mut()
            .find(|sf| sf.instanz_id == instanz)
            .expect("projizierte Vergabe");
        if alternativen.iter().any(|w| w.instanz_id == instanz)
            && sf.erworben
            && sf.zahlungswaehrung != Zahlungswaehrung::Enthalten
            && sf.variante.as_ref().and_then(referenz_id) != referenz.as_ref().and_then(referenz_id)
        {
            return Err(eingabefehler(
                "Eine erworbene Ausprägung dieses Angebots kann nicht umgewählt werden.",
                "/sonderfertigkeiten",
            ));
        }
        if sf.variante.as_ref().and_then(referenz_id) != referenz.as_ref().and_then(referenz_id)
            && !a.sonderfertigkeitsbelege.contains_key(&instanz)
        {
            // Ein Beleg gehört zur konkreten Ausprägung. Eine frühere Angabe
            // beweist keinen Aufenthalt am neu gewählten Ort/Gelände.
            sf.lernbeleg = None;
        }
        sf.variante = referenz;
    }
    for (instanz, name) in a.sonderfertigkeitsbenennungen {
        if name.is_none()
            && alternativen.iter().any(|w| w.instanz_id == instanz)
            && !angebote
                .iter()
                .any(|w| w.instanz_id == instanz && w.freie_auspraegung.is_some())
        {
            continue;
        }
        let angebot = angebote
            .iter()
            .chain(&alte_sf_angebote)
            .find(|w| w.instanz_id == instanz && w.freie_auspraegung.is_some())
            .ok_or_else(|| {
                eingabefehler(
                    "Die benannte Ausprägung gehört nicht zu diesem Paketplatz.",
                    "/sonderfertigkeiten",
                )
            })?;
        let name = name.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
        if name
            .as_ref()
            .is_some_and(|s| s.chars().count() > 200 || s.chars().any(char::is_control))
        {
            return Err(eingabefehler(
                "Die Ausprägung benötigt einen Namen mit höchstens 200 Zeichen ohne Steuerzeichen.",
                "/sonderfertigkeiten",
            ));
        }
        let Some(sf) = ausgewertet
            .sonderfertigkeiten
            .iter_mut()
            .find(|s| s.instanz_id == instanz)
        else {
            if name.is_none() {
                continue;
            }
            return Err(eingabefehler(
                "Der Paketplatz ist nicht mehr wirksam.",
                "/sonderfertigkeiten",
            ));
        };
        if sf.freie_auspraegung != name {
            if sf.erworben && sf.zahlungswaehrung != Zahlungswaehrung::Enthalten {
                return Err(eingabefehler(
                    "Eine erworbene Ortsausprägung kann nicht umbenannt werden.",
                    "/sonderfertigkeiten",
                ));
            }
            sf.lernbeleg = None;
            if a.sonderfertigkeitsbelege.get(&instanz) == Some(&angebot.aktueller_lernbeleg) {
                a.sonderfertigkeitsbelege.remove(&instanz);
            }
            sf.freie_auspraegung = name;
        }
    }
    for (instanz, beleg) in a.sonderfertigkeitsbelege {
        if beleg.is_none()
            && alternativen.iter().any(|w| w.instanz_id == instanz)
            && !angebote.iter().any(|w| w.instanz_id == instanz)
        {
            continue;
        }
        if !angebote
            .iter()
            .chain(&alte_sf_angebote)
            .any(|w| w.instanz_id == instanz && w.aufenthalt_minimum_monate.is_some())
        {
            return Err(eingabefehler("Der Lernbeleg gehört nicht zu einer aktuellen Paketwahl mit Aufenthaltsanforderung.", "/sonderfertigkeiten"));
        }
        if !ausgewertet
            .sonderfertigkeiten
            .iter()
            .any(|s| s.instanz_id == instanz)
        {
            if beleg.is_none() {
                continue;
            }
            if let Some(alt) = alte_sf_zustaende.get(&instanz) {
                ausgewertet.sonderfertigkeiten.push(alt.clone());
            }
        }
        ausgewertet
            .sonderfertigkeiten
            .iter_mut()
            .find(|sf| sf.instanz_id == instanz)
            .expect("projizierte Vergabe")
            .lernbeleg = beleg;
    }
    held.sonderfertigkeiten = ausgewertet.sonderfertigkeiten;
    if a.freigaben.is_empty() {
        return Ok(());
    }
    let anlaesse = freigabeanlaesse_mit_pfad(held, paket, freigabepfad(a.bereich));
    setze_freigaben(held, &anlaesse, a.freigaben)
}

pub(super) fn setze_freigaben(
    held: &mut Heldenentwurf,
    anlaesse: &[WizardFreigabeanlassDto],
    freigaben: Vec<WizardFreigabewahlDto>,
) -> Result<(), WizardAenderungsfehler> {
    let mut gesehen = BTreeSet::new();
    for wahl in freigaben {
        if !gesehen.insert((
            wahl.regel_id.clone(),
            wahl.kontext.code.clone(),
            wahl.kontext.pfad.clone(),
        )) {
            return Err(eingabefehler(
                "Der Freigabeanlass wurde mehrfach angegeben.",
                "/entscheidungen",
            ));
        }
        if !anlaesse
            .iter()
            .any(|anlass| anlass.regel_id == wahl.regel_id && anlass.kontext == wahl.kontext)
        {
            return Err(eingabefehler(
                "Der Anlass der Freigabe hat sich geändert. Bitte erneut prüfen.",
                "/entscheidungen",
            ));
        }
        if wahl.akzeptiert
            && (wahl.begruendung.trim().is_empty() || wahl.entschieden_von.trim().is_empty())
        {
            return Err(eingabefehler(
                "Eine Freigabe benötigt Begründung und Namen der freigebenden Person.",
                "/entscheidungen",
            ));
        }
        let bestehend = held.entscheidungen.iter().find(|e| {
            e.regel_id == wahl.regel_id
                && e.kontext.as_ref() == Some(&wahl.kontext)
                && held.regelprofil.spielleiterentscheidungen.contains(&e.id)
        });
        if bestehend.is_some_and(|e| {
            wahl.akzeptiert
                && e.begruendung == wahl.begruendung.trim()
                && e.entschieden_von == wahl.entschieden_von.trim()
        }) {
            continue;
        }
        for e in &held.entscheidungen {
            if e.regel_id == wahl.regel_id && e.kontext.as_ref() == Some(&wahl.kontext) {
                held.regelprofil.spielleiterentscheidungen.remove(&e.id);
            }
        }
        if wahl.akzeptiert {
            let mut nummer = held.entscheidungen.len() + 1;
            while held
                .entscheidungen
                .iter()
                .any(|e| e.id.as_str() == format!("sl-{nummer}"))
            {
                nummer += 1;
            }
            let id = EntscheidungsId::neu(format!("sl-{nummer}")).expect("nicht leer");
            held.regelprofil
                .spielleiterentscheidungen
                .insert(id.clone());
            held.entscheidungen.push(Entscheidung {
                id,
                regel_id: wahl.regel_id,
                kontext: Some(wahl.kontext),
                entscheidung: Entscheidungswert::Akzeptiert,
                begruendung: wahl.begruendung.trim().into(),
                entschieden_von: wahl.entschieden_von.trim().into(),
                zeitpunkt: wahl.zeitpunkt,
            });
        }
    }
    Ok(())
}

fn freigabepfad(bereich: WizardPaketbereich) -> &'static str {
    match bereich {
        WizardPaketbereich::Rasse => "/auswahlen/rasse",
        WizardPaketbereich::Kultur => "/auswahlen/kultur",
        WizardPaketbereich::Profession => "/auswahlen/profession",
    }
}

pub(super) fn freigabeanlaesse_mit_pfad(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    prefix: &str,
) -> Vec<WizardFreigabeanlassDto> {
    let mut ohne = held.clone();
    ohne.regelprofil.spielleiterentscheidungen.clear();
    let Ok(auswertung) = heldenprogramm_rule_engine::werte_heldenentwurf_aus(&ohne, paket) else {
        return Vec::new();
    };
    freigaben_aus_ergebnissen(held, &auswertung.pruefergebnisse, prefix)
}

pub(super) fn freigaben_aus_ergebnissen(
    held: &Heldenentwurf,
    ergebnisse: &[Pruefergebnis],
    prefix: &str,
) -> Vec<WizardFreigabeanlassDto> {
    ergebnisse
        .iter()
        .filter(|p| p.pfad.as_str().starts_with(prefix))
        .filter_map(|p| {
            let kontext = heldenprogramm_rule_engine::freigabekontext(held, p)?;
            let entscheidung = held
                .entscheidungen
                .iter()
                .find(|e| heldenprogramm_rule_engine::entscheidung_gilt(held, e, p))
                .map(|e| WizardFreigabewahlDto {
                    regel_id: e.regel_id.clone(),
                    kontext: kontext.clone(),
                    akzeptiert: true,
                    begruendung: e.begruendung.clone(),
                    entschieden_von: e.entschieden_von.clone(),
                    zeitpunkt: e.zeitpunkt.clone(),
                });
            Some(WizardFreigabeanlassDto {
                regel_id: p.regel_id.clone(),
                kontext,
                entscheidung,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "katalog_sf_tests.rs"]
mod sf_tests;

#[cfg(test)]
#[path = "katalog_zugang_tests.rs"]
mod zugang_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesbare_ueberschriften_fuer_aussehen_und_wahlgruppen() {
        for (id, titel) in [
            ("augenfarbe", "Augenfarbe"),
            ("haarfarbe", "Haarfarbe"),
            ("groesse", "Größe"),
            ("fernkampfwahl", "Fernkampfwahl"),
            ("talentwahl-2", "Talentwahl 2"),
        ] {
            assert_eq!(titel_aus_id(&katalog_id(id)), titel);
        }
    }

    #[test]
    fn gemischte_talentwahl_einer_variante_zeigt_den_festen_bonus() {
        let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/talentwahl.rulepack.json"
        ))
        .unwrap();
        let gruppe = Wahlgruppe {
            id: katalog_id("profilwahl"),
            minimum: 1,
            maximum: 1,
            verschieden: true,
            ausschluss_wahlgruppen: BTreeSet::new(),
            ausgeschlossene_optionen: BTreeSet::new(),
            optionen: ["talent-a", "talent-b"]
                .map(|name| RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    id: katalog_id(name),
                })
                .into(),
            wert_je_wahl: Wertausdruck::Ganzzahl { wert: 2 },
            punktebudget: None,
            maximum_pro_option: None,
            ziel_muss_aktiv_sein: false,
        };
        assert_eq!(titel_fuer_talentwahl(&gruppe, &paket, false), None);
        let Fertigkeitseintrag::Talent { gruppe: art, .. } = paket
            .kataloge
            .fertigkeit
            .get_mut(&katalog_id("talent-a"))
            .unwrap()
        else {
            panic!("Talent erwartet")
        };
        *art = Talentgruppe::Handwerk;
        assert_eq!(
            titel_fuer_talentwahl(&gruppe, &paket, false).as_deref(),
            Some("Talent nach Wahl (+2)")
        );
    }

    #[test]
    fn gekoppelte_talentwahl_nimmt_neue_folgeentscheidung_im_selben_aufruf_an() {
        let paket: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/talentwahl.rulepack.json"
        ))
        .unwrap();
        let mut held = Heldenentwurf::neu(
            paket.manifest.regelversion.clone(),
            Regelprofil {
                id: RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: BTreeSet::new(),
                spielleiterentscheidungen: BTreeSet::new(),
            },
        );
        let mut a = aktueller_entwurf(&held, &paket, WizardPaketbereich::Profession);
        let ursprung = schluessel(Katalogart::Profession, &katalog_id("neutrale-profession"));
        a.eintrag = Some(ursprung.clone());
        a.paketwahlen = [
            ("vier", vec!["talent-a"]),
            ("zwei", vec!["talent-b"]),
            ("eins", vec!["talent-c", "talent-d"]),
            ("umverteilung-talent-a", vec!["talent-e"]),
        ]
        .into_iter()
        .map(|(g, ts)| WizardPaketentscheidungDto {
            sonderfertigkeitsvariante: None,
            ursprung: ursprung.clone(),
            wahlgruppen_id: katalog_id(&format!("neutrale-wahl-{g}")),
            gewaehlt: ts
                .into_iter()
                .map(|t| schluessel(Katalogart::Fertigkeit, &katalog_id(t)))
                .collect(),
            punkteverteilung: None,
        })
        .collect();
        anwenden(&mut held, &paket, a.clone()).unwrap();
        let ausgewertet =
            heldenprogramm_rule_engine::werte_heldenentwurf_aus(&held, &paket).unwrap();
        assert_eq!(
            ausgewertet.talente.as_ref().unwrap()[&katalog_id("talent-e")].startwert_aus_paketen,
            Some(2)
        );
        let form = formular(&ausgewertet, &paket, WizardPaketbereich::Profession);
        assert_eq!(form.wahlgruppen.len(), 4);
        assert!(form
            .wahlgruppen
            .iter()
            .any(|g| g.titel.contains("vorhandene +2")));
        assert!(form.wahlgruppen.iter().all(|g| g.punktebudget.is_none()));
        a.paketwahlen[3].ursprung = schluessel(Katalogart::Kultur, &katalog_id("neutrale-kultur"));
        assert!(anwenden(&mut held, &paket, a).is_err());
    }

    #[test]
    fn eigenstaendige_variante_wird_inklusive_basis_und_pflichtprofil_gespeichert() {
        let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap();
        let basis = paket.kataloge.profession.values().next().unwrap().clone();
        for (id, eltern, art, rolle, gp) in [
            (
                "neues-profil",
                basis.id.as_str(),
                Katalogart::Profession,
                Paketrolle::Pflichtprofil,
                12,
            ),
            (
                "eigene-variante",
                "neues-profil",
                Katalogart::Professionsvariante,
                Paketrolle::Variante,
                0,
            ),
        ] {
            let mut p = basis.clone();
            p.id = katalog_id(id);
            p.anzeig_name = id.into();
            p.basisreferenz = Some(RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: art,
                id: katalog_id(eltern),
            });
            p.paketrolle = rolle;
            p.kostenart = if rolle == Paketrolle::Pflichtprofil {
                Kostenart::Gesamt
            } else {
                Kostenart::Aufschlag
            };
            p.gp_angabe = GpAngabe::Fest { wert: gp };
            let mut index = paket.referenzindex.profession[&basis.id].clone();
            index.anzeig_name = id.into();
            paket
                .referenzindex
                .professionsvariante
                .insert(p.id.clone(), index);
            paket.kataloge.professionsvariante.insert(p.id.clone(), p);
        }
        paket.manifest.eintragsanzahlen.professionsvariante =
            paket.kataloge.professionsvariante.len() as u32;
        let mut held = Heldenentwurf::neu(
            paket.manifest.regelversion.clone(),
            Regelprofil {
                id: RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: BTreeSet::new(),
                spielleiterentscheidungen: BTreeSet::new(),
            },
        );
        let liste = formular(&held, &paket, WizardPaketbereich::Profession);
        assert!(liste
            .optionen
            .iter()
            .any(|o| o.schluessel.id.as_str() == "eigene-variante" && o.kosten_gp == Some(12)));
        assert!(!liste
            .optionen
            .iter()
            .any(|o| o.schluessel.id.as_str() == "neues-profil"));
        let mut auswahl = aktueller_entwurf(&held, &paket, WizardPaketbereich::Profession);
        auswahl.eintrag = Some(schluessel(
            Katalogart::Professionsvariante,
            &katalog_id("eigene-variante"),
        ));
        anwenden(&mut held, &paket, auswahl).unwrap();
        let a = held.auswahlen.as_ref().unwrap();
        assert_eq!(
            a.professionshauptvariante,
            Some(katalog_id("eigene-variante"))
        );
        assert_eq!(a.professionsvarianten.len(), 2);
        assert_eq!(
            ref_schluessel(a.profession.as_ref().unwrap()).unwrap().id,
            basis.id
        );
        assert_eq!(
            aktueller_entwurf(&held, &paket, WizardPaketbereich::Profession)
                .eintrag
                .unwrap()
                .id
                .as_str(),
            "eigene-variante"
        );
        let bytes = serde_json::to_vec(&held).unwrap();
        let geladen: Heldenentwurf = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            aktueller_entwurf(&geladen, &paket, WizardPaketbereich::Profession),
            aktueller_entwurf(&held, &paket, WizardPaketbereich::Profession)
        );
    }
}
