//! Historische Endprofile. Ein späterer Spielbeginn ändert die Schule nicht.
use super::*;

const PFAD: &str = "/auswahlen/profession/ausbildungszeit";

#[derive(Clone, Copy)]
enum Lehrzeit {
    Regulaer,
    Historisch { abschluss: u16, spiel: u16 },
    Zusatzjahre(u16),
}

fn zeitraum(
    eingabe: Option<&Ausbildungszeit>,
    profil: &KatalogId,
    regel: &HistorischeAusbildung,
) -> Result<Lehrzeit, (&'static str, String)> {
    let fehlt = |text: &str| ("AUSBILDUNGSZEIT_FEHLT", text.to_owned());
    if eingabe.is_some_and(|t| &t.profil != profil) {
        return Err((
            "AUSBILDUNGSZEIT_PROFIL",
            "Die Zeitangaben gehören zu einer anderen Ausbildung.".into(),
        ));
    }
    let grenze = regel
        .regulaere_lehre
        .as_ref()
        .and_then(|l| l.gildenwechsel.as_ref())
        .and_then(|wechsel| wechsel.stichtag(eingabe?.abschluss_bf?));
    let ab = eingabe.and_then(|z| z.aufnahme.as_ref()?.ab_stichtag);
    match (grenze, ab) {
        (Some(_), None) => {
            return Err(fehlt(
                "Bitte den Abschluss vor oder ab dem Gildenwechsel angeben.",
            ))
        }
        (None, Some(_)) => {
            return Err((
                "AUSBILDUNGSZEIT_UNGUELTIG",
                "Für diesen Abschluss ist kein Gildenstichtag vorgesehen.".into(),
            ))
        }
        _ => {}
    }
    let aufnahme = regel
        .regulaere_lehre
        .as_ref()
        .and_then(|l| l.aufnahme.as_ref());
    if regel.tiergestalt().is_none()
        && eingabe
            .and_then(|t| t.aufnahme.as_ref()?.tierart.as_ref())
            .is_some()
    {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Diese Ausbildung sieht keine einzelne Tiergestalt vor.".into(),
        ));
    }
    if eingabe
        .and_then(|t| t.aufnahme.as_ref()?.verpflichtung.as_ref())
        .is_some_and(|ziel| {
            regel
                .verpflichtungswahl()
                .is_none_or(|liste| !liste.contains(ziel))
        })
    {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Der Empfänger der Verpflichtung passt nicht zur Ausbildung.".into(),
        ));
    }
    if eingabe
        .and_then(|t| t.aufnahme.as_ref()?.namenswahl.as_ref())
        .is_some()
        && regel
            .regulaere_lehre
            .as_ref()
            .is_none_or(|s| s.namenslehre.is_none())
    {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Die Wahren Namen gehören zu einer anderen Ausbildung.".into(),
        ));
    }
    if aufnahme.is_none()
        && eingabe.and_then(|t| t.aufnahme.as_ref()).is_some_and(|a| {
            a.bekenntnis.is_some()
                || (a.tierart.is_none()
                    && a.namenswahl.is_none()
                    && regel.verpflichtungswahl().is_none())
        })
    {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Die Aufnahmeangaben gehören zu einer anderen Ausbildung.".into(),
        ));
    }
    if eingabe
        .and_then(|t| t.aufnahme.as_ref())
        .is_some_and(|a| a.zusatzbindung)
        && aufnahme.is_none_or(|o| o.zusatzbindung.is_none())
    {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Diese Schule sieht keine zusätzliche Verpflichtung vor.".into(),
        ));
    }
    if eingabe.is_some_and(|t| t.hexalogien_anwenden.is_some())
        && regel
            .konzil
            .as_ref()
            .is_none_or(|k| k.hexalogien.is_empty())
    {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Für diesen Lehrplan sind keine Hexalogien hinterlegt.".into(),
        ));
    }
    if let Some(lehre) = regel
        .regulaere_lehre
        .as_ref()
        .filter(|_| regel.ab_bf.is_none())
    {
        return if eingabe.is_some_and(|t| {
            t.abschluss_bf
                .is_some_and(|jahr| !lehre.abschlussjahr_erlaubt(jahr))
                || t.spielbeginn_bf.is_some()
                || t.vor_schliessung.is_some()
                || t.zusaetzliche_lehrjahre.is_some()
                || t.schmerzschule.is_some()
                || t.wandelschule.is_some()
        }) {
            Err((
                "AUSBILDUNGSZEIT_UNGUELTIG",
                "Die Zeitangaben passen nicht zum regulären Lehrplan.".into(),
            ))
        } else {
            Ok(Lehrzeit::Regulaer)
        };
    }
    if let Some(k) = &regel.konzil {
        if eingabe.is_some_and(|t| {
            t.abschluss_bf.is_some()
                || t.spielbeginn_bf.is_some()
                || t.vor_schliessung.is_some()
                || t.schmerzschule.is_some()
                || t.wandelschule.is_some()
        }) {
            return Err((
                "AUSBILDUNGSZEIT_UNGUELTIG",
                "Das Konzil berücksichtigt die zusätzliche Lehrzeit in Jahren.".into(),
            ));
        }
        let jahre = eingabe
            .and_then(|t| t.zusaetzliche_lehrjahre)
            .unwrap_or(k.uebliche_jahre);
        return if jahre >= k.mindestjahre {
            Ok(Lehrzeit::Zusatzjahre(jahre))
        } else {
            Err((
                "AUSBILDUNGSZEIT_UNGUELTIG",
                format!(
                    "Am Konzil sind mindestens {} zusätzliche Lehrjahre erforderlich.",
                    k.mindestjahre
                ),
            ))
        };
    }
    let zeit = eingabe.ok_or_else(|| {
        fehlt("Für den gewählten Lehrplan fehlen Abschlussjahr und Spielbeginn in BF.")
    })?;
    if zeit.zusaetzliche_lehrjahre.is_some() {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Zu diesem Lehrplan gehören keine zusätzlichen Lehrjahre.".into(),
        ));
    }
    let jahr = zeit
        .abschluss_bf
        .ok_or_else(|| fehlt("Bitte das Abschlussjahr der Ausbildung in BF angeben."))?;
    if jahr == 0 || regel.ab_bf.is_some_and(|ab| jahr < ab) {
        return Err((
            "AUSBILDUNGSZEIT_UNBELEGT",
            "Für dieses Abschlussjahr ist der gewählte Lehrplan nicht belegt.".into(),
        ));
    }
    if regel.regulaere_lehre.is_some() {
        if zeit.vor_schliessung.is_some()
            || zeit.wandelschule.is_some()
            || zeit.schmerzschule.is_some()
        {
            return Err(("AUSBILDUNGSZEIT_UNGUELTIG",
                "Für diesen Lehrplan gibt es keinen Schließungsstichtag oder abweichenden Abschlussweg.".into()));
        }
    } else {
        let ende = regel
            .schliessung_bf
            .ok_or_else(|| fehlt("Der Stichtag der Schule fehlt."))?;
        pruefe_stichtag(regel, zeit, jahr, ende)?;
    }
    spielbeginn(zeit, jahr)
}

