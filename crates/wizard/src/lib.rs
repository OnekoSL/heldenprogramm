use std::collections::{BTreeMap, BTreeSet};

use heldenprogramm_contracts::{
    WizardAenderungDto, WizardAenderungsfehlercode, WizardFormularDto, WizardKatalogoptionDto,
    WizardPruefergebnisDto, WizardSchrittDto, WizardSchrittstatus, WizardSnapshotDto,
    WizardWurfanforderungDto,
};
use heldenprogramm_domain::{
    AbgeleiteteWerte, Alterswahl, Alterszustand, Ausruestung, Aussehenswurf, Aussehenszustand,
    Auswahlstatus, Biografie, Eigenschaft, Fachzahl, Formeltext, Heldenentwurf, Heldenstatus,
    InstanzId, KatalogId, Katalogart, Katalogreferenz, Merkmalsauspraegung, Merkmalsherkunft,
    Merkmalswahl, Pruefergebnis, Pruefschweregrad, Punktekonto, Sozialstatus, Waehrung,
    Wertzustand,
};
use heldenprogramm_rule_data::{Katalogindexeintrag, Merkmalseintrag, Regelpaket, Wuerfelausdruck};
use heldenprogramm_rule_engine::{
    gleiche_heldenentwurf_nach_aenderung_ab, Erstellungsschritt, Regelenginefehler,
    VerworfeneFolgeentscheidung,
};

pub const RASSE_ID: &str = "mittellaender";
pub const KULTUR_ID: &str = "mittellaendische-staedte";
pub const PROFESSION_ID: &str = "handwerker-handwerkerin";
pub const ALTERSGRUPPE_ID: &str = "mittellaender";
pub const KULTURWAHL_ID: &str = "fernkampfwahl";
pub const VETERAN_ID: &str = "veteran";
pub const GEBILDET_ID: &str = "gebildet";
const GROESSE_ID: &str = "groesse";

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

#[derive(Debug, Clone, PartialEq)]
pub struct WizardAnwendungsergebnis {
    pub heldenentwurf: Heldenentwurf,
    pub verworfene_folgeentscheidungen: Vec<VerworfeneFolgeentscheidung>,
    pub geaendert: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WizardAenderungsfehler {
    pub code: WizardAenderungsfehlercode,
    pub meldung: String,
    pub feldpfad: Option<String>,
}

impl std::fmt::Display for WizardAenderungsfehler {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.meldung)
    }
}

impl std::error::Error for WizardAenderungsfehler {}

pub fn pruefe_unterstuetzungsprofil(paket: &Regelpaket) -> Result<(), WizardAenderungsfehler> {
    pruefe_eintrag(&paket.kataloge.rasse, RASSE_ID, "/rasse")?;
    let kultur = pruefe_eintrag(&paket.kataloge.kultur, KULTUR_ID, "/kultur")?;
    pruefe_eintrag(&paket.kataloge.profession, PROFESSION_ID, "/profession")?;
    pruefe_eintrag(
        &paket.kataloge.altersgrundgruppe,
        ALTERSGRUPPE_ID,
        "/altersgrundgruppe",
    )?;
    pruefe_eintrag(&paket.kataloge.merkmal, VETERAN_ID, "/vorteile/veteran")?;
    pruefe_eintrag(&paket.kataloge.merkmal, GEBILDET_ID, "/vorteile/gebildet")?;
    let gruppe = kultur
        .talentwerte
        .iter()
        .find_map(|wert| match wert {
            heldenprogramm_rule_data::WertOderWahlgruppe::Wahl { gruppe }
                if gruppe.id.as_str() == KULTURWAHL_ID =>
            {
                Some(gruppe)
            }
            _ => None,
        })
        .ok_or_else(|| {
            referenzpfad_fehler(
                "Die Kulturwahl fernkampfwahl fehlt.",
                "/kultur/fernkampfwahl",
            )
        })?;
    if gruppe.optionen.is_empty() {
        return Err(referenzpfad_fehler(
            "Die Kulturwahl fernkampfwahl besitzt keine aufgelöste Option.",
            "/kultur/fernkampfwahl/optionen",
        ));
    }
    Ok(())
}

fn pruefe_eintrag<'a, T>(
    katalog: &'a BTreeMap<KatalogId, T>,
    id: &str,
    pfad: &str,
) -> Result<&'a T, WizardAenderungsfehler> {
    katalog.get(&katalog_id(id)).ok_or_else(|| {
        referenzpfad_fehler(format!("Der benötigte Katalogeintrag {id} fehlt."), pfad)
    })
}

