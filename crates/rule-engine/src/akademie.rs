//! Gemeinsame Lehrregeln einer Grundprofession. Für Altstände bleibt das
//! Fehlen der Lehre entscheidend, auch beim Laden in einem neueren Programm.
use super::*;
use std::collections::BTreeSet;

pub(super) const VORTEIL: &str = "akademische-ausbildung-magier";

pub const MERKMALE_REGULAERER_LEHRE: [&str; 3] = ["adlig", "eisern", "zaeher-hund"];

pub(super) const SCHULGEBUNDENE_MERKMALE: [&str; 3] =
    ["speisegebote", "wesen-der-nacht", "fluch-der-finsternis"];

pub(super) const WEITERE_SCHULMERKMALE: [&str; 8] = [
    "balance",
    "innerer-kompass",
    "kaelteresistenz",
    "kampfrausch",
    "prophezeien",
    "richtungssinn",
    "blutrausch",
    "zoegerlicher-zauberer",
];

pub(super) const EMPFOHLENE_UNFAEHIGKEITEN: [&str; 2] =
    ["unfaehigkeit-kampftalente", "unfaehigkeit-merkmal-schaden"];

pub(super) const TOLLPATSCH: &str = "tollpatsch";

pub(super) const GLUECKSVORTEILE: [&str; 2] = ["glueck", "glueck-im-spiel"];

pub(super) const WAHLEN_MIT_SINNEN: [&str; 4] = [
    "herausragender-sinn",
    "magiegespuer",
    "zeitgefuehl",
    "verhuellte-aura",
];

/// Geruch und Geschmack zählen als ein Sinn, der sechste Sinn hat eigene Kosten.
pub fn merkmalsoptionen(id: &str) -> &'static [&'static str] {
    match id {
        "herausragender-sinn" => &["Gehör", "Sicht", "Tastsinn", "Geruchssinn"],
        _ => &[],
    }
}

/// Nur Merkmale mit vollständig berechenbarer Wirkung im geladenen Paket.
pub fn merkmale_regulaerer_lehre(paket: &Regelpaket) -> impl Iterator<Item = &str> {
    let v = paket.manifest.schema_version.wert();
    MERKMALE_REGULAERER_LEHRE
        .into_iter()
        .filter(move |_| v >= 51)
        .chain(
            ["ausruestungsvorteil", "herausragender-sechster-sinn"]
                .into_iter()
                .filter(move |_| v >= 55),
        )
        .chain(
            ["unfaehigkeit-gesellschaftliche-talente"]
                .into_iter()
                .filter(move |_| v >= 69),
        )
        .chain(
            ["ausdauernd", "hohe-lebenskraft", "entfernungssinn"]
                .into_iter()
                .filter(move |_| v >= 75),
        )
        .chain(
            ["glasknochen", "kurzatmig", "lahm", "schnelle-heilung"]
                .into_iter()
                .filter(move |_| v >= 77),
        )
        .chain(
            ["affinitaet-zu-geistern"]
                .into_iter()
                .filter(move |_| v >= 78),
        )
        .chain(["wohlklang"].into_iter().filter(move |_| v >= 76))
        .chain([TOLLPATSCH].into_iter().filter(move |_| v >= 73))
        .chain(GLUECKSVORTEILE.into_iter().filter(move |_| v >= 72))
        .chain(["hitzeresistenz"].into_iter().filter(move |_| v >= 66))
        .chain(WAHLEN_MIT_SINNEN.into_iter().filter(move |_| v >= 65))
        .chain(["meeresangst"].into_iter().filter(move |_| v >= 64))
        .chain(["meisterhandwerk"].into_iter().filter(move |_| v >= 62))
        .chain(WEITERE_SCHULMERKMALE.into_iter().filter(move |_| v >= 63))
        .chain(["tierfreund"].into_iter().filter(move |_| v >= 57))
        .chain(SCHULGEBUNDENE_MERKMALE.into_iter().filter(move |_| v >= 59))
        .chain(
            EMPFOHLENE_UNFAEHIGKEITEN
                .into_iter()
                .filter(move |_| v >= 60),
        )
}

