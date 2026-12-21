use super::*;
use MagischeAusbildungsart::*;

pub fn gegenelement(element: &str) -> Option<&'static str> {
    Some(match element {
        "Feuer" => "Wasser",
        "Wasser" => "Feuer",
        "Eis" => "Humus",
        "Humus" => "Eis",
        "Erz" => "Luft",
        "Luft" => "Erz",
        _ => return None,
    })
}

fn zuordnung(regel: &MagischeAusbildung, paket: &Regelpaket) -> bool {
    match (regel.art, &regel.repraesentation, regel.elemente.as_slice()) {
        (
            ZweiteRepraesentation,
            Some(RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Repraesentation,
                id,
            }),
            [],
        ) => paket.kataloge.repraesentation.contains_key(id),
        (ElementarharmonisierteAura, None, [a, b]) => {
            a.merkmal == Zaubermerkmalart::Elementar
                && b.merkmal == Zaubermerkmalart::Elementar
                && b.aspekt.is_some()
                && a.aspekt.as_deref().and_then(gegenelement) == b.aspekt.as_deref()
        }
        (Runenkunde, None, []) => paket.kataloge.fertigkeit.iter().any(|(id, f)| {
            id.as_str() == "ritualkenntnis-runenzauberei"
                && f.art() == Fertigkeitsart::Ritualkenntnis
        }),
        (Standard | Lernnachweis | GefaessDerSterne | Matrixverstaendnis, None, []) => true,
        _ => false,
    }
}

struct Pruefung<'a> {
    paket: &'a Regelpaket,
    erlaubt: bool,
}

impl Pruefung<'_> {
    fn bedingung(&self, b: &Bedingung) -> bool {
        match b {
            Bedingung::Alle { bedingungen } | Bedingung::MindestensEine { bedingungen } => {
                bedingungen.iter().all(|b| self.bedingung(b))
            }
            Bedingung::Nicht { bedingung } => self.bedingung(bedingung),
            Bedingung::Vergleich { links, rechts, .. } => self.wert(links) && self.wert(rechts),
            _ => true,
        }
    }

    fn wert(&self, w: &Wertausdruck) -> bool {
        use Wertausdruck::*;
        match w {
            Zauberwert { zauber } => {
                self.erlaubt
                    && matches!(zauber,
                RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Zauber, id }
                if self.paket.kataloge.zauber.contains_key(id))
            }
            Wenn {
                bedingung,
                dann,
                sonst,
            } => self.bedingung(bedingung) && self.wert(dann) && self.wert(sonst),
            Summe { werte } | Produkt { werte } | Minimum { werte } | Maximum { werte } => {
                werte.iter().all(|w| self.wert(w))
            }
            Differenz { links, rechts }
            | Quotient {
                zaehler: links,
                nenner: rechts,
            } => self.wert(links) && self.wert(rechts),
            Rundung { wert, .. } => self.wert(wert),
            _ => true,
        }
    }

    fn kosten(&self, k: &Sonderfertigkeitskosten) -> bool {
        self.wert(&k.ap_berechnung)
            && self.wert(&k.gp_bei_generierung)
            && k.rabattregeln
                .iter()
                .all(|r| self.bedingung(&r.wenn) && self.wert(&r.faktor))
    }
}

