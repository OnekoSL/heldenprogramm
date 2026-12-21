use std::collections::{BTreeMap, BTreeSet};
mod ausbildungszeit;
mod besitz;
mod ersatzverbilligung;
mod freie_merkmale;
mod katalog;
mod lehrsteigerungen;
mod magische_kaeufe;
mod merkmalsangebot;
mod paketvergaben;
mod ritualkenntnis;
mod spezialisierung;
mod talentgrenzen;
mod tiergestalten;

use heldenprogramm_contracts::{
    WizardAenderungDto, WizardAenderungsfehlercode, WizardFormularDto, WizardGrundausruestungDto,
    WizardKampfangebotDto, WizardKatalogoptionDto, WizardPruefergebnisDto, WizardPunktnachteilDto,
    WizardSchrittDto, WizardSchrittstatus, WizardSnapshotDto, WizardStilbonusDto,
    WizardWurfanforderungDto,
};
use heldenprogramm_domain::{
    AbgeleiteteWerte, Alterswahl, Alterszustand, Ausruestung, Aussehenswurf, Aussehenszustand,
    Auswahlstatus, Biografie, Eigenschaft, Fachzahl, Formeltext, Heldenentwurf, Heldenstatus,
    InstanzId, Kampfmodus, KatalogId, Katalogart, Katalogreferenz, Merkmalsauspraegung,
    Merkmalsherkunft, Merkmalswahl, Pruefergebnis, Pruefschweregrad, Punktekonto, Sozialstatus,
    Waehrung, Wertzustand,
};
use heldenprogramm_rule_data::{Katalogindexeintrag, Merkmalseintrag, Regelpaket, Wuerfelausdruck};
use heldenprogramm_rule_engine::{
    erstellungsvorgaben, gleiche_heldenentwurf_nach_aenderung_ab, kampfangebote,
    waffenlose_stilboni, Erstellungsschritt, Erstellungsvorgaben, Regelenginefehler,
    VerworfeneFolgeentscheidung, EIGENSCHAFTSSUMME_MAXIMUM, EIGENSCHAFT_BASIS_MAXIMUM,
    EIGENSCHAFT_BASIS_MINIMUM,
};

pub const RASSE_ID: &str = "mittellaender";
pub const KULTUR_ID: &str = "mittellaendische-staedte";
pub const PROFESSION_ID: &str = "handwerker-handwerkerin";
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
    if paket.kataloge.rasse.is_empty()
        || paket.kataloge.kultur.is_empty()
        || paket.kataloge.profession.is_empty()
    {
        return Err(referenzpfad_fehler(
            "Das Regelpaket benötigt Rassen, Kulturen und Professionen.",
            "/kataloge",
        ));
    }
    Ok(())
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
    if schritt == Erstellungsschritt::Profession {
        ausbildungszeit::pruefe_tierwechsel(entwurf, &bearbeitet, paket)?;
    }
    let mut abgleich = gleiche_heldenentwurf_nach_aenderung_ab(&bearbeitet, paket, schritt)
        .map_err(enginefehler)?;
    let mut entfallen =
        magische_kaeufe::entferne_entfallene(&mut bearbeitet, &abgleich.heldenentwurf);
    entfallen.extend(talentgrenzen::entferne_entfallene(
        &mut bearbeitet,
        &abgleich.heldenentwurf,
        paket,
    ));
    entfallen.extend(ritualkenntnis::entferne_entfallene(
        entwurf,
        &mut bearbeitet,
        &abgleich.heldenentwurf,
        paket,
    ));
    entfallen.extend(spezialisierung::entferne_entfallene(
        entwurf,
        &mut bearbeitet,
        &abgleich.heldenentwurf,
        paket,
    ));
    entfallen.extend(lehrsteigerungen::entferne_entfallene(
        entwurf,
        &mut bearbeitet,
        &abgleich.heldenentwurf,
        paket,
    ));
    if !entfallen.is_empty() {
        abgleich = gleiche_heldenentwurf_nach_aenderung_ab(&bearbeitet, paket, schritt)
            .map_err(enginefehler)?;
        abgleich.verworfene_folgeentscheidungen.extend(entfallen);
    }
    abgleich
        .verworfene_folgeentscheidungen
        .extend(ausbildungszeit::verluste(entwurf, &bearbeitet));
    let geaendert = abgleich.heldenentwurf != *entwurf;
    Ok(WizardAnwendungsergebnis {
        heldenentwurf: abgleich.heldenentwurf,
        verworfene_folgeentscheidungen: abgleich.verworfene_folgeentscheidungen,
        geaendert,
    })
}

fn stelle_ap_konto_bereit(held: &mut Heldenentwurf) {
    held.ap_konto.get_or_insert_with(|| Punktekonto {
        waehrung: Waehrung::Ap,
        startwert: 0,
        buchungen: Vec::new(),
        saldo: 0,
    });
}

fn setze_alter(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    alterswahl: Alterswahl,
) -> Result<(), WizardAenderungsfehler> {
    let gruppen_id = altersgruppen_id(held, paket).ok_or_else(|| {
        eingabefehler(
            "Für die gewählte Rasse fehlt die Altersgruppe.",
            "/alter/grundgruppe",
        )
    })?;
    let gruppe = &paket.kataloge.altersgrundgruppe[&gruppen_id];
    if let Alterswahl::Gewuerfelt { ergebnisse } = &alterswahl {
        pruefe_wuerfe(
            ergebnisse,
            gruppe.zufallsformel.anzahl as usize,
            gruppe.zufallsformel.seiten,
            "/alter/wahl/ergebnisse",
        )?;
    }
    stelle_ap_konto_bereit(held);
    held.talente.get_or_insert_with(BTreeMap::new);
    held.alter = Some(Alterszustand {
        grundgruppe: referenz(paket, Katalogart::Altersgrundgruppe, gruppen_id.as_str())?,
        minimum: Fachzahl::neu(gruppe.minimum).expect("Schema garantiert endliche Zahl"),
        maximum: Fachzahl::neu(gruppe.maximum).expect("Schema garantiert endliche Zahl"),
        zufallsformel: formeltext(&gruppe.zufallsformel),
        wahl: alterswahl,
        modifikatoren: Vec::new(),
        endalter: Fachzahl::neu(0.0).expect("endlich"),
    });
    Ok(())
}