fn pruefe_stichtag(
    regel: &HistorischeAusbildung,
    zeit: &Ausbildungszeit,
    jahr: u16,
    ende: u16,
) -> Result<(), (&'static str, String)> {
    if regel.elementarschule.is_some() {
        // Das Ereignis beendet hier nur den Schwesterzweig. Eine frühere
        // Fassung des fortbestehenden Lehrplans ist nicht belegt.
        if jahr > ende && zeit.vor_schliessung == Some(true) {
            return Err((
                "AUSBILDUNGSZEIT_UNGUELTIG",
                format!(
                    "Ein Abschluss im Jahr {jahr} BF kann nicht vor dem Umsturz {ende} BF liegen."
                ),
            ));
        }
        if jahr == ende {
            match zeit.vor_schliessung {
                Some(false) => (),
                Some(true) => {
                    return Err((
                        "AUSBILDUNGSZEIT_UNBELEGT",
                        "Für die Zeit vor dem Umsturz ist diese Hauszauberliste nicht belegt."
                            .into(),
                    ))
                }
                None => {
                    return Err((
                        "AUSBILDUNGSZEIT_FEHLT",
                        "Bitte den Abschluss zeitlich zur Auflösung des anderen Zweigs einordnen."
                            .into(),
                    ))
                }
            }
        }
    } else if let Some(s) = &regel.schmerzschule {
        schmerzschule::pruefe_weg(s, regel, zeit, jahr)?;
    } else if regel.gemeinsame_lehre.is_some() && jahr < ende && zeit.vor_schliessung == Some(false)
    {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            format!("Ein Abschluss im Jahr {jahr} BF kann nicht nach dem Ende der gemeinsamen Lehre {ende} BF liegen."),
        ));
    } else if jahr > ende || (jahr == ende && zeit.vor_schliessung == Some(false)) {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            format!(
                "Ein regulärer Abschluss nach der Schließung ist ausgeschlossen ({}).",
                regel.ereignis
            ),
        ));
    } else if jahr == ende && zeit.vor_schliessung.is_none() {
        return Err((
            "AUSBILDUNGSZEIT_FEHLT",
            format!(
                "Für den Abschluss im Schließungsjahr fehlt die zeitliche Einordnung ({}).",
                regel.ereignis
            ),
        ));
    }
    Ok(())
}

fn spielbeginn(zeit: &Ausbildungszeit, jahr: u16) -> Result<Lehrzeit, (&'static str, String)> {
    let spiel = zeit.spielbeginn_bf.ok_or_else(|| {
        (
            "AUSBILDUNGSZEIT_FEHLT",
            "Bitte das Jahr des Spielbeginns in BF angeben.".to_owned(),
        )
    })?;
    if spiel < jahr {
        return Err((
            "AUSBILDUNGSZEIT_UNGUELTIG",
            "Der Spielbeginn liegt vor dem Abschluss der Ausbildung.".into(),
        ));
    }
    Ok(Lehrzeit::Historisch {
        abschluss: jahr,
        spiel,
    })
}

pub fn profil<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Option<(&'a Professionseintrag, &'a HistorischeAusbildung)> {
    gewaehlter_professionspfad(held, paket)
        .into_iter()
        .rev()
        .find_map(|(art, id)| {
            let eintrag = match art {
                Katalogart::Profession => paket.kataloge.profession.get(&id),
                Katalogart::Professionsvariante => paket.kataloge.professionsvariante.get(&id),
                _ => None,
            }?;
            Some((eintrag, eintrag.historische_ausbildung.as_ref()?))
        })
}

/// Kleidung und Lehrangebot verwenden dieselbe geprüfte Abschlusszeit.
pub(super) fn reisekleidung<'a>(
    held: &Heldenentwurf,
    paket: &'a Regelpaket,
) -> Option<(&'a RegeldatenKatalogreferenz, &'a RegeldatenKatalogreferenz)> {
    let (schule, regel) = profil(held, paket)?;
    if let Some(lehre) = &regel.regulaere_lehre {
        if let Some(k) = &lehre.schulkleidung {
            return Some((&k.reisekleidung, &k.reisegewand));
        }
        if let Some(o) = &lehre.aufnahme {
            return o.reisekleidung.as_ref().zip(o.reisegewand.as_ref());
        }
    }
    if let Some(o) = regel.wandelschule.as_ref().and_then(|w| w.ordnung.as_ref()) {
        return Some((&o.reisekleidung, &o.kulturkleidung));
    }
    if let Some(o) = regel
        .schmerzschule
        .as_ref()
        .and_then(|s| s.ordnung.as_ref())
    {
        return Some((&o.reisekleidung, &o.kulturkleidung));
    }
    let ordnung = regel.schulordnung.as_ref()?;
    let wechsel = regel.lehrangebot.as_ref()?.gilde_ab_bf?;
    let Lehrzeit::Historisch { abschluss, .. } =
        zeitraum(held.ausbildungszeit.as_ref(), &schule.id, regel).ok()?
    else {
        return None;
    };
    Some((
        &ordnung.reisekleidung,
        if abschluss < wechsel {
            &ordnung.vor_wechsel
        } else {
            &ordnung.ab_wechsel
        },
    ))
}