pub fn wende_wizardaenderung_an(
    entwurf: &Heldenentwurf,
    paket: &Regelpaket,
    aenderung: WizardAenderungDto,
) -> Result<WizardAnwendungsergebnis, WizardAenderungsfehler> {
    pruefe_unterstuetzungsprofil(paket)?;
    let schritt = aenderung.erstellungsschritt();
    let mut bearbeitet = entwurf.clone();
    wende_rohe_aenderung_an(&mut bearbeitet, paket, aenderung)?;
    let abgleich = gleiche_heldenentwurf_nach_aenderung_ab(&bearbeitet, paket, schritt)
        .map_err(enginefehler)?;
    let geaendert = abgleich.heldenentwurf != *entwurf;
    Ok(WizardAnwendungsergebnis {
        heldenentwurf: abgleich.heldenentwurf,
        verworfene_folgeentscheidungen: abgleich.verworfene_folgeentscheidungen,
        geaendert,
    })
}

fn wende_rohe_aenderung_an(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    aenderung: WizardAenderungDto,
) -> Result<(), WizardAenderungsfehler> {
    match aenderung {
        WizardAenderungDto::Konzept {
            rolle,
            notizen,
            geschlecht,
        } => {
            let rolle = rolle.trim().to_owned();
            if rolle.is_empty() {
                return Err(eingabefehler(
                    "Die Rolle darf nicht leer sein.",
                    "/konzept/rolle",
                ));
            }
            held.konzept = Some(heldenprogramm_domain::Konzept {
                rolle,
                notizen: normalisiere_optional(notizen),
            });
            held.geschlecht = Some(geschlecht);
        }
        WizardAenderungDto::Rasse { id, wuerfe } => {
            pruefe_erwartete_id(&id, RASSE_ID, "/auswahlen/rasse")?;
            let rasse = &paket.kataloge.rasse[&katalog_id(RASSE_ID)];
            let erwartete = rasse
                .aussehen
                .wuerfeltabellen
                .iter()
                .map(|tabelle| {
                    (
                        tabelle.id.clone(),
                        (
                            tabelle.wurf.anzahl as usize * tabelle.anzahl_wuerfe as usize,
                            tabelle.wurf.seiten,
                        ),
                    )
                })
                .chain(std::iter::once((
                    katalog_id(GROESSE_ID),
                    (
                        rasse.aussehen.groesse.wurf.anzahl as usize,
                        rasse.aussehen.groesse.wurf.seiten,
                    ),
                )))
                .collect::<BTreeMap<_, _>>();
            if wuerfe.keys().collect::<BTreeSet<_>>() != erwartete.keys().collect::<BTreeSet<_>>() {
                return Err(eingabefehler(
                    "Die Aussehenswürfe entsprechen nicht den benötigten Tabellen.",
                    "/aussehen/wuerfe",
                ));
            }
            for (id, ergebnisse) in &wuerfe {
                let (anzahl, seiten) = erwartete[id];
                pruefe_wuerfe(
                    ergebnisse,
                    anzahl,
                    seiten,
                    &format!("/aussehen/wuerfe/{}", id.as_str()),
                )?;
            }
            let auswahlen = held.auswahlen.get_or_insert_with(Default::default);
            auswahlen.rasse = Some(referenz(paket, Katalogart::Rasse, RASSE_ID)?);
            auswahlen.rassenvarianten.clear();
            held.aussehen = Some(Aussehenszustand {
                wuerfe: wuerfe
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
        WizardAenderungDto::Kultur { id, fertigkeit } => {
            pruefe_erwartete_id(&id, KULTUR_ID, "/auswahlen/kultur")?;
            let kultur = &paket.kataloge.kultur[&katalog_id(KULTUR_ID)];
            let gruppe = kultur
                .talentwerte
                .iter()
                .find_map(|wert| match wert {
                    heldenprogramm_rule_data::WertOderWahlgruppe::Wahl { gruppe }
                        if gruppe.id.as_str() == KULTURWAHL_ID =>
                    {
                        Some(gruppe)
                    }
                    _ => None,
                })
                .expect("Unterstützungsprofil wurde geprüft");
            if !gruppe.optionen.iter().any(|option| {
                matches!(option, heldenprogramm_rule_data::RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Fertigkeit, id } if id == &fertigkeit)
            }) {
                return Err(eingabefehler(
                    "Die gewählte Fertigkeit gehört nicht zur Kulturwahl.",
                    "/auswahlen/paketwahlen/fernkampfwahl",
                ));
            }
            let auswahlen = held.auswahlen.get_or_insert_with(Default::default);
            auswahlen.kultur = Some(referenz(paket, Katalogart::Kultur, KULTUR_ID)?);
            auswahlen.kulturvarianten.clear();
            auswahlen.paketwahlen.retain(|wahl| {
                !(referenz_id(&wahl.ursprung) == Some(KULTUR_ID)
                    && wahl.wahlgruppen_id.as_str() == KULTURWAHL_ID)
            });
            auswahlen
                .paketwahlen
                .push(heldenprogramm_domain::Paketwahl {
                    ursprung: referenz(paket, Katalogart::Kultur, KULTUR_ID)?,
                    wahlgruppen_id: katalog_id(KULTURWAHL_ID),
                    gewaehlt: vec![referenz(
                        paket,
                        Katalogart::Fertigkeit,
                        fertigkeit.as_str(),
                    )?],
                    punkteverteilung: Some(BTreeMap::from([(fertigkeit, 1)])),
                });
        }
        WizardAenderungDto::Profession { id } => {
            pruefe_erwartete_id(&id, PROFESSION_ID, "/auswahlen/profession")?;
            let auswahlen = held.auswahlen.get_or_insert_with(Default::default);
            auswahlen.profession = Some(referenz(paket, Katalogart::Profession, PROFESSION_ID)?);
            auswahlen.professionsvarianten.clear();
            auswahlen.weitere_professionen.clear();
        }
        WizardAenderungDto::EigenschaftenUndSozialstatus {
            basiswerte,
            sozialstatus,
        } => {
            let alle = alle_eigenschaften();
            if basiswerte.keys().copied().collect::<BTreeSet<_>>()
                != alle.iter().copied().collect::<BTreeSet<_>>()
            {
                return Err(eingabefehler(
                    "Alle acht Eigenschaftsbasiswerte werden benötigt.",
                    "/eigenschaften",
                ));
            }
            held.eigenschaften = Some(
                basiswerte
                    .into_iter()
                    .map(|(eigenschaft, wert)| {
                        let wert = Fachzahl::neu(f64::from(wert)).expect("Ganzzahlen sind endlich");
                        (
                            eigenschaft,
                            Wertzustand {
                                basiswert: wert,
                                modifikatoren: Vec::new(),
                                endwert: wert,
                            },
                        )
                    })
                    .collect(),
            );
            let profession = &paket.kataloge.profession[&katalog_id(PROFESSION_ID)];
            let rahmen = profession
                .so_rahmen
                .as_ref()
                .expect("Referenzprofession besitzt einen SO-Rahmen");
            held.sozialstatus = Some(Sozialstatus {
                profession_minimum: i32::from(rahmen.von),
                kultur_maximum: paket.kataloge.kultur[&katalog_id(KULTUR_ID)]
                    .so_maximum
                    .map(i32::from),
                profession_maximum: i32::from(rahmen.bis),
                effektives_maximum: i32::from(rahmen.bis),
                gewaehlt: sozialstatus,
                gp_kosten: 0,
            });
        }
        WizardAenderungDto::VorNachteileUndSonderfertigkeiten { veteran, gebildet } => {
            if gebildet.is_some_and(|wert| wert <= 0) {
                return Err(eingabefehler(
                    "Gebildet benötigt einen positiven GP-Wert.",
                    "/vorteile/gebildet",
                ));
            }
            let mut vorteile = Vec::new();
            if let Some(wert) = gebildet {
                vorteile.push(merkmal(
                    paket,
                    GEBILDET_ID,
                    Merkmalsauspraegung::Stufe(wert),
                )?);
            }
            if veteran {
                vorteile.push(merkmal(
                    paket,
                    VETERAN_ID,
                    Merkmalsauspraegung::Boolean(true),
                )?);
            }
            held.vorteile = Some(vorteile);
            held.nachteile = Some(Vec::new());
        }
        WizardAenderungDto::StartApFertigkeitenZauberUndAlter { alterswahl } => {
            let gruppe = &paket.kataloge.altersgrundgruppe[&katalog_id(ALTERSGRUPPE_ID)];
            if let Alterswahl::Gewuerfelt { ergebnisse } = &alterswahl {
                pruefe_wuerfe(
                    ergebnisse,
                    gruppe.zufallsformel.anzahl as usize,
                    gruppe.zufallsformel.seiten,
                    "/alter/wahl/ergebnisse",
                )?;
            }
            held.ap_konto = Some(Punktekonto {
                waehrung: Waehrung::Ap,
                startwert: 0,
                buchungen: Vec::new(),
                saldo: 0,
            });
            held.talente = Some(BTreeMap::new());
            held.alter = Some(Alterszustand {
                grundgruppe: referenz(paket, Katalogart::Altersgrundgruppe, ALTERSGRUPPE_ID)?,
                minimum: Fachzahl::neu(gruppe.minimum).expect("Schema garantiert endliche Zahl"),
                maximum: Fachzahl::neu(gruppe.maximum).expect("Schema garantiert endliche Zahl"),
                zufallsformel: formeltext(&gruppe.zufallsformel),
                wahl: alterswahl,
                modifikatoren: Vec::new(),
                endalter: Fachzahl::neu(0.0).expect("endlich"),
            });
        }
        WizardAenderungDto::AbgeleiteteWerte => {
            held.abgeleitete_werte = Some(leere_abgeleitete_werte());
        }
        WizardAenderungDto::Kampfwerte => held.kampfwerte = Some(Vec::new()),
        WizardAenderungDto::Ausruestung => {
            held.ausruestung = Some(Ausruestung {
                professionspaket: Vec::new(),
                startkapital_silbertaler: 0,
                zusatzbudget_silbertaler: 0,
                kauefe: Vec::new(),
                restgeld_silbertaler: Fachzahl::neu(0.0).expect("endlich"),
                besonderer_besitz: Vec::new(),
            });
        }
        WizardAenderungDto::Persoenlichkeit {
            name,
            aussehen,
            hintergrund,
            motivation,
        } => {
            let name = name.trim().to_owned();
            if name.is_empty() {
                return Err(eingabefehler(
                    "Der Name darf nicht leer sein.",
                    "/biografie/name",
                ));
            }
            held.biografie = Some(Biografie {
                name,
                aussehen: normalisiere_optional(aussehen),
                hintergrund: normalisiere_optional(hintergrund),
                motivation: normalisiere_optional(motivation),
                zwanzig_fragen: BTreeMap::new(),
            });
        }
    }
    Ok(())
}

pub fn projiziere_wizard(
    entwurf: &Heldenentwurf,
    paket: &Regelpaket,
    verworfene_folgeentscheidungen: Vec<VerworfeneFolgeentscheidung>,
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
        .find(|schritt| !ist_schritt_vollstaendig(entwurf, *schritt));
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
            } else if ist_schritt_vollstaendig(entwurf, *schritt) {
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
                formular: formular(entwurf, paket, *schritt),
            }
        })
        .collect();
    WizardSnapshotDto {
        heldenentwurf: entwurf.clone(),
        schritte,
        pruefergebnisse,
        regelversion: paket.manifest.regelversion.as_str().to_owned(),
        paket_version: paket.manifest.paket_version.as_str().to_owned(),
        schema_version: paket.manifest.schema_version.wert(),
        verworfene_folgeentscheidungen,
    }
}

fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    schritt: Erstellungsschritt,
) -> WizardFormularDto {
    match schritt {
        Erstellungsschritt::Konzept => WizardFormularDto::Konzept {
            rolle: held
                .konzept
                .as_ref()
                .map(|wert| wert.rolle.clone())
                .unwrap_or_default(),
            notizen: held.konzept.as_ref().and_then(|wert| wert.notizen.clone()),
            geschlecht: held.geschlecht,
        },
        Erstellungsschritt::Rasse => {
            let rasse = &paket.kataloge.rasse[&katalog_id(RASSE_ID)];
            let wuerfe = rasse
                .aussehen
                .wuerfeltabellen
                .iter()
                .map(|tabelle| {
                    wurfanforderung(
                        &tabelle.id,
                        wurftitel(tabelle.id.as_str()),
                        &tabelle.wurf,
                        tabelle.anzahl_wuerfe,
                        aktuelle_wuerfe(held, tabelle.id.as_str()),
                    )
                })
                .chain(std::iter::once(wurfanforderung(
                    &katalog_id(GROESSE_ID),
                    "Größe".to_owned(),
                    &rasse.aussehen.groesse.wurf,
                    1,
                    aktuelle_wuerfe(held, GROESSE_ID),
                )))
                .collect();
            WizardFormularDto::Rasse {
                option: option(paket, Katalogart::Rasse, RASSE_ID),
                ausgewaehlt: auswahl_id(held, Katalogart::Rasse) == Some(RASSE_ID),
                wuerfe,
            }
        }
        Erstellungsschritt::Kultur => {
            let kultur = &paket.kataloge.kultur[&katalog_id(KULTUR_ID)];
            let gruppe = kultur
                .talentwerte
                .iter()
                .find_map(|wert| match wert {
                    heldenprogramm_rule_data::WertOderWahlgruppe::Wahl { gruppe }
                        if gruppe.id.as_str() == KULTURWAHL_ID =>
                    {
                        Some(gruppe)
                    }
                    _ => None,
                })
                .expect("Unterstützungsprofil wurde geprüft");
            let fernkampf_optionen = gruppe
                .optionen
                .iter()
                .filter_map(|referenz| match referenz {
                    heldenprogramm_rule_data::RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Fertigkeit,
                        id,
                    } => Some(option(paket, Katalogart::Fertigkeit, id.as_str())),
                    _ => None,
                })
                .collect();
            let gewaehlte_fertigkeit = held
                .auswahlen
                .as_ref()
                .and_then(|auswahlen| {
                    auswahlen.paketwahlen.iter().find(|wahl| {
                        referenz_id(&wahl.ursprung) == Some(KULTUR_ID)
                            && wahl.wahlgruppen_id.as_str() == KULTURWAHL_ID
                    })
                })
                .and_then(|wahl| wahl.gewaehlt.first())
                .and_then(|referenz| referenz_id(referenz))
                .map(katalog_id);
            WizardFormularDto::Kultur {
                option: option(paket, Katalogart::Kultur, KULTUR_ID),
                ausgewaehlt: auswahl_id(held, Katalogart::Kultur) == Some(KULTUR_ID),
                wahlgruppen_id: katalog_id(KULTURWAHL_ID),
                fernkampf_optionen,
                gewaehlte_fertigkeit,
            }
        }
        Erstellungsschritt::Profession => WizardFormularDto::Profession {
            option: option(paket, Katalogart::Profession, PROFESSION_ID),
            ausgewaehlt: auswahl_id(held, Katalogart::Profession) == Some(PROFESSION_ID),
        },
        Erstellungsschritt::EigenschaftenUndSozialstatus => {
            let profession = &paket.kataloge.profession[&katalog_id(PROFESSION_ID)];
            let rahmen = profession.so_rahmen.as_ref().expect("SO-Rahmen vorhanden");
            WizardFormularDto::EigenschaftenUndSozialstatus {
                basiswerte: held
                    .eigenschaften
                    .as_ref()
                    .map(|werte| {
                        werte
                            .iter()
                            .map(|(id, wert)| (*id, wert.basiswert.wert().round() as i32))
                            .collect()
                    })
                    .unwrap_or_default(),
                sozialstatus: held.sozialstatus.as_ref().map(|wert| wert.gewaehlt),
                minimum: i32::from(rahmen.von),
                maximum: i32::from(rahmen.bis),
            }
        }
        Erstellungsschritt::VorNachteileUndSonderfertigkeiten => {
            let veteran = hat_merkmal(held, VETERAN_ID);
            let gebildet = held.vorteile.as_ref().and_then(|werte| {
                werte.iter().find_map(|wert| {
                    if referenz_id(&wert.katalog) != Some(GEBILDET_ID) {
                        return None;
                    }
                    match wert.auspraegung {
                        Merkmalsauspraegung::Integer(wert) | Merkmalsauspraegung::Stufe(wert) => {
                            Some(wert)
                        }
                        _ => None,
                    }
                })
            });
            WizardFormularDto::VorNachteileUndSonderfertigkeiten {
                veteran,
                gebildet,
                veteran_option: option(paket, Katalogart::Merkmal, VETERAN_ID),
                gebildet_option: option(paket, Katalogart::Merkmal, GEBILDET_ID),
            }
        }
        Erstellungsschritt::StartApFertigkeitenZauberUndAlter => {
            let gruppe = &paket.kataloge.altersgrundgruppe[&katalog_id(ALTERSGRUPPE_ID)];
            let aktuelle = held
                .alter
                .as_ref()
                .and_then(|alter| match &alter.wahl {
                    Alterswahl::Gewuerfelt { ergebnisse } => Some(ergebnisse.clone()),
                    Alterswahl::Frei { .. } => None,
                })
                .unwrap_or_default();
            WizardFormularDto::StartApFertigkeitenZauberUndAlter {
                grundgruppe: option(paket, Katalogart::Altersgrundgruppe, ALTERSGRUPPE_ID),
                minimum: gruppe.minimum.round() as i32,
                maximum: gruppe.maximum.round() as i32,
                wurf: wurfanforderung(
                    &katalog_id("startalter"),
                    "Startalter".to_owned(),
                    &gruppe.zufallsformel,
                    1,
                    aktuelle,
                ),
                alterswahl: held.alter.as_ref().map(|alter| alter.wahl.clone()),
            }
        }
        Erstellungsschritt::AbgeleiteteWerte => WizardFormularDto::AbgeleiteteWerte {
            berechnet: held.abgeleitete_werte.is_some(),
        },
        Erstellungsschritt::Kampfwerte => WizardFormularDto::Kampfwerte {
            bestaetigt: held.kampfwerte.is_some(),
        },
        Erstellungsschritt::Ausruestung => WizardFormularDto::Ausruestung {
            bestaetigt: held.ausruestung.is_some(),
        },
        Erstellungsschritt::Persoenlichkeit => WizardFormularDto::Persoenlichkeit {
            name: held
                .biografie
                .as_ref()
                .map(|wert| wert.name.clone())
                .unwrap_or_default(),
            aussehen: held
                .biografie
                .as_ref()
                .and_then(|wert| wert.aussehen.clone()),
            hintergrund: held
                .biografie
                .as_ref()
                .and_then(|wert| wert.hintergrund.clone()),
            motivation: held
                .biografie
                .as_ref()
                .and_then(|wert| wert.motivation.clone()),
        },
        Erstellungsschritt::Abschluss => WizardFormularDto::Abschluss,
    }
}

