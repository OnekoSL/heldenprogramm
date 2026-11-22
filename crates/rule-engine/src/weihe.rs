use super::*;

const PREFIX: &str = "auto-weihe:";

/// Leitet die Weihe aus der gewählten Grundprofession und ihrem gültigen Paket ab.
pub fn paketweihe(held: &Heldenentwurf, paket: &Regelpaket) -> Option<Katalogreferenz> {
    let (_, vergabe) = aktive_weihevergabe(held, paket)?;
    heldenreferenz(paket, &vergabe.weihe)
}

fn aktive_weihevergabe<'a, 'b>(
    held: &'a Heldenentwurf,
    paket: &'b Regelpaket,
) -> Option<(&'a KatalogId, &'b Weihevergabe)> {
    let beruf = held.auswahlen.as_ref()?.profession.as_ref()?;
    let Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id,
        ..
    } = beruf
    else {
        return None;
    };
    let vergabe = weihevergabe(paket, id)?;
    let referenz = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Profession,
        id: id.clone(),
    };
    (heldenreferenz(paket, &referenz).as_ref() == Some(beruf)).then_some((id, vergabe))
}

fn heldenreferenz(
    paket: &Regelpaket,
    referenz: &RegeldatenKatalogreferenz,
) -> Option<Katalogreferenz> {
    let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = referenz else {
        return None;
    };
    let index = indexeintrag(paket, *katalogart, id)?;
    Some(Katalogreferenz::Aufgeloest {
        katalogart: *katalogart,
        id: id.clone(),
        anzeig_name: index.anzeig_name.clone(),
        katalogversion: index.katalogversion.clone(),
        quelle: index.quelle.clone(),
    })
}

pub(super) fn ist_automatisches_weihemerkmal(wahl: &Merkmalswahl) -> bool {
    wahl.automatisch && wahl.instanz_id.as_str().starts_with(PREFIX)
}

pub(super) fn paketmerkmal_ist_nicht_frei_waehlbar(
    paket: &Regelpaket,
    definition: &Merkmalseintrag,
) -> bool {
    paket
        .referenzindex
        .merkmal
        .get(&definition.id)
        .and_then(|index| index.ursprungs_schema_version)
        .is_some_and(|v| v.wert() >= 21)
        && definition.wirkungen.iter().any(|wirkung| {
            matches!(
                wirkung,
                Merkmalswirkung::Paketgebunden | Merkmalswirkung::FreieWahlVerboten
            )
        })
}

impl Auswertung {
    pub(super) fn vergebe_weihemerkmale(&mut self, paket: &Regelpaket) {
        let Some((beruf, vergabe)) = aktive_weihevergabe(&self.held, paket) else {
            return;
        };
        let beruf = beruf.clone();
        for (referenz, auspraegung) in [
            (&vergabe.geweiht, Merkmalsauspraegung::Boolean(true)),
            (
                &vergabe.moralkodex,
                Merkmalsauspraegung::Integer(i32::from(vergabe.moralkodex_wert)),
            ),
            (&vergabe.verpflichtungen, Merkmalsauspraegung::Boolean(true)),
        ] {
            let id = regeldatenreferenz_id(referenz).expect("Weihevergabe wurde geprüft");
            let definition = &paket.kataloge.merkmal[id];
            let liste = if definition.art == Merkmalsart::Vorteil {
                &mut self.held.vorteile
            } else {
                &mut self.held.nachteile
            };
            let liste = liste.get_or_insert_with(Vec::new);
            liste.retain(|w| !w.automatisch || heldenreferenz_id(&w.katalog) != Some(id));
            liste.push(Merkmalswahl {
                katalog: heldenreferenz(paket, referenz).expect("Weihevergabe wurde geprüft"),
                instanz_id: InstanzId::neu(format!("{PREFIX}{}:{}", beruf.as_str(), id.as_str()))
                    .expect("Paketinstanz"),
                herkunft: Merkmalsherkunft::Profession,
                auspraegung,
                gp_formel: Formeltext::neu(format!("katalog:{}", id.as_str())).expect("Formel"),
                gp_wert_effektiv: 0,
                auswahlstatus: Auswahlstatus::Paketgebunden,
                marker: merkmalsmarker(&definition.marker),
                voraussetzungen_erfuellt: true,
                zaehlt_zum_nachteil_limit: false,
                zaehlt_zum_schlechte_eigenschaft_limit: false,
                automatisch: true,
                quelle: vergabe.quelle.clone(),
            });
        }
    }
}