fn wende_rohe_aenderung_an(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    aenderung: WizardAenderungDto,
) -> Result<(), WizardAenderungsfehler> {
    match aenderung {
        WizardAenderungDto::Paketauswahl { auswahl } => {
            let wechsel =
                auswahl.bereich == heldenprogramm_contracts::WizardPaketbereich::Profession;
            katalog::anwenden(held, paket, auswahl)?;
            if wechsel {
                ausbildungszeit::entferne_fremde_zeit(held, paket);
            }
        }
        WizardAenderungDto::Professionszeit { auswahl, zeit } => {
            ausbildungszeit::anwenden(held, paket, auswahl, zeit)?;
        }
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
                    sonderfertigkeitsvariante: None,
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
            ausbildungszeit::entferne_fremde_zeit(held, paket);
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
            let (minimum, maximum) = heldenprogramm_rule_engine::sozialstatusrahmen(held, paket)
                .map_err(enginefehler)?;
            held.sozialstatus = Some(Sozialstatus {
                profession_minimum: minimum,
                kultur_maximum: Some(maximum),
                profession_maximum: maximum,
                effektives_maximum: maximum,
                gewaehlt: sozialstatus,
                gp_kosten: 0,
            });
        }
        WizardAenderungDto::VorNachteileUndSonderfertigkeiten {
            veteran,
            gebildet,
            punkte_nachteile,
            besonderer_besitz_stufe,
            sprachbegabung,
            freie_merkmale,
            ersatzverbilligungen,
        } => {
            if paket.manifest.schema_version.wert() >= 44 && gebildet.is_some_and(|wert| wert > 5) {
                return Err(eingabefehler(
                    "Gebildet erlaubt höchstens 5 GP.",
                    "/vorteile/gebildet",
                ));
            }
            if gebildet.is_some_and(|wert| wert <= 0) {
                return Err(eingabefehler(
                    "Gebildet benötigt einen positiven GP-Wert.",
                    "/vorteile/gebildet",
                ));
            }
            let mut vorteile = held.vorteile.clone().unwrap_or_default();
            vorteile.retain(|m| !matches!(referenz_id(&m.katalog), Some(VETERAN_ID | GEBILDET_ID)));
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
            if let Some(stufe) = besonderer_besitz_stufe {
                besitz::setze_vorteil(held, paket, stufe)?;
            }
            if let Some(gewaehlt) = sprachbegabung {
                merkmalsangebot::setze_sprachbegabung(held, paket, gewaehlt)?;
            }
            for (id, wert) in punkte_nachteile {
                let d = paket
                    .kataloge
                    .merkmal
                    .get(&id)
                    .filter(|d| heldenprogramm_rule_data::punktmerkmal_gueltig(paket, d))
                    .ok_or_else(|| {
                        eingabefehler("Dieser Punktnachteil ist nicht verfügbar.", "/nachteile")
                    })?;
                if wert < 0 || wert > i32::from(d.punktebereich.as_ref().expect("geprüft").maximum)
                {
                    return Err(eingabefehler(
                        "Ungültige zusätzliche Nachteilspunkte.",
                        "/nachteile",
                    ));
                }
                let werte = held.nachteile.get_or_insert_with(Vec::new);
                // Einen unveränderten eigenen Eintrag samt Instanz-ID bewahren.
                let eigene = werte
                    .iter()
                    .filter(|m| !m.automatisch && referenz_id(&m.katalog) == Some(id.as_str()))
                    .collect::<Vec<_>>();
                if eigene.len() == 1 && eigene[0].auspraegung == Merkmalsauspraegung::Integer(wert)
                {
                    continue;
                }
                werte.retain(|m| m.automatisch || referenz_id(&m.katalog) != Some(id.as_str()));
                if wert > 0 {
                    let mut w = merkmal(paket, id.as_str(), Merkmalsauspraegung::Integer(wert))?;
                    w.instanz_id = InstanzId::neu(format!("wizard:nachteil:{}", id.as_str()))
                        .expect("Instanz");
                    werte.push(w);
                }
            }
            held.nachteile.get_or_insert_with(Vec::new);
            if let Some(eingabe) = freie_merkmale {
                freie_merkmale::setzen(held, paket, eingabe)?;
            }
            if let Some(wahlen) = ersatzverbilligungen {
                ersatzverbilligung::setze_wahlen(held, paket, wahlen)?;
            }
        }
        WizardAenderungDto::StartApFertigkeitenZauberUndAlter { alterswahl } => {
            setze_alter(held, paket, alterswahl)?
        }
        WizardAenderungDto::TiergestaltenSteigern { alterswahl, ziele } => {
            tiergestalten::setzen(held, paket, ziele)?;
            setze_alter(held, paket, alterswahl)?;
        }
        WizardAenderungDto::LehrzauberSteigern { alterswahl, ziele } => {
            lehrsteigerungen::setzen(held, paket, ziele)?;
            setze_alter(held, paket, alterswahl)?;
        }
        WizardAenderungDto::TalentwerteSteigern { alterswahl, ziele } => {
            setze_alter(held, paket, alterswahl)?;
            talentgrenzen::setzen(held, paket, ziele)?;
        }
        WizardAenderungDto::RitualkenntnisSteigern {
            alterswahl,
            talent,
            erwartet,
            ziel,
        } => {
            setze_alter(held, paket, alterswahl)?;
            ritualkenntnis::setzen(held, paket, talent, erwartet, ziel)?;
        }
        WizardAenderungDto::SpezialisierungSteigern {
            alterswahl,
            talent,
            variante,
            steigern,
        } => {
            setze_alter(held, paket, alterswahl)?;
            spezialisierung::setzen(held, paket, talent, variante, steigern)?;
        }
        WizardAenderungDto::AbgeleiteteWerte => {
            held.abgeleitete_werte = Some(leere_abgeleitete_werte());
        }
        WizardAenderungDto::Kampfwerte => {
            ersetze_aktive_kampfwerte(held, kampfangebote(held, paket));
        }
        WizardAenderungDto::Kampfwertaufteilung { aufteilungen } => {
            let mut angebote = kampfangebote(held, paket);
            let mut gesehen = BTreeSet::new();
            for aufteilung in aufteilungen {
                if !gesehen.insert(aufteilung.talent.clone()) {
                    return Err(eingabefehler(
                        "Eine Kampfwertaufteilung wurde doppelt angegeben.",
                        "/kampfwerte",
                    ));
                }
                let Some(angebot) = angebote.iter_mut().find(|angebot| {
                    angebot.modus == Kampfmodus::Nahkampf
                        && referenz_id(&angebot.talent) == Some(aufteilung.talent.as_str())
                }) else {
                    return Err(eingabefehler(
                        "Die Aufteilung gehört zu keinem aktiven Nahkampftalent.",
                        "/kampfwerte",
                    ));
                };
                angebot.at_anteil = aufteilung.at_anteil;
                angebot.pa_anteil = aufteilung.pa_anteil;
            }
            // Die Transaktion ersetzt alle verteilbaren Anteile. Ausgelassene
            // positive Talente bleiben offen und werden von der Engine geprüft.
            for angebot in &mut angebote {
                if angebot.modus == Kampfmodus::Nahkampf
                    && angebot.talentwert != 0
                    && referenz_id(&angebot.talent)
                        .is_some_and(|id| !gesehen.contains(&katalog_id(id)))
                {
                    angebot.at_anteil = None;
                    angebot.pa_anteil = None;
                }
            }
            ersetze_aktive_kampfwerte(held, angebote);
        }
        WizardAenderungDto::Ausruestung { besitzwahl } => {
            if let Some(wahl) = besitzwahl {
                besitz::setze_wahl(held, paket, wahl)?;
            }
            held.ausruestung.get_or_insert_with(|| Ausruestung {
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
                zwanzig_fragen: held
                    .biografie
                    .take()
                    .map(|b| b.zwanzig_fragen)
                    .unwrap_or_default(),
            });
        }
    }
    Ok(())
}

