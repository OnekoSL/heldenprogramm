use super::*;
use heldenprogramm_contracts::{WizardFreiesMerkmalDto, WizardMerkmalswahlDto};
use heldenprogramm_rule_data::{Merkmalsart, Merkmalswirkung};
use heldenprogramm_rule_engine::{
    ausbildungsmerkmal, magiermerkmale_aktiv, merkmale_regulaerer_lehre, AUSBILDUNGSMERKMALE,
    KONZILSMERKMALE, MAGIERMERKMALE, SCHMERZSCHULMERKMALE,
};

// Die Variante wird erst nach dem Kauf wirksam. Für das Angebot zählt
// daher die gewählte Variante der aktuellen Kultur, auch vor der SO-Wahl.
fn adel_erforderlich(held: &Heldenentwurf, paket: &Regelpaket) -> bool {
    use heldenprogramm_rule_data::{Bedingung, RegeldatenKatalogreferenz};
    if paket.manifest.schema_version.wert() < 68 {
        return false;
    }
    let Some(a) = &held.auswahlen else {
        return false;
    };
    let Some(kultur) = a
        .kultur
        .as_ref()
        .and_then(katalog::ref_schluessel)
        .and_then(|k| paket.kataloge.kultur.get(&k.id))
    else {
        return false;
    };
    a.kulturvarianten.iter().filter_map(katalog::ref_schluessel)
        .filter(|s| s.katalogart == Katalogart::Kulturvariante && kultur.varianten.contains(&s.id))
        .filter_map(|s| paket.kataloge.kulturvariante.get(&s.id))
        .any(|v| v.basis_id == kultur.id && v.voraussetzungen.iter().any(|b| matches!(b,
            Bedingung::Katalogauswahl {
                referenz: RegeldatenKatalogreferenz::Aufgeloest { katalogart: Katalogart::Merkmal, id },
                gewaehlt: true,
            } if id.as_str() == "adlig"
        )))
}