/// Ein weiterer Spruch der Schulrepräsentation kostet eine Aktivierung.
pub struct Lehrzauber {
    pub id: KatalogId,
    pub zustand: Zauberzustand,
    pub freigabe: bool,
    pub selbststudium: bool,
    pub abgeraten: bool,
}

/// Der Zuschlag hängt an der Ausbildung und an der Formel, unabhängig
/// davon, ob die Aktivierung im Assistenten oder direkt eingetragen wurde.
pub fn im_selbststudium(held: &Heldenentwurf, paket: &Regelpaket, id: &KatalogId) -> bool {
    let ausbildung = profil(held, paket).map(|(_, r)| r);
    paket
        .kataloge
        .zauber
        .get(id)
        .is_some_and(|spruch| selbststudium(ausbildung, spruch))
}

pub(super) fn selbststudium(regel: Option<&HistorischeAusbildung>, spruch: &Zaubereintrag) -> bool {
    let Some(r) = regel else {
        return false;
    };
    r.elementarschule.as_ref().is_some_and(|s| {
        spruch
            .merkmale
            .iter()
            .any(|m| s.selbststudium.contains(&m.merkmal))
    }) || r
        .regulaere_lehre
        .as_ref()
        .and_then(|s| s.selbststudium.as_ref())
        .is_some_and(|liste| wandelschule::enthaelt(liste, &spruch.id))
}

fn fremdunterricht<'a>(
    regel: &'a HistorischeAusbildung,
    id: &KatalogId,
) -> Option<&'a Fremdunterricht> {
    regel
        .regulaere_lehre
        .as_ref()?
        .fremdunterricht
        .as_ref()?
        .iter()
        .find(|g| wandelschule::enthaelt(&g.zauber, id))
}

/// Das erreichbare Ziel hängt von der tatsächlich beherrschten Repräsentation ab.
pub fn lehrzauber_maximum(held: &Heldenentwurf, paket: &Regelpaket, id: &KatalogId) -> Option<i32> {
    let (_, regel) = profil(held, paket)?;
    let z = held.zauber.as_ref()?.get(id)?;
    if !z.aktiviert
        || (regel.elementarschule.is_none()
            && regel.konzil.is_none()
            && regel.regulaere_lehre.is_none())
    {
        return None;
    }
    let rep = heldenreferenz_id(&z.repraesentation)?;
    if lehrform(held, regel, regel.lehrangebot.as_ref()?, id, paket)? != rep {
        return None;
    }
    if konzil::Spruchmerkmale::neu(held, paket).gesperrt(paket.kataloge.zauber.get(id)?, rep) {
        return Some(z.startwert_aus_paketen.unwrap_or_default());
    }
    let maximum = if z.eigene_repraesentation {
        eigenes_maximum(paket, held.eigenschaften.as_ref(), id, z)?
    } else {
        magische_ausbildung::fremdmaximum(paket, held.eigenschaften.as_ref(), id)?
    };
    Some(maximum.min(talentkosten::TALENTKOSTEN.len() as i32))
}

pub(super) fn eigenes_maximum(
    paket: &Regelpaket,
    werte: Option<&BTreeMap<Eigenschaft, Wertzustand>>,
    id: &KatalogId,
    z: &Zauberzustand,
) -> Option<i32> {
    let hoechste =
        if paket.manifest.schema_version.wert() >= 70
            && paket.kataloge.zauber.get(id)?.eigenschaftsprobe?.contains(
                &heldenprogramm_rule_data::Zauberprobeneigenschaft::GesteigerteEigenschaft,
            )
        {
            // Attributo hat einen gemeinsamen ZfW. Jede der acht Eigenschaften
            // kann in der dritten Position der Probe stehen (LC2 S. 30).
            let alle = werte?;
            if alle.len() != 8 {
                return None;
            }
            alle.values()
                .map(|w| w.endwert.wert().floor() as i32)
                .max()?
        } else {
            magische_ausbildung::probengrenzen(paket, werte, id)?.1
        };
    Some(hoechste.saturating_add(if z.begabung_zauber { 5 } else { 3 }))
}

#[derive(PartialEq)]
enum Zugang {
    Frei,
    Freigabe,
    Ausgeschlossen,
    Gilde,
    Unbelegt,
}

pub(super) fn fruehere_lehrform<'a>(
    held: &Heldenentwurf,
    regel: &'a HistorischeAusbildung,
    id: &KatalogId,
) -> Option<&'a RegeldatenKatalogreferenz> {
    let jahr = held.ausbildungszeit.as_ref()?.abschluss_bf?;
    let alt = regel
        .regulaere_lehre
        .as_ref()?
        .frueherer_unterricht
        .as_ref()?;
    ((alt.ab_bf..=alt.bis_bf).contains(&jahr) && wandelschule::enthaelt(&alt.zauber, id))
        .then_some(&alt.repraesentation)
}

fn lehrform<'a>(
    held: &Heldenentwurf,
    regel: &'a HistorischeAusbildung,
    lehre: &'a Lehrangebot,
    id: &KatalogId,
    paket: &Regelpaket,
) -> Option<&'a KatalogId> {
    let form = if let Some(alt) = fruehere_lehrform(held, regel, id) {
        alt
    } else if let Some(g) = fremdunterricht(regel, id) {
        &g.repraesentation
    } else if let Some(k) = regel
        .konzil
        .as_ref()
        .filter(|k| wandelschule::enthaelt(&k.druidische_zauber, id))
    {
        &k.druidisch
    } else if let Some(s) = &regel.schmerzschule {
        schmerzschule::erlaubte_form(s, lehre, paket.kataloge.zauber.get(id)?)
    } else if let Some(w) = regel
        .wandelschule
        .as_ref()
        .filter(|w| wandelschule::enthaelt(&w.leiterzauber, id))
    {
        &w.leiterrepraesentation
    } else {
        &lehre.repraesentation
    };
    regeldatenreferenz_id(form)
}

