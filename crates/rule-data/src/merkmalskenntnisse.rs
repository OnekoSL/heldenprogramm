use super::*;

fn schema_genuegt(paket: &Regelpaket, eintrag: Option<&Katalogindexeintrag>) -> bool {
    paket.manifest.schema_version.wert() >= 34
        && eintrag
            .and_then(|i| i.ursprungs_schema_version)
            .is_some_and(|v| v.wert() >= 34)
}

pub(super) fn pruefe(paket: &Regelpaket, probleme: &mut Vec<Regeldatenproblem>) {
    let mut kenntnisse = BTreeSet::new();
    for (id, sf) in &paket.kataloge.sonderfertigkeit {
        let Some(m) = sf.merkmalskenntnis.as_ref() else {
            continue;
        };
        let text = if !schema_genuegt(paket, paket.referenzindex.sonderfertigkeit.get(id)) {
            "Eine Merkmalskenntnis benötigt mindestens Schema 34 für Paket und Ursprung."
        } else if sf.kategorie != Sonderfertigkeitskategorie::Magisch
            || !sf.varianten.is_empty()
            || sf.exklusive_variantenwahl
            || sf.freie_auspraegung.is_some()
            || sf.kosten.erwerbsstaffel.is_some()
        {
            "Eine Merkmalskenntnis muss eine eigenständige magische Sonderfertigkeit ohne Varianten, freie Ausprägung oder Mehrfacherwerb sein."
        } else if !aspekt_gueltig(m) {
            "Nur elementare und dämonische Einzelkenntnisse haben einen benannten Aspekt. Bei Gesamtkenntnissen entfällt er."
        } else if !kenntnisse.insert(m) {
            "Für dieses Merkmal und diesen Aspekt existiert bereits eine Merkmalskenntnis."
        } else {
            continue;
        };
        validation::problem(
            probleme,
            "MERKMALSKENNTNIS_UNGUELTIG",
            &format!(
                "/kataloge/sonderfertigkeit/{}/merkmalskenntnis",
                id.as_str()
            ),
            &sf.quelle,
            text,
        );
    }
    for (art, eintraege, index) in [
        (
            "profession",
            &paket.kataloge.profession,
            &paket.referenzindex.profession,
        ),
        (
            "professionsvariante",
            &paket.kataloge.professionsvariante,
            &paket.referenzindex.professionsvariante,
        ),
    ] {
        for (id, beruf) in eintraege {
            if beruf.merkmalskenntniswahlen.is_empty() {
                continue;
            }
            let fehler = if !schema_genuegt(paket, index.get(id)) {
                Some(
                    "Merkmalskenntniswahlen benötigen mindestens Schema 34 für Paket und Ursprung.",
                )
            } else {
                let version = index
                    .get(id)
                    .and_then(|i| i.ursprungs_schema_version)
                    .map_or(0, |v| v.wert());
                pruefe_wahlen(
                    paket,
                    beruf,
                    version.min(paket.manifest.schema_version.wert()),
                )
                .err()
            };
            if let Some(text) = fehler {
                validation::problem(
                    probleme,
                    "MERKMALSKENNTNISWAHL_UNGUELTIG",
                    &format!("/kataloge/{art}/{}/merkmalskenntniswahlen", id.as_str()),
                    &beruf.quelle,
                    text,
                );
            }
        }
    }
}

fn aspekt_gueltig(m: &Zaubermerkmal) -> bool {
    let Some(a) = m.aspekt.as_deref() else {
        return true;
    };
    matches!(
        m.merkmal,
        Zaubermerkmalart::Elementar | Zaubermerkmalart::Daemonisch
    ) && a.chars().next().is_some_and(char::is_uppercase)
        && a.chars().skip(1).all(char::is_lowercase)
        && !matches!(a, "Gesamt" | "Allgemein" | "Alle")
}