fn option(paket: &Regelpaket, art: Katalogart, id: &str) -> WizardKatalogoptionDto {
    let index =
        indexeintrag(paket, art, &katalog_id(id)).expect("Unterstützungsprofil wurde geprüft");
    WizardKatalogoptionDto {
        id: katalog_id(id),
        anzeig_name: index.anzeig_name.clone(),
        quelle: index.quelle.clone(),
    }
}

fn indexeintrag<'a>(
    paket: &'a Regelpaket,
    art: Katalogart,
    id: &KatalogId,
) -> Option<&'a Katalogindexeintrag> {
    match art {
        Katalogart::Rasse => paket.referenzindex.rasse.get(id),
        Katalogart::Kultur => paket.referenzindex.kultur.get(id),
        Katalogart::Profession => paket.referenzindex.profession.get(id),
        Katalogart::Merkmal => paket.referenzindex.merkmal.get(id),
        Katalogart::Fertigkeit => paket.referenzindex.fertigkeit.get(id),
        Katalogart::Altersgrundgruppe => paket.referenzindex.altersgrundgruppe.get(id),
        _ => None,
    }
}

fn referenz(
    paket: &Regelpaket,
    art: Katalogart,
    id: &str,
) -> Result<Katalogreferenz, WizardAenderungsfehler> {
    let index =
        indexeintrag(paket, art, &katalog_id(id)).ok_or_else(|| WizardAenderungsfehler {
            code: WizardAenderungsfehlercode::KatalogeintragFehlt,
            meldung: format!("Der Katalogeintrag {id} ist nicht verfügbar."),
            feldpfad: None,
        })?;
    Ok(Katalogreferenz::Aufgeloest {
        katalogart: art,
        id: katalog_id(id),
        anzeig_name: index.anzeig_name.clone(),
        katalogversion: index.katalogversion.clone(),
        quelle: index.quelle.clone(),
    })
}

