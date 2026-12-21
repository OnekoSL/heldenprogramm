use super::*;

fn fall(
    ab: i16,
    stand: i32,
    kauf: Option<Steigerungsgrund>,
    basis: Option<i32>,
) -> Vec<Pruefergebnis> {
    let mut p = paket();
    let mut h = vollstaendiger_held(&p);
    let id = KatalogId::neu("neutrales-talent").unwrap();
    let grundlage = KatalogId::neu("grundlage").unwrap();
    let mut eintrag = p.kataloge.fertigkeit[&id].clone();
    let Fertigkeitseintrag::Talent { id: name, .. } = &mut eintrag else {
        unreachable!()
    };
    *name = grundlage.clone();
    p.kataloge.fertigkeit.insert(grundlage.clone(), eintrag);
    let Fertigkeitseintrag::Talent {
        voraussetzungen, ..
    } = p.kataloge.fertigkeit.get_mut(&id).unwrap()
    else {
        unreachable!()
    };
    voraussetzungen.push(Talentwertvoraussetzung {
        ab_talentwert: ab,
        bedingung: Bedingung::Vergleich {
            links: Wertausdruck::Fertigkeitswert {
                fertigkeit: RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Fertigkeit,
                    id: grundlage.clone(),
                },
            },
            operator: Vergleichsoperator::Mindestens,
            rechts: Wertausdruck::Ganzzahl { wert: 4 },
        },
    });
    let mut t = Fertigkeitszustand {
        katalog: referenz(&p, Katalogart::Fertigkeit, id.as_str()),
        art: Fertigkeitsart::Talent,
        basis_talent: false,
        aktiviert: true,
        startwert_aus_paketen: Some(stand),
        steigerungen: vec![],
        endwert: stand,
        steigerungsspalte: Steigerungsspalte::B,
        eigenschaftsprobe: vec![],
        begabung: false,
    };
    let talente = h.talente.get_or_insert_default();
    if let Some(b) = basis {
        let mut g = t.clone();
        let Katalogreferenz::Aufgeloest { id: kennung, .. } = &mut g.katalog else {
            unreachable!()
        };
        *kennung = grundlage.clone();
        g.endwert = b;
        talente.insert(grundlage, g);
    }
    if let Some(grund) = kauf {
        let start = if grund == Steigerungsgrund::Aktivierung {
            None
        } else {
            Some(stand - 1)
        };
        t.startwert_aus_paketen = start;
        t.steigerungen.push(Steigerung {
            grund,
            von: start,
            auf: stand,
            ap_kosten: 0,
            quelle: quelle_fuer(AP_REGEL),
        });
    }
    talente.insert(id, t);
    let mut a = Auswertung::neu(h);
    a.held.pruefergebnisse.clear();
    a.pruefe_talentvoraussetzungen(&p);
    a.held.pruefergebnisse
}

#[test]
fn talentvoraussetzung_unterscheidet_paket_und_aktivierung() {
    let ruht = fall(0, 2, None, None);
    assert_eq!(ruht[0].code.as_str(), "TALENT_RUHT");
    assert_eq!(ruht[0].schweregrad, Pruefschweregrad::Hinweis);
    let kauf = Some(Steigerungsgrund::Aktivierung);
    let fehlt = fall(0, 0, kauf, Some(3));
    assert_eq!(fehlt[0].code.as_str(), "TALENT_VORAUSSETZUNG_FEHLT");
    assert_eq!(fehlt[0].schweregrad, Pruefschweregrad::Fehler);
    assert!(fall(0, 0, kauf, Some(4)).is_empty());
}

#[test]
fn talentvoraussetzung_prueft_schwelle_am_endwert() {
    let kauf = Some(Steigerungsgrund::Wertsteigerung);
    assert!(fall(11, 10, kauf, None).is_empty());
    assert_eq!(
        fall(11, 11, kauf, Some(3))[0].schweregrad,
        Pruefschweregrad::Fehler
    );
    assert!(fall(11, 11, kauf, Some(4)).is_empty());
}