fn ersetze_aktive_kampfwerte(
    held: &mut Heldenentwurf,
    mut angebote: Vec<heldenprogramm_domain::Kampfwert>,
) {
    let bekannte_ids = angebote
        .iter()
        .filter_map(|wert| referenz_id(&wert.talent))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    // Nicht mehr angebotene Altentscheidungen bleiben bis zum gemeinsamen
    // Abgleich erhalten, damit dieser ihr Verwerfen nachvollziehbar meldet.
    angebote.extend(held.kampfwerte.iter().flatten().filter(|wert| {
        !matches!(&wert.talent, Katalogreferenz::Aufgeloest { katalogart: Katalogart::Fertigkeit, id, .. } if bekannte_ids.contains(id.as_str()))
    }).cloned());
    held.kampfwerte = Some(angebote);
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
    let vorgaben = erstellungsvorgaben(entwurf, paket);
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
                formular: schrittformular(entwurf, paket, *schritt, &vorgaben),
            }
        })
        .collect();
    WizardSnapshotDto {
        sitzungsrevision: None,
        heldenentwurf: entwurf.clone(),
        schritte,
        pruefergebnisse,
        regelversion: paket.manifest.regelversion.as_str().to_owned(),
        paket_version: paket.manifest.paket_version.as_str().to_owned(),
        schema_version: paket.manifest.schema_version.wert(),
        verworfene_folgeentscheidungen,
    }
}

#[cfg(test)]
fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    schritt: Erstellungsschritt,
) -> WizardFormularDto {
    schrittformular(held, paket, schritt, &erstellungsvorgaben(held, paket))
}

