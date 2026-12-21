//! Der Lehrplan bindet Zeitangaben und Zusatzzauber an das gewählte
//! Ausbildungsprofil. Zeitraum und Altersaufschläge prüft der Fachkern.
use super::*;
use heldenprogramm_contracts::{
    Ausbildungszeit, HistorischeAusbildung, WizardAusbildungszeitDto, WizardAuswahlstatus,
    WizardLehrzauberDto, WizardPaketaenderungDto, WizardPaketbereich, WizardPaketoptionDto,
};
use heldenprogramm_domain::{Pruefpfad, RegelId, Steigerungsgrund, Zauberzustand};
use heldenprogramm_rule_data::RegeldatenKatalogreferenz;
use heldenprogramm_rule_engine::{
    historische_ausbildung_im_pfad, lehrzauber_vorschau, werte_heldenentwurf_aus,
    Folgeentscheidungsart, Verwerfungsgrund,
};

const PFAD: &str = "/auswahlen/profession/ausbildungszeit";

fn bezeichnungen(regel: &HistorischeAusbildung, paket: &Regelpaket) -> BTreeMap<KatalogId, String> {
    let wandel = regel.wandelschule.iter().flat_map(|schule| {
        schule
            .nachteile
            .iter()
            .map(|n| &n.merkmal)
            .chain(&schule.besondere_lehre)
            .chain(&schule.leiterzauber)
            .chain([&schule.leiterrepraesentation, &schule.grundzauber])
    });
    let schmerz = regel.schmerzschule.iter().flat_map(|schule| {
        std::iter::once(&schule.gesuchter_nachteil).chain(&schule.weitere_zauber)
    });
    let konzil = regel.konzil.iter().flat_map(|k| {
        std::iter::once(&k.druidisch)
            .chain(&k.druidische_zauber)
            .chain(&k.ausgeschlossen)
    });
    wandel
        .chain(regel.tiergestalt().map(|t| &t.zauber))
        .chain(
            regel
                .regulaere_lehre
                .iter()
                .flat_map(|s| s.erschwerte_zauber.iter().flatten()),
        )
        .chain(
            regel
                .regulaere_lehre
                .as_ref()
                .and_then(|s| s.lehrplanerweiterung.as_ref())
                .into_iter()
                .flat_map(|l| &l.zauber),
        )
        .chain(
            regel
                .regulaere_lehre
                .iter()
                .filter_map(|s| s.frueherer_unterricht.as_ref())
                .flat_map(|alt| std::iter::once(&alt.repraesentation).chain(&alt.zauber)),
        )
        .chain(schmerz)
        .chain(konzil)
        .filter_map(|r| {
            let RegeldatenKatalogreferenz::Aufgeloest { katalogart, id } = r else {
                return None;
            };
            let eintrag = indexeintrag(paket, *katalogart, id)?;
            Some((id.clone(), eintrag.anzeig_name.clone()))
        })
        .collect()
}

// Alle Tierarten gehören zu einem bestimmten Zauber. Ein Wechsel darf
// bereits bezahlte Steigerungen und Begabungen nicht auf eine andere Art übertragen.
pub(super) fn tierformen<'a>(
    held: &Heldenentwurf,
    regel: &'a HistorischeAusbildung,
    zeit: &'a Ausbildungszeit,
) -> Vec<(&'a KatalogId, &'a str, String)> {
    let mut formen = Vec::new();
    if let Some((schule, wahl)) = regel.wandelschule.as_ref().zip(zeit.wandelschule.as_ref()) {
        for (i, r) in schule.formen.iter().enumerate() {
            if let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = r {
                formen.push((
                    id,
                    wahl.tierarten[i].trim(),
                    format!("/auswahlen/profession/wandelschule/tierarten/{i}"),
                ));
            }
        }
    }
    if let Some(form) = regel.aktive_tiergestalt(held, &zeit.zusatzzauber) {
        if let RegeldatenKatalogreferenz::Aufgeloest { id, .. } = &form.zauber {
            let art = zeit
                .aufnahme
                .as_ref()
                .and_then(|a| a.tierart.as_deref())
                .unwrap_or_default();
            formen.push((
                id,
                art.trim(),
                "/auswahlen/profession/aufnahme/tierart".into(),
            ));
        }
    }
    formen
}

