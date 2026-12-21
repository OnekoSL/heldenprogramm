//! Gemeinsame Grenzen nach Anwendung der RKP-Pakete und der eigenen Lernschritte.
use super::*;

/// Die eigene Wahl ist unabhängig von der Profession möglich. Bei Hinweisen
/// zur Herkunft und zur Ausbildung genügt ein einziger Vorbehalt.
pub(super) fn einordnung(
    h: &Heldenentwurf,
    p: &Regelpaket,
    id: &KatalogId,
) -> Option<Sammlungsziel> {
    use Sammlungsziel::{EmpfohleneMerkmale, UngeeigneteMerkmale};
    let auswahl = h.auswahlen.as_ref()?;
    let passt = |r: &RegeldatenKatalogreferenz| regeldatenreferenz_id(r) == Some(id);
    if auswahl
        .rasse
        .as_ref()
        .and_then(heldenreferenz_id)
        .and_then(|n| p.kataloge.rasse.get(n))
        .is_some_and(|r| r.ungeeignete_nachteile.iter().any(passt))
        || kulturmerkmalshinweise(h, p)
            .iter()
            .any(|(ziel, r, _)| *ziel == UngeeigneteMerkmale && passt(r))
    {
        return Some(UngeeigneteMerkmale);
    }
    gewaehlter_professionspfad(h, p)
        .iter()
        .rev()
        .find_map(|(art, n)| {
            let katalog = match art {
                Katalogart::Profession => &p.kataloge.profession,
                Katalogart::Professionsvariante => &p.kataloge.professionsvariante,
                _ => return None,
            };
            katalog.get(n)?.operationen.iter().find_map(|o| match o {
                Paketoperation::ReferenzHinzufuegen {
                    ziel: ziel @ (EmpfohleneMerkmale | UngeeigneteMerkmale),
                    referenz,
                } if passt(referenz) => Some(*ziel),
                _ => None,
            })
        })
}

// Aktivieren auf 0 zählt nicht als Anhebung. Eine bezahlte Anhebung
// eines negativen Paketwerts gehört dagegen zum gemeinsamen Kontingent.
fn zuwachs(start: i32, schritte: &[Steigerung]) -> Result<u32, ()> {
    let mut stand = start;
    for (i, s) in schritte.iter().enumerate() {
        let schritt = match s.grund {
            Steigerungsgrund::Aktivierung => i == 0 && stand == 0 && s.auf == 0,
            Steigerungsgrund::Negativausgleich => stand < 0 && s.auf == stand + 1,
            Steigerungsgrund::Wertsteigerung => stand >= 0 && s.auf > stand,
        };
        if !schritt || s.von.is_some_and(|von| von != stand) {
            return Err(());
        }
        stand = s.auf;
    }
    Ok(stand.abs_diff(start))
}

pub fn aktive_erschaffungsgrenzen<'h, 'p: 'h>(
    held: &'h Heldenentwurf,
    paket: &'p Regelpaket,
) -> impl Iterator<Item = (&'p Merkmalseintrag, &'p Merkmalswirkung)> + 'h {
    held.nachteile
        .iter()
        .flatten()
        .filter(|m| {
            m.voraussetzungen_erfuellt
                && matches!(m.auspraegung, Merkmalsauspraegung::Boolean(true))
        })
        .filter_map(move |m| paket.kataloge.merkmal.get(heldenreferenz_id(&m.katalog)?))
        .filter_map(|m| Some((m, m.erschaffungsgrenzen()?)))
}

impl Auswertung {
    // Basistalente ohne Paketbonus stehen sonst erst in der Ausgabekopie.
    // Der Assistent braucht sie schon vor der ersten AP-Wahl mit Startwert 0.
    pub(super) fn ergaenze_begrenzte_basistalente(&mut self, paket: &Regelpaket) {
        if paket.manifest.schema_version.wert() < 45 {
            return;
        }
        let gruppen = aktive_erschaffungsgrenzen(&self.held, paket)
            .filter_map(|(_, w)| match w {
                Merkmalswirkung::Erschaffungsgrenzen { talentgruppen, .. } => Some(talentgruppen),
                _ => None,
            })
            .flatten()
            .collect::<Vec<_>>();
        if gruppen.is_empty() {
            return;
        }
        for (id, def) in &paket.kataloge.fertigkeit {
            let Fertigkeitseintrag::Talent {
                gruppe,
                aktivierung: Talentaktivierung::Basis,
                ..
            } = def
            else {
                continue;
            };
            if gruppen.contains(&gruppe)
                && !self
                    .held
                    .talente
                    .as_ref()
                    .is_some_and(|werte| werte.contains_key(id))
                && !self
                    .held
                    .weitere_fertigkeiten
                    .iter()
                    .any(|t| heldenreferenz_id(&t.katalog) == Some(id))
            {
                self.fuege_fertigkeitswert_hinzu(id, 0, false, paket);
            }
        }
    }