fn merkmal(
    paket: &Regelpaket,
    id: &str,
    auspraegung: Merkmalsauspraegung,
) -> Result<Merkmalswahl, WizardAenderungsfehler> {
    let definition: &Merkmalseintrag = paket
        .kataloge
        .merkmal
        .get(&katalog_id(id))
        .ok_or_else(|| referenzpfad_fehler(format!("Das Merkmal {id} fehlt."), "/vorteile"))?;
    Ok(Merkmalswahl {
        katalog: referenz(paket, Katalogart::Merkmal, id)?,
        instanz_id: InstanzId::neu(format!("wizard:vorteil:{id}"))
            .expect("statische Instanz-ID ist nicht leer"),
        herkunft: Merkmalsherkunft::Gewaehlt,
        auspraegung,
        gp_formel: Formeltext::neu(format!("katalog:{id}"))
            .expect("statischer Formelbeleg ist nicht leer"),
        gp_wert_effektiv: 0,
        auswahlstatus: Auswahlstatus::Standard,
        marker: BTreeSet::new(),
        voraussetzungen_erfuellt: false,
        zaehlt_zum_nachteil_limit: false,
        zaehlt_zum_schlechte_eigenschaft_limit: false,
        automatisch: false,
        quelle: definition.quelle.clone(),
    })
}

