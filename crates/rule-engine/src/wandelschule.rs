//! Profilgebundene Entscheidungen im historischen Lehrplan der Wandelschule.
use super::*;
use heldenprogramm_rule_data::Wandelschulordnung;

const PFAD: &str = "/auswahlen/profession/wandelschule";

pub(super) fn enthaelt(liste: &[RegeldatenKatalogreferenz], id: &KatalogId) -> bool {
    liste.iter().any(|r| regeldatenreferenz_id(r) == Some(id))
}

pub(super) fn regel<'a>(h: &Heldenentwurf, p: &'a Regelpaket) -> Option<&'a Wandelschule> {
    if p.manifest.schema_version.wert() < 38 {
        return None;
    }
    historische_ausbildung::profil(h, p)?
        .1
        .wandelschule
        .as_ref()
}

pub(super) fn reserviert(p: &Regelpaket, id: &KatalogId) -> bool {
    p.manifest.schema_version.wert() >= 38
        && p.kataloge
            .professionsvariante
            .values()
            .chain(p.kataloge.profession.values())
            .filter_map(|e| e.historische_ausbildung.as_ref()?.wandelschule.as_ref())
            .any(|w| enthaelt(&w.formen, id))
}

pub(super) fn unterricht_moeglich(regel: &Wandelschule, abschluss: u16) -> bool {
    regel
        .ordnung
        .as_ref()
        .is_none_or(|o| abschluss >= o.unterricht_fruehestens_bf)
}