fn gebundene_formen<'a>(
    regel: &'a HistorischeAusbildung,
    held: &'a Heldenentwurf,
) -> impl Iterator<Item = (&'a KatalogId, &'a str, String)> {
    held.ausbildungszeit
        .iter()
        .flat_map(|z| tierformen(held, regel, z))
        .filter(|(id, art, _)| {
            !art.is_empty()
                && held
                    .zauber
                    .as_ref()
                    .and_then(|z| z.get(*id))
                    // Die Aktivierung zum ZfW 0 ist noch keine bezahlte Wertsteigerung.
                    .is_some_and(|z| {
                        z.begabung_zauber
                            || z.steigerungen
                                .iter()
                                .any(|s| s.grund != Steigerungsgrund::Aktivierung)
                    })
        })
}

pub(super) fn pruefe_tierwechsel(
    alt: &Heldenentwurf,
    neu: &Heldenentwurf,
    paket: &Regelpaket,
) -> Result<(), WizardAenderungsfehler> {
    let Some((profil, regel)) = historische_ausbildung_im_pfad(alt, paket) else {
        return Ok(());
    };
    let nachher = neu
        .ausbildungszeit
        .iter()
        .filter(|z| z.profil == profil.id)
        .flat_map(|z| tierformen(neu, regel, z))
        .collect::<Vec<_>>();
    for (id, art, pfad) in gebundene_formen(regel, alt) {
        // Bei vollständiger Rücknahme der Zusatzformel entfallen auch ihre
        // Steigerungen. Ein Wechsel bei erhaltenem Zauber bleibt gesperrt.
        if alt
            .ausbildungszeit
            .as_ref()
            .is_some_and(|t| t.zusatzzauber.contains(id))
            && !neu.zauber.as_ref().is_some_and(|z| z.contains_key(id))
        {
            continue;
        }
        if !nachher
            .iter()
            .any(|(neu, name, _)| *neu == id && *name == art)
        {
            let meldung = format!("Die Tiergestalt „{art}“ hat eigene Steigerungen oder eine Begabung. Die Schule und diese Tierart müssen erhalten bleiben.");
            return Err(eingabefehler(&meldung, pfad));
        }
    }
    Ok(())
}

pub(super) fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> Option<WizardAusbildungszeitDto> {
    let (profil, regel) = historische_ausbildung_im_pfad(held, paket)?;
    let mut lehrzauber = lehrzauber_vorschau(held, paket)
        .into_iter()
        .filter_map(|z| {
            let Katalogreferenz::Aufgeloest {
                anzeig_name: repraesentation,
                ..
            } = z.zustand.repraesentation
            else {
                return None;
            };
            Some(WizardLehrzauberDto {
                repraesentation,
                spalte: z.zustand.effektive_steigerungsspalte,
                anzeig_name: paket.kataloge.zauber.get(&z.id)?.anzeig_name.clone(),
                id: z.id,
                ap: z.zustand.steigerungen.first()?.ap_kosten,
                freigabe: z.freigabe,
                abgeraten: z.abgeraten,
                selbststudium: z.selbststudium,
            })
        })
        .collect::<Vec<_>>();
    lehrzauber.sort_by(|a, b| (a.freigabe, &a.anzeig_name).cmp(&(b.freigabe, &b.anzeig_name)));
    Some(WizardAusbildungszeitDto {
        lehrsteigerungen: lehrsteigerungen::formular(held, paket, &lehrzauber),
        lehrzauber,
        bezeichnungen: bezeichnungen(regel, paket),
        gebundene_tierformen: gebundene_formen(regel, held)
            .map(|(id, _, _)| id.clone())
            .collect(),
        zeit: held
            .ausbildungszeit
            .clone()
            .filter(|z| z.profil == profil.id),
        profil: profil.id.clone(),
        regel: regel.clone(),
    })
}