fn schrittformular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    schritt: Erstellungsschritt,
    vorgaben: &Erstellungsvorgaben,
) -> WizardFormularDto {
    use heldenprogramm_contracts::WizardPaketbereich;
    let paketauswahl = |bereich| WizardFormularDto::Paketauswahl {
        formular: Box::new(katalog::paketformular(held, paket, bereich, vorgaben)),
    };
    match schritt {
        Erstellungsschritt::Rasse => paketauswahl(WizardPaketbereich::Rasse),
        Erstellungsschritt::Kultur => paketauswahl(WizardPaketbereich::Kultur),
        Erstellungsschritt::Profession => paketauswahl(WizardPaketbereich::Profession),
        Erstellungsschritt::Konzept => WizardFormularDto::Konzept {
            rolle: held
                .konzept
                .as_ref()
                .map(|wert| wert.rolle.clone())
                .unwrap_or_default(),
            notizen: held.konzept.as_ref().and_then(|wert| wert.notizen.clone()),
            geschlecht: held.geschlecht,
        },
        Erstellungsschritt::EigenschaftenUndSozialstatus => {
            let (minimum, maximum) = vorgaben.sozialstatus.as_ref().copied().unwrap_or((0, 0));
            WizardFormularDto::EigenschaftenUndSozialstatus {
                basiswerte: vorgaben
                    .eigenschaften
                    .as_ref()
                    .cloned()
                    .unwrap_or_else(|_| {
                        alle_eigenschaften()
                            .into_iter()
                            .map(|e| (e, EIGENSCHAFT_BASIS_MINIMUM))
                            .collect()
                    }),
                sozialstatus: held.sozialstatus.as_ref().map(|wert| wert.gewaehlt),
                eigenschaft_minimum: EIGENSCHAFT_BASIS_MINIMUM,
                eigenschaft_maximum: EIGENSCHAFT_BASIS_MAXIMUM,
                eigenschaftssumme_maximum: EIGENSCHAFTSSUMME_MAXIMUM,
                sozialstatus_minimum: minimum,
                sozialstatus_maximum: maximum,
            }
        }
        Erstellungsschritt::VorNachteileUndSonderfertigkeiten => {
            if !paket
                .referenzindex
                .merkmal
                .contains_key(&katalog_id(VETERAN_ID))
                || !paket
                    .referenzindex
                    .merkmal
                    .contains_key(&katalog_id(GEBILDET_ID))
            {
                return WizardFormularDto::Hinweis { meldung: "Freie Vor- und Nachteile sowie Sonderfertigkeitskäufe folgen in einem eigenen Arbeitspaket.".into() };
            }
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
            let merkmalsangebot = merkmalsangebot::formular(
                held,
                paket,
                vorgaben.ohne_freigaben.as_deref().unwrap_or_default(),
            )
            .map(Box::new);
            WizardFormularDto::VorNachteileUndSonderfertigkeiten {
                veteran,
                gebildet,
                veteran_option: option(paket, Katalogart::Merkmal, VETERAN_ID),
                gebildet_option: option(paket, Katalogart::Merkmal, GEBILDET_ID),
                paketweihe: heldenprogramm_rule_engine::paketweihe(held, paket).map(Box::new),
                punktnachteile: paket
                    .kataloge
                    .merkmal
                    .values()
                    .filter(|d| heldenprogramm_rule_data::punktmerkmal_gueltig(paket, d))
                    .map(|d| {
                        let mut automatisch = 0_i32;
                        let mut eigene_punkte = 0_i32;
                        for w in held
                            .nachteile
                            .iter()
                            .flatten()
                            .filter(|w| referenz_id(&w.katalog) == Some(d.id.as_str()))
                        {
                            if let Merkmalsauspraegung::Integer(n) = w.auspraegung {
                                if w.automatisch {
                                    automatisch = automatisch.saturating_add(n);
                                } else {
                                    eigene_punkte = eigene_punkte.saturating_add(n);
                                }
                            }
                        }
                        let b = d.punktebereich.as_ref().expect("geprüft");
                        WizardPunktnachteilDto {
                            option: option(paket, Katalogart::Merkmal, d.id.as_str()),
                            automatisch,
                            eigene_punkte,
                            gesamt: automatisch.saturating_add(eigene_punkte),
                            minimum: i32::from(b.minimum),
                            maximum: i32::from(b.maximum),
                            eigene_punkte_maximum: (i32::from(b.maximum) - automatisch).max(0),
                        }
                    })
                    .filter(|m| {
                        m.eigene_punkte > 0
                            || !merkmalsangebot.as_ref().is_some_and(|angebot| {
                                angebot.ausgeschlossen.iter().any(|a| a.id == m.option.id)
                            })
                    })
                    .collect(),
                besitzvorteil: besitz::vorteilformular(held, paket).map(Box::new),
                merkmalsangebot,
                paketvergaben: paketvergaben::formular(held, paket).map(Box::new),
                ersatzverbilligungen: ersatzverbilligung::formular(held, paket),
            }
        }
        Erstellungsschritt::StartApFertigkeitenZauberUndAlter => {
            let Some(gruppen_id) = altersgruppen_id(held, paket) else {
                return WizardFormularDto::Hinweis { meldung: "Zuerst eine Rasse wählen. Ihre Altersgruppe muss im Regelpaket zugeordnet sein.".into() };
            };
            let gruppe = &paket.kataloge.altersgrundgruppe[&gruppen_id];
            let aktuelle = held
                .alter
                .as_ref()
                .and_then(|alter| match &alter.wahl {
                    Alterswahl::Gewuerfelt { ergebnisse } => Some(ergebnisse.clone()),
                    Alterswahl::Frei { .. } => None,
                })
                .unwrap_or_default();
            WizardFormularDto::StartApFertigkeitenZauberUndAlter {
                tiergestalten: tiergestalten::formular(held, paket),
                ritualkenntnis: ritualkenntnis::formular(held, paket),
                talentgrenzen: talentgrenzen::formular(held, paket),
                spezialisierungen: spezialisierung::formular(held, paket),
                grundgruppe: option(paket, Katalogart::Altersgrundgruppe, gruppen_id.as_str()),
                minimum: gruppe.minimum.round() as i32,
                maximum: (!gruppe.freies_alter_ohne_obergrenze)
                    .then(|| gruppe.maximum.round() as i32),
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
        Erstellungsschritt::Kampfwerte => {
            let stilboni = waffenlose_stilboni(held, paket);
            WizardFormularDto::Kampfwerte {
                bestaetigt: held.kampfwerte.is_some(),
                angebote: kampfangebote(held, paket)
                    .into_iter()
                    .filter_map(|werte| {
                        let id = referenz_id(&werte.talent)?;
                        Some(WizardKampfangebotDto {
                            talent: option(paket, Katalogart::Fertigkeit, id),
                            stilbonus: stilboni
                                .get(&katalog_id(id))
                                .filter(|bonus| **bonus != (0, 0))
                                .map(|&(attacke, parade)| WizardStilbonusDto { attacke, parade }),
                            werte,
                        })
                    })
                    .collect(),
            }
        }
        Erstellungsschritt::Ausruestung => WizardFormularDto::Ausruestung {
            bestaetigt: held.ausruestung.is_some(),
            grundausruestung: held
                .ausruestung
                .iter()
                .flat_map(Ausruestung::paketpositionen)
                .map(|(_, katalog, anzahl)| WizardGrundausruestungDto {
                    katalog: katalog.clone(),
                    anzahl,
                })
                .collect(),
            besitzwahl: besitz::wahlformular(
                held,
                paket,
                vorgaben.ohne_freigaben.as_deref().unwrap_or_default(),
            ),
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
        Katalogart::Rassenvariante => paket.referenzindex.rassenvariante.get(id),
        Katalogart::Kultur => paket.referenzindex.kultur.get(id),
        Katalogart::Kulturvariante => paket.referenzindex.kulturvariante.get(id),
        Katalogart::Profession => paket.referenzindex.profession.get(id),
        Katalogart::Professionsvariante => paket.referenzindex.professionsvariante.get(id),
        Katalogart::Merkmal => paket.referenzindex.merkmal.get(id),
        Katalogart::Fertigkeit => paket.referenzindex.fertigkeit.get(id),
        Katalogart::Altersgrundgruppe => paket.referenzindex.altersgrundgruppe.get(id),
        Katalogart::Ausruestung => paket.referenzindex.ausruestung.get(id),
        Katalogart::Sonderfertigkeit => paket.referenzindex.sonderfertigkeit.get(id),
        Katalogart::Zauber => paket.referenzindex.zauber.get(id),
        Katalogart::Liturgie => paket.referenzindex.liturgie.get(id),
        Katalogart::Ritual => paket.referenzindex.ritual.get(id),
        Katalogart::Tradition => paket.referenzindex.tradition.get(id),
        Katalogart::Repraesentation => paket.referenzindex.repraesentation.get(id),
        Katalogart::Weihe => paket.referenzindex.weihe.get(id),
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
        seiten_je_wurf: None,
        bonus: wurf.bonus,
        aktuelle_ergebnisse,
    }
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
    } else if pfad.starts_with("/auswahlen/profession")
        || pfad.starts_with("/auswahlen/weitere_professionen")
        || (pfad.starts_with("/auswahlen/paketwahlen")
            && ordne_regel_id_zu(ergebnis.regel_id.as_str()) == Erstellungsschritt::Profession)
    {
        Erstellungsschritt::Profession
    } else if pfad.starts_with("/auswahlen/kultur") || pfad.starts_with("/auswahlen/paketwahlen") {
        Erstellungsschritt::Kultur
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

fn altersgruppen_id(held: &Heldenentwurf, paket: &Regelpaket) -> Option<KatalogId> {
    let rasse = held
        .auswahlen
        .as_ref()?
        .rasse
        .as_ref()
        .and_then(referenz_id)?;
    let eintrag = paket.kataloge.rasse.get(&katalog_id(rasse))?;
    match &eintrag.altersgrundgruppe {
        Some(heldenprogramm_rule_data::RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Altersgrundgruppe,
            id,
        }) => paket
            .kataloge
            .altersgrundgruppe
            .contains_key(id)
            .then(|| id.clone()),
        // Der Container kann ältere unveränderte Katalogeinträge enthalten.
        // Nur eine belegte v7-Herkunft erhält die historische Gleich-ID-Zuordnung.
        None if paket
            .referenzindex
            .rasse
            .get(&eintrag.id)
            .is_some_and(|index| {
                index
                    .ursprungs_schema_version
                    .is_some_and(|version| version.wert() == 7)
                    || index.ursprungs_schema_version.is_none()
                        && paket.manifest.schema_version.wert() == 7
            }) =>
        {
            paket
                .kataloge
                .altersgrundgruppe
                .contains_key(&eintrag.id)
                .then(|| eintrag.id.clone())
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kampfformular_testfall() -> (Regelpaket, Heldenentwurf) {
        let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap();
        let definition = paket
            .kataloge
            .fertigkeit
            .get_mut(&katalog_id("neutrales-talent"))
            .unwrap();
        if let heldenprogramm_rule_data::Fertigkeitseintrag::Talent { gruppe, probe, .. } =
            definition
        {
            *gruppe = heldenprogramm_rule_data::Talentgruppe::Kampf;
            *probe = heldenprogramm_rule_data::Talentprobe::Kampftechnik {
                kampfart: heldenprogramm_rule_data::Kampftalentart::BewaffneterNahkampf,
            };
        }
        let mut held = Heldenentwurf::neu(
            paket.manifest.regelversion.clone(),
            heldenprogramm_domain::Regelprofil {
                id: heldenprogramm_domain::RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: BTreeSet::new(),
                spielleiterentscheidungen: BTreeSet::new(),
            },
        );
        let definition = &paket.kataloge.fertigkeit[&katalog_id("neutrales-talent")];
        held.talente = Some(BTreeMap::from([(
            katalog_id("neutrales-talent"),
            heldenprogramm_domain::Fertigkeitszustand {
                katalog: referenz(&paket, Katalogart::Fertigkeit, "neutrales-talent").unwrap(),
                art: definition.art(),
                basis_talent: true,
                aktiviert: true,
                startwert_aus_paketen: Some(3),
                steigerungen: Vec::new(),
                endwert: 3,
                steigerungsspalte: definition.steigerungsspalte(),
                eigenschaftsprobe: Vec::new(),
                begabung: false,
            },
        )]));
        (paket, held)
    }

    #[test]
    fn namenswechsel_erhaelt_antworten_nach_dateirundlauf() {
        use heldenprogramm_contracts::{lade_heldendatei, serialisiere_heldendatei, Heldendatei};
        let (paket, mut held) = kampfformular_testfall();
        let antworten = BTreeMap::from([("frage".to_owned(), "Antwort".to_owned())]);
        held.biografie = Some(Biografie {
            name: "Vorher".into(),
            aussehen: None,
            hintergrund: None,
            motivation: None,
            zwanzig_fragen: antworten.clone(),
        });
        let datei = Heldendatei::neu(held, &paket.manifest).unwrap();
        let geladen = lade_heldendatei(&serialisiere_heldendatei(&datei).unwrap()).unwrap();
        let neu = wende_wizardaenderung_an(
            geladen.dokument.heldenentwurf().unwrap(),
            &paket,
            WizardAenderungDto::Persoenlichkeit {
                name: "Nachher".into(),
                aussehen: None,
                hintergrund: None,
                motivation: None,
            },
        )
        .unwrap();
        let bio = neu.heldenentwurf.biografie.unwrap();
        assert_eq!(bio.name, "Nachher");
        assert_eq!(bio.zwanzig_fragen, antworten);
    }

    #[test]
    fn alterswechsel_erhaelt_steigerung_und_eigene_ap_buchung() {
        use heldenprogramm_domain::{
            Auswahlen, Buchung, BuchungsId, Steigerung, Steigerungsgrund, UrsprungId, Zahlungsart,
        };
        use heldenprogramm_rule_data::RegeldatenKatalogreferenz;
        let (mut paket, mut held) = kampfformular_testfall();
        paket
            .kataloge
            .rasse
            .get_mut(&katalog_id("neutrale-rasse"))
            .unwrap()
            .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Altersgrundgruppe,
            id: katalog_id("neutrale-altersgrundgruppe"),
        });
        held.auswahlen = Some(Auswahlen {
            rasse: Some(referenz(&paket, Katalogart::Rasse, "neutrale-rasse").unwrap()),
            ..Default::default()
        });
        let id = katalog_id("neutrales-talent");
        let quelle = paket.referenzindex.fertigkeit[&id].quelle.clone();
        held.talente
            .as_mut()
            .unwrap()
            .get_mut(&id)
            .unwrap()
            .steigerungen
            .push(Steigerung {
                von: Some(0),
                auf: 1,
                ap_kosten: 0,
                grund: Steigerungsgrund::Wertsteigerung,
                quelle: quelle.clone(),
            });
        held.ap_konto = Some(Punktekonto {
            waehrung: Waehrung::Ap,
            startwert: 0,
            saldo: 0,
            buchungen: vec![Buchung {
                id: BuchungsId::neu("eigene-buchung").unwrap(),
                betrag: -1,
                kategorie: "talent".into(),
                ursprung_id: UrsprungId::neu("eingabe").unwrap(),
                zahlungsart: Zahlungsart::Gewaehlt,
                quelle,
                zweckbindung: None,
            }],
        });
        let vorher = heldenprogramm_rule_engine::werte_heldenentwurf_aus(&held, &paket).unwrap();
        assert_eq!(vorher.talente.as_ref().unwrap()[&id].steigerungen.len(), 1);
        let neu = wende_wizardaenderung_an(
            &vorher,
            &paket,
            WizardAenderungDto::StartApFertigkeitenZauberUndAlter {
                alterswahl: Alterswahl::Frei {
                    alter: Fachzahl::neu(17.0).unwrap(),
                },
            },
        )
        .unwrap()
        .heldenentwurf;
        assert_eq!(neu.talente, vorher.talente);
        assert_eq!(neu.ap_konto, vorher.ap_konto);
        assert!(neu.alter.is_some());
    }

    #[test]
    fn kampfformular_erhaelt_anteile_ohne_stille_positive_vorauswahl() {
        let (paket, mut held) = kampfformular_testfall();
        let WizardFormularDto::Kampfwerte { angebote, .. } =
            formular(&held, &paket, Erstellungsschritt::Kampfwerte)
        else {
            panic!("Kampfwerte erwartet")
        };
        assert_eq!(angebote.len(), 1);
        assert!(angebote[0].stilbonus.is_none());
        assert!(serde_json::to_value(&angebote[0])
            .unwrap()
            .get("stilbonus")
            .is_none());
        assert_eq!(
            (angebote[0].werte.at_anteil, angebote[0].werte.pa_anteil),
            (None, None)
        );
        assert!(
            held.kampfwerte.is_none(),
            "Formularprojektion ändert den Helden nicht"
        );
        let aenderung = WizardAenderungDto::Kampfwertaufteilung {
            aufteilungen: vec![heldenprogramm_contracts::WizardKampfaufteilungDto {
                talent: katalog_id("neutrales-talent"),
                at_anteil: Some(2),
                pa_anteil: Some(1),
            }],
        };
        wende_rohe_aenderung_an(&mut held, &paket, aenderung).unwrap();
        // Auch der historische Bestätigungsbefehl darf die echte Wahl nicht löschen.
        wende_rohe_aenderung_an(&mut held, &paket, WizardAenderungDto::Kampfwerte).unwrap();
        let WizardFormularDto::Kampfwerte { angebote, .. } =
            formular(&held, &paket, Erstellungsschritt::Kampfwerte)
        else {
            panic!("Kampfwerte erwartet")
        };
        assert_eq!(
            (angebote[0].werte.at_anteil, angebote[0].werte.pa_anteil),
            (Some(2), Some(1))
        );
    }

    #[test]
    fn kampfformular_projeziert_stilboni_ohne_unbekannte_endwerte_zu_erfinden() {
        use heldenprogramm_domain::{
            Sonderfertigkeitsherkunft, Sonderfertigkeitszustand, Verbreitung, Zahlungswaehrung,
        };
        use heldenprogramm_rule_data::{
            Fertigkeitseintrag, Kampftalentart, RegeldatenKatalogreferenz, Schemaversion,
            Sonderfertigkeitswirkung, Talentprobe,
        };
        let (mut paket, mut held) = kampfformular_testfall();
        paket.manifest.schema_version = Schemaversion::V28;
        if let Fertigkeitseintrag::Talent { probe, .. } = paket
            .kataloge
            .fertigkeit
            .get_mut(&katalog_id("neutrales-talent"))
            .unwrap()
        {
            *probe = Talentprobe::Kampftechnik {
                kampfart: Kampftalentart::WaffenloserKampf,
            };
        }
        let sf = paket
            .kataloge
            .sonderfertigkeit
            .get_mut(&katalog_id("neutrale-sonderfertigkeit"))
            .unwrap();
        sf.voraussetzungen.clear();
        sf.wirkungen = vec![Sonderfertigkeitswirkung::WaffenloserStilbonus {
            talent: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Fertigkeit,
                id: katalog_id("neutrales-talent"),
            },
            attacke: 1,
            parade: 1,
        }];
        paket
            .referenzindex
            .sonderfertigkeit
            .get_mut(&katalog_id("neutrale-sonderfertigkeit"))
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V28);
        held.sonderfertigkeiten.push(Sonderfertigkeitszustand {
            instanz_id: InstanzId::neu("neutraler-stil").unwrap(),
            katalog: referenz(
                &paket,
                Katalogart::Sonderfertigkeit,
                "neutrale-sonderfertigkeit",
            )
            .unwrap(),
            variante: None,
            freie_auspraegung: None,
            lernbeleg: None,
            herkunft: Sonderfertigkeitsherkunft::Gekauft,
            zahlungswaehrung: Zahlungswaehrung::Ap,
            listenpreis_ap: None,
            rabattquellen: vec![],
            effektive_ap_kosten: 0,
            effektive_gp_kosten: None,
            verbreitung: Verbreitung::Fest(4),
            voraussetzungen_erfuellt: true,
            erworben: true,
            einsetzbar: true,
        });
        let WizardFormularDto::Kampfwerte { angebote, .. } =
            formular(&held, &paket, Erstellungsschritt::Kampfwerte)
        else {
            panic!("Kampfwerte erwartet")
        };
        assert_eq!(
            angebote[0].stilbonus,
            Some(WizardStilbonusDto {
                attacke: 1,
                parade: 1
            })
        );
        assert_eq!(angebote[0].werte.talentwert, 3);
        assert_eq!(
            (angebote[0].werte.attacke, angebote[0].werte.parade),
            (None, None)
        );
        held.sonderfertigkeiten[0].einsetzbar = false;
        let WizardFormularDto::Kampfwerte { angebote, .. } =
            formular(&held, &paket, Erstellungsschritt::Kampfwerte)
        else {
            panic!("Kampfwerte erwartet")
        };
        assert!(angebote[0].stilbonus.is_none());
    }

    #[test]
    fn fremde_und_doppelte_kampfaufteilungen_aendern_die_sitzung_nicht() {
        let (paket, held) = kampfformular_testfall();
        let original = held.clone();
        let zeile = heldenprogramm_contracts::WizardKampfaufteilungDto {
            talent: katalog_id("neutrales-talent"),
            at_anteil: Some(2),
            pa_anteil: Some(1),
        };
        for aufteilungen in [
            vec![zeile.clone(), zeile.clone()],
            vec![heldenprogramm_contracts::WizardKampfaufteilungDto {
                talent: katalog_id("fremd"),
                ..zeile
            }],
        ] {
            assert!(wende_wizardaenderung_an(
                &held,
                &paket,
                WizardAenderungDto::Kampfwertaufteilung { aufteilungen }
            )
            .is_err());
            assert_eq!(held, original);
        }
    }

    #[test]
    fn kampfbestaetigung_meldet_verworfene_inkonsistente_altzeile() {
        let (paket, mut held) = kampfformular_testfall();
        let mut alt = kampfangebote(&held, &paket).remove(0);
        if let Katalogreferenz::Aufgeloest { katalogart, .. } = &mut alt.talent {
            *katalogart = Katalogart::Sonderfertigkeit;
        }
        held.kampfwerte = Some(vec![alt]);
        let vorher = held.clone();
        let neu = wende_wizardaenderung_an(&held, &paket, WizardAenderungDto::Kampfwerte).unwrap();
        assert_eq!(held, vorher);
        assert!(neu
            .verworfene_folgeentscheidungen
            .iter()
            .any(|v| v.art == heldenprogramm_rule_engine::Folgeentscheidungsart::Kampfwert));
        assert!(neu
            .heldenentwurf
            .kampfwerte
            .unwrap()
            .iter()
            .all(|k| matches!(
                k.talent,
                Katalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    ..
                }
            )));
    }

    #[test]
    fn eigenschaftsformular_trennt_grenzen_und_erhaelt_gespeicherte_werte() {
        let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap();
        paket
            .kataloge
            .profession
            .get_mut(&katalog_id("neutrale-profession"))
            .unwrap()
            .so_rahmen = Some(heldenprogramm_rule_data::Intervall { von: 5, bis: 10 });
        paket
            .kataloge
            .kultur
            .get_mut(&katalog_id("neutrale-kultur"))
            .unwrap()
            .so_maximum = Some(9);
        let mut held = Heldenentwurf::neu(
            paket.manifest.regelversion.clone(),
            heldenprogramm_domain::Regelprofil {
                id: heldenprogramm_domain::RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: BTreeSet::new(),
                spielleiterentscheidungen: BTreeSet::new(),
            },
        );
        held.auswahlen = Some(heldenprogramm_domain::Auswahlen {
            kultur: Some(referenz(&paket, Katalogart::Kultur, "neutrale-kultur").unwrap()),
            profession: Some(
                referenz(&paket, Katalogart::Profession, "neutrale-profession").unwrap(),
            ),
            ..Default::default()
        });
        for bestehender_wert in [None, Some(14), Some(7)] {
            held.eigenschaften = bestehender_wert.map(|wert| {
                let basiswert = Fachzahl::neu(f64::from(wert)).unwrap();
                BTreeMap::from([(
                    Eigenschaft::Mut,
                    Wertzustand {
                        basiswert,
                        modifikatoren: Vec::new(),
                        endwert: Fachzahl::neu(f64::from(wert + 1)).unwrap(),
                    },
                )])
            });
            let vorher = held.clone();
            let WizardFormularDto::EigenschaftenUndSozialstatus {
                basiswerte,
                eigenschaft_minimum,
                eigenschaft_maximum,
                eigenschaftssumme_maximum,
                sozialstatus_minimum,
                sozialstatus_maximum,
                ..
            } = formular(
                &held,
                &paket,
                Erstellungsschritt::EigenschaftenUndSozialstatus,
            )
            else {
                panic!("Eigenschaftsformular erwartet")
            };
            assert_eq!(
                held, vorher,
                "Die Vorbelegung darf den gespeicherten Helden nicht ändern"
            );
            assert_eq!((eigenschaft_minimum, eigenschaft_maximum), (8, 14));
            assert_eq!(eigenschaftssumme_maximum, 100);
            assert_eq!((sozialstatus_minimum, sozialstatus_maximum), (5, 9));
            assert_eq!(basiswerte.len(), 8);
            assert_eq!(basiswerte[&Eigenschaft::Mut], bestehender_wert.unwrap_or(8));
            assert_eq!(
                basiswerte.values().sum::<i32>(),
                56 + bestehender_wert.unwrap_or(8)
            );
        }
    }

    #[test]
    fn referenzprofil_verwendet_stabile_ids() {
        assert_eq!(RASSE_ID, "mittellaender");
        assert_eq!(KULTUR_ID, "mittellaendische-staedte");
        assert_eq!(PROFESSION_ID, "handwerker-handwerkerin");
    }

    #[test]
    fn gemischte_pakete_behalten_nur_belegte_historische_alterszuordnungen() {
        use heldenprogramm_rule_data::{RegeldatenKatalogreferenz, Schemaversion};
        let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap();
        let rasse_id = katalog_id("neutrale-rasse");
        let alters_id = katalog_id("neutrale-altersgrundgruppe");
        let mut historische_gruppe = paket.kataloge.altersgrundgruppe[&alters_id].clone();
        historische_gruppe.id = rasse_id.clone();
        paket
            .kataloge
            .altersgrundgruppe
            .insert(rasse_id.clone(), historische_gruppe);
        let mut held = Heldenentwurf::neu(
            paket.manifest.regelversion.clone(),
            heldenprogramm_domain::Regelprofil {
                id: heldenprogramm_domain::RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: BTreeSet::new(),
                spielleiterentscheidungen: BTreeSet::new(),
            },
        );
        held.auswahlen = Some(heldenprogramm_domain::Auswahlen {
            rasse: Some(referenz(&paket, Katalogart::Rasse, rasse_id.as_str()).unwrap()),
            ..Default::default()
        });
        for (container, ursprung, erwartet) in [
            (Schemaversion::V7, None, true),
            (Schemaversion::V8, None, false),
            (Schemaversion::V9, None, false),
            (Schemaversion::V9, Some(Schemaversion::V7), true),
            (Schemaversion::V9, Some(Schemaversion::V8), false),
            (Schemaversion::V9, Some(Schemaversion::V9), false),
            (Schemaversion::V10, None, false),
            (Schemaversion::V10, Some(Schemaversion::V7), true),
            (Schemaversion::V10, Some(Schemaversion::V10), false),
            (Schemaversion::V8, Some(Schemaversion::V7), true),
            (Schemaversion::V25, Some(Schemaversion::V7), true),
            (Schemaversion::V25, None, false),
        ] {
            paket.manifest.schema_version = container;
            paket
                .referenzindex
                .rasse
                .get_mut(&rasse_id)
                .unwrap()
                .ursprungs_schema_version = ursprung;
            assert_eq!(
                altersgruppen_id(&held, &paket),
                erwartet.then(|| rasse_id.clone()),
                "Container {container:?}, Ursprung {ursprung:?}"
            );
        }
        paket
            .referenzindex
            .rasse
            .get_mut(&rasse_id)
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V7);
        paket
            .kataloge
            .rasse
            .get_mut(&rasse_id)
            .unwrap()
            .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Altersgrundgruppe,
            id: alters_id.clone(),
        });
        assert_eq!(altersgruppen_id(&held, &paket), Some(alters_id));
        paket
            .kataloge
            .rasse
            .get_mut(&rasse_id)
            .unwrap()
            .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Ausstehend {
            katalogart: Katalogart::Altersgrundgruppe,
            erwartete_id: Some(rasse_id.clone()),
            anzeig_name: "Offene Alterszuordnung".into(),
            grund: heldenprogramm_domain::AusstehenderReferenzgrund::KatalogeintragFehlt,
            detail: None,
            quelle: None,
        });
        assert_eq!(altersgruppen_id(&held, &paket), None);
        paket
            .kataloge
            .rasse
            .get_mut(&rasse_id)
            .unwrap()
            .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Rasse,
            id: rasse_id.clone(),
        });
        assert_eq!(altersgruppen_id(&held, &paket), None);
        paket
            .kataloge
            .rasse
            .get_mut(&rasse_id)
            .unwrap()
            .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Altersgrundgruppe,
            id: katalog_id("fehlende-altersgruppe"),
        });
        assert_eq!(altersgruppen_id(&held, &paket), None);
    }

    #[test]
    fn moderne_alterswahl_trennt_ueblichen_wurfbereich_von_freiem_alter() {
        use heldenprogramm_rule_data::{RegeldatenKatalogreferenz, Schemaversion};
        use heldenprogramm_rule_engine::werte_heldenentwurf_aus;

        let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/neutral.rulepack.json"
        ))
        .unwrap();
        let gruppe = katalog_id("neutrale-altersgrundgruppe");
        let rasse = katalog_id("neutrale-rasse");
        let profession = katalog_id("neutrale-profession");
        let mut held = Heldenentwurf::neu(
            paket.manifest.regelversion.clone(),
            heldenprogramm_domain::Regelprofil {
                id: heldenprogramm_domain::RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: BTreeSet::new(),
                spielleiterentscheidungen: BTreeSet::new(),
            },
        );
        held.auswahlen = Some(heldenprogramm_domain::Auswahlen {
            rasse: Some(referenz(&paket, Katalogart::Rasse, rasse.as_str()).unwrap()),
            profession: Some(
                referenz(&paket, Katalogart::Profession, profession.as_str()).unwrap(),
            ),
            ..Default::default()
        });
        paket
            .kataloge
            .rasse
            .get_mut(&rasse)
            .unwrap()
            .altersgrundgruppe = Some(RegeldatenKatalogreferenz::Aufgeloest {
            katalogart: Katalogart::Altersgrundgruppe,
            id: gruppe.clone(),
        });
        let altersgruppe = paket.kataloge.altersgrundgruppe.get_mut(&gruppe).unwrap();
        altersgruppe.freies_alter_ohne_obergrenze = true;
        altersgruppe.allgemeiner_professionsaufschlag_enthalten = true;
        paket
            .kataloge
            .profession
            .get_mut(&profession)
            .unwrap()
            .zeitaufwendig = true;
        assert!(heldenprogramm_rule_data::pruefe_regeldaten(&paket)
            .iter()
            .any(|m| m.code.as_str() == "ALTERSGRUNDGRUPPE_SCHEMA_UNGUELTIG"));

        paket.manifest.schema_version = Schemaversion::V25;
        let index = paket
            .referenzindex
            .altersgrundgruppe
            .get_mut(&gruppe)
            .unwrap();
        index.ursprungs_schema_version = Some(Schemaversion::V25);
        let schritt = Erstellungsschritt::StartApFertigkeitenZauberUndAlter;
        let WizardFormularDto::StartApFertigkeitenZauberUndAlter {
            minimum,
            maximum,
            wurf,
            ..
        } = formular(&held, &paket, schritt)
        else {
            panic!("Altersformular erwartet");
        };
        assert_eq!((minimum, maximum), (16, None));
        assert_eq!((wurf.anzahl, wurf.seiten, wurf.bonus), (1, 3, 15));

        let anwenden = |paket: &Regelpaket, alterswahl| {
            wende_wizardaenderung_an(
                &held,
                paket,
                WizardAenderungDto::StartApFertigkeitenZauberUndAlter { alterswahl },
            )
        };
        let frei = |alter| Alterswahl::Frei {
            alter: Fachzahl::neu(alter).unwrap(),
        };
        let meldung = |held: &Heldenentwurf, code| {
            held.pruefergebnisse.iter().any(|e| e.code.as_str() == code)
        };
        let spaet = anwenden(&paket, frei(31.0)).unwrap().heldenentwurf;
        assert_eq!(spaet.alter.as_ref().unwrap().endalter.wert(), 34.0);
        assert_eq!(spaet.alter.as_ref().unwrap().maximum.wert(), 18.0);
        assert!(!meldung(&spaet, "STARTALTER_UEBER_MAXIMUM"));
        let zu_jung = anwenden(&paket, frei(15.0)).unwrap().heldenentwurf;
        assert!(meldung(&zu_jung, "STARTALTER_UNTER_MINIMUM"));
        let gewuerfelt = |ergebnisse| Alterswahl::Gewuerfelt { ergebnisse };
        let max_wurf = anwenden(&paket, gewuerfelt(vec![3])).unwrap().heldenentwurf;
        assert_eq!(max_wurf.alter.as_ref().unwrap().endalter.wert(), 21.0);
        for ergebnisse in [vec![], vec![0], vec![4], vec![1, 1]] {
            assert!(anwenden(&paket, gewuerfelt(ergebnisse.clone())).is_err());
            let mut roh = max_wurf.clone();
            roh.alter.as_mut().unwrap().wahl = gewuerfelt(ergebnisse);
            let wert = werte_heldenentwurf_aus(&roh, &paket).unwrap();
            assert!(meldung(&wert, "STARTALTER_WURF_UNGUELTIG"));
        }

        paket
            .kataloge
            .altersgrundgruppe
            .get_mut(&gruppe)
            .unwrap()
            .freies_alter_ohne_obergrenze = false;
        paket
            .referenzindex
            .altersgrundgruppe
            .get_mut(&gruppe)
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V8);
        assert!(matches!(
            formular(&held, &paket, schritt),
            WizardFormularDto::StartApFertigkeitenZauberUndAlter {
                maximum: Some(18),
                ..
            }
        ));
        let spaet = anwenden(&paket, frei(31.0)).unwrap().heldenentwurf;
        assert!(meldung(&spaet, "STARTALTER_UEBER_MAXIMUM"));
        let mut roh = max_wurf;
        roh.alter.as_mut().unwrap().wahl = gewuerfelt(vec![1, 1]);
        let wert = werte_heldenentwurf_aus(&roh, &paket).unwrap();
        assert!(!meldung(&wert, "STARTALTER_WURF_UNGUELTIG"));
    }

    #[test]
    fn wuerfe_werden_strikt_geprueft() {
        assert!(pruefe_wuerfe(&[1, 20], 2, 20, "/wurf").is_ok());
        assert!(pruefe_wuerfe(&[0], 1, 20, "/wurf").is_err());
        assert!(pruefe_wuerfe(&[21], 1, 20, "/wurf").is_err());
        assert!(pruefe_wuerfe(&[1], 2, 20, "/wurf").is_err());
    }
}