impl Auswertung {
    pub(super) fn werte_wandelschule_aus(&mut self, p: &Regelpaket) {
        let zeit = self.held.ausbildungszeit.clone();
        let zeit = zeit.as_ref();
        let eingabe = zeit.and_then(|z| z.wandelschule.as_ref());
        if p.manifest.schema_version.wert() < 38 && eingabe.is_none() {
            return;
        }
        let ausbildung = historische_ausbildung::profil(&self.held, p)
            .and_then(|(e, r)| Some((e, r.wandelschule.as_ref()?)));
        if self.held.zauber.iter().flatten().any(|(id, z)| {
            z.aktiviert
                && reserviert(p, id)
                && !ausbildung.is_some_and(|(_, w)| {
                    enthaelt(&w.formen, id) && z.startwert_aus_paketen.is_some_and(|v| v > 0)
                })
        }) {
            self.fehler(PROFESSION_REGEL,"WANDELSCHULE_GESTALT",PFAD,"Die einzelnen Tiergestalten gehören ausschließlich zum Startpaket der jeweiligen Schule.");
        }
        let Some((e, regel)) = ausbildung else {
            if eingabe.is_some() {
                self.fehler(
                    PROFESSION_REGEL,
                    "WANDELSCHULE_VORAUSSETZUNG",
                    PFAD,
                    "Die Angaben zur Wandelschule gehören zu einer anderen Ausbildung.",
                );
            }
            return;
        };
        let quelle = &e.quelle;
        let Some((zeit, wahl)) = zeit.filter(|z| z.profil == e.id).zip(eingabe) else {
            self.blocker_mit_quelle(
                PROFESSION_REGEL,
                "WANDELSCHULE_WAHL_FEHLT",
                PFAD,
                "Zur Ausbildung fehlen Haltung, Glaubensangaben, Schulnachteil und drei Tierarten.",
                quelle.clone(),
            );
            return;
        };

        let jahre = zeit.abschluss_bf.zip(zeit.spielbeginn_bf);
        if wahl.unterricht_beim_leiter
            && zeit
                .abschluss_bf
                .is_some_and(|jahr| !unterricht_moeglich(regel, jahr))
        {
            self.blocker_mit_quelle(PROFESSION_REGEL,"WANDELSCHULE_UNTERRICHT",
                &format!("{PFAD}/unterricht_beim_leiter"),
                "Der persönliche Unterricht war vor diesem Abschluss noch nicht möglich. Prüfe den Unterrichtsnachweis und das Abschlussjahr.",quelle.clone());
        }
        if wahl.besatzung == Some(Besatzungshaltung::Neutral)
            || wahl.rastullahglaeubig == Some(true)
            || wahl.rur_und_gror_feindlich == Some(true)
        {
            self.blocker_mit_quelle(PROFESSION_REGEL,"WANDELSCHULE_VORAUSSETZUNG",PFAD,"Die Schule verlangt Ablehnung der mittelreichischen Besatzung und schließt Rastullahgläubige sowie Feinde des Rur-und-Gror-Glaubens aus.",quelle.clone());
        } else if wahl.besatzung.is_none()
            || wahl.rastullahglaeubig.is_none()
            || wahl.rur_und_gror_feindlich.is_none()
        {
            self.blocker_mit_quelle(
                PROFESSION_REGEL,
                "WANDELSCHULE_WAHL_FEHLT",
                PFAD,
                "Bitte Haltung zur Besatzung und beide Glaubensangaben beantworten.",
                quelle.clone(),
            );
        }
        if let Some((id, n)) = wahl.nachteil.as_ref().and_then(|id| {
            regel
                .nachteile
                .iter()
                .find(|n| regeldatenreferenz_id(&n.merkmal) == Some(id))
                .map(|n| (id, n))
        }) {
            self.buche_punktmerkmal(
                p,
                Katalogart::Profession,
                id.clone(),
                format!("auto-punkte:profession:{}:schulnachteil", e.id.as_str()),
                i32::from(n.wert),
                quelle,
            );
        } else {
            self.blocker_mit_quelle(
                PROFESSION_REGEL,
                "WANDELSCHULE_NACHTEIL",
                &format!("{PFAD}/nachteil"),
                "Wähle genau einen der beiden Schulnachteile.",
                quelle.clone(),
            );
        }
        let arten = wahl
            .tierarten
            .each_ref()
            .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "));
        let schluessel = arten.each_ref().map(|art| {
            if regel.ordnung.is_some() {
                Wandelschulordnung::artenschluessel(art)
            } else {
                art.to_lowercase()
            }
        });
        for (i, tier) in arten.iter().enumerate() {
            let pfad = format!("{PFAD}/tierarten/{i}");
            if !gueltige_tierart(tier) || schluessel[..i].contains(&schluessel[i]) {
                self.blocker_mit_quelle(
                    PROFESSION_REGEL,
                    "WANDELSCHULE_GESTALT",
                    &pfad,
                    "Bitte drei verschiedene Tierarten angeben, je Gestalt eine.",
                    quelle.clone(),
                );
            } else if regel
                .ordnung
                .as_ref()
                .is_some_and(|o| o.tierart_verboten(tier))
            {
                self.blocker_mit_quelle(PROFESSION_REGEL,"WANDELSCHULE_TIERART_VERBOTEN",&pfad,
                    &format!("„{tier}“ ist an dieser Schule als Tiergestalt verboten. Wähle eine andere Tierart."),quelle.clone());
            } else if !regel
                .tierarten
                .iter()
                .any(|a| a.to_lowercase() == tier.to_lowercase())
            {
                if let Some((abschluss, spiel)) = jahre {
                    self.meldung(PROFESSION_REGEL,"WANDELSCHULE_TIERART_FREIGABE",Pruefschweregrad::FreigabeErforderlich,&pfad,
                    &format!("Die Spielleitung muss für „{tier}“ eine zulässige, eigenständige Tierart von Ratten- bis Pferdegröße bestätigen. Gewählt sind {} (Abschluss {abschluss} BF, Spielbeginn {spiel} BF).",arten.join(", ")),quelle.clone());
                }
            }
        }
    }
}

pub(super) fn gueltige_tierart(tier: &str) -> bool {
    (2..=48).contains(&tier.chars().count())
        && tier
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, ' ' | '-'))
        && tier.chars().any(char::is_alphabetic)
}

pub fn tiergestalt_maximum(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    id: &KatalogId,
) -> Option<i32> {
    let (_, schule) = historische_ausbildung::profil(held, paket)?;
    if !schule
        .wandelschule
        .as_ref()
        .is_some_and(|w| enthaelt(&w.formen, id))
        && schule
            .tiergestalt()
            .and_then(|t| regeldatenreferenz_id(&t.zauber))
            != Some(id)
    {
        return None;
    }
    let z = held.zauber.as_ref()?.get(id)?;
    let (_, max) = magische_ausbildung::probengrenzen(paket, held.eigenschaften.as_ref(), id)?;
    Some(
        max.saturating_add(if z.begabung_zauber { 5 } else { 3 })
            .min(20),
    )
}

// Pro Zielwert zahlt die erste Gestalt, die ihn erreicht, den regulären Preis.
