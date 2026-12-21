//! Eine Ausbildungsverbilligung bleibt getrennt vom freiwilligen Kauf.
//! Die Auflösung der Voraussetzungen und Preise erfolgt im Fachkern.
use super::*;
use heldenprogramm_contracts::{
    WizardKaufwaehrung, WizardMagischeSonderfertigkeitDto, WizardMerkmalskenntnisDto,
};
use heldenprogramm_domain::{
    Pruefpfad, RegelId, Sonderfertigkeitsherkunft as Herkunft, Sonderfertigkeitslernbeleg,
    Sonderfertigkeitszustand as Sf, Zahlungswaehrung,
};
use heldenprogramm_rule_data::MagischeAusbildung;
use heldenprogramm_rule_engine::{
    werte_heldenentwurf_aus, Folgeentscheidungsart, Verwerfungsgrund,
};

const KENNTNIS: &str = "wizard:merkmalskenntnis:";
const SONDERFERTIGKEIT: &str = "wizard:magische-sf:";

#[cfg(test)]
#[path = "magische_kaeufe_tests.rs"]
mod tests;

fn kaufquelle(sf: &Sf) -> Option<&str> {
    if sf.herkunft != Herkunft::Gekauft
        || !sf.erworben
        || sf.zahlungswaehrung == Zahlungswaehrung::Enthalten
    {
        return None;
    }
    let instanz = sf.instanz_id.as_str();
    let id = referenz_id(&sf.katalog)?;
    if let Some(quelle) = instanz.strip_prefix(KENNTNIS) {
        return (quelle.starts_with("paket-rabatt:") && quelle.rsplit(':').next() == Some(id))
            .then_some(quelle);
    }
    instanz
        .strip_prefix(SONDERFERTIGKEIT)?
        .strip_prefix(id)?
        .strip_prefix(':')
        .filter(|q| q.starts_with("paket-rabatt:") || q.starts_with("paket-sf:"))
}

fn rabatt(sf: &Sf) -> bool {
    let aus_ersatzwahl = sf.herkunft == Herkunft::Kultur
        && sf
            .rabattquellen
            .iter()
            .any(|r| r.as_str().starts_with("ersatzverbilligung:"));
    !sf.erworben
        && (sf.herkunft == Herkunft::Profession || aus_ersatzwahl)
        && sf
            .rabattquellen
            .iter()
            .any(|r| r.as_str().starts_with("paketverbilligung:"))
}

struct Angebot<'a> {
    rabatt: &'a Sf,
    kauf: Option<&'a Sf>,
    // Kampf-SF nutzen den gleichen Kaufweg, aber keinen magischen Lernbeleg.
    hinweis: Option<&'a str>,
    ausbildung: Option<&'a MagischeAusbildung>,
}

impl Angebot<'_> {
    fn lernmonate(&self) -> Option<u16> {
        self.ausbildung.and_then(|m| m.art.lernmonate())
    }

    fn zahlung(&self) -> Option<WizardKaufwaehrung> {
        self.kauf.map(|s| match s.zahlungswaehrung {
            Zahlungswaehrung::Ap => WizardKaufwaehrung::Ap,
            _ => WizardKaufwaehrung::Gp,
        })
    }

    fn gesperrt(&self) -> bool {
        !self.rabatt.voraussetzungen_erfuellt && !self.darf_ruhen()
    }

    fn darf_ruhen(&self) -> bool {
        self.hinweis.is_some() && self.lernmonate().unwrap_or_default() == 0
    }
}

fn angebote<'a>(
    held: &'a Heldenentwurf,
    paket: &'a Regelpaket,
) -> BTreeMap<&'a KatalogId, Angebot<'a>> {
    let mut ergebnis = BTreeMap::new();
    if paket.manifest.schema_version.wert() < 34 {
        return ergebnis;
    }
    for sf in held.sonderfertigkeiten.iter().filter(|s| rabatt(s)) {
        let Katalogreferenz::Aufgeloest {
            katalogart: Katalogart::Sonderfertigkeit,
            id,
            ..
        } = &sf.katalog
        else {
            continue;
        };
        let Some(def) = paket.kataloge.sonderfertigkeit.get(id) else {
            continue;
        };
        let Some(schema) = paket
            .referenzindex
            .sonderfertigkeit
            .get(id)
            .and_then(|i| i.ursprungs_schema_version)
        else {
            continue;
        };
        let version = schema.wert().min(paket.manifest.schema_version.wert());
        let ausbildung = def.magische_ausbildung.as_ref().filter(|_| version >= 35);
        let hinweis = ausbildung.map(|a| a.hinweis.as_str()).or_else(|| {
            let ersatz =
                paket.manifest.schema_version.wert() >= 75 && sf.herkunft == Herkunft::Kultur;
            if (version < 75 && !ersatz)
                || def.kategorie != heldenprogramm_rule_data::Sonderfertigkeitskategorie::Kampf
                || !def.varianten.is_empty()
                || def.freie_auspraegung.is_some()
            {
                return None;
            }
            def.wirkungen.iter().find_map(|w| match w {
                heldenprogramm_rule_data::Sonderfertigkeitswirkung::Kurzregel { regel } => {
                    Some(regel.text.as_str())
                }
                _ => None,
            })
        });
        if hinweis.is_none() && (version < 34 || def.merkmalskenntnis.is_none()) {
            continue;
        }
        let kauf = held
            .sonderfertigkeiten
            .iter()
            .find(|s| s.erworben && referenz_id(&s.katalog) == Some(id.as_str()));
        if kauf.is_some_and(|s| kaufquelle(s) != Some(sf.instanz_id.as_str())) {
            continue;
        }
        ergebnis.entry(id).or_insert(Angebot {
            rabatt: sf,
            kauf,
            ausbildung,
            hinweis,
        });
    }
    ergebnis
}