    pub(super) fn pruefe_erschaffungsgrenzen(&mut self, paket: &Regelpaket) {
        if paket.manifest.schema_version.wert() < 45 {
            return;
        }
        for (m, wirkung) in aktive_erschaffungsgrenzen(&self.held, paket).collect::<Vec<_>>() {
            let Merkmalswirkung::Erschaffungsgrenzen {
                eigenschaften,
                eigenschaftsmaximum,
                talentgruppen,
                anzahl_talente,
                zuwachs_je_talent,
            } = wirkung
            else {
                continue;
            };
            let name = &m.anzeig_name;
            for e in eigenschaften.iter().copied().map(regel_eigenschaft) {
                if let Some(wert) = self
                    .eigenschaftswert(e)
                    .filter(|v| *v > f64::from(*eigenschaftsmaximum))
                {
                    let code = eigenschaft_code(e);
                    let text = format!("Mit {name} darf {code} bei Spielbeginn höchstens {eigenschaftsmaximum} betragen. Der Endwert ist {wert}.");
                    self.meldung(
                        MERKMAL_REGEL,
                        "MERKMAL_EIGENSCHAFT_ZU_HOCH",
                        Pruefschweregrad::Fehler,
                        &format!("/eigenschaften/{code}"),
                        &text,
                        m.quelle.clone(),
                    );
                }
            }

            let talente = self
                .held
                .talente
                .iter()
                .flat_map(|t| t.iter().map(|(id, t)| (id, t, None)))
                .chain(
                    self.held
                        .weitere_fertigkeiten
                        .iter()
                        .enumerate()
                        .filter_map(|(i, t)| Some((heldenreferenz_id(&t.katalog)?, t, Some(i)))),
                );
            let mut gelernt = BTreeMap::new();
            let mut fehler = vec![];
            for (id, t, index) in talente.filter(|(_, t, _)| !t.steigerungen.is_empty()) {
                let Some(Fertigkeitseintrag::Talent {
                    gruppe,
                    anzeig_name,
                    ..
                }) = paket.kataloge.fertigkeit.get(id)
                else {
                    continue;
                };
                if !talentgruppen.contains(gruppe) {
                    continue;
                }
                let pfad = index.map_or_else(
                    || format!("/talente/{}/steigerungen", id.as_str()),
                    |i| format!("/weitere_fertigkeiten/{i}/steigerungen"),
                );
                let start = t.startwert_aus_paketen.unwrap_or_default();
                let Ok(punkte) = zuwachs(start, &t.steigerungen) else {
                    let text=format!("Die Steigerungen für {anzeig_name} müssen lückenlos am aktuellen Paketwert beginnen.");
                    fehler.push(("MERKMAL_TALENTFOLGE_UNGUELTIG", pfad, text));
                    continue;
                };
                if punkte == 0 {
                    continue;
                }
                // Beim Import kann eine ID in beiden Listen stehen. Alle Punkte
                // teilen sich dieselbe Grenze und belegen gemeinsam einen Platz.
                let (basis, gesamt) = gelernt.entry(id).or_insert((start, 0u32));
                *gesamt = gesamt.saturating_add(punkte);
                if *gesamt > u32::from(*zuwachs_je_talent) {
                    let max = basis.saturating_add(i32::from(*zuwachs_je_talent));
                    let text=format!("Mit {name} darf {anzeig_name} vom Paketwert {basis} um höchstens {zuwachs_je_talent} Punkte auf {max} steigen.");
                    fehler.push(("MERKMAL_TALENTZUWACHS_ZU_HOCH", pfad, text));
                }
            }
            if gelernt.len() > usize::from(*anzahl_talente) {
                let liste = gelernt
                    .keys()
                    .filter_map(|id| {
                        paket
                            .referenzindex
                            .fertigkeit
                            .get(id)
                            .map(|k| k.anzeig_name.as_str())
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let anzahl = gelernt.len();
                let text=format!("Mit {name} dürfen insgesamt höchstens {anzahl_talente} dieser Talente steigen. Aktuell sind es {anzahl} ({liste}).");
                fehler.push(("MERKMAL_TALENTANZAHL_ZU_HOCH", "/talente".into(), text));
            }
            for (code, pfad, text) in fehler {
                self.meldung(
                    MERKMAL_REGEL,
                    code,
                    Pruefschweregrad::Fehler,
                    &pfad,
                    &text,
                    m.quelle.clone(),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Steigerungsgrund::{Aktivierung, Negativausgleich, Wertsteigerung};

    fn schritt(von: i32, auf: i32, grund: Steigerungsgrund) -> Steigerung {
        Steigerung {
            von: Some(von),
            auf,
            grund,
            ap_kosten: 0,
            quelle: quelle_fuer(TALENT_REGEL),
        }
    }

    #[test]
    fn paket_und_aktivierung_verbrauchen_keine_punkte() {
        assert_eq!(zuwachs(9, &[]), Ok(0));
        let aktiv = schritt(0, 0, Aktivierung);
        assert_eq!(zuwachs(0, std::slice::from_ref(&aktiv)), Ok(0));
        assert_eq!(zuwachs(0, &[aktiv, schritt(0, 2, Wertsteigerung)]), Ok(2));
    }

    #[test]
    fn negativausgleich_und_einzelkaeufe_bilden_eine_folge() {
        let folge = [
            schritt(-1, 0, Negativausgleich),
            schritt(0, 1, Wertsteigerung),
            schritt(1, 2, Wertsteigerung),
        ];
        assert_eq!(zuwachs(-1, &folge[..2]), Ok(2));
        assert_eq!(zuwachs(-1, &folge), Ok(3));
        assert_eq!(zuwachs(-2, &[schritt(-2, 0, Negativausgleich)]), Err(()));
    }

    #[test]
    fn gespeicherte_steigerungen_duerfen_weder_springen_noch_zuruecksetzen() {
        let kauf = schritt(4, 6, Wertsteigerung);
        assert_eq!(zuwachs(3, std::slice::from_ref(&kauf)), Err(()));
        assert_eq!(zuwachs(4, &[kauf, schritt(6, 0, Aktivierung)]), Err(()));
        assert_eq!(zuwachs(6, &[schritt(6, 5, Wertsteigerung)]), Err(()));
    }
}