pub const AUSBILDUNGSMERKMALE: [&str; 16] = [
    "astrale-regeneration",
    "ausdauernder-zauberer",
    "feste-matrix",
    "laestige-mindergeister",
    "schulden",
    "feenfreund",
    "koboldfreund",
    "medium",
    "ungebildet",
    "unstet",
    "unvertraeglichkeit-mit-verarbeitetem-metall",
    VORTEIL,
    "eigene-weltfremd",
    "eigene-vorurteile",
    "eigene-verpflichtungen",
    "ausbildungsschulden-abloesen",
];

struct Ausbildung<'a> {
    magie: &'a ProfessionsMagiepaket,
    lehre: &'a Akademielehre,
    pfad: Vec<&'a Professionseintrag>,
    privat: bool,
}
/// WdH3 S. 31 und 174. Ohne Elfenaufwuchs gelten die menschlichen
/// Kulturen des Rassenprofils. Der Preisvorteil gilt einmal je Ausbildung.
pub fn magiernachlass<'a>(
    h: &Heldenentwurf,
    p: &'a Regelpaket,
    basis: &KatalogId,
) -> Option<(&'a Rasseneintrag, i32)> {
    if p.manifest.schema_version.wert() < 70 {
        return None;
    }
    p.kataloge
        .profession
        .get(basis)?
        .magiepaket
        .as_ref()?
        .akademielehre
        .as_ref()?;
    let a = h.auswahlen.as_ref()?;
    let id = heldenreferenz_id(a.rasse.as_ref()?)?;
    if id.as_str() != "halbelfen"
        || a.rassenvarianten
            .iter()
            .filter_map(heldenreferenz_id)
            .any(|n| n.as_str() == "halbelfen-elfenaufwuchs")
    {
        return None;
    }
    let r = p.kataloge.rasse.get(id)?;
    let kultur = heldenreferenz_id(a.kultur.as_ref()?)?;
    r.uebliche_kulturen
        .iter()
        .chain(&r.moegliche_kulturen)
        .any(|k| k.bedingung.is_none() && regeldatenreferenz_id(&k.referenz) == Some(kultur))
        .then_some((r, 2))
}

fn ausbildung<'a>(h: &Heldenentwurf, p: &'a Regelpaket) -> Option<Ausbildung<'a>> {
    if p.manifest.schema_version.wert() < 44 {
        return None;
    }
    let pfad = gewaehlter_professionspfad(h, p);
    let [(_, basis), (_, schule), ..] = pfad.as_slice() else {
        return None;
    };
    let e = p.kataloge.profession.get(basis)?;
    let magie = e.magiepaket.as_ref()?;
    let lehre = magie.akademielehre.as_ref()?;
    let (art, id) = pfad.last()?;
    if professionspaketpfad(p, *art, id)? != pfad {
        return None;
    }
    let privat = lehre
        .privatunterricht
        .iter()
        .any(|r| regeldatenreferenz_id(r) == Some(schule));
    let mut profile = vec![e];
    for (_, id) in &pfad[1..] {
        profile.push(p.kataloge.professionsvariante.get(id)?);
    }
    Some(Ausbildung {
        magie,
        lehre,
        pfad: profile,
        privat,
    })
}
pub(super) fn ritual<'a>(
    h: &Heldenentwurf,
    p: &'a Regelpaket,
) -> Option<(&'a KatalogId, RegelEigenschaft)> {
    let a = ausbildung(h, p)?;
    Some((
        regeldatenreferenz_id(&a.magie.ritualkenntnis.as_ref()?.referenz)?,
        a.lehre.ritual_leiteigenschaft,
    ))
}
fn schuld(h: &Heldenentwurf) -> Option<i32> {
    h.nachteile
        .iter()
        .flatten()
        .filter(|w| w.automatisch && w.herkunft == Merkmalsherkunft::Profession)
        .find_map(|w| match heldenreferenz_id(&w.katalog)?.as_str() {
            "schulden-500-dukaten" => Some(5),
            "schulden-1000-dukaten" => Some(10),
            "schulden-1500-dukaten" => Some(15),
            _ => None,
        })
}
// Die freie Eingabe enthält je Zeile Punkte, Häufigkeit und eine Gruppe.
// Nur ganze Wörter im Gruppenfeld zählen. So bleibt z. B. eine
// ähnlich geschriebene Berufsgruppe außerhalb der Sonderregel.
fn betrifft_gruppe(text: &str, gruppen: &[Vorurteilsgruppe]) -> bool {
    text.lines().any(|zeile| {
        zeile
            .split_whitespace()
            .skip(2)
            .flat_map(|teil| teil.split(|c: char| !c.is_alphabetic()))
            .filter(|wort| !wort.is_empty())
            .any(|wort| {
                let wort = wort.to_lowercase();
                gruppen.iter().any(|g| {
                    std::iter::once(&g.name)
                        .chain(&g.weitere_bezeichnungen)
                        .any(|s| s.to_lowercase() == wort)
                })
            })
    })
}