fn zugang(
    held: &Heldenentwurf,
    paket: &Regelpaket,
    regel: &HistorischeAusbildung,
    zeit: Lehrzeit,
    id: &KatalogId,
    rep: &KatalogId,
) -> Zugang {
    let Some(lehre) = &regel.lehrangebot else {
        return Zugang::Unbelegt;
    };
    if lehre
        .ausgeschlossen
        .iter()
        .any(|r| regeldatenreferenz_id(r) == Some(rep))
    {
        return Zugang::Ausgeschlossen;
    }
    if matches!(zeit,Lehrzeit::Historisch{abschluss,..} if lehre.gilde_ab_bf.is_some_and(|ab| abschluss < ab))
        && lehre
            .gildenzauber
            .iter()
            .any(|s| regeldatenreferenz_id(s) == Some(id))
    {
        return Zugang::Gilde;
    }
    let Some(spruch) = paket.kataloge.zauber.get(id) else {
        return Zugang::Unbelegt;
    };
    let formel = RegeldatenKatalogreferenz::Aufgeloest {
        katalogart: Katalogart::Repraesentation,
        id: rep.clone(),
    };
    if !spruch.repraesentationen.contains(&formel) {
        return Zugang::Unbelegt;
    }
    if regel.konzil.is_some()
        && konzil::Spruchmerkmale::neu(held, paket).gesperrt(spruch, rep)
        && !magische_ausbildung::repraesentationen(held, paket).contains(rep.as_str())
    {
        return Zugang::Ausgeschlossen;
    }
    if wandelschule::reserviert(paket, id) {
        return Zugang::Ausgeschlossen;
    }
    if let Some(s) = &regel.regulaere_lehre {
        use wandelschule::enthaelt;
        if let Some(alt) = fruehere_lehrform(held, regel, id) {
            return if alt == &formel {
                Zugang::Frei
            } else {
                Zugang::Ausgeschlossen
            };
        }
        if let Some(g) = fremdunterricht(regel, id) {
            return if g.repraesentation != formel {
                Zugang::Ausgeschlossen
            } else if g.bedingung.is_some() {
                Zugang::Freigabe
            } else {
                Zugang::Frei
            };
        }
        if formel != lehre.repraesentation || enthaelt(&s.ausgeschlossen, id) {
            return Zugang::Ausgeschlossen;
        }
        if let Some(neu) = s
            .lehrplanerweiterung
            .as_ref()
            .filter(|l| enthaelt(&l.zauber, id))
        {
            // Ein späterer Spielbeginn allein erweitert die Ausbildung nicht.
            return if held
                .ausbildungszeit
                .as_ref()
                .and_then(|t| t.abschluss_bf)
                .is_some_and(|jahr| jahr >= neu.ab_bf)
            {
                Zugang::Frei
            } else {
                Zugang::Ausgeschlossen
            };
        }
        if s.lehrfreigabe
            .as_ref()
            .is_some_and(|f| enthaelt(&f.seltene_zauber, id))
            || s.gastunterricht
                .as_ref()
                .is_some_and(|g| enthaelt(&g.zauber, id))
            || enthaelt(&s.bester_ruf, id)
            || s.aufnahme
                .as_ref()
                .is_some_and(|o| enthaelt(&o.bedingte_zauber, id))
        {
            return Zugang::Freigabe;
        }
        if s.selbststudium
            .as_ref()
            .is_some_and(|liste| enthaelt(liste, id))
            || enthaelt(&s.weitere_zauber, id)
            || s.bordunterricht
                .as_ref()
                .is_some_and(|b| enthaelt(&b.bordzauber, id))
        {
            return Zugang::Frei;
        }
        // Eine bibliografisch verfügbare Formel ist kein Schulunterricht.
        // Auch eine Einzelbestätigung darf eine feste Liste nicht erweitern.
        if let Some(liste) = &s.lehrliste {
            return if enthaelt(liste, id) && s.lehrlistenbedingung.is_some() {
                Zugang::Freigabe
            } else if enthaelt(liste, id) {
                Zugang::Frei
            } else {
                Zugang::Ausgeschlossen
            };
        }
    }
    if let Some(k) = &regel.konzil {
        use wandelschule::enthaelt;
        if Some(rep) != lehrform(held, regel, lehre, id, paket)
            || enthaelt(&k.ausgeschlossen, id)
            || spruch
                .merkmale
                .iter()
                .any(|m| k.verbotene_merkmale.contains(&m.merkmal))
        {
            return Zugang::Ausgeschlossen;
        }
        if enthaelt(&k.weitere_zauber, id) || enthaelt(&k.druidische_zauber, id) {
            return Zugang::Frei;
        }
    }
    if let Some(s) = &regel.elementarschule {
        if formel != lehre.repraesentation {
            return Zugang::Ausgeschlossen;
        }
        if wandelschule::enthaelt(&s.weitere_zauber, id) {
            return Zugang::Frei;
        }
    }
    if let Some(g) = &regel.gemeinsame_lehre {
        // Das Abschlussjahr entscheidet über die Lehre. Ein späterer
        // Spielbeginn ändert weder Angebot noch Aktivierungspreis.
        if formel != lehre.repraesentation || wandelschule::enthaelt(&g.spaetere_zauber, id) {
            return Zugang::Ausgeschlossen;
        }
        if wandelschule::enthaelt(&g.weitere_zauber, id) {
            return Zugang::Frei;
        }
    }
    if let Some(s) = &regel.schmerzschule {
        if wandelschule::enthaelt(&s.gildenpflicht, id) {
            return Zugang::Gilde;
        }
        if formel != *schmerzschule::erlaubte_form(s, lehre, spruch)
            || schmerzschule::elementare_herbeirufung(spruch, &formel)
        {
            return Zugang::Ausgeschlossen;
        }
        if wandelschule::enthaelt(&s.weitere_zauber, id)
            || spruch.repraesentationen.contains(&s.kanon)
        {
            return Zugang::Frei;
        }
    }
    if let Some(w) = &regel.wandelschule {
        use wandelschule::enthaelt;
        let wahl = held
            .ausbildungszeit
            .as_ref()
            .and_then(|z| z.wandelschule.as_ref());
        if Some(rep) != lehrform(held, regel, lehre, id, paket)
            || regeldatenreferenz_id(&w.grundzauber) == Some(id)
            || enthaelt(&w.ausgeschlossen, id)
        {
            return Zugang::Ausgeschlossen;
        }
        if enthaelt(&w.leiterzauber, id) {
            return if wahl.is_some_and(|x| x.unterricht_beim_leiter)
                && matches!(zeit,Lehrzeit::Historisch{abschluss,..} if wandelschule::unterricht_moeglich(w, abschluss))
            {
                Zugang::Frei
            } else {
                Zugang::Ausgeschlossen
            };
        }
        // Die persönlich vermittelte Ausnahme geht dem allgemeinen Merkmalsverbot vor.
        if enthaelt(&w.besondere_lehre, id) {
            let erreicht = |art, min: u8| {
                held.eigenschaften
                    .as_ref()
                    .and_then(|e| e.get(&art))
                    .is_some_and(|e| e.endwert.wert() >= f64::from(min))
            };
            return if wahl.is_some_and(|x| x.besatzung == Some(Besatzungshaltung::Reichsfeindlich))
                && erreicht(Eigenschaft::Mut, w.mu_minimum)
                && erreicht(Eigenschaft::Intuition, w.in_minimum)
            {
                Zugang::Frei
            } else {
                Zugang::Ausgeschlossen
            };
        }
        if !enthaelt(&w.ausnahmen, id)
            && spruch
                .merkmale
                .iter()
                .any(|m| w.verbotene_merkmale.contains(&m.merkmal))
        {
            return Zugang::Ausgeschlossen;
        }
    }
    let freigabe = regel
        .regulaere_lehre
        .as_ref()
        .and_then(|s| s.lehrfreigabe.as_ref());
    let mut zugang = Zugang::Unbelegt;
    for v in &spruch.verbreitung {
        if v.repraesentation != formel || v.grad == 0 {
            continue;
        }
        if regel
            .regulaere_lehre
            .as_ref()
            .is_some_and(|s| s.fremdunterricht.is_some())
            && regeldatenreferenz_id(&v.tradition) != Some(rep)
        {
            continue;
        }
        if let Some(f) = freigabe {
            // Maßgeblich ist die Verbreitung in der Lehrtradition der Schule.
            if v.grad < f.ab_verbreitung || regeldatenreferenz_id(&v.tradition) != Some(rep) {
                continue;
            }
        }
        if v.grad >= lehre.ab_verbreitung
            && v.repraesentation == lehre.repraesentation
            && regeldatenreferenz_id(&v.tradition) == Some(rep)
            && v.einschraenkungen.is_empty()
        {
            return Zugang::Frei;
        }
        zugang = if regel.wandelschule.is_some()
            || regel.schmerzschule.is_some()
            || regel.konzil.is_some()
        {
            Zugang::Ausgeschlossen
        } else {
            Zugang::Freigabe
        };
    }
    zugang
}