pub(super) fn hinweis(
    option: &mut WizardPaketoptionDto,
    regel: &HistorischeAusbildung,
    held: &Heldenentwurf,
) {
    if let Some(k) = &regel.konzil {
        option.gruende.push(format!(
            "Zusätzliche Lehrzeit von mindestens {} Jahren, üblich sind {} Jahre.",
            k.mindestjahre, k.uebliche_jahre
        ));
    }
    if let Some(schule) = &regel.schmerzschule {
        option
            .gruende
            .push(format!("Eröffnung {}", schule.eroeffnung));
    }
    if regel.elementarschule.is_some() {
        option
            .gruende
            .push("Dieser Lehrplan gilt für Abschlüsse nach dem Umsturz.".into());
    }
    if let Some(jahr) = regel.schliessung_bf {
        let jahr = format!("{jahr} BF");
        option.gruende.push(if regel.ereignis.contains(&jahr) {
            regel.ereignis.clone()
        } else {
            format!("{} ({jahr})", regel.ereignis)
        });
    }
    let hat_zeit = held
        .ausbildungszeit
        .as_ref()
        .is_some_and(|z| z.profil == option.schluessel.id);
    let aufnahme = regel
        .regulaere_lehre
        .as_ref()
        .and_then(|l| l.aufnahme.as_ref());
    let mut offen = !hat_zeit
        && (regel.schliessung_bf.is_some()
            || regel.ab_bf.is_some()
            || aufnahme.is_some()
            || regel
                .regulaere_lehre
                .as_ref()
                .is_some_and(|s| s.namenslehre.is_some())
            || regel.verpflichtungswahl().is_some()
            || regel.aktive_tiergestalt(held, &[]).is_some());
    if let Some(ab) = regel.ab_bf.filter(|_| regel.schliessung_bf.is_none()) {
        option
            .gruende
            .push(format!("Abschluss ab {ab} BF möglich."));
    }
    if let Some(o) = aufnahme {
        if let Some(frage) = &o.aufnahmefrage {
            option.gruende.push(frage.clone());
        } else if let Some(glaube) = &o.bekenntnis {
            option.gruende.push(format!(
                "Voraussetzung für die Aufnahme ist das Bekenntnis zum {glaube}."
            ));
        }
    }
    if hat_zeit {
        for e in held.pruefergebnisse.iter().filter(|e| {
            matches!(
                e.pfad.as_str(),
                PFAD | "/auswahlen/profession/schmerzschule"
                    | "/auswahlen/profession/aufnahme/namenswahl"
                    | "/auswahlen/profession/aufnahme/bekenntnis"
                    | "/auswahlen/profession/aufnahme/verpflichtung"
                    | "/auswahlen/profession/aufnahme/tierart"
            )
        }) {
            option.gruende.push(e.meldung.clone());
            offen = true;
        }
    }
    if offen && option.status == WizardAuswahlstatus::Passend {
        option.status = WizardAuswahlstatus::Offen;
    }
}

fn reine_aktivierung(z: &Zauberzustand) -> bool {
    !z.begabung_zauber
        && z.aktiviert
        && matches!(z.steigerungen.as_slice(), [s] if s.grund == Steigerungsgrund::Aktivierung && s.von.is_none() && s.auf == 0)
}

fn entferne_abgewaehlte(held: &mut Heldenentwurf, behalten: &[KatalogId]) {
    let (Some(alt), Some(zauber)) = (&held.ausbildungszeit, &mut held.zauber) else {
        return;
    };
    for id in &alt.zusatzzauber {
        if !behalten.contains(id)
            && zauber.get(id).is_some_and(|z| {
                reine_aktivierung(z) || lehrsteigerungen::eigene_zusatzstufen(z, &alt.profil, id)
            })
        {
            // Ein inzwischen gewählter Paketwert wird vom Fachkern neu aufgebaut.
            zauber.remove(id);
        }
    }
    if zauber.is_empty() {
        held.zauber = None;
    }
}

pub(super) fn verluste(
    alt: &Heldenentwurf,
    neu: &Heldenentwurf,
) -> Vec<VerworfeneFolgeentscheidung> {
    let Some(zeit) = alt.ausbildungszeit.as_ref() else {
        return vec![];
    };
    if neu
        .ausbildungszeit
        .as_ref()
        .is_some_and(|z| z.profil == zeit.profil)
    {
        return vec![];
    }
    zeit.zusatzzauber
        .iter()
        .filter(|id| !neu.zauber.as_ref().is_some_and(|z| z.contains_key(*id)))
        .filter_map(|id| verlust(id, &alt.zauber.as_ref()?.get(id)?.katalog))
        .collect()
}