pub fn meisterhandwerk<'a>(
    h: &Heldenentwurf,
    p: &'a Regelpaket,
) -> Option<&'a [RegeldatenKatalogreferenz]> {
    historische_ausbildung::profil(h, p)?
        .1
        .regulaere_lehre
        .as_ref()?
        .meisterhandwerk
        .as_deref()
}

pub(super) fn pruefe_meisterhandwerk(
    h: &Heldenentwurf,
    p: &Regelpaket,
    w: &Merkmalswahl,
) -> Result<(), String> {
    let liste = meisterhandwerk(h, p)
        .ok_or("Das Meisterhandwerk ist für diese Ausbildung nicht hinterlegt.")?;
    let mut gewaehlt = BTreeSet::new();
    for talent in merkmalsdetails::parameter(w)?.lines() {
        if !gewaehlt.insert(talent) || gewaehlt.len() > 5 {
            return Err("Für das Meisterhandwerk bis zu fünf verschiedene Talente wählen.".into());
        }
        if !liste
            .iter()
            .filter_map(regeldatenreferenz_id)
            .any(|id| id.as_str() == talent)
        {
            return Err("Dieses Talent gehört nicht zur Auswahl für das Meisterhandwerk.".into());
        }
        if h.vorteile.iter().flatten().any(|m| {
            heldenreferenz_id(&m.katalog).is_some_and(|id| id.as_str() == "talentschub")
                && merkmalsdetails::parameter(m).is_ok_and(|text| text.lines().any(|t| t == talent))
        }) {
            return Err(
                "Talentschub und Meisterhandwerk können nicht dasselbe Talent betreffen.".into(),
            );
        }
    }
    Ok(())
}

pub fn vorurteilsgruppen(h: &Heldenentwurf, p: &Regelpaket) -> Option<String> {
    historische_ausbildung::profil(h, p)?
        .0
        .vorurteilsgruppen_namen()
}

/// Ein allgemeiner Ausschluss gilt auch für eine frei benannte Ausprägung.
pub fn aufnahmeausschluss_gilt(
    paket: &Regelpaket,
    ausschluss: &KatalogId,
    wahl: &KatalogId,
) -> bool {
    wahl == ausschluss
        || paket.manifest.schema_version.wert() >= 76
            && wahl.as_str().strip_prefix("eigene-") == Some(ausschluss.as_str())
}

/// Verbindliche Aufnahmebedingungen haben Vorrang vor Empfehlungen und Ausnahmen.
pub fn aufnahmeausschluesse<'a>(
    h: &Heldenentwurf,
    p: &'a Regelpaket,
) -> impl Iterator<
    Item = (
        &'a KatalogId,
        &'a RegeldatenKatalogreferenz,
        &'a Quellenreferenz,
    ),
> {
    (p.manifest.schema_version.wert() >= 65)
        .then(|| historische_ausbildung::profil(h, p))
        .flatten()
        .into_iter()
        .flat_map(|(profil, _)| {
            profil.voraussetzungen.iter().filter_map(|v| {
                if v.art != VoraussetzungArt::Ausschluss
                    || v.operator != VoraussetzungOperator::NichtEnthalten
                {
                    return None;
                }
                let r = v.referenz.as_ref()?;
                match r {
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Merkmal,
                        id,
                    } => Some((id, r, &profil.quelle)),
                    _ => None,
                }
            })
        })
}