pub(super) fn formular(
    held: &Heldenentwurf,
    paket: &Regelpaket,
) -> (
    Vec<WizardMerkmalskenntnisDto>,
    Vec<WizardMagischeSonderfertigkeitDto>,
) {
    let mut kenntnisse = vec![];
    let mut weitere = vec![];
    for (id, a) in angebote(held, paket) {
        let option = option(paket, Katalogart::Sonderfertigkeit, id.as_str());
        let gewaehlt = a.zahlung();
        let aktuell = a.kauf.unwrap_or(a.rabatt);
        if let Some(text) = a.hinweis {
            let mut hinweis = text.to_owned();
            // Der Lernbeleg umfasst auch nicht maschinell prüfbare Ausschlüsse.
            // Vor einer Anerkennung muss die Spielleitung die Kurzregel sehen können.
            if a.lernmonate().is_some_and(|n| n > 0) {
                for wirkung in &paket.kataloge.sonderfertigkeit[id].wirkungen {
                    if let heldenprogramm_rule_data::Sonderfertigkeitswirkung::Kurzregel { regel } =
                        wirkung
                    {
                        hinweis.push(' ');
                        hinweis.push_str(&regel.text);
                    }
                }
            }
            weitere.push(WizardMagischeSonderfertigkeitDto {
                option,
                gewaehlt,
                gp: a.rabatt.effektive_gp_kosten,
                ap: Some(a.rabatt.effektive_ap_kosten),
                hinweis,
                voraussetzungen_erfuellt: aktuell.voraussetzungen_erfuellt,
                lernmonate: a.lernmonate(),
                lernbeleg: a.kauf.and_then(|s| s.lernbeleg.clone()),
                sperrgrund: a
                    .gesperrt()
                    .then(|| "Für den Erwerb fehlen noch Voraussetzungen.".into()),
            });
        } else if a.kauf.is_some() || !a.gesperrt() {
            let gp = aktuell
                .effektive_gp_kosten
                .filter(|&gp| gp > 0 && aktuell.voraussetzungen_erfuellt);
            kenntnisse.push(WizardMerkmalskenntnisDto {
                option,
                gewaehlt,
                gp,
                ap: gp.map(|_| aktuell.effektive_ap_kosten),
            });
        }
    }
    kenntnisse.sort_by(|a, b| a.option.anzeig_name.cmp(&b.option.anzeig_name));
    weitere.sort_by(|a, b| a.option.anzeig_name.cmp(&b.option.anzeig_name));
    (kenntnisse, weitere)
}

fn nicht_verfuegbar() -> WizardAenderungsfehler {
    eingabefehler(
        "Diese verbilligte Sonderfertigkeit ist nicht verfügbar.",
        "/sonderfertigkeiten",
    )
}

