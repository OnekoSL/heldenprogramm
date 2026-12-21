use super::*;
use heldenprogramm_domain::{Auswahlen, Regelprofil, RegelprofilId};
use heldenprogramm_rule_data::Schemaversion;
use Sammlungsziel::{EmpfohleneMerkmale, UngeeigneteMerkmale};

fn merkmal() -> RegeldatenKatalogreferenz {
    RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        id: katalog_id("neutrales-merkmal"),
    }
}

fn hinweis(ziel: Sammlungsziel) -> Paketoperation {
    Paketoperation::ReferenzHinzufuegen {
        ziel,
        referenz: merkmal(),
    }
}

fn testfall() -> (Regelpaket, Heldenentwurf) {
    let mut paket: Regelpaket = serde_json::from_slice(include_bytes!(
        "../../rule-engine/tests/fixtures/neutral.rulepack.json"
    ))
    .unwrap();
    paket.manifest.schema_version = Schemaversion::V30;
    for index in [
        &mut paket.referenzindex.profession,
        &mut paket.referenzindex.professionsvariante,
        &mut paket.referenzindex.kultur,
    ] {
        index.values_mut().next().unwrap().ursprungs_schema_version = Some(Schemaversion::V30);
    }
    paket
        .kataloge
        .profession
        .values_mut()
        .next()
        .unwrap()
        .operationen = vec![hinweis(UngeeigneteMerkmale)];
    paket
        .kataloge
        .professionsvariante
        .values_mut()
        .next()
        .unwrap()
        .operationen = vec![hinweis(EmpfohleneMerkmale)];
    let mut held = Heldenentwurf::neu(
        paket.manifest.regelversion.clone(),
        Regelprofil {
            id: RegelprofilId::neu("standard").unwrap(),
            standardregeln_aktiv: true,
            optionale_regeln: Default::default(),
            spielleiterentscheidungen: Default::default(),
        },
    );
    held.auswahlen = Some(Auswahlen {
        profession: Some(referenz(&paket, Katalogart::Profession, "neutrale-profession").unwrap()),
        professionsvarianten: vec![referenz(
            &paket,
            Katalogart::Professionsvariante,
            "neutrale-professionsvariante",
        )
        .unwrap()],
        ..Default::default()
    });
    (paket, held)
}

#[test]
fn spezifische_empfehlung_ueberschreibt_nur_den_eigenen_beruf() {
    let (mut paket, mut held) = testfall();
    let angebot = formular(&held, &paket, &[]).unwrap();
    assert_eq!(angebot.empfohlen.len(), 1);
    assert!(angebot.ungeeignet.is_empty());
    let kultur = paket.kataloge.kultur.values_mut().next().unwrap();
    kultur.ungeeignete_merkmale = vec![merkmal()];
    held.auswahlen.as_mut().unwrap().kultur =
        Some(referenz(&paket, Katalogart::Kultur, "neutrale-kultur").unwrap());
    let angebot = formular(&held, &paket, &[]).unwrap();
    assert_eq!(angebot.empfohlen.len(), 1);
    assert_eq!(angebot.ungeeignet.len(), 1);
    assert_eq!(angebot.empfohlen[0].id, angebot.ungeeignet[0].id);
    held.auswahlen
        .as_mut()
        .unwrap()
        .professionsvarianten
        .clear();
    let angebot = formular(&held, &paket, &[]).unwrap();
    assert!(angebot.empfohlen.is_empty());
    assert_eq!(angebot.ungeeignet.len(), 1);
}

#[test]
fn untervariante_hat_vorrang_unabhaengig_von_der_auswahlreihenfolge() {
    let (mut paket, mut held) = testfall();
    let mut unter = paket
        .kataloge
        .professionsvariante
        .values()
        .next()
        .unwrap()
        .clone();
    let index = paket.referenzindex.professionsvariante[&unter.id].clone();
    unter.basisreferenz = Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Professionsvariante,
        id: unter.id.clone(),
    });
    unter.id = katalog_id("untervariante");
    unter.operationen = vec![hinweis(UngeeigneteMerkmale)];
    paket
        .referenzindex
        .professionsvariante
        .insert(unter.id.clone(), index);
    paket
        .kataloge
        .professionsvariante
        .insert(unter.id.clone(), unter);
    held.auswahlen
        .as_mut()
        .unwrap()
        .professionsvarianten
        .push(referenz(&paket, Katalogart::Professionsvariante, "untervariante").unwrap());
    for _ in 0..2 {
        let angebot = formular(&held, &paket, &[]).unwrap();
        assert!(angebot.empfohlen.is_empty());
        assert_eq!(angebot.ungeeignet.len(), 1);
        held.auswahlen
            .as_mut()
            .unwrap()
            .professionsvarianten
            .reverse();
    }
    // Ohne Abstammung vom ersten Zweig ist die zweite Wahl ein Geschwisterprofil.
    let variante = paket
        .kataloge
        .professionsvariante
        .get_mut(&katalog_id("untervariante"))
        .unwrap();
    variante.basisreferenz = Some(RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id: katalog_id("neutrale-profession"),
    });
    let angebot = formular(&held, &paket, &[]).unwrap();
    assert_eq!(angebot.empfohlen.len(), 1);
    assert_eq!(angebot.ungeeignet.len(), 1);
}
