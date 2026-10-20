//! Begleitender Nachweis der Auswertung, ohne Erweiterung des Heldendateiformats.
use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Nachweisstatus {
    Bestaetigt,
    Vorlaeufig(Vec<String>),
    Unbekannt(String),
}

#[derive(Debug, Clone)]
pub struct Ausgabenachweis {
    pub held: Heldenentwurf,
    berechnet: std::collections::BTreeSet<&'static str>,
    pakete_bestimmt: bool,
    gp_bestimmt: bool,
}

impl Ausgabenachweis {
    pub fn quellen(&self, pfad: &str) -> Vec<Quellenreferenz> {
        let regel = match pfad.trim_start_matches('/').split('/').next().unwrap_or("") {
            "eigenschaften" => EIGENSCHAFTEN_REGEL,
            "talente" | "weitere_fertigkeiten" => TALENT_REGEL,
            "ap_konto" => AP_REGEL,
            "gp_konto" => EIGENSCHAFTEN_REGEL,
            "alter" => ALTER_REGEL,
            "ausruestung" => AUSRUESTUNG_REGEL,
            "kampfwerte" => KAMPF_REGEL,
            "sonderfertigkeiten" => SF_REGEL,
            "aussehen" => RASSE_REGEL,
            "abgeleitete_werte" => "gen-schritt-08-abgeleitete-werte",
            _ => return vec![],
        };
        vec![quelle_fuer(regel)]
    }
    pub fn direkt(&self, pfad: &str) -> Nachweisstatus {
        let hinweise: Vec<_> = self
            .held
            .pruefergebnisse
            .iter()
            .filter(|p| {
                matches!(
                    p.schweregrad,
                    Pruefschweregrad::Fehler | Pruefschweregrad::FreigabeErforderlich
                )
            })
            .filter(|p| verwandt(p.pfad.as_str(), pfad))
            .map(|p| p.meldung.clone())
            .collect();
        if hinweise.is_empty() {
            Nachweisstatus::Bestaetigt
        } else {
            Nachweisstatus::Vorlaeufig(hinweise)
        }
    }

    pub fn berechnet(&self, pfad: &str) -> Nachweisstatus {
        let bereich = pfad.trim_start_matches('/').split('/').next().unwrap_or("");
        let vorhanden = match bereich {
            "abgeleitete_werte" | "ap_konto" | "alter" | "ausruestung" => {
                self.berechnet.contains(bereich)
            }
            "kampfwerte" => self.berechnet.contains("abgeleitete_werte"),
            "gp_konto" => self.gp_bestimmt,
            "eigenschaften" | "talente" | "weitere_fertigkeiten" | "sonderfertigkeiten" => true,
            "aussehen" => self.held.aussehen.is_some(),
            _ => false,
        };
        if !vorhanden || !self.pakete_bestimmt {
            return Nachweisstatus::Unbekannt(
                "Die erforderlichen Eingaben oder Berechnungsergebnisse fehlen.".into(),
            );
        }
        // Modifikationen und Fertigkeitsvergaben können von Eigenschaften und Merkmalen
        // abhängen. Beanstandete Grundlagen bleiben in sämtlichen Folgewerten sichtbar.
        let mut abhaengigkeiten = vec![
            pfad.to_owned(),
            "/eigenschaften".into(),
            "/vorteile".into(),
            "/nachteile".into(),
            "/merkmale".into(),
            "/auswahlen".into(),
        ];
        if bereich == "kampfwerte" {
            if let Some(talent) = pfad
                .split('/')
                .nth(2)
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|n| self.held.kampfwerte.as_ref()?.get(n))
                .and_then(|k| heldenreferenz_id(&k.talent))
            {
                abhaengigkeiten.push(format!("/talente/{}", talent.as_str()));
            }
        }
        let mut hinweise = Vec::new();
        for abhaengigkeit in abhaengigkeiten {
            if self.held.pruefergebnisse.iter().any(|p| {
                verwandt(p.pfad.as_str(), &abhaengigkeit)
                    && matches!(
                        p.code.as_str(),
                        "REFERENZ_AUSSTEHEND" | "KATALOGZIEL_FEHLT" | "KATALOGREFERENZ_ABWEICHEND"
                    )
            }) {
                return Nachweisstatus::Unbekannt(
                    "Eine erforderliche Katalogreferenz fehlt oder weicht vom gebundenen Paket ab."
                        .into(),
                );
            }
            if let Nachweisstatus::Vorlaeufig(werte) = self.direkt(&abhaengigkeit) {
                hinweise.extend(werte);
            }
        }
        hinweise.sort();
        hinweise.dedup();
        if hinweise.is_empty() {
            Nachweisstatus::Bestaetigt
        } else {
            Nachweisstatus::Vorlaeufig(hinweise)
        }
    }
}