pub fn ausbildungsmerkmal(h: &Heldenentwurf, p: &Regelpaket, id: &str) -> Option<Sammlungsziel> {
    if p.manifest.schema_version.wert() < 44 {
        return konzilsmerkmal(h, p, id);
    }
    if p.manifest.schema_version.wert() >= 45 {
        if let Some(m) = p
            .kataloge
            .merkmal
            .get(&KatalogId::neu(id).ok()?)
            .filter(|m| m.erschaffungsgrenzen().is_some())
        {
            return erschaffungsgrenzen::einordnung(h, p, &m.id);
        }
    }
    if merkmale_regulaerer_lehre(p).any(|m| m == id) {
        historische_ausbildung::profil(h, p)?
            .1
            .regulaere_lehre
            .as_ref()?;
    }
    if id == "meisterhandwerk" {
        meisterhandwerk(h, p)?;
    }
    if SCHMERZSCHULMERKMALE.contains(&id) {
        // Die Affinität wird nur einmal angeboten. Auch ein regulärer
        // Lehrplan kann sie ab Schema 59 ausdrücklich empfehlen.
        let profil = historische_ausbildung::profil(h, p)?.1;
        let version = p.manifest.schema_version.wert();
        let regulaer = profil.regulaere_lehre.is_some()
            && ((id == "affinitaet-zu-elementaren" && version >= 59)
                || (id == "einbildungen" && version >= 62)
                || (id == "wahnvorstellungen" && version >= 66)
                || (matches!(id, "affinitaet-zu-daemonen" | "schlafstoerungen") && version >= 78));
        if !regulaer {
            profil.schmerzschule.as_ref()?.ordnung.as_ref()?;
        }
    }
    let a = ausbildung(h, p)?;
    if id == VORTEIL && (!a.privat || regeldatenreferenz_id(&a.lehre.vorteil)?.as_str() != id) {
        return None;
    }
    if (id == "schulden" && schuld(h).is_some())
        || (id == "ausbildungsschulden-abloesen" && schuld(h).is_none())
    {
        return None;
    }
    let bezug = match id {
        "ausbildungsschulden-abloesen" => "schulden",
        _ => id.strip_prefix("eigene-").unwrap_or(id),
    };
    // Die speziellste tatsächlich gewählte Aussage hat Vorrang.
    let ziel = a.pfad.iter().rev().find_map(|e| {
        if id == "eigene-vorurteile" {
            if let Some(gruppen) = e.vorurteilsgruppen() {
                let betrifft = h.nachteile.iter().flatten().any(|m| {
                    !m.automatisch
                        && heldenreferenz_id(&m.katalog).is_some_and(|k| k.as_str() == id)
                        && merkmalsdetails::parameter(m)
                            .is_ok_and(|text| betrifft_gruppe(text, gruppen))
                });
                if !betrifft {
                    // Für andere Gruppen bleibt die Empfehlung der Basis erhalten.
                    return None;
                }
            }
        }
        e.operationen.iter().find_map(|o| match o {
            Paketoperation::ReferenzHinzufuegen {
                ziel:
                    ziel @ (Sammlungsziel::EmpfohleneMerkmale | Sammlungsziel::UngeeigneteMerkmale),
                referenz,
            } if regeldatenreferenz_id(referenz).is_some_and(|k| k.as_str() == bezug) => {
                Some(*ziel)
            }
            _ => None,
        })
    });
    // Tierfreund kann auch eine Empfehlung der gewählten Kultur sein.
    if ziel.is_none() && id == "tierfreund" {
        return kulturmerkmalshinweise(h, p)
            .into_iter()
            .find_map(|(ziel, r, _)| {
                regeldatenreferenz_id(r)
                    .is_some_and(|k| k.as_str() == id)
                    .then_some(ziel)
            });
    }
    ziel
}
pub(super) fn asp(h: &Heldenentwurf, p: &Regelpaket) -> i32 {
    let Some(a) = ausbildung(h, p).filter(|a| a.privat) else {
        return 0;
    };
    if h.vorteile.iter().flatten().any(|m| {
        !m.automatisch
            && m.voraussetzungen_erfuellt
            && heldenreferenz_id(&m.katalog) == regeldatenreferenz_id(&a.lehre.vorteil)
    }) {
        i32::from(a.lehre.asp_bei_zukauf)
    } else {
        0
    }
}
pub(super) struct Lernvorteil<'a> {
    gruppen: &'a [Talentgruppe],
    grenze: i32,
}
impl<'a> Lernvorteil<'a> {
    pub(super) fn neu(h: &Heldenentwurf, p: &'a Regelpaket) -> Self {
        let ohne = Self {
            gruppen: &[],
            grenze: 0,
        };
        let Some(a) = ausbildung(h, p) else {
            return ohne;
        };
        let vorteil = |name: &str| {
            h.vorteile.iter().flatten().any(|m| {
                m.voraussetzungen_erfuellt
                    && matches!(m.auspraegung, Merkmalsauspraegung::Boolean(true))
                    && heldenreferenz_id(&m.katalog).is_some_and(|id| id.as_str() == name)
            })
        };
        if !regeldatenreferenz_id(&a.lehre.vorteil).is_some_and(|id| vorteil(id.as_str())) {
            return ohne;
        }
        let grenze = if vorteil("veteran") {
            a.lehre.mit_veteran_bis_taw
        } else {
            a.lehre.bis_taw
        };
        Self {
            gruppen: &a.lehre.lerngruppen,
            grenze: i32::from(grenze),
        }
    }
    pub(super) fn verlauf(
        &self,
        p: &Regelpaket,
        id: &KatalogId,
        t: &Fertigkeitszustand,
    ) -> Option<verwandtschaft::Lernverlauf> {
        if self.gruppen.is_empty() {
            return None;
        }
        let Fertigkeitseintrag::Talent { gruppe, .. } = p.kataloge.fertigkeit.get(id)? else {
            return None;
        };
        self.gruppen
            .contains(gruppe)
            .then(|| verwandtschaft::Lernverlauf::talent(self.grenze, t.steigerungsspalte))
    }
}
pub(super) fn pruefe(h: &Heldenentwurf, w: &Merkmalswahl, id: &str) -> Result<Option<i32>, String> {
    match id {
        "ausbildungsschulden-abloesen" => {
            let max = schuld(h).ok_or("Es sind keine festen Ausbildungsschulden vorhanden.")?;
            if !matches!(w.auspraegung,Merkmalsauspraegung::Integer(n) if (1..=max).contains(&n)) {
                return Err(format!(
                    "Bei diesen Ausbildungsschulden können 1 bis {max} GP eingesetzt werden."
                ));
            }
            Ok(None)
        }
        "eigene-verpflichtungen" | "eigene-weltfremd" | "eigene-vorurteile" => {
            let text = merkmalsdetails::parameter(w)?;
            let original = id.trim_start_matches("eigene-");
            if h.nachteile.iter().flatten().any(|m| {
                m.automatisch
                    && heldenreferenz_id(&m.katalog).is_some_and(|k| k.as_str() == original)
            }) {
                return Err("Diese Bindung stammt bereits aus der Ausbildung. Sie darf nicht noch einmal abgerechnet werden.".into());
            }
            if original == "verpflichtungen" {
                if !text.chars().any(char::is_alphabetic) || text.lines().count() != 1 {
                    return Err("Bitte eine Person oder Gemeinschaft als Bezug angeben.".into());
                }
                return Ok(None);
            }
            let mut ziele = BTreeSet::new();
            let mut gp = 0;
            for zeile in text.lines() {
                let (punkte, beschreibung) = merkmalsdetails::zahl_und_beschreibung(zeile)
                    .filter(|(n, _)| (5..=12).contains(n))
                    .ok_or("Je Zeile 5 bis 12 Punkte und einen konkreten Bezug angeben.")?;
                let (voll, ziel) = if original == "vorurteile" {
                    let (umfang, ziel) = beschreibung
                        .split_once(char::is_whitespace)
                        .ok_or("Bitte normal oder häufig vor der Gruppe angeben.")?;
                    (
                        match umfang {
                            "normal" => false,
                            "häufig" => true,
                            _ => return Err("Als Umfang normal oder häufig angeben.".into()),
                        },
                        ziel.trim(),
                    )
                } else {
                    (true, beschreibung)
                };
                if !ziel.chars().any(char::is_alphabetic) || !ziele.insert(ziel.to_lowercase()) {
                    return Err("Jeder Bezug muss eindeutig benannt sein.".into());
                }
                gp += if voll { punkte } else { (punkte + 1) / 2 };
                if gp > 30 {
                    return Err("Die eigenen schlechten Eigenschaften überschreiten 30 GP.".into());
                }
            }
            Ok(Some(gp))
        }
        _ => Ok(None),
    }
}