pub(super) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    for (id, sf) in &paket.kataloge.sonderfertigkeit {
        let v35 = paket.manifest.schema_version.wert() >= 35
            && paket
                .referenzindex
                .sonderfertigkeit
                .get(id)
                .and_then(|i| i.ursprungs_schema_version)
                .is_some_and(|v| v.wert() >= 35);
        if let Some(regel) = &sf.magische_ausbildung {
            if !v35
                || regel.hinweis.trim().is_empty()
                || sf.kategorie != Sonderfertigkeitskategorie::Magisch
                || sf.merkmalskenntnis.is_some()
                || sf.aufenthalt_monate.is_some()
                || sf.reisebeleg_erlaubt
                || sf.freie_auspraegung.is_some()
                || sf.kosten.erwerbsstaffel.is_some()
                || !zuordnung(regel, paket)
            {
                validation::problem(probleme, "MAGISCHE_AUSBILDUNG_UNGUELTIG",
                    &format!("/kataloge/sonderfertigkeit/{}/magische_ausbildung",id.as_str()),
                    &sf.quelle, "Eine magische Ausbildung benötigt Schema 35, einen Hinweis und eine zur Art passende Repräsentation oder ein gültiges Elementpaar.");
            }
        }
        let p = Pruefung {
            paket,
            erlaubt: v35 && sf.magische_ausbildung.is_some(),
        };
        if !sf.voraussetzungen.iter().all(|b| p.bedingung(b))
            || !p.kosten(&sf.kosten)
            || !sf.varianten.iter().all(|v| {
                v.voraussetzungen.iter().all(|b| p.bedingung(b))
                    && v.kosten.as_ref().is_none_or(|k| p.kosten(k))
            })
        {
            validation::problem(probleme, "SF_ZAUBERWERT_UNGUELTIG",
                &format!("/kataloge/sonderfertigkeit/{}",id.as_str()),
                &sf.quelle,"Ein Zauberwert erfordert eine magische Ausbildung ab Schema 35 und einen aufgelösten Zauber des Pakets.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SF: &str = "neutrale-sonderfertigkeit";
    fn id(n: &str) -> KatalogId {
        KatalogId::neu(n).unwrap()
    }
    fn fall() -> Regelpaket {
        let mut p: Regelpaket = serde_json::from_slice(include_bytes!(
            "../../rule-engine/tests/fixtures/sprachschriftwahl.rulepack.json"
        ))
        .unwrap();
        p.manifest.schema_version = Schemaversion::V35;
        p.referenzindex
            .sonderfertigkeit
            .get_mut(&id(SF))
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V35);
        let s = p.kataloge.sonderfertigkeit.get_mut(&id(SF)).unwrap();
        s.kategorie = Sonderfertigkeitskategorie::Magisch;
        s.magische_ausbildung = Some(MagischeAusbildung {
            art: Standard,
            hinweis: "Voraussetzung".into(),
            repraesentation: None,
            elemente: vec![],
        });
        p
    }
    fn codes(p: &Regelpaket) -> Vec<String> {
        let mut befunde = vec![];
        pruefe(p, &mut befunde);
        befunde.iter().map(|e| e.code.as_str().to_owned()).collect()
    }
    #[test]
    fn herkunft_und_verschachtelte_zauberreferenz_werden_validiert() {
        let mut p = fall();
        assert!(codes(&p).is_empty());
        p.referenzindex
            .sonderfertigkeit
            .get_mut(&id(SF))
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V34);
        assert_eq!(codes(&p), ["MAGISCHE_AUSBILDUNG_UNGUELTIG"]);
        p.referenzindex
            .sonderfertigkeit
            .get_mut(&id(SF))
            .unwrap()
            .ursprungs_schema_version = Some(Schemaversion::V35);
        let wert = |art| Wertausdruck::Zauberwert {
            zauber: RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: art,
                id: id("neutraler-zauber"),
            },
        };
        for art in [Katalogart::Fertigkeit, Katalogart::Zauber] {
            p.kataloge
                .sonderfertigkeit
                .get_mut(&id(SF))
                .unwrap()
                .voraussetzungen = vec![Bedingung::MindestensEine {
                bedingungen: vec![Bedingung::Vergleich {
                    links: Wertausdruck::Maximum {
                        werte: vec![wert(art)],
                    },
                    operator: Vergleichsoperator::Mindestens,
                    rechts: Wertausdruck::Ganzzahl { wert: 7 },
                }],
            }];
            assert_eq!(
                codes(&p).is_empty(),
                art == Katalogart::Zauber
                    && p.kataloge.zauber.contains_key(&id("neutraler-zauber"))
            );
        }
    }

    #[test]
    fn aura_braucht_genau_ein_gegenpaar_und_zweite_repraesentation_ein_ziel() {
        let mut p = fall();
        for (a, b, ok) in [
            ("Feuer", "Wasser", true),
            ("Eis", "Humus", true),
            ("Luft", "Erz", true),
            ("Feuer", "Eis", false),
            ("Luft", "Luft", false),
        ] {
            let r = p
                .kataloge
                .sonderfertigkeit
                .get_mut(&id(SF))
                .unwrap()
                .magische_ausbildung
                .as_mut()
                .unwrap();
            r.art = ElementarharmonisierteAura;
            r.elemente = [a, b]
                .map(|x| Zaubermerkmal {
                    merkmal: Zaubermerkmalart::Elementar,
                    aspekt: Some(x.into()),
                })
                .into();
            assert_eq!(codes(&p).is_empty(), ok);
        }
        let r = p
            .kataloge
            .sonderfertigkeit
            .get_mut(&id(SF))
            .unwrap()
            .magische_ausbildung
            .as_mut()
            .unwrap();
        r.art = ZweiteRepraesentation;
        r.elemente.clear();
        assert_eq!(codes(&p), ["MAGISCHE_AUSBILDUNG_UNGUELTIG"]);
    }
}