fn verlust(id: &KatalogId, referenz: &Katalogreferenz) -> Option<VerworfeneFolgeentscheidung> {
    let Katalogreferenz::Aufgeloest {
        anzeig_name,
        quelle,
        ..
    } = referenz
    else {
        return None;
    };
    Some(VerworfeneFolgeentscheidung {
        schritt: Erstellungsschritt::Profession,
        art: Folgeentscheidungsart::Katalogauswahl,
        grund: Verwerfungsgrund::UrsprungEntfallen,
        urspruenglicher_pfad: Pruefpfad::neu(format!("/zauber/{}",id.as_str())).ok()?,
        anzeig_name: anzeig_name.clone(),
        regel_id: RegelId::neu("gen-schritt-04-profession").unwrap(),
        quelle: quelle.clone(),
        meldung: format!("Mit der bisherigen Ausbildung entfällt die Aktivierung von {anzeig_name} einschließlich etwaiger Steigerungen im Assistenten. Die Start-AP werden wieder frei."),
    })
}

pub(super) fn entferne_fremde_zeit(held: &mut Heldenentwurf, paket: &Regelpaket) {
    if held.ausbildungszeit.as_ref().is_some_and(|z| {
        historische_ausbildung_im_pfad(held, paket).is_none_or(|(p, _)| p.id != z.profil)
    }) {
        entferne_abgewaehlte(held, &[]);
        held.ausbildungszeit = None;
    }
}

pub(super) fn anwenden(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    mut auswahl: WizardPaketaenderungDto,
    zeit: Option<Ausbildungszeit>,
) -> Result<(), WizardAenderungsfehler> {
    if auswahl.bereich != WizardPaketbereich::Profession {
        return Err(eingabefehler(
            "Die Ausbildungszeit gehört zur Profession.",
            PFAD,
        ));
    }
    // Erst Pfad und Paketwahlen aufbauen. Eine Freigabe für eine seltene
    // Formel kann erst nach deren Aktivierung auf ihren Anlass geprüft werden.
    let freigaben = std::mem::take(&mut auswahl.freigaben);
    katalog::anwenden(held, paket, auswahl)?;
    let Some((profil, regel)) = historische_ausbildung_im_pfad(held, paket) else {
        return Err(eingabefehler(
            "Die gewählte Ausbildung hat keine Zeitvorgabe.",
            PFAD,
        ));
    };
    if zeit.as_ref().is_some_and(|z| z.profil != profil.id) {
        return Err(eingabefehler(
            "Die Zeitangabe gehört zu einem anderen Ausbildungsprofil.",
            PFAD,
        ));
    }
    if let Some(z) = &zeit {
        if z.aufnahme.as_ref().is_some_and(|a| a.namenswahl.is_some())
            && regel
                .regulaere_lehre
                .as_ref()
                .is_none_or(|s| s.namenslehre.is_none())
        {
            return Err(eingabefehler(
                "Die Wahren Namen gehören zu einer anderen Ausbildung.",
                PFAD,
            ));
        }
        if z.aufnahme.as_ref().is_some_and(|a| a.ab_stichtag.is_some())
            && regel
                .regulaere_lehre
                .as_ref()
                .and_then(|l| l.gildenwechsel.as_ref()?.stichtag(z.abschluss_bf?))
                .is_none()
        {
            return Err(eingabefehler(
                "Die Angabe zum Gildenwechsel gehört zu einem anderen Abschluss.",
                PFAD,
            ));
        }
        if regel.schliessung_bf.is_none()
            && regel.ab_bf.is_none()
            && (z.abschluss_bf.is_some_and(|jahr| {
                regel
                    .regulaere_lehre
                    .as_ref()
                    .is_none_or(|s| !s.abschlussjahr_erlaubt(jahr))
            }) || z.spielbeginn_bf.is_some()
                || z.vor_schliessung.is_some())
        {
            return Err(eingabefehler(
                "Die Zeitangaben passen nicht zu dieser Ausbildung.",
                PFAD,
            ));
        }
        if regel.konzil.is_none() && z.zusaetzliche_lehrjahre.is_some() {
            return Err(eingabefehler(
                "Zusätzliche Lehrjahre gehören nicht zur gewählten Schule.",
                PFAD,
            ));
        }
        if z.hexalogien_anwenden.is_some()
            && regel
                .konzil
                .as_ref()
                .is_none_or(|k| k.hexalogien.is_empty())
        {
            return Err(eingabefehler(
                "Diese Ausbildung bietet keine Expertenregel für Hexalogien an.",
                PFAD,
            ));
        }
    }
    if zeit
        .as_ref()
        .and_then(|z| z.aufnahme.as_ref()?.verpflichtung.as_ref())
        .is_some_and(|ziel| {
            regel
                .verpflichtungswahl()
                .is_none_or(|liste| !liste.contains(ziel))
        })
    {
        return Err(eingabefehler(
            "Unbekannter Empfänger der Verpflichtung.",
            PFAD,
        ));
    }
    if zeit.as_ref().is_some_and(|z| {
        z.aufnahme.as_ref().is_some_and(|a| {
            (regel.aktive_tiergestalt(held, &z.zusatzzauber).is_none()
                && ((regel.verpflichtungswahl().is_none() && a.namenswahl.is_none())
                    || a.tierart.is_some()))
                || a.bekenntnis.is_some()
                || a.zusatzbindung
        })
    }) && regel
        .regulaere_lehre
        .as_ref()
        .is_none_or(|s| s.aufnahme.is_none())
    {
        return Err(eingabefehler(
            "Die Aufnahmeangaben gehören zu einer anderen Ausbildung.",
            PFAD,
        ));
    }
    if regel.wandelschule.is_none() && zeit.as_ref().is_some_and(|z| z.wandelschule.is_some()) {
        return Err(eingabefehler(
            "Die gewählte Schule bietet keine Tiergestalten an.",
            PFAD,
        ));
    }
    if regel.schmerzschule.is_none() && zeit.as_ref().is_some_and(|z| z.schmerzschule.is_some()) {
        return Err(eingabefehler(
            "Die Angaben zur Schule der Schmerzen gehören nicht zur gewählten Ausbildung.",
            PFAD,
        ));
    }
    uebernehme_lehrzauber(held, paket, zeit)?;
    if freigaben.is_empty() {
        return Ok(());
    }
    let anlaesse = katalog::freigabeanlaesse_mit_pfad(held, paket, "/auswahlen/profession");
    katalog::setze_freigaben(held, &anlaesse, freigaben)
}