// Den gebundenen Anteil zunächst auf fachliche Ausgaben legen. Nur die
// tatsächlich gedeckten Beträge dürfen das freie Budget entlasten.
impl Auswertung {
    pub(super) fn bildungsbudget(&mut self, p: &Regelpaket) -> i32 {
        if p.manifest.schema_version.wert() < 44 {
            return 0;
        }
        let Some(gp) = self
            .held
            .vorteile
            .iter()
            .flatten()
            .find(|w| {
                !w.automatisch
                    && w.voraussetzungen_erfuellt
                    && heldenreferenz_id(&w.katalog).is_some_and(|id| id.as_str() == "gebildet")
            })
            .map(|w| w.gp_wert_effektiv)
        else {
            return 0;
        };
        let id = KatalogId::neu("gebildet").unwrap();
        let Some(m) = p.kataloge.merkmal.get(&id) else {
            return 0;
        };
        let betrag = gp * 40;
        let mut fach = 0;
        let mut magie = 0;
        for b in self.ap_buchungen.iter().filter(|b| b.betrag < 0) {
            let Ok(id) = KatalogId::neu(b.ursprung_id.as_str()) else {
                continue;
            };
            let passend = |id: &KatalogId| {
                matches!(
                    p.kataloge.fertigkeit.get(id),
                    Some(Fertigkeitseintrag::Talent {
                        gruppe: Talentgruppe::Wissen
                            | Talentgruppe::Handwerk
                            | Talentgruppe::Sprache
                            | Talentgruppe::Schrift,
                        ..
                    })
                )
            };
            match b.kategorie.as_str() {
                "fertigkeit" | "talent" if passend(&id) => fach -= b.betrag,
                "zauber" | "fertigkeit" if p.kataloge.zauber.contains_key(&id) => magie -= b.betrag,
                "sonderfertigkeit"
                    if p.kataloge
                        .sonderfertigkeit
                        .get(&id)
                        .is_some_and(|sf| sf.kategorie == Sonderfertigkeitskategorie::Magisch) =>
                {
                    magie -= b.betrag
                }
                "sonderfertigkeit"
                    if id
                        .as_str()
                        .strip_prefix("talentspezialisierung-")
                        .and_then(|s| KatalogId::neu(s).ok())
                        .as_ref()
                        .is_some_and(passend) =>
                {
                    fach -= b.betrag
                }
                _ => {}
            }
        }
        self.ap_buchung(
            AP_REGEL,
            id.as_str(),
            betrag,
            "start-ap-gebildet",
            &m.quelle,
            None,
        );
        (betrag - fach - magie.min(betrag / 2)).max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Steigerungsspalte::{APlus, A, B};

    #[test]
    fn lernkosten_wechseln_mit_dem_zielwert_und_stapeln_keinen_rabatt() {
        for (regulaer, billiger) in [(B, A), (A, APlus), (APlus, APlus)] {
            let v = verwandtschaft::Lernverlauf::talent(10, regulaer);
            assert_eq!(v.spalte(1, regulaer), billiger);
            assert_eq!(v.spalte(10, regulaer), billiger);
            assert_eq!(v.spalte(11, regulaer), regulaer);
            assert_eq!(v.spalte(10, regulaer), billiger);
        }
        let v = verwandtschaft::Lernverlauf::talent(15, B);
        assert_eq!(v.spalte(15, B), A);
        assert_eq!(v.spalte(16, B), B);
    }
}

#[cfg(test)]
mod gruppentests {
    use super::*;
    #[test]
    fn bezeichnung_gilt_nur_als_eigenes_wort_im_gruppenfeld() {
        let gruppen = [Vorurteilsgruppe {
            name: "Händler".into(),
            weitere_bezeichnungen: vec!["Händlerinnen".into()],
        }];
        assert!(betrifft_gruppe(
            "6 normal Stadtadel\n5 häufig reisende HÄNDLERINNEN",
            &gruppen
        ));
        assert!(betrifft_gruppe("6 normal Händler, Gaukler", &gruppen));
        assert!(!betrifft_gruppe("6 normal Buchhändler", &gruppen));
        assert!(!betrifft_gruppe("6 Händler Stadtadel", &gruppen));
    }
}
