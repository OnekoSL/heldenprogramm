use super::*;

pub fn sprachbegabung_gewaehlt(held: &Heldenentwurf, paket: &Regelpaket) -> bool {
    let Some((definition, _)) = sprachbegabung(paket) else {
        return false;
    };
    let ist_gruppe = |w: &&Merkmalswahl| heldenreferenz_id(&w.katalog) == Some(&definition.id);
    let mut vorteile = held.vorteile.iter().flatten().filter(ist_gruppe);
    let Some(wahl) = vorteile.next() else {
        return false;
    };
    if vorteile.next().is_some() || held.nachteile.iter().flatten().any(|w| ist_gruppe(&w)) {
        return false;
    }
    let Katalogreferenz::Aufgeloest {
        katalogart: Katalogart::Merkmal,
        anzeig_name,
        katalogversion,
        quelle,
        ..
    } = &wahl.katalog
    else {
        return false;
    };
    let index = &paket.referenzindex.merkmal[&definition.id];
    !wahl.automatisch
        && wahl.herkunft == Merkmalsherkunft::Gewaehlt
        && wahl.auspraegung == Merkmalsauspraegung::Boolean(true)
        && anzeig_name == &index.anzeig_name
        && katalogversion == &index.katalogversion
        && quelle == &index.quelle
}

pub(super) fn ist_einzelspezialisierung(wahl: &Merkmalswahl, paket: &Regelpaket) -> bool {
    let Merkmalsauspraegung::Spezialisierung(spezialisierung) = &wahl.auspraegung else {
        return false;
    };
    let name = spezialisierung.trim().to_lowercase();
    paket.kataloge.fertigkeit.values().any(|f| {
        sprachprobe(f).is_some()
            && (f.id().as_str() == name || f.anzeig_name().to_lowercase() == name)
    })
}

fn sprachprobe(fertigkeit: &Fertigkeitseintrag) -> Option<(&[RegelEigenschaft; 3], u16)> {
    let Fertigkeitseintrag::Talent {
        probe:
            Talentprobe::Sprache {
                eigenschaften,
                komplexitaet,
                ..
            }
            | Talentprobe::Schrift {
                eigenschaften,
                komplexitaet,
                ..
            },
        ..
    } = fertigkeit
    else {
        return None;
    };
    Some((eigenschaften, *komplexitaet))
}

pub(super) struct Sprachfertigkeitsauswertung<'a> {
    paket: Option<&'a Regelpaket>,
    begabung: bool,
    werte: BTreeMap<Eigenschaft, i32>,
}

impl<'a> Sprachfertigkeitsauswertung<'a> {
    pub(super) fn neu(held: &Heldenentwurf, paket: &'a Regelpaket) -> Self {
        let paket = sprachbegabung(paket).map(|_| paket);
        let begabung = paket.is_some_and(|p| sprachbegabung_gewaehlt(held, p));
        let werte = held
            .eigenschaften
            .iter()
            .flatten()
            .map(|(eigenschaft, wert)| (*eigenschaft, wert.endwert.wert().round() as i32))
            .collect();
        Self {
            paket,
            begabung,
            werte,
        }
    }

    pub(super) fn werte_aus(
        &self,
        id: &KatalogId,
        zustand: &mut Fertigkeitszustand,
        aus_liste: bool,
    ) -> Option<i32> {
        let paket = self.paket?;
        let definition = paket.kataloge.fertigkeit.get(id)?;
        let (eigenschaften, komplexitaet) = sprachprobe(definition)?;
        let basis = definition.steigerungsspalte();
        if aus_liste {
            zustand.steigerungsspalte = basis;
        }
        zustand.begabung = self.begabung;
        // In der Generierung zählen die Ursprungsspalten. Eine bereits
        // günstigere Spalte wird durch die Begabung nicht erneut verschoben.
        if self.begabung
            && talentkosten::spaltenindex(zustand.steigerungsspalte)
                >= talentkosten::spaltenindex(basis)
        {
            zustand.steigerungsspalte =
                sonderfertigkeiten::verschiebe_spalte(zustand.steigerungsspalte, -1);
        }
        let obergrenze = i32::from(komplexitaet);
        let [a, b, c] = eigenschaften.map(|e| self.werte.get(&regel_eigenschaft(e)).copied());
        Some(match (a, b, c) {
            (Some(a), Some(b), Some(c)) => {
                let zuschlag = if self.begabung { 5 } else { 3 };
                let steigerungsgrenze = a.max(b).max(c).saturating_add(zuschlag);
                // WdH3 S. 17–18: Erst die festen Boni addieren. Die
                // Eigenschaftsgrenze gilt für Steigerungen mit Start-AP.
                // Ein Paketwert darf die Sprachkomplexität nie überschreiten.
                let start = if !aus_liste && paket.manifest.schema_version.wert() >= 51 {
                    zustand.startwert_aus_paketen.unwrap_or_default()
                } else {
                    0
                };
                obergrenze.min(steigerungsgrenze.max(start))
            }
            _ => obergrenze,
        })
    }
}