pub(super) fn angebot(held: &Heldenentwurf, paket: &Regelpaket) -> Vec<WizardFreiesMerkmalDto> {
    let magier = magiermerkmale_aktiv(paket);
    if !magier && paket.manifest.schema_version.wert() < 45 {
        return vec![];
    }
    let mut felder = Vec::new();
    for id in MAGIERMERKMALE
        .into_iter()
        .chain(
            KONZILSMERKMALE
                .into_iter()
                .filter(|_| paket.manifest.schema_version.wert() >= 43),
        )
        .chain(
            AUSBILDUNGSMERKMALE
                .into_iter()
                .filter(|_| paket.manifest.schema_version.wert() >= 44),
        )
        .chain(
            SCHMERZSCHULMERKMALE
                .into_iter()
                .filter(|_| paket.manifest.schema_version.wert() >= 48),
        )
        .chain(merkmale_regulaerer_lehre(paket))
        .filter(|_| magier)
        .chain(
            paket
                .kataloge
                .merkmal
                .values()
                .filter(|m| {
                    m.erschaffungsgrenzen().is_some()
                        || m.vereinbarte_gp().is_some()
                        || m.doppelte_lernkosten().is_some()
                })
                .map(|m| m.id.as_str()),
        )
    {
        let Some(m) = paket.kataloge.merkmal.get(&katalog_id(id)) else {
            continue;
        };
        if m.punktebereich.is_some()
            || id != "akademische-ausbildung-magier"
                && m.wirkungen.iter().any(|w| {
                    matches!(
                        w,
                        Merkmalswirkung::Paketgebunden | Merkmalswirkung::FreieWahlVerboten
                    )
                })
        {
            continue;
        }
        let nachteil = m.art == Merkmalsart::Nachteil;
        let liste = if nachteil {
            &held.nachteile
        } else {
            &held.vorteile
        };
        let mut aktuell = liste
            .iter()
            .flatten()
            .filter(|w| referenz_id(&w.katalog) == Some(id));
        let eigens = aktuell.clone().find(|w| !w.automatisch);
        // Eine frühere Wahl bleibt auch nach Verlust der Magiebegabung abwählbar.
        if m.doppelte_lernkosten().is_some()
            && eigens.is_none()
            && !heldenprogramm_rule_engine::magiestatus(paket, held)
                .is_some_and(|s| m.marker.magiestatus.contains(&s))
        {
            continue;
        }
        let ziel = ausbildungsmerkmal(held, paket, id);
        if (KONZILSMERKMALE.contains(&id)
            || merkmale_regulaerer_lehre(paket).any(|m| m == id)
            || AUSBILDUNGSMERKMALE.contains(&id)
            || SCHMERZSCHULMERKMALE.contains(&id))
            && ziel.is_none()
            && !(id == "adlig" && adel_erforderlich(held, paket))
            && eigens.is_none()
        {
            continue;
        }
        let bereits_enthalten = id.strip_prefix("eigene-").is_some_and(|ursprung| {
            liste
                .iter()
                .flatten()
                .any(|m| m.automatisch && referenz_id(&m.katalog) == Some(ursprung))
        });
        if eigens.is_none() && (bereits_enthalten || aktuell.any(|w| w.automatisch)) {
            continue;
        }
        let eingabehilfe=match id{
            "kurzatmig"=>"1 bis 3 GP, je 2 AuP weniger. Ab dem zweiten GP sinkt die Erschöpfungsschwelle.",
            "lahm"=>"GE sinkt um 2 und GS zusätzlich um 1. Körperliche Proben mit Beinarbeit sind um 3 erschwert.",
            "schnelle-heilung"=>"Stufe 1 bis 3, je 5 GP.",
            "ausdauernd"=>"1 bis 3 GP, je 2 AuP. Ab dem zweiten GP steigt auch die Erschöpfungsschwelle.",
            "hohe-lebenskraft"=>"1 bis 6 zusätzliche LeP, je 2 GP.",
            "ausruestungsvorteil"=>"1 GP bis maximal zum eigenen SO. Jeder GP gewährt zweimal den SO in Dukaten nur für Ausrüstung.",
            "herausragender-sechster-sinn"=>"Proben zum Erkennen und Untersuchen astraler Muster und Präsenzen sind um 3 Punkte erleichtert.",
            "adlig"=>"Adlige Abstammung für 7 GP. Der Sozialstatus muss zum gewählten Rang passen.",
            _ if m.vereinbarte_gp().is_some() => "Zuerst den vereinbarten GP-Wert und dann die Ausprägung eingeben, z. B. 2 verschiedenfarbige Augen. Anschließend die Zustimmung der Spielleitung erfassen.",
            "schlafstoerungen"=>"Stufe 1 oder 2 auswählen. Alpträume gehören zur ersten Stufe.",
            "astrale-regeneration" | "wesen-der-nacht" | "fluch-der-finsternis"=>"Stufe 1 bis 3 auswählen.",
            "schulden"=>"Betrag in Hunderten Dukaten eingeben, 5 bis 20. Mindestens SO 7 erforderlich.",
            "ausbildungsschulden-abloesen"=>"Pro eingesetztem GP entfallen 100 Dukaten der festen Ausbildungsschulden.",
            "akademische-ausbildung-magier"=>"Separater Erwerb bei persönlichem Unterricht. Die Ausbildung wird einmal berechnet.",
            "eigene-verpflichtungen"=>"Person oder Gemeinschaft und Verpflichtung benennen.",
            "eigene-weltfremd"=>"Je Zeile 5 bis 12 Punkte und einen Lebensbereich angeben, z. B. 6 Geldhandel.",
            "eigene-vorurteile"=>"Je Zeile Punkte, Häufigkeit und Gruppe angeben, z. B. 6 normal Stadtadel oder 5 häufig Menschen.",
            "gesucht"=>"Stufe (1 bis 3) | Verfolger | Grund, zum Beispiel 2 | Stadtgarde | Falsche Anklage.",
            "verbindungen"=>"Je Kontakt eine Zeile mit Sozialstatus und Namen, z. B. 9 Edda.",
            "prinzipientreue"=>"GP und Grundsätze, z. B. 8 Schutz der Schwachen.",
            "sucht"=>"Name des Mittels. Für weitere Mittel Giftstufe, Name und Beleg angeben, z. B. 4 Beispielmittel, Buch S. 123.",
            "zoegerlicher-zauberer"=>"1 bis 5 Punkte. Zweimal MU in einer Zauberprobe erschwert die Steigerung um eine Spalte.",
            "hitzeresistenz"=>"Mehrjährige Gewöhnung an große Hitze oder entsprechende Herkunft. Kein Schutz vor Feuer oder Zauberschaden.",
            "herausragender-sinn"=>"Geruch und Geschmack zählen zusammen. Sicht bezieht sich auf die Fernsicht.",
            "magiegespuer"=>"Die Gabe startet mit 3 und der Probe MU/IN/IN. Willentlich einsetzbar ab 7.",
            "prophezeien"=>"Die Gabe mit der Spielleitung abstimmen. Startwert 3, Probe IN/IN/CH.",
            "feste-gewohnheit"=>"Die zusätzliche Bedingung beim Zaubern beschreiben. Anschließend die Zustimmung der Spielleitung erfassen.",
            "thesisgebunden"=>"Die betroffenen Startzauber auswählen.",
            _=>"",
        };
        let mut talente = vec![];
        if id == "meisterhandwerk" {
            for r in heldenprogramm_rule_engine::meisterhandwerk(held, paket)
                .into_iter()
                .flatten()
            {
                if let heldenprogramm_rule_data::RegeldatenKatalogreferenz::Aufgeloest {
                    id, ..
                } = r
                {
                    talente.push(option(paket, Katalogart::Fertigkeit, id.as_str()));
                }
            }
            talente.sort_by(|a, b| a.anzeig_name.cmp(&b.anzeig_name));
        }
        let mut zauber = vec![];
        if id == "thesisgebunden" {
            for (key, z) in held.zauber.iter().flatten() {
                if z.aktiviert
                    && z.startwert_aus_paketen.is_some_and(|n| n > 0)
                    && paket.referenzindex.zauber.contains_key(key)
                {
                    zauber.push(option(paket, Katalogart::Zauber, key.as_str()));
                }
            }
            zauber.sort_by(|a, b| a.anzeig_name.cmp(&b.anzeig_name));
        }
        let mut regel = m
            .wirkungen
            .iter()
            .find_map(|w| match w {
                Merkmalswirkung::Kurzregel { regel } => Some(regel.text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        if let Some(wert) =
            eigens.and_then(|wahl| heldenprogramm_rule_engine::erschoepfungsschwelle(held, wahl, m))
        {
            regel.push_str(&format!(" Aktuelle Erschöpfungsschwelle {wert}."));
        }
        if let Some(zusatz) =
            heldenprogramm_rule_engine::historische_ausbildung_im_pfad(held, paket)
                .and_then(|(_, r)| r.regulaere_lehre.as_ref()?.merkmalszusatz.as_ref())
                .and_then(|texte| texte.get(&katalog_id(id.strip_prefix("eigene-").unwrap_or(id))))
        {
            regel = format!("{}. {regel}", zusatz.trim_end_matches('.'));
        }
        if id == "eigene-vorurteile" {
            if let Some(gruppen) = heldenprogramm_rule_engine::vorurteilsgruppen(held, paket) {
                regel = format!("Für diese Gruppen ist die Zustimmung der Spielleitung nötig ({gruppen}). {regel}");
            }
        }
        if ziel == Some(heldenprogramm_rule_data::Sammlungsziel::UngeeigneteMerkmale) {
            regel = format!(
                "Als ungeeignet eingestuft. Zustimmung der Spielleitung erforderlich. {regel}"
            );
        }
        felder.push(WizardFreiesMerkmalDto {
            option: option(paket, Katalogart::Merkmal, id),
            nachteil,
            eingabe: m.auspraegung,
            gewaehlt: eigens.map(|w| w.auspraegung.clone()),
            gp: eigens
                .filter(|w| w.voraussetzungen_erfuellt)
                .map(|w| w.gp_wert_effektiv),
            regel,
            eingabehilfe: eingabehilfe.into(),
            talente,
            spezialisierungen: heldenprogramm_rule_engine::merkmalsoptionen(id)
                .iter()
                .map(|s| (*s).into())
                .collect(),
            zauber,
        });
    }
    felder.sort_by(|a, b| {
        (a.nachteil, &a.option.anzeig_name).cmp(&(b.nachteil, &b.option.anzeig_name))
    });
    felder
}

pub(super) fn setzen(
    held: &mut Heldenentwurf,
    paket: &Regelpaket,
    eingabe: WizardMerkmalswahlDto,
) -> Result<(), WizardAenderungsfehler> {
    let felder = angebot(held, paket);
    for (id, wert) in eingabe.wahlen {
        let Some(feld) = felder.iter().find(|f| f.option.id == id) else {
            return Err(eingabefehler(
                "Dieses Merkmal steht nicht zur freien Wahl.",
                "/vorteile",
            ));
        };
        let liste = if feld.nachteil {
            &mut held.nachteile
        } else {
            &mut held.vorteile
        };
        let liste = liste.get_or_insert_with(Vec::new);
        let eigene =
            |m: &Merkmalswahl| !m.automatisch && referenz_id(&m.katalog) == Some(id.as_str());
        if let Some(wert) = wert {
            if let Some(wahl) = liste.iter_mut().find(|m| eigene(m)) {
                wahl.auspraegung = wert;
            } else {
                let mut wahl = merkmal(paket, id.as_str(), wert)?;
                if feld.nachteil {
                    wahl.instanz_id = InstanzId::neu(format!("wizard:nachteil:{}", id.as_str()))
                        .expect("Instanz");
                }
                liste.push(wahl);
            }
        } else {
            liste.retain(|m| !eigene(m));
        }
    }
    if !eingabe.freigaben.is_empty() {
        let mut anlaesse = katalog::freigabeanlaesse_mit_pfad(held, paket, "/nachteile/");
        anlaesse.extend(katalog::freigabeanlaesse_mit_pfad(
            held,
            paket,
            "/vorteile/",
        ));
        katalog::setze_freigaben(held, &anlaesse, eingabe.freigaben)?;
    }
    magische_kaeufe::setzen(held, paket, eingabe.merkmalskenntnisse, eingabe.lernbelege)
}
