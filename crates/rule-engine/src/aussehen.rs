use super::*;

pub struct Aussehenswurfanfrage {
    pub id: KatalogId,
    pub seiten: Vec<u16>,
    pub bonus: i16,
}

pub fn aussehenswuerfe(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Aussehenswurfanfrage> {
    let Some(rasse) = held
        .auswahlen
        .as_ref()
        .and_then(|a| a.rasse.as_ref())
        .and_then(heldenreferenz_id)
        .and_then(|id| paket.kataloge.rasse.get(id))
    else {
        return Vec::new();
    };
    let (profil, _, _) = aufloesen(held, paket, rasse);
    let kontext = Auswertungskontext {
        held,
        gewaehlt: ausgewaehlte_ids(held),
        magiestatus: magiestatus(paket, held),
    };
    let mut wuerfe = profil
        .wuerfeltabellen
        .iter()
        .filter(|t| {
            !t.bedingung
                .as_ref()
                .is_some_and(|b| matches!(pruefe_bedingung(b, &kontext), Ok(false)))
        })
        .map(|t| Aussehenswurfanfrage {
            id: t.id.clone(),
            seiten: vec![t.wurf.seiten; usize::from(t.wurf.anzahl) * usize::from(t.anzahl_wuerfe)],
            bonus: t.wurf.bonus,
        })
        .collect::<Vec<_>>();
    let mut seiten = vec![profil.groesse.wurf.seiten; usize::from(profil.groesse.wurf.anzahl)];
    let mut bonus = profil.groesse.wurf.bonus;
    for extra in &profil.groesse.zusaetzliche_wuerfe {
        if matches!(pruefe_bedingung(&extra.wenn, &kontext), Ok(true)) {
            seiten.extend(vec![extra.wurf.seiten; usize::from(extra.wurf.anzahl)]);
            bonus += extra.wurf.bonus;
        }
    }
    wuerfe.push(Aussehenswurfanfrage {
        id: KatalogId::neu("groesse").expect("stabil"),
        seiten,
        bonus,
    });
    wuerfe
}

pub(super) fn aufloesen(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    rasse: &Rasseneintrag,
) -> (Aussehen, BTreeMap<KatalogId, String>, Vec<Ausdrucksfehler>) {
    let mut effektives_aussehen = rasse.aussehen.clone();
    let mut feste_werte = BTreeMap::new();
    let mut fehler = Vec::new();
    let mut aussehensoperationen = Vec::new();
    for regel in &rasse.besonderheiten {
        let kontext = Auswertungskontext {
            held,
            gewaehlt: ausgewaehlte_ids(held),
            magiestatus: magiestatus(paket, held),
        };
        match pruefe_bedingung(&regel.wenn, &kontext) {
            Ok(true) => aussehensoperationen.extend(regel.dann.clone()),
            Ok(false) => aussehensoperationen.extend(regel.sonst.clone()),
            Err(error) => fehler.push(error),
        }
    }
    if let Some(auswahlen) = &held.auswahlen {
        let mut varianten = auswahlen.rassenvarianten.clone();
        varianten.sort_by_key(referenz_sortierschluessel);
        for referenz in &varianten {
            if let Some(variante) =
                heldenreferenz_id(referenz).and_then(|id| paket.kataloge.rassenvariante.get(id))
            {
                aussehensoperationen.extend(variante.operationen.clone());
            }
        }
    }
    for operation in aussehensoperationen {
        match operation {
            Paketoperation::WuerfeltabelleErsetzen { tabelle } => {
                effektives_aussehen
                    .wuerfeltabellen
                    .retain(|wert| wert.id != tabelle.id);
                effektives_aussehen.wuerfeltabellen.push(*tabelle);
            }
            Paketoperation::WuerfeltabelleEntfernen { id } => {
                effektives_aussehen
                    .wuerfeltabellen
                    .retain(|wert| wert.id != id);
            }
            Paketoperation::AussehenswertFestsetzen {
                id, anzeig_name, ..
            } => {
                feste_werte.insert(id, anzeig_name);
            }
            Paketoperation::GroessenformelErsetzen { formel } => {
                effektives_aussehen.groesse = formel;
            }
            Paketoperation::GewichtsformelErsetzen { formel } => {
                effektives_aussehen.gewicht = formel;
            }
            _ => {}
        }
    }
    effektives_aussehen
        .wuerfeltabellen
        .sort_by(|links, rechts| links.id.cmp(&rechts.id));

    (effektives_aussehen, feste_werte, fehler)
}