fn leere_abgeleitete_werte() -> AbgeleiteteWerte {
    let z = leerer_wert();
    AbgeleiteteWerte {
        lebensenergie: z.clone(),
        ausdauer: z.clone(),
        wundschwelle: z.clone(),
        astralenergie: None,
        karmaenergie: None,
        at_basis: z.clone(),
        pa_basis: z.clone(),
        fk_basis: z.clone(),
        ini_basis: z.clone(),
        magieresistenz: z.clone(),
        geschwindigkeit: z,
    }
}

fn leerer_wert() -> Wertzustand {
    let null = Fachzahl::neu(0.0).expect("endlich");
    Wertzustand {
        basiswert: null,
        modifikatoren: Vec::new(),
        endwert: null,
    }
}

fn formeltext(wurf: &Wuerfelausdruck) -> Formeltext {
    let vorzeichen = if wurf.bonus >= 0 { "+" } else { "" };
    Formeltext::neu(format!(
        "{}W{}{}{}",
        wurf.anzahl, wurf.seiten, vorzeichen, wurf.bonus
    ))
    .expect("Würfelformel ist nicht leer")
}

fn wurfanforderung(
    id: &KatalogId,
    titel: String,
    wurf: &Wuerfelausdruck,
    wiederholungen: u8,
    aktuelle_ergebnisse: Vec<u16>,
) -> WizardWurfanforderungDto {
    WizardWurfanforderungDto {
        id: id.clone(),
        titel,
        anzahl: wurf.anzahl.saturating_mul(wiederholungen),
        seiten: wurf.seiten,
        bonus: wurf.bonus,
        aktuelle_ergebnisse,
    }
}

