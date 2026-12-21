use std::collections::BTreeSet;

use heldenprogramm_domain::{
    Eigenschaft, Geschlecht, Heldenentwurf, KatalogId, Katalogart, Katalogreferenz,
    Merkmalsauspraegung, Quellenreferenz,
};
use heldenprogramm_rule_data::{
    Bedingung, Magiestatus, OffenerGrund, RegelEigenschaft, RegeldatenKatalogreferenz, Rundungsart,
    Vergleichsoperator, Wertausdruck,
};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Ausdruckswert {
    Zahl(f64),
    Wahrheitswert(bool),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Ausdrucksfehler {
    FehlenderWert(&'static str),
    Typkonflikt(&'static str),
    DivisionDurchNull,
    LeereWertemenge,
    NichtEndlichesErgebnis,
    NegativeRundung,
    Ausstehend {
        grund: OffenerGrund,
        detail: String,
        quelle: Option<Quellenreferenz>,
    },
}

pub(crate) struct Auswertungskontext<'a> {
    pub held: &'a Heldenentwurf,
    pub gewaehlt: BTreeSet<(Katalogart, KatalogId)>,
    pub magiestatus: Option<Magiestatus>,
}

impl Auswertungskontext<'_> {
    fn eigenschaft(&self, eigenschaft: RegelEigenschaft) -> Result<f64, Ausdrucksfehler> {
        let fachwert = match eigenschaft {
            RegelEigenschaft::Mu => Eigenschaft::Mut,
            RegelEigenschaft::Kl => Eigenschaft::Klugheit,
            RegelEigenschaft::In => Eigenschaft::Intuition,
            RegelEigenschaft::Ch => Eigenschaft::Charisma,
            RegelEigenschaft::Ff => Eigenschaft::Fingerfertigkeit,
            RegelEigenschaft::Ge => Eigenschaft::Gewandtheit,
            RegelEigenschaft::Ko => Eigenschaft::Konstitution,
            RegelEigenschaft::Kk => Eigenschaft::Koerperkraft,
        };
        self.held
            .eigenschaften
            .as_ref()
            .and_then(|werte| werte.get(&fachwert))
            .map(|wert| wert.endwert.wert())
            .ok_or(Ausdrucksfehler::FehlenderWert("Eigenschaft"))
    }

    fn merkmalswert(&self, referenz: &RegeldatenKatalogreferenz) -> Result<f64, Ausdrucksfehler> {
        let id = referenz_id(referenz)?;
        let werte = self
            .held
            .vorteile
            .iter()
            .chain(self.held.nachteile.iter())
            .flatten()
            .filter(|wahl| heldenreferenz_id(&wahl.katalog) == Some(id))
            .collect::<Vec<_>>();
        let Some(erster) = werte.first() else {
            return Err(Ausdrucksfehler::FehlenderWert("Merkmal"));
        };
        if werte
            .iter()
            .any(|w| w.automatisch && w.instanz_id.as_str().starts_with("auto-punkte:"))
            && werte
                .iter()
                .all(|w| matches!(w.auspraegung, Merkmalsauspraegung::Integer(_)))
        {
            return Ok(werte
                .iter()
                .map(|w| match w.auspraegung {
                    Merkmalsauspraegung::Integer(n) => f64::from(n),
                    _ => 0.0,
                })
                .sum());
        }
        Ok(match &erster.auspraegung {
            Merkmalsauspraegung::Boolean(wert) => f64::from(*wert as u8),
            Merkmalsauspraegung::Integer(wert) | Merkmalsauspraegung::Stufe(wert) => {
                f64::from(*wert)
            }
            Merkmalsauspraegung::Spezialisierung(_) => 1.0,
        })
    }

    fn fertigkeitswert(
        &self,
        referenz: &RegeldatenKatalogreferenz,
    ) -> Result<f64, Ausdrucksfehler> {
        let id = referenz_id(referenz)?;
        self.held
            .talente
            .as_ref()
            .and_then(|werte| werte.get(id))
            .filter(|wert| wert.aktiviert || wert.basis_talent)
            .map(|wert| f64::from(wert.endwert))
            .ok_or(Ausdrucksfehler::FehlenderWert("Fertigkeit"))
    }
}

pub(crate) fn werte_ausdruck_aus(
    ausdruck: &Wertausdruck,
    kontext: &Auswertungskontext<'_>,
) -> Result<Ausdruckswert, Ausdrucksfehler> {
    let wert = match ausdruck {
        Wertausdruck::Ganzzahl { wert } => Ausdruckswert::Zahl(f64::from(*wert)),
        Wertausdruck::Dezimalzahl { wert } => Ausdruckswert::Zahl(*wert),
        Wertausdruck::Wahrheitswert { wert } => Ausdruckswert::Wahrheitswert(*wert),
        Wertausdruck::Text { wert } => Ausdruckswert::Text(wert.clone()),
        Wertausdruck::Eigenschaft { eigenschaft } => {
            Ausdruckswert::Zahl(kontext.eigenschaft(*eigenschaft)?)
        }
        Wertausdruck::IniBasis | Wertausdruck::PaBasis => {
            // Die Engine baut alle Grundwerte vor den SF neu auf. Ein
            // unvollständiger Entwurf darf keinen historischen Cache verwenden.
            for eigenschaft in [
                RegelEigenschaft::Mu,
                RegelEigenschaft::Kl,
                RegelEigenschaft::In,
                RegelEigenschaft::Ch,
                RegelEigenschaft::Ff,
                RegelEigenschaft::Ge,
                RegelEigenschaft::Ko,
                RegelEigenschaft::Kk,
            ] {
                kontext.eigenschaft(eigenschaft)?;
            }
            let werte = kontext.held.abgeleitete_werte.as_ref();
            let (basis, name) = if matches!(ausdruck, Wertausdruck::PaBasis) {
                (werte.map(|w| &w.pa_basis), "PA-Basis")
            } else {
                (werte.map(|w| &w.ini_basis), "INI-Basis")
            };
            Ausdruckswert::Zahl(
                basis
                    .ok_or(Ausdrucksfehler::FehlenderWert(name))?
                    .endwert
                    .wert(),
            )
        }
        Wertausdruck::Wenn {
            bedingung,
            dann,
            sonst,
        } => werte_ausdruck_aus(
            if pruefe_bedingung(bedingung, kontext)? {
                dann
            } else {
                sonst
            },
            kontext,
        )?,
        Wertausdruck::Sozialstatus => Ausdruckswert::Zahl(f64::from(
            kontext
                .held
                .sozialstatus
                .as_ref()
                .ok_or(Ausdrucksfehler::FehlenderWert("Sozialstatus"))?
                .gewaehlt,
        )),
        Wertausdruck::Geschlecht => Ausdruckswert::Text(
            match kontext
                .held
                .geschlecht
                .ok_or(Ausdrucksfehler::FehlenderWert("Geschlecht"))?
            {
                Geschlecht::Weiblich => "weiblich",
                Geschlecht::Maennlich => "maennlich",
                Geschlecht::Divers => "divers",
            }
            .to_owned(),
        ),
        Wertausdruck::Magiestatus => Ausdruckswert::Text(
            match kontext
                .magiestatus
                .ok_or(Ausdrucksfehler::FehlenderWert("Magiestatus"))?
            {
                Magiestatus::Vollzauberer => "vollzauberer",
                Magiestatus::Halbzauberer => "halbzauberer",
                Magiestatus::Viertelzauberer => "viertelzauberer",
            }
            .to_owned(),
        ),
        Wertausdruck::Merkmalswert { merkmal } => {
            Ausdruckswert::Zahl(kontext.merkmalswert(merkmal)?)
        }
        Wertausdruck::Zauberwert { zauber } => {
            let id = referenz_id(zauber)?;
            let zfw = kontext
                .held
                .zauber
                .as_ref()
                .and_then(|liste| liste.get(id))
                .filter(|z| z.aktiviert && heldenreferenz_id(&z.katalog) == Some(id))
                .map_or(0, |z| z.endwert);
            Ausdruckswert::Zahl(f64::from(zfw))
        }
        Wertausdruck::Fertigkeitswert { fertigkeit } => {
            Ausdruckswert::Zahl(kontext.fertigkeitswert(fertigkeit)?)
        }
        Wertausdruck::Summe { werte } => Ausdruckswert::Zahl(
            werte
                .iter()
                .map(|wert| zahl(werte_ausdruck_aus(wert, kontext)?))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .sum(),
        ),
        Wertausdruck::Differenz { links, rechts } => Ausdruckswert::Zahl(
            zahl(werte_ausdruck_aus(links, kontext)?)?
                - zahl(werte_ausdruck_aus(rechts, kontext)?)?,
        ),
        Wertausdruck::Produkt { werte } => Ausdruckswert::Zahl(
            werte
                .iter()
                .map(|wert| zahl(werte_ausdruck_aus(wert, kontext)?))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .product(),
        ),
        Wertausdruck::Quotient { zaehler, nenner } => {
            let nenner = zahl(werte_ausdruck_aus(nenner, kontext)?)?;
            if nenner == 0.0 {
                return Err(Ausdrucksfehler::DivisionDurchNull);
            }
            Ausdruckswert::Zahl(zahl(werte_ausdruck_aus(zaehler, kontext)?)? / nenner)
        }
        Wertausdruck::Minimum { werte } => Ausdruckswert::Zahl(extremum(werte, kontext, f64::min)?),
        Wertausdruck::Maximum { werte } => Ausdruckswert::Zahl(extremum(werte, kontext, f64::max)?),
        Wertausdruck::Rundung { art, wert } => {
            let wert = zahl(werte_ausdruck_aus(wert, kontext)?)?;
            if wert < 0.0 {
                return Err(Ausdrucksfehler::NegativeRundung);
            }
            Ausdruckswert::Zahl(match art {
                Rundungsart::Mathematisch => (wert + 0.5).floor(),
                Rundungsart::Aufwaerts => wert.ceil(),
                Rundungsart::Abwaerts => wert.floor(),
            })
        }
        Wertausdruck::Ausstehend {
            grund,
            detail,
            quelle,
        } => {
            return Err(Ausdrucksfehler::Ausstehend {
                grund: *grund,
                detail: detail.clone(),
                quelle: Some(quelle.clone()),
            });
        }
    };

    if matches!(wert, Ausdruckswert::Zahl(zahl) if !zahl.is_finite()) {
        Err(Ausdrucksfehler::NichtEndlichesErgebnis)
    } else {
        Ok(wert)
    }
}

pub(crate) fn pruefe_bedingung(
    bedingung: &Bedingung,
    kontext: &Auswertungskontext<'_>,
) -> Result<bool, Ausdrucksfehler> {
    match bedingung {
        Bedingung::Alle { bedingungen } => {
            for bedingung in bedingungen {
                if !pruefe_bedingung(bedingung, kontext)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Bedingung::MindestensEine { bedingungen } => {
            // Eine unbekannte Alternative, etwa die erste von mehreren
            // Ritualkenntnissen, darf einen belegten Treffer nicht verdecken.
            let mut ergebnis = Ok(false);
            for bedingung in bedingungen {
                match pruefe_bedingung(bedingung, kontext) {
                    Ok(true) => return Ok(true),
                    Ok(false) => {}
                    Err(fehlt @ Ausdrucksfehler::FehlenderWert(_)) => {
                        if ergebnis.is_ok() {
                            ergebnis = Err(fehlt);
                        }
                    }
                    Err(fehler) => return Err(fehler),
                }
            }
            ergebnis
        }
        Bedingung::Nicht { bedingung } => Ok(!pruefe_bedingung(bedingung, kontext)?),
        Bedingung::Vergleich {
            links,
            operator,
            rechts,
        } => vergleiche(
            werte_ausdruck_aus(links, kontext)?,
            *operator,
            werte_ausdruck_aus(rechts, kontext)?,
        ),
        Bedingung::Katalogauswahl { referenz, gewaehlt } => {
            let id = referenz_id(referenz)?;
            let art = referenz_art(referenz)?;
            Ok(kontext.gewaehlt.contains(&(art, id.clone())) == *gewaehlt)
        }
        Bedingung::Sonderfertigkeitsbesitz { referenz, nur_paketherkunft, herkuenfte } => {
            let id = referenz_id(referenz)?;
            Ok(kontext.held.sonderfertigkeiten.iter().any(|sf|
                heldenreferenz_id(&sf.katalog) == Some(id) && sf.erworben &&
                (herkuenfte.is_empty() || herkuenfte.contains(&match sf.herkunft {
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Rasse => heldenprogramm_rule_data::Sonderfertigkeitsquelle::Rasse,
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Kultur => heldenprogramm_rule_data::Sonderfertigkeitsquelle::Kultur,
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Profession => heldenprogramm_rule_data::Sonderfertigkeitsquelle::Profession,
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Gekauft => heldenprogramm_rule_data::Sonderfertigkeitsquelle::Gekauft,
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Ersatzwahl => heldenprogramm_rule_data::Sonderfertigkeitsquelle::Ersatzwahl,
                })) &&
                (!nur_paketherkunft || matches!(sf.herkunft,
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Rasse |
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Kultur |
                    heldenprogramm_domain::Sonderfertigkeitsherkunft::Profession))))
        }
        Bedingung::Merkmalsbesitz { referenz, nur_paketherkunft } => {
            let id = referenz_id(referenz)?;
            Ok(kontext.held.vorteile.iter().chain(kontext.held.nachteile.iter()).flatten().any(|m|
                heldenreferenz_id(&m.katalog) == Some(id) &&
                (!nur_paketherkunft || matches!(m.herkunft,
                    heldenprogramm_domain::Merkmalsherkunft::Rasse |
                    heldenprogramm_domain::Merkmalsherkunft::Kultur |
                    heldenprogramm_domain::Merkmalsherkunft::Profession))))
        }
        Bedingung::Merkmalsparameter { merkmal, wert, gewaehlt } => {
            Ok(kontext.held.vorteile.iter().chain(kontext.held.nachteile.iter()).flatten().any(|m|
                heldenreferenz_id(&m.katalog) == Some(merkmal) &&
                matches!(&m.auspraegung, Merkmalsauspraegung::Spezialisierung(p) if p == wert)) == *gewaehlt)
        }
        Bedingung::Ausstehend {
            grund,
            detail,
            quelle,
        } => Err(Ausdrucksfehler::Ausstehend {
            grund: *grund,
            detail: detail.clone(),
            quelle: Some(quelle.clone()),
        }),
    }
}

fn extremum(
    werte: &[Wertausdruck],
    kontext: &Auswertungskontext<'_>,
    operation: fn(f64, f64) -> f64,
) -> Result<f64, Ausdrucksfehler> {
    let mut werte = werte.iter();
    let erster = werte.next().ok_or(Ausdrucksfehler::LeereWertemenge)?;
    let mut ergebnis = zahl(werte_ausdruck_aus(erster, kontext)?)?;
    for wert in werte {
        ergebnis = operation(ergebnis, zahl(werte_ausdruck_aus(wert, kontext)?)?);
    }
    Ok(ergebnis)
}

fn zahl(wert: Ausdruckswert) -> Result<f64, Ausdrucksfehler> {
    match wert {
        Ausdruckswert::Zahl(wert) => Ok(wert),
        _ => Err(Ausdrucksfehler::Typkonflikt("Zahl erwartet")),
    }
}

fn vergleiche(
    links: Ausdruckswert,
    operator: Vergleichsoperator,
    rechts: Ausdruckswert,
) -> Result<bool, Ausdrucksfehler> {
    match operator {
        Vergleichsoperator::Gleich => Ok(links == rechts),
        Vergleichsoperator::Ungleich => Ok(links != rechts),
        Vergleichsoperator::Mindestens
        | Vergleichsoperator::Hoechstens
        | Vergleichsoperator::Groesser
        | Vergleichsoperator::Kleiner => {
            let links = zahl(links)?;
            let rechts = zahl(rechts)?;
            Ok(match operator {
                Vergleichsoperator::Mindestens => links >= rechts,
                Vergleichsoperator::Hoechstens => links <= rechts,
                Vergleichsoperator::Groesser => links > rechts,
                Vergleichsoperator::Kleiner => links < rechts,
                _ => unreachable!(),
            })
        }
        Vergleichsoperator::Enthaelt | Vergleichsoperator::EnthaeltNicht => {
            let (Ausdruckswert::Text(links), Ausdruckswert::Text(rechts)) = (links, rechts) else {
                return Err(Ausdrucksfehler::Typkonflikt("Text erwartet"));
            };
            let enthaelt = links.contains(&rechts);
            Ok(if operator == Vergleichsoperator::Enthaelt {
                enthaelt
            } else {
                !enthaelt
            })
        }
    }
}

fn referenz_id(referenz: &RegeldatenKatalogreferenz) -> Result<&KatalogId, Ausdrucksfehler> {
    match referenz {
        RegeldatenKatalogreferenz::Aufgeloest { id, .. } => Ok(id),
        RegeldatenKatalogreferenz::Ausstehend {
            grund,
            detail,
            quelle,
            ..
        } => Err(Ausdrucksfehler::Ausstehend {
            grund: match grund {
                heldenprogramm_domain::AusstehenderReferenzgrund::KatalogeintragFehlt => {
                    OffenerGrund::KatalogFehlt
                }
                _ => OffenerGrund::NichtFormalisiert,
            },
            detail: detail
                .clone()
                .unwrap_or_else(|| "Katalogreferenz ist ausstehend".to_owned()),
            quelle: quelle.clone(),
        }),
    }
}

fn referenz_art(referenz: &RegeldatenKatalogreferenz) -> Result<Katalogart, Ausdrucksfehler> {
    match referenz {
        RegeldatenKatalogreferenz::Aufgeloest { katalogart, .. } => Ok(*katalogart),
        RegeldatenKatalogreferenz::Ausstehend { .. } => {
            referenz_id(referenz)?;
            unreachable!()
        }
    }
}

fn heldenreferenz_id(referenz: &Katalogreferenz) -> Option<&KatalogId> {
    match referenz {
        Katalogreferenz::Aufgeloest { id, .. } => Some(id),
        Katalogreferenz::Ausstehend { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use heldenprogramm_domain::{Fachzahl, Regelprofil, RegelprofilId, Regelversion, Wertzustand};
    use proptest::{
        prelude::*,
        test_runner::{Config as ProptestConfig, RngSeed},
    };

    use super::*;

    fn kontext() -> (Heldenentwurf, BTreeSet<(Katalogart, KatalogId)>) {
        let mut held = Heldenentwurf::neu(
            Regelversion::neu("dsa-4.1-wdh3").unwrap(),
            Regelprofil {
                id: RegelprofilId::neu("standard").unwrap(),
                standardregeln_aktiv: true,
                optionale_regeln: BTreeSet::new(),
                spielleiterentscheidungen: BTreeSet::new(),
            },
        );
        held.geschlecht = Some(Geschlecht::Weiblich);
        held.eigenschaften = Some(BTreeMap::from([(
            Eigenschaft::Mut,
            Wertzustand {
                basiswert: Fachzahl::neu(12.0).unwrap(),
                modifikatoren: Vec::new(),
                endwert: Fachzahl::neu(12.0).unwrap(),
            },
        )]));
        (held, BTreeSet::new())
    }

    #[test]
    fn fehlendes_talent_verdeckt_keine_andere_erfuellte_voraussetzung() {
        let (held, gewaehlt) = kontext();
        let k = Auswertungskontext {
            held: &held,
            gewaehlt,
            magiestatus: None,
        };
        let fehlt = Bedingung::Vergleich {
            links: Wertausdruck::Fertigkeitswert {
                fertigkeit: RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    id: KatalogId::neu("andere-kenntnis").unwrap(),
                },
            },
            operator: Vergleichsoperator::Mindestens,
            rechts: Wertausdruck::Ganzzahl { wert: 1 },
        };
        let mutprobe = |wert| Bedingung::Vergleich {
            links: Wertausdruck::Eigenschaft {
                eigenschaft: RegelEigenschaft::Mu,
            },
            operator: Vergleichsoperator::Mindestens,
            rechts: Wertausdruck::Ganzzahl { wert },
        };
        let oder = |a, b| Bedingung::MindestensEine {
            bedingungen: vec![a, b],
        };
        assert_eq!(
            pruefe_bedingung(&oder(fehlt.clone(), mutprobe(12)), &k),
            Ok(true)
        );
        assert_eq!(
            pruefe_bedingung(&oder(mutprobe(12), fehlt.clone()), &k),
            Ok(true)
        );
        assert_eq!(
            pruefe_bedingung(&oder(mutprobe(13), mutprobe(14)), &k),
            Ok(false)
        );
        let unbekannt = oder(fehlt, mutprobe(13));
        assert_eq!(
            pruefe_bedingung(&unbekannt, &k),
            Err(Ausdrucksfehler::FehlenderWert("Fertigkeit"))
        );
        let nicht = Bedingung::Nicht {
            bedingung: Box::new(unbekannt),
        };
        assert_eq!(
            pruefe_bedingung(&nicht, &k),
            Err(Ausdrucksfehler::FehlenderWert("Fertigkeit"))
        );
    }

    #[test]
    fn wertet_unionvarianten_und_rundung_aus() {
        let (held, gewaehlt) = kontext();
        let kontext = Auswertungskontext {
            held: &held,
            gewaehlt,
            magiestatus: None,
        };
        let summe = Wertausdruck::Summe {
            werte: vec![
                Wertausdruck::Eigenschaft {
                    eigenschaft: RegelEigenschaft::Mu,
                },
                Wertausdruck::Rundung {
                    art: Rundungsart::Mathematisch,
                    wert: Box::new(Wertausdruck::Dezimalzahl { wert: 1.5 }),
                },
            ],
        };
        assert_eq!(
            werte_ausdruck_aus(&summe, &kontext),
            Ok(Ausdruckswert::Zahl(14.0))
        );
        assert_eq!(
            werte_ausdruck_aus(&Wertausdruck::Geschlecht, &kontext),
            Ok(Ausdruckswert::Text("weiblich".to_owned()))
        );
    }

    #[test]
    fn meldet_division_leere_extrema_typfehler_und_negative_rundung() {
        let (held, gewaehlt) = kontext();
        let kontext = Auswertungskontext {
            held: &held,
            gewaehlt,
            magiestatus: None,
        };
        assert_eq!(
            werte_ausdruck_aus(
                &Wertausdruck::Quotient {
                    zaehler: Box::new(Wertausdruck::Ganzzahl { wert: 1 }),
                    nenner: Box::new(Wertausdruck::Ganzzahl { wert: 0 }),
                },
                &kontext,
            ),
            Err(Ausdrucksfehler::DivisionDurchNull)
        );
        assert_eq!(
            werte_ausdruck_aus(&Wertausdruck::Minimum { werte: vec![] }, &kontext),
            Err(Ausdrucksfehler::LeereWertemenge)
        );
        assert_eq!(
            werte_ausdruck_aus(
                &Wertausdruck::Rundung {
                    art: Rundungsart::Mathematisch,
                    wert: Box::new(Wertausdruck::Ganzzahl { wert: -1 }),
                },
                &kontext,
            ),
            Err(Ausdrucksfehler::NegativeRundung)
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 256,
            failure_persistence: None,
            rng_seed: RngSeed::Fixed(0x4845_4c44_454e_0001),
            ..ProptestConfig::default()
        })]

        #[test]
        fn invariante_rundung_bleibt_fuer_endliche_nichtnegative_werte_stabil(
            ganze in 0_u32..1_000_000,
            tausendstel in 0_u16..1_000,
        ) {
            let (held, gewaehlt) = kontext();
            let kontext = Auswertungskontext {
                held: &held,
                gewaehlt,
                magiestatus: None,
            };
            let wert = f64::from(ganze) + f64::from(tausendstel) / 1_000.0;
            let auswerten = |art| {
                werte_ausdruck_aus(
                    &Wertausdruck::Rundung {
                        art,
                        wert: Box::new(Wertausdruck::Dezimalzahl { wert }),
                    },
                    &kontext,
                )
            };

            let Ausdruckswert::Zahl(abwaerts) = auswerten(Rundungsart::Abwaerts).unwrap() else {
                unreachable!();
            };
            let Ausdruckswert::Zahl(aufwaerts) = auswerten(Rundungsart::Aufwaerts).unwrap() else {
                unreachable!();
            };
            let Ausdruckswert::Zahl(mathematisch) =
                auswerten(Rundungsart::Mathematisch).unwrap()
            else {
                unreachable!();
            };

            prop_assert!(abwaerts <= wert);
            prop_assert!(wert <= aufwaerts);
            prop_assert!(aufwaerts - abwaerts <= 1.0);
            prop_assert!(mathematisch == abwaerts || mathematisch == aufwaerts);
            prop_assert_eq!(mathematisch, (wert + 0.5).floor());
        }
    }
}