pub(super) fn setzen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    wahlen: BTreeMap<KatalogId, Option<WizardKaufwaehrung>>,
    belege: BTreeMap<KatalogId, Sonderfertigkeitslernbeleg>,
) -> Result<(), WizardAenderungsfehler> {
    if wahlen.is_empty() && belege.is_empty() {
        return Ok(());
    }
    // Nur ausdrücklich geänderte Quellen bearbeiten. Ein Zahlartwechsel bleibt
    // an der bisherigen Stelle der Erwerbsfolge und bewahrt den Lernbeleg.
    let mut erwerben = BTreeMap::new();
    let mut pruefen = BTreeSet::new();
    for (id, wahl) in wahlen {
        let eigener = held.sonderfertigkeiten.iter().position(|sf| {
            kaufquelle(sf).is_some() && referenz_id(&sf.katalog) == Some(id.as_str())
        });
        let Some(wahl) = wahl else {
            held.sonderfertigkeiten
                .remove(eigener.ok_or_else(nicht_verfuegbar)?);
            continue;
        };
        let zahlung = match wahl {
            WizardKaufwaehrung::Gp => Zahlungswaehrung::Gp,
            WizardKaufwaehrung::Ap => {
                stelle_ap_konto_bereit(held);
                Zahlungswaehrung::Ap
            }
        };
        if let Some(i) = eigener {
            if held.sonderfertigkeiten[i].zahlungswaehrung != zahlung {
                held.sonderfertigkeiten[i].zahlungswaehrung = zahlung;
                pruefen.insert(id);
            }
        } else {
            erwerben.insert(id, zahlung);
        }
    }
    if erwerben.is_empty() && pruefen.is_empty() && belege.is_empty() {
        return Ok(());
    }

    let aktuell = werte_heldenentwurf_aus(held, paket).map_err(enginefehler)?;
    let angebote = angebote(&aktuell, paket);
    for (id, zahlungswaehrung) in erwerben {
        let a = angebote
            .get(&id)
            .filter(|a| a.kauf.is_none() && !a.gesperrt())
            .ok_or_else(nicht_verfuegbar)?;
        let mut kauf = a.rabatt.clone();
        let quelle = kauf.instanz_id.as_str();
        // Bei einer übertragenen Verbilligung ist die Quelle nach der
        // ursprünglichen SF benannt. Die Kauf-ID muss auch das Ziel enthalten.
        kauf.instanz_id = InstanzId::neu(
            if a.hinweis.is_some() || kauf.herkunft == Herkunft::Kultur {
                format!("{SONDERFERTIGKEIT}{}:{quelle}", id.as_str())
            } else {
                format!("{KENNTNIS}{quelle}")
            },
        )
        .expect("Kauf-ID");
        kauf.herkunft = Herkunft::Gekauft;
        kauf.erworben = true;
        kauf.zahlungswaehrung = zahlungswaehrung;
        kauf.lernbeleg = None;
        held.sonderfertigkeiten.push(kauf);
        pruefen.insert(id);
    }
    for (id, beleg) in belege {
        if angebote.get(&id).and_then(Angebot::lernmonate).is_none() {
            return Err(nicht_verfuegbar());
        }
        let kauf = held
            .sonderfertigkeiten
            .iter_mut()
            .find(|s| kaufquelle(s).is_some() && referenz_id(&s.katalog) == Some(id.as_str()))
            .ok_or_else(nicht_verfuegbar)?;
        kauf.lernbeleg = Some(beleg);
        pruefen.insert(id);
    }

    // Mehrere einzeln mögliche Käufe können gemeinsam die KL-Grenze überschreiten.
    // Eine regulär ruhende Sonderfertigkeit bleibt dagegen kostenpflichtig.
    let ergebnis = werte_heldenentwurf_aus(held, paket).map_err(enginefehler)?;
    for id in pruefen {
        let a = angebote.get(&id).ok_or_else(nicht_verfuegbar)?;
        let (i, kauf) = ergebnis
            .sonderfertigkeiten
            .iter()
            .enumerate()
            .find(|(_, s)| {
                kaufquelle(s) == Some(a.rabatt.instanz_id.as_str())
                    && referenz_id(&s.katalog) == Some(id.as_str())
            })
            .ok_or_else(nicht_verfuegbar)?;
        if let Some(f) = ergebnis.pruefergebnisse.iter().find(|f| {
            f.code.as_str() == "SF_MAGISCH_ERWERB_UNZULAESSIG"
                && f.pfad.as_str() == format!("/sonderfertigkeiten/{i}")
        }) {
            return Err(eingabefehler(&f.meldung, f.pfad.as_str()));
        }
        if kauf.effektive_gp_kosten.is_none_or(|gp| gp <= 0)
            || (!kauf.einsetzbar && !a.darf_ruhen())
        {
            return Err(nicht_verfuegbar());
        }
    }
    Ok(())
}

pub(super) fn entferne_entfallene(
    entwurf: &mut Heldenentwurf,
    aktuell: &Heldenentwurf,
) -> Vec<VerworfeneFolgeentscheidung> {
    let mut entfallen = vec![];
    for i in (0..entwurf.sonderfertigkeiten.len()).rev() {
        let sf = &entwurf.sonderfertigkeiten[i];
        let Some(ursprung) = kaufquelle(sf) else {
            continue;
        };
        if aktuell.sonderfertigkeiten.iter().any(|s| {
            rabatt(s)
                && s.instanz_id.as_str() == ursprung
                && s.katalog == sf.katalog
                && s.variante == sf.variante
        }) {
            continue;
        }
        let Katalogreferenz::Aufgeloest {
            anzeig_name,
            quelle,
            ..
        } = &sf.katalog
        else {
            continue;
        };
        entfallen.push(VerworfeneFolgeentscheidung {
            schritt: Erstellungsschritt::VorNachteileUndSonderfertigkeiten,
            art: Folgeentscheidungsart::Katalogauswahl,
            grund: Verwerfungsgrund::UrsprungEntfallen,
            urspruenglicher_pfad: Pruefpfad::neu(format!("/sonderfertigkeiten/{i}")).unwrap(),
            anzeig_name: anzeig_name.clone(),
            regel_id: RegelId::neu("gen-sf-kauf").unwrap(),
            quelle: quelle.clone(),
            meldung: format!("Der Kauf von {anzeig_name} entfällt, weil die Ausbildung diese Verbilligung nicht mehr vorsieht."),
        });
        entwurf.sonderfertigkeiten.remove(i);
    }
    entfallen.reverse();
    entfallen
}