fn aktuelle_wuerfe(held: &Heldenentwurf, id: &str) -> Vec<u16> {
    held.aussehen
        .as_ref()
        .and_then(|aussehen| {
            aussehen
                .wuerfe
                .iter()
                .find(|wurf| wurf.tabelle_id.as_str() == id)
        })
        .map(|wurf| wurf.ergebnisse.clone())
        .unwrap_or_default()
}

fn pruefe_wuerfe(
    ergebnisse: &[u16],
    anzahl: usize,
    seiten: u16,
    pfad: &str,
) -> Result<(), WizardAenderungsfehler> {
    if ergebnisse.len() != anzahl || ergebnisse.iter().any(|wert| *wert == 0 || *wert > seiten) {
        return Err(eingabefehler(
            format!("Erwartet werden {anzahl} Ergebnisse zwischen 1 und {seiten}."),
            pfad,
        ));
    }
    Ok(())
}

fn pruefe_erwartete_id(
    id: &KatalogId,
    erwartet: &str,
    pfad: &str,
) -> Result<(), WizardAenderungsfehler> {
    if id.as_str() == erwartet {
        Ok(())
    } else {
        Err(WizardAenderungsfehler {
            code: WizardAenderungsfehlercode::KatalogartFalsch,
            meldung: "Diese Auswahl gehört nicht zum unterstützten Referenzpfad.".to_owned(),
            feldpfad: Some(pfad.to_owned()),
        })
    }
}

fn normalisiere_optional(wert: Option<String>) -> Option<String> {
    wert.and_then(|wert| {
        let wert = wert.trim().to_owned();
        (!wert.is_empty()).then_some(wert)
    })
}

fn katalog_id(id: &str) -> KatalogId {
    KatalogId::neu(id).expect("statische Katalog-ID ist gültig")
}

fn referenz_id(referenz: &Katalogreferenz) -> Option<&str> {
    match referenz {
        Katalogreferenz::Aufgeloest { id, .. } => Some(id.as_str()),
        Katalogreferenz::Ausstehend { .. } => None,
    }
}

fn auswahl_id(held: &Heldenentwurf, art: Katalogart) -> Option<&str> {
    let auswahlen = held.auswahlen.as_ref()?;
    let referenz = match art {
        Katalogart::Rasse => auswahlen.rasse.as_ref(),
        Katalogart::Kultur => auswahlen.kultur.as_ref(),
        Katalogart::Profession => auswahlen.profession.as_ref(),
        _ => None,
    }?;
    referenz_id(referenz)
}