/// Vorschau für einen bereits ausgewerteten Entwurf. Die Kosten folgen
/// derselben Lernspalte und Rundung wie die anschließende AP-Buchung.
pub fn lehrzauber_vorschau(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<Lehrzauber> {
    let zeit = held.ausbildungszeit.as_ref();
    let Some((eintrag, regel)) = profil(held, paket) else {
        return vec![];
    };
    let (Some(lehre), Some(magie), Ok(dauer)) = (
        &regel.lehrangebot,
        &eintrag.magiepaket,
        zeitraum(zeit, &eintrag.id, regel),
    ) else {
        return vec![];
    };
    let eigene = magische_ausbildung::repraesentationen(held, paket);
    let spalten = merkmalbindungen::Lernspalten::neu(held, paket);
    let gedaechtnis = gedaechtnis::aktiv(held, paket);
    paket
        .kataloge
        .zauber
        .iter()
        .filter_map(|(id, spruch)| {
            if held
                .zauber
                .as_ref()
                .and_then(|z| z.get(id))
                .is_some_and(|z| {
                    z.startwert_aus_paketen.unwrap_or_default() > 0
                        || !zeit.is_some_and(|t| t.zusatzzauber.contains(id))
                })
            {
                return None;
            }
            let rep = lehrform(held, regel, lehre, id, paket)?;
            let freigabe = match zugang(held, paket, regel, dauer, id, rep) {
                Zugang::Frei => false,
                Zugang::Freigabe => true,
                _ => return None,
            };
            let mut zustand = professionszauber::startzauber(paket, magie, id, 0, false)?;
            zustand.repraesentation =
                heldenreferenz_aus_index(paket, Katalogart::Repraesentation, rep)?;
            zustand.eigene_repraesentation = eigene.contains(rep.as_str());
            zustand.startwert_aus_paketen = None;
            zustand.effektive_steigerungsspalte =
                verwandtschaft::aktivierungsspalte(held, paket, &spalten, &zustand, spruch)?;
            let ap_kosten = gedaechtnis::kosten(
                aktivierungskosten(zustand.effektive_steigerungsspalte),
                gedaechtnis::zauberrabatt(gedaechtnis, &zustand),
            );
            zustand.steigerungen.push(Steigerung {
                von: None,
                auf: 0,
                ap_kosten,
                grund: Steigerungsgrund::Aktivierung,
                quelle: eintrag.quelle.clone(),
            });
            Some(Lehrzauber {
                id: id.clone(),
                zustand,
                freigabe,
                abgeraten: regel.konzil.as_ref().is_some_and(|k| {
                    spruch
                        .merkmale
                        .iter()
                        .any(|m| k.abgeratene_merkmale.contains(&m.merkmal))
                }),
                selbststudium: selbststudium(Some(regel), spruch),
            })
        })
        .collect()
}

impl Auswertung {
    pub(super) fn pruefe_ausbildungszeit(&mut self, paket: &Regelpaket) {
        if paket.manifest.schema_version.wert() < 37 && self.held.ausbildungszeit.is_none() {
            return;
        }
        let Some((eintrag, regel)) = profil(&self.held, paket) else {
            if self.held.ausbildungszeit.is_some() {
                self.fehler(
                    PROFESSION_REGEL,
                    "AUSBILDUNGSZEIT_PROFIL",
                    PFAD,
                    "Die Zeitangaben gehören zu keinem gewählten Lehrplan.",
                );
            }
            return;
        };
        let quelle = &eintrag.quelle;
        if let Some((code, text)) =
            schmerzschule::eignung(self.held.ausbildungszeit.as_ref(), regel)
        {
            self.blocker_mit_quelle(
                PROFESSION_REGEL,
                code,
                "/auswahlen/profession/schmerzschule",
                text,
                quelle.clone(),
            );
        }
        if let Some(n) = regel
            .regulaere_lehre
            .as_ref()
            .and_then(|s| s.namenslehre.as_ref())
        {
            if let Err(meldung) = namenslehre::pruefe(
                &self.held,
                n,
                self.held
                    .ausbildungszeit
                    .as_ref()
                    .filter(|t| t.profil == eintrag.id)
                    .and_then(|t| t.aufnahme.as_ref()?.namenswahl.as_deref()),
            ) {
                self.blocker_mit_quelle(
                    PROFESSION_REGEL,
                    "NAMENSWAHL_UNGUELTIG",
                    "/auswahlen/profession/aufnahme/namenswahl",
                    &meldung,
                    n.quelle.clone(),
                );
            }
        }
        let zeit = self
            .held
            .ausbildungszeit
            .as_ref()
            .filter(|t| t.profil == eintrag.id);
        let aufnahme = zeit.and_then(|t| t.aufnahme.as_ref());
        let verpflichtung_fehlt = regel.verpflichtungswahl().is_some()
            && aufnahme.and_then(|a| a.verpflichtung.as_ref()).is_none();
        let antwort = aufnahme.and_then(|a| a.bekenntnis);
        let zusatz = zeit.map_or(&[][..], |t| t.zusatzzauber.as_slice());
        if let Some(form) = regel.aktive_tiergestalt(&self.held, zusatz) {
            let tier = aufnahme
                .and_then(|a| a.tierart.as_deref())
                .unwrap_or_default()
                .trim();
            let pfad = "/auswahlen/profession/aufnahme/tierart";
            if !wandelschule::gueltige_tierart(tier) {
                self.blocker_mit_quelle(
                    PROFESSION_REGEL,
                    "TIERGESTALT_FEHLT",
                    pfad,
                    "Bitte eine Tierart für die beim Erlernen festgelegte Gestalt angeben.",
                    quelle.clone(),
                );
            } else if !form
                .tierarten
                .iter()
                .any(|a| a.to_lowercase() == tier.to_lowercase())
            {
                self.meldung(PROFESSION_REGEL, "TIERGESTALT_FREIGABE", Pruefschweregrad::FreigabeErforderlich, pfad,
                        &format!("Die Spielleitung muss für „{tier}“ eine zulässige Tierart von Ratten- bis Pferdegröße bestätigen."),quelle.clone());
            }
        } else if regel.tiergestalt().is_some() && aufnahme.is_some_and(|a| a.tierart.is_some()) {
            self.blocker_mit_quelle(
                PROFESSION_REGEL,
                "AUSBILDUNGSZEIT_UNGUELTIG",
                "/auswahlen/profession/aufnahme/tierart",
                "Die Tierart gehört zu einem nicht gewählten Zauber.",
                quelle.clone(),
            );
        }
        if verpflichtung_fehlt {
            self.blocker_mit_quelle(
                PROFESSION_REGEL,
                "VERPFLICHTUNGSWAHL_FEHLT",
                "/auswahlen/profession/aufnahme/verpflichtung",
                "Bitte wählen, wem die Figur nach dem Abschluss verpflichtet ist.",
                quelle.clone(),
            );
        }
        if let Some(o) = regel
            .regulaere_lehre
            .as_ref()
            .and_then(|s| s.aufnahme.as_ref())
        {
            let grund = match (antwort, o.aufnahmefrage.as_ref(), o.bekenntnis.as_ref()) {
                (Some(true), _, _) => None,
                (None, Some(frage), _) => Some((
                    "AUFNAHMEFRAGE_FEHLT",
                    format!("Bitte die Aufnahmefrage beantworten. {frage}"),
                )),
                (Some(false), Some(_), _) => Some((
                    "AUFNAHME_BEDINGUNG_NICHT_ERFUELLT",
                    "Die persönliche Aufnahmebedingung ist nicht erfüllt.".to_owned(),
                )),
                (None, _, Some(glaube)) => Some((
                    "AUFNAHME_BEKENNTNIS_FEHLT",
                    format!("Bitte die Aufnahmefrage zum Bekenntnis beantworten ({glaube})."),
                )),
                (Some(false), _, Some(glaube)) => Some((
                    "AUFNAHME_BEKENNTNIS_UNZULAESSIG",
                    format!("Diese Schule verlangt das Bekenntnis zum {glaube}."),
                )),
                _ => Some((
                    "AUSBILDUNGSZEIT_UNGUELTIG",
                    "Die Aufnahmefrage fehlt im Lehrplan.".into(),
                )),
            };
            if let Some((code, text)) = grund {
                self.blocker_mit_quelle(
                    PROFESSION_REGEL,
                    code,
                    "/auswahlen/profession/aufnahme/bekenntnis",
                    &text,
                    quelle.clone(),
                );
            }
        }
        if let Some((gruppe, bedingungen)) =
            regel.regulaere_lehre.as_ref().and_then(|s| s.sprachwahl())
        {
            if let Some(wahl) = self.finde_paketwahl(&eintrag.id, gruppe) {
                for id in wahl.gewaehlt.iter().filter_map(heldenreferenz_id) {
                    if let Some(text) = bedingungen.get(id) {
                        self.meldung(
                            PROFESSION_REGEL,
                            "FREMDSPRACHE_NACHWEIS",
                            Pruefschweregrad::FreigabeErforderlich,
                            &format!("/auswahlen/profession/fremdsprache/{}", id.as_str()),
                            text,
                            quelle.clone(),
                        );
                    }
                }
            }
        }
        let zeit = match zeitraum(self.held.ausbildungszeit.as_ref(), &eintrag.id, regel) {
            Ok(zeit) => {
                let (jahre, ursprung) = match zeit {
                    Lehrzeit::Historisch { abschluss, spiel } => {
                        if let Some(fall) = regel.schliessung_bf.filter(|_| {
                            regel
                                .schmerzschule
                                .as_ref()
                                .is_some_and(|s| s.ordnung.is_some())
                        }) {
                            // Für die Fertigstellung nach der Flucht gibt es kein festes
                            // Endjahr. Die Figur muss beim Fall bereits gelebt haben.
                            if abschluss > fall
                                && self.held.alter.as_ref().is_some_and(|a| {
                                    a.endalter.wert() < f64::from(abschluss - fall)
                                })
                            {
                                self.blocker_mit_quelle(PROFESSION_REGEL, "AUSBILDUNGSZEIT_UNGUELTIG",
                                    PFAD, "Bei der Flucht war die Figur noch nicht geboren. Prüfe Alter und Abschlussjahr.", quelle.clone());
                            }
                        }
                        (spiel - abschluss, "jahre-seit-abschluss")
                    }
                    Lehrzeit::Regulaer => (0, "regulaere-lehre"),
                    Lehrzeit::Zusatzjahre(n) => (n, "zusaetzliche-lehrjahre"),
                };
                if let Some(alter) = self.held.alter.as_mut().filter(|_| jahre > 0) {
                    let jahre = f64::from(jahre);
                    alter.modifikatoren.push(Wertbeitrag {
                        wert: Fachzahl::neu(jahre).expect("Jahresabstand"),
                        art: Wertbeitragsart::Profession,
                        ursprung_id: UrsprungId::neu(ursprung).unwrap(),
                        quelle: quelle.clone(),
                    });
                    alter.endalter =
                        Fachzahl::neu(alter.endalter.wert() + jahre).expect("Endalter");
                }
                Some(zeit)
            }
            Err((code, meldung)) => {
                self.blocker_mit_quelle(PROFESSION_REGEL, code, PFAD, &meldung, quelle.clone());
                None
            }
        };
        // Ausdrückliche Sperren des Kulturzugangs bleiben unabhängig bestehen.
        if let Some(kultur) = self
            .held
            .auswahlen
            .as_ref()
            .and_then(|a| a.kultur.as_ref())
            .and_then(heldenreferenz_id)
        {
            if !regel.uebliche_kulturen.is_empty()
                && !regel.uebliche_kulturen.iter().any(|r| match r {
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Kulturvariante,
                        id,
                    } => self.held.auswahlen.as_ref().is_some_and(|a| {
                        a.kulturvarianten
                            .iter()
                            .any(|v| heldenreferenz_id(v) == Some(id))
                            && paket
                                .kataloge
                                .kulturvariante
                                .get(id)
                                .is_some_and(|v| &v.basis_id == kultur)
                    }),
                    RegeldatenKatalogreferenz::Aufgeloest {
                        katalogart: Katalogart::Kultur,
                        id,
                    } => id == kultur,
                    _ => false,
                })
            {
                let bedingung = regel
                    .regulaere_lehre
                    .as_ref()
                    .and_then(|s| s.ausnahmepruefung.as_deref())
                    .unwrap_or("Die Spielleitung muss die Kombination genehmigen.");
                self.meldung(PROFESSION_REGEL,"AUSBILDUNG_KULTUR_UNUEBLICH",Pruefschweregrad::FreigabeErforderlich,
                    "/auswahlen/profession/kultur",&format!("Die gewählte Kultur „{}“ ist für die Ausbildung „{}“ unüblich. {bedingung}",kultur.as_str(),eintrag.anzeig_name),quelle.clone());
            }
        }
        if let (Some(_), Some(dauer)) = (&regel.lehrangebot, zeit) {
            self.pruefe_lehrangebot(paket, regel, dauer, quelle);
        }
    }

    fn pruefe_lehrangebot(
        &mut self,
        paket: &Regelpaket,
        regel: &HistorischeAusbildung,
        dauer: Lehrzeit,
        quelle: &Quellenreferenz,
    ) {
        let Some(lehre) = &regel.lehrangebot else {
            return;
        };
        let mut ergebnisse = Vec::new();
        let zeit = self.held.ausbildungszeit.as_ref();
        let (abschluss, spiel) = match dauer {
            Lehrzeit::Historisch { abschluss, spiel } => (abschluss, spiel),
            Lehrzeit::Regulaer | Lehrzeit::Zusatzjahre(_) => (0, 0),
        };
        let mut ids = std::collections::BTreeSet::new();
        if zeit.into_iter().flat_map(|t| &t.zusatzzauber).any(|id| {
            !ids.insert(id)
                || !self
                    .held
                    .zauber
                    .as_ref()
                    .and_then(|z| z.get(id))
                    .is_some_and(|z| {
                        z.aktiviert
                            && z.startwert_aus_paketen.unwrap_or_default() == 0
                            && heldenreferenz_id(&z.repraesentation)
                                == lehrform(&self.held, regel, lehre, id, paket)
                    })
        }) {
            ergebnisse.push((
                "LEHRANGEBOT_AUSWAHL",
                Pruefschweregrad::Fehler,
                PFAD.into(),
                "Zusatzzauber müssen einzeln aktiviert und vom Startpaket getrennt sein."
                    .to_owned(),
            ));
        }
        if let Some(b) = regel
            .regulaere_lehre
            .as_ref()
            .and_then(|s| s.bordunterricht.as_ref())
        {
            if ids
                .iter()
                .filter(|id| wandelschule::enthaelt(&b.bordzauber, id))
                .count()
                > 1
            {
                ergebnisse.push(("BORDUNTERRICHT_ZEIT",Pruefschweregrad::Hinweis,
                    "/auswahlen/profession/lehrangebot/bordzauber".into(),
                    "Für mehr als eine der zusätzlichen Formeln an Bord bleibt während der Ausbildung nur selten Zeit.".to_owned()));
            }
        }
        // Auch abweichend gespeicherte Aktivierungen zählen, unabhängig
        // von der Reihenfolge und der Liste im Assistenten.
        if let Some(gruppe) = regel
            .regulaere_lehre
            .as_ref()
            .and_then(|s| s.fremdzauber_einzelwahl.as_ref())
        {
            if self
                .held
                .zauber
                .iter()
                .flatten()
                .filter(|(id, z)| {
                    z.aktiviert
                        && z.startwert_aus_paketen.unwrap_or_default() == 0
                        && wandelschule::enthaelt(gruppe, id)
                })
                .nth(1)
                .is_some()
            {
                ergebnisse.push(("FREMDUNTERRICHT_EINZELWAHL",Pruefschweregrad::Fehler,
                    "/auswahlen/profession/lehrangebot".into(),
                    "Aus der gemeinsamen Auswahl des Fremdunterrichts ist höchstens eine zusätzliche Formel erlaubt.".to_owned()));
            }
        }
        let eigene = magische_ausbildung::repraesentationen(&self.held, paket);
        for (id, z) in self.held.zauber.iter().flatten() {
            if !z.aktiviert || z.startwert_aus_paketen.unwrap_or_default() > 0 {
                continue;
            }
            let rep = heldenreferenz_id(&z.repraesentation);
            let spruch = paket.kataloge.zauber.get(id);
            let name = spruch.map_or(id.as_str(), |s| s.anzeig_name.as_str());
            let pfad = format!("/auswahlen/profession/lehrangebot/{}", id.as_str());
            let problem = |code, text| (code, Pruefschweregrad::Fehler, text);
            let status = rep.map_or(Zugang::Unbelegt, |rep| {
                zugang(&self.held, paket, regel, dauer, id, rep)
            });
            let (code, grad, text) = if status == Zugang::Ausgeschlossen {
                problem(
                    "LEHRANGEBOT_AUSGESCHLOSSEN",
                    format!("Die Schule lehrt „{name}“ in dieser Repräsentation nicht."),
                )
            } else if status == Zugang::Gilde {
                problem("LEHRANGEBOT_GILDE",format!("Im Abschlussjahr {abschluss} BF gehört die Schule keiner für „{name}“ zugelassenen Gilde an."))
            } else if status == Zugang::Unbelegt
                || rep
                    .and_then(|id| heldenreferenz_aus_index(paket, Katalogart::Repraesentation, id))
                    .as_ref()
                    != Some(&z.repraesentation)
                || heldenreferenz_aus_index(paket, Katalogart::Zauber, id).as_ref()
                    != Some(&z.katalog)
                || !matches!(z.steigerungen.split_first(),Some((s,rest)) if s.grund==Steigerungsgrund::Aktivierung && s.auf==0 && rest.iter().all(|s|s.grund==Steigerungsgrund::Wertsteigerung))
                || z.hauszauber
                || spruch.and_then(|s| s.komplexitaet) != Some(z.komplexitaet)
                || z.eigene_repraesentation != eigene.contains(rep.map_or("", KatalogId::as_str))
            {
                problem("LEHRANGEBOT_UNBELEGT",format!("Für „{name}“ fehlen eine gültige Aktivierung oder passende Katalogdaten der Formel."))
            } else if status == Zugang::Freigabe && regel.regulaere_lehre.is_some() {
                let lehre = regel.regulaere_lehre.as_ref();
                let text = if let Some(bedingung) =
                    fremdunterricht(regel, id).and_then(|g| g.bedingung.as_ref())
                {
                    format!("Für „{name}“ muss die Spielleitung den Unterricht einzeln bestätigen. {bedingung}")
                } else if let Some(bedingung) = lehre
                    .filter(|s| {
                        s.lehrliste
                            .as_ref()
                            .is_some_and(|l| wandelschule::enthaelt(l, id))
                    })
                    .and_then(|s| s.lehrlistenbedingung.as_ref())
                {
                    format!("Für „{name}“ muss die Spielleitung die Unterrichtsbedingungen bestätigen. {bedingung}")
                } else if let Some(gast) = lehre
                    .and_then(|l| l.gastunterricht.as_ref())
                    .filter(|g| wandelschule::enthaelt(&g.zauber, id))
                {
                    format!("Für „{name}“ muss die Spielleitung den Gastunterricht einzeln bestätigen. {}", gast.bedingung)
                } else if let Some(f) = lehre.and_then(|l| l.lehrfreigabe.as_ref()) {
                    format!("Für „{name}“ ist eine Einzelentscheidung der Spielleitung erforderlich. {}", f.bedingung)
                } else if let Some(bedingung) = lehre
                    .and_then(|l| l.aufnahme.as_ref())
                    .filter(|o| wandelschule::enthaelt(&o.bedingte_zauber, id))
                    .and_then(|o| o.lehrbedingung.as_deref())
                {
                    format!("Für „{name}“ muss die Spielleitung die Unterrichtsbedingungen bestätigen. {bedingung}")
                } else if lehre.is_some_and(|l| wandelschule::enthaelt(&l.bester_ruf, id)) {
                    format!("Für „{name}“ muss die Spielleitung den ausgezeichneten Ruf der Figur bestätigen.")
                } else {
                    format!("Für „{name}“ muss die Spielleitung eine Lehrperson oder geeignete Literatur bestätigen.")
                };
                (
                    "LEHRANGEBOT_FREIGABE",
                    Pruefschweregrad::FreigabeErforderlich,
                    text,
                )
            } else if status == Zugang::Freigabe {
                ("LEHRANGEBOT_FREIGABE",Pruefschweregrad::FreigabeErforderlich,
                format!("Für „{name}“ ({}, {}, Abschluss {abschluss} BF, Spielbeginn {spiel} BF) muss die Spielleitung eine Lehrperson oder geeignete Literatur bestätigen.",zeit.map_or("?",|t|t.profil.as_str()),rep.map_or("?",KatalogId::as_str)))
            } else {
                continue;
            };
            ergebnisse.push((code, grad, pfad, text));
        }
        for (code, grad, pfad, text) in ergebnisse {
            self.meldung(PROFESSION_REGEL, code, grad, &pfad, &text, quelle.clone());
        }
    }
}