fn pruefe_wahlen(
    paket: &Regelpaket,
    beruf: &Professionseintrag,
    version: u16,
) -> Result<(), &'static str> {
    let mut belegt = lehrsprachen::belegte_ids(beruf);
    for sprache in &beruf.lehrsprachen {
        if let Lehrsprache::Wahl { gruppe, .. } = sprache {
            belegt.insert(gruppe.id.as_str().into());
        }
    }
    let mut gruppen = BTreeMap::new();
    for w in &beruf.merkmalskenntniswahlen {
        let g = &w.gruppe;
        if !belegt.insert(g.id.as_str().into()) {
            return Err(
                "Die Gruppen-ID einer Merkmalskenntnis wird im selben Eintrag mehrfach verwendet.",
            );
        }
        if g.minimum != 1
            || g.maximum != 1
            || !g.verschieden
            || g.optionen.len() < 2
            || !matches!(g.wert_je_wahl, Wertausdruck::Ganzzahl { wert: 0 })
            || g.ziel_muss_aktiv_sein
            || !g.ausgeschlossene_optionen.is_empty()
            || g.punktebudget.is_some()
            || g.maximum_pro_option.is_some()
        {
            return Err("Eine Merkmalskenntniswahl erfordert genau eine von mindestens zwei Optionen ohne Zusatzwert, Punktebudget oder Vorbelegung.");
        }
        if let Some(a) = &w.alternative {
            if version < 76
                || w.vergabe != Sonderfertigkeitsvergabeart::Automatisch
                || a.start_ap == 0
                || a.bedingung.trim().is_empty()
                || g.optionen.len() != 2
                || !g.optionen.contains(&a.sonderfertigkeit)
                || !g.ausschluss_wahlgruppen.is_empty()
                || beruf.operationen.iter().any(|op| matches!(op, Paketoperation::ReferenzHinzufuegen {
                    ziel: Sammlungsziel::Sonderfertigkeiten | Sammlungsziel::VerbilligteSonderfertigkeiten, referenz
                } if g.optionen.contains(referenz)))
            {
                return Err("Eine Alternative ab Schema 76 erfordert genau zwei ungekoppelte, nicht anderweitig vergebene Kenntnisse, eine Freigabebedingung und positive Start-AP.");
            }
        }
        let mut optionen = BTreeSet::new();
        for r in &g.optionen {
            let RegeldatenKatalogreferenz::Aufgeloest {
                katalogart: Katalogart::Sonderfertigkeit,
                id,
            } = r
            else {
                return Err("Eine Merkmalskenntniswahl verweist ausschließlich auf aufgelöste Sonderfertigkeiten.");
            };
            let Some(m) = paket
                .kataloge
                .sonderfertigkeit
                .get(id)
                .and_then(|sf| sf.merkmalskenntnis.as_ref())
            else {
                return Err("Das Ziel der Wahl muss eine Merkmalskenntnis sein.");
            };
            if !optionen.insert(m) {
                return Err("Eine Merkmalskenntnis darf nur einmal in derselben Gruppe vorkommen.");
            }
        }
        gruppen.insert(&g.id, (&g.ausschluss_wahlgruppen, optionen));
    }
    for (&id, (ausschluesse, optionen)) in &gruppen {
        for andere in *ausschluesse {
            let Some((rueckweg, ziele)) = gruppen.get(andere) else {
                return Err("Ein Ausschluss muss auf eine Merkmalskenntniswahl desselben Eintrags verweisen.");
            };
            if andere == id || !rueckweg.contains(id) {
                return Err("Zwei verschiedene Merkmalskenntniswahlen müssen einander wechselseitig ausschließen.");
            }
            if !optionen.iter().any(|a| {
                ziele.iter().any(|b| {
                    a != b && (a.merkmal != b.merkmal || a.aspekt.is_none() || b.aspekt.is_none())
                })
            }) {
                return Err(
                    "Die gekoppelten Gruppen lassen keine unterschiedlichen Merkmalskenntnisse zu.",
                );
            }
        }
    }
    Ok(())
}