fn verwandt(a: &str, b: &str) -> bool {
    a == b
        || a.strip_prefix(b).is_some_and(|rest| rest.starts_with('/'))
        || b.strip_prefix(a).is_some_and(|rest| rest.starts_with('/'))
}

pub fn werte_heldenentwurf_mit_nachweis_aus(
    entwurf: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<Ausgabenachweis, Regelenginefehler> {
    let mut auswertung = werte_intern(entwurf, paket, true)?;
    let h = &auswertung.held;
    let pakete_bestimmt = entwurf.auswahlen.as_ref().is_some_and(|a| {
        [&a.rasse, &a.kultur, &a.profession]
            .iter()
            .all(|r| r.as_ref().is_some_and(Katalogreferenz::ist_aufgeloest))
    }) && entwurf.vorteile.is_some()
        && entwurf.nachteile.is_some()
        && entwurf
            .eigenschaften
            .as_ref()
            .is_some_and(|werte| alle_eigenschaften().iter().all(|e| werte.contains_key(e)))
        && !h.pruefergebnisse.iter().any(|p| {
            p.code.as_str().starts_with("AUSDRUCK_")
                || p.code.as_str() == "PROFESSIONSDATEN_UNVOLLSTAENDIG"
        })
        && !h.pruefergebnisse.iter().any(|p| {
            p.pfad.as_str().starts_with("/auswahlen")
                && matches!(
                    p.schweregrad,
                    Pruefschweregrad::Fehler | Pruefschweregrad::FreigabeErforderlich
                )
        });

    // Virtuelle Zeilen für vorhandene Kampftechniken; keine individuellen
    // AT/PA-Entscheidungen ergänzen und nichts in den Originalhelden schreiben.
    let talente = auswertung.held.talente.clone().unwrap_or_default();
    let mut virtuelle_kampfpfade = std::collections::BTreeSet::new();
    for (id, talent) in &talente {
        if !talent.aktiviert && !talent.basis_talent {
            continue;
        }
        let Some(Fertigkeitseintrag::Talent {
            probe: Talentprobe::Kampftechnik { kampfart },
            ..
        }) = paket.kataloge.fertigkeit.get(id)
        else {
            continue;
        };
        let modus = match kampfart {
            Kampftalentart::Fernkampf => Kampfmodus::Fernkampf,
            Kampftalentart::ReineAttacketechnik => Kampfmodus::ReineAttacke,
            _ => Kampfmodus::Nahkampf,
        };
        let kampf = auswertung.held.kampfwerte.get_or_insert_with(Vec::new);
        if !kampf
            .iter()
            .any(|k| heldenreferenz_id(&k.talent) == Some(id))
        {
            virtuelle_kampfpfade.insert(format!("/kampfwerte/{}", kampf.len()));
            kampf.push(Kampfwert {
                talent: talent.katalog.clone(),
                modus,
                talentwert: talent.endwert,
                at_anteil: None,
                pa_anteil: None,
                attacke: None,
                parade: None,
                fernkampf: None,
            });
        }
    }
    // Kampfwert.talentwert ist ein gespeicherter Zwischenwert. In der Ausgabekopie
    // durch die soeben berechneten Fertigkeiten ersetzen, bevor AT/PA/FK entstehen.
    if let Some(kampf) = &mut auswertung.held.kampfwerte {
        for zeile in kampf {
            if let Some(talent) = heldenreferenz_id(&zeile.talent)
                .and_then(|id| auswertung.held.talente.as_ref()?.get(id))
            {
                zeile.talentwert = talent.endwert;
            }
        }
    }
    // Vorherige Kampfdiagnosen bezogen sich möglicherweise auf veraltete Zwischenwerte.
    auswertung.held.pruefergebnisse.retain(|p| {
        !matches!(
            p.code.as_str(),
            "AT_PA_SUMME_FALSCH" | "AT_PA_DIFFERENZ_UEBER_5"
        )
    });
    auswertung.werte_kampf_aus();
    // Eine nur für die Ausgabe ergänzte leere Verteilung ist keine ungültige
    // Benutzerentscheidung. Der Projektor kennzeichnet ihre AT/PA als unbekannt.
    auswertung
        .held
        .pruefergebnisse
        .retain(|p| !virtuelle_kampfpfade.contains(p.pfad.as_str()));
    auswertung.leite_status_ab();
    auswertung.sortiere_pruefergebnisse();
    Ok(Ausgabenachweis {
        gp_bestimmt: vollstaendige_gp_eingaben(entwurf),
        held: auswertung.held,
        berechnet: auswertung.berechnet,
        pakete_bestimmt,
    })
}