fn hat_merkmal(held: &Heldenentwurf, id: &str) -> bool {
    held.vorteile.as_ref().is_some_and(|werte| {
        werte
            .iter()
            .any(|wert| referenz_id(&wert.katalog) == Some(id))
    })
}

fn alle_eigenschaften() -> [Eigenschaft; 8] {
    [
        Eigenschaft::Mut,
        Eigenschaft::Klugheit,
        Eigenschaft::Intuition,
        Eigenschaft::Charisma,
        Eigenschaft::Fingerfertigkeit,
        Eigenschaft::Gewandtheit,
        Eigenschaft::Konstitution,
        Eigenschaft::Koerperkraft,
    ]
}

fn ist_schritt_vollstaendig(entwurf: &Heldenentwurf, schritt: Erstellungsschritt) -> bool {
    match schritt {
        Erstellungsschritt::Konzept => entwurf.konzept.is_some() && entwurf.geschlecht.is_some(),
        Erstellungsschritt::Rasse => {
            entwurf.aussehen.is_some()
                && entwurf
                    .auswahlen
                    .as_ref()
                    .is_some_and(|auswahlen| auswahlen.rasse.is_some())
        }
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
            entwurf.ap_konto.is_some() && entwurf.talente.is_some() && entwurf.alter.is_some()
        }
        Erstellungsschritt::AbgeleiteteWerte => entwurf.abgeleitete_werte.is_some(),
        Erstellungsschritt::Kampfwerte => entwurf.kampfwerte.is_some(),
        Erstellungsschritt::Ausruestung => entwurf.ausruestung.is_some(),
        Erstellungsschritt::Persoenlichkeit => entwurf.biografie.is_some(),
        Erstellungsschritt::Abschluss => matches!(
            entwurf.status,
            Heldenstatus::Regelkonform | Heldenstatus::Freigegeben
        ),
    }
}

fn ordne_pruefergebnis_zu(ergebnis: &Pruefergebnis) -> Erstellungsschritt {
    let pfad = ergebnis.pfad.as_str();
    if pfad.starts_with("/konzept") {
        Erstellungsschritt::Konzept
    } else if pfad.starts_with("/auswahlen/rasse") || pfad.starts_with("/aussehen") {
        Erstellungsschritt::Rasse
    } else if pfad.starts_with("/auswahlen/kultur") || pfad.starts_with("/auswahlen/paketwahlen") {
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

fn wurftitel(id: &str) -> String {
    match id {
        "haarfarbe" => "Haarfarbe".to_owned(),
        "augenfarbe" => "Augenfarbe".to_owned(),
        _ => id.replace('-', " "),
    }
}

fn referenzpfad_fehler(
    meldung: impl Into<String>,
    pfad: impl Into<String>,
) -> WizardAenderungsfehler {
    WizardAenderungsfehler {
        code: WizardAenderungsfehlercode::ReferenzpfadNichtVerfuegbar,
        meldung: meldung.into(),
        feldpfad: Some(pfad.into()),
    }
}

fn eingabefehler(meldung: impl Into<String>, pfad: impl Into<String>) -> WizardAenderungsfehler {
    WizardAenderungsfehler {
        code: WizardAenderungsfehlercode::EingabeStrukturellUngueltig,
        meldung: meldung.into(),
        feldpfad: Some(pfad.into()),
    }
}

fn enginefehler(error: Regelenginefehler) -> WizardAenderungsfehler {
    WizardAenderungsfehler {
        code: WizardAenderungsfehlercode::Enginefehler,
        meldung: format!("Der Heldenentwurf konnte nicht neu ausgewertet werden: {error}"),
        feldpfad: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn referenzprofil_verwendet_stabile_ids() {
        assert_eq!(RASSE_ID, "mittellaender");
        assert_eq!(KULTUR_ID, "mittellaendische-staedte");
        assert_eq!(PROFESSION_ID, "handwerker-handwerkerin");
    }

    #[test]
    fn wuerfe_werden_strikt_geprueft() {
        assert!(pruefe_wuerfe(&[1, 20], 2, 20, "/wurf").is_ok());
        assert!(pruefe_wuerfe(&[0], 1, 20, "/wurf").is_err());
        assert!(pruefe_wuerfe(&[21], 1, 20, "/wurf").is_err());
        assert!(pruefe_wuerfe(&[1], 2, 20, "/wurf").is_err());
    }
}