fn uebernehme_lehrzauber(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    mut zeit: Option<Ausbildungszeit>,
) -> Result<(), WizardAenderungsfehler> {
    let gewuenscht = zeit
        .as_mut()
        .map(|z| std::mem::take(&mut z.zusatzzauber))
        .unwrap_or_default();
    if gewuenscht.iter().collect::<BTreeSet<_>>().len() != gewuenscht.len() {
        return Err(eingabefehler(
            "Eine Formel kann nur einmal aktiviert werden.",
            PFAD,
        ));
    }
    entferne_fremde_zeit(held, paket);
    entferne_abgewaehlte(held, &gewuenscht);
    if let (Some(alt), Some(neu)) = (held.ausbildungszeit.take(), &mut zeit) {
        neu.zusatzzauber = alt
            .zusatzzauber
            .into_iter()
            .filter(|id| gewuenscht.contains(id))
            .collect();
    }
    held.ausbildungszeit = zeit;
    let Some(aktuell) = &held.ausbildungszeit else {
        return Ok(());
    };
    let mut neu = gewuenscht
        .iter()
        .filter(|id| !aktuell.zusatzzauber.contains(id))
        .peekable();
    if neu.peek().is_some() {
        // Nur frühere Markierungen sind vertrauenswürdig. Die Vorschau
        // schließt selbst aktivierte Zauber und aktuelle Paketwerte aus.
        let stand = werte_heldenentwurf_aus(held, paket).map_err(enginefehler)?;
        let mut angebot = lehrzauber_vorschau(&stand, paket)
            .into_iter()
            .map(|z| (z.id, z.zustand))
            .collect::<BTreeMap<_, _>>();
        for id in neu {
            let zustand = angebot.remove(id).ok_or_else(|| {
                eingabefehler(
                    "Dieser Zauber ist im aktuellen Lehrangebot nicht zusätzlich aktivierbar.",
                    PFAD,
                )
            })?;
            held.zauber
                .get_or_insert_with(Default::default)
                .insert(id.clone(), zustand);
        }
        stelle_ap_konto_bereit(held);
    }
    held.ausbildungszeit
        .as_mut()
        .expect("Zeit der gewählten Schule")
        .zusatzzauber = gewuenscht;
    Ok(())
}
