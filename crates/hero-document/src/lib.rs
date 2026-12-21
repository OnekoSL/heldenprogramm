//! Reine Projektion. Kein Dateizugriff, keine Uhr, keine Renderer- oder Regelberechnung.
mod abilities;
mod possessions;

use heldenprogramm_contracts::*;
use heldenprogramm_rule_engine::{
    werte_heldenentwurf_mit_nachweis_aus, Ausgabenachweis, Nachweisstatus,
};

pub fn projiziere_heldendokument(
    datei: &Heldendatei,
    regelpaket: &Regelpaket,
    optionen: &DruckoptionenDto,
) -> Result<HeldendokumentDto, DruckprojektionsfehlerDto> {
    let Heldendateiinhalt::Heldenentwurf {
        regelpaket: bindung,
        heldenentwurf,
    } = &datei.inhalt
    else {
        return Err(DruckprojektionsfehlerDto::AltbestandNichtUnterstuetzt);
    };
    bindung
        .pruefe_manifest(&regelpaket.manifest)
        .map_err(|e| DruckprojektionsfehlerDto::Paketabweichung { felder: e.felder })?;
    let nachweis =
        werte_heldenentwurf_mit_nachweis_aus(heldenentwurf, regelpaket).map_err(|e| {
            DruckprojektionsfehlerDto::AuswertungFehlgeschlagen {
                detail: e.to_string(),
            }
        })?;
    let kontext = Kontext {
        nachweis: &nachweis,
        paket: regelpaket,
    };
    let h = &nachweis.held;
    Ok(HeldendokumentDto {
        vertragsversion: Druckvertragsversion::V1,
        sprache: "de".into(),
        held_id: h.id.clone(),
        regelpaket: bindung.clone(),
        status: h.status,
        entwurf: !matches!(
            h.status,
            Heldenstatus::Regelkonform | Heldenstatus::Freigegeben
        ),
        optionen: optionen.clone(),
        hinweise: h.pruefergebnisse.clone(),
        stammdaten: kontext.stammdaten(optionen),
        talente: kontext.fertigkeiten(),
        zauber: kontext.zauber(),
        kampf: kontext.kampf(),
        besitz: kontext.besitz(),
        hintergrund: kontext.hintergrund(optionen),
        luecken: luecken(),
        schreibbereiche: vec![
            "identitaet.bild".into(),
            "notizen.text".into(),
            "talent-ergaenzung.zeile".into(),
        ],
    })
}

struct Kontext<'a> {
    nachweis: &'a Ausgabenachweis,
    paket: &'a Regelpaket,
}

fn zahl(wert: impl Into<f64>) -> Fachzahl {
    Fachzahl::neu(wert.into()).expect("endliche Zahl")
}
fn text(wert: Option<&String>) -> Option<String> {
    wert.filter(|s| !s.trim().is_empty()).cloned()
}
fn referenz_id(r: &Katalogreferenz) -> Option<&KatalogId> {
    match r {
        Katalogreferenz::Aufgeloest { id, .. } => Some(id),
        _ => None,
    }
}
fn sortiername(s: &str) -> String {
    s.to_lowercase()
        .replace('ä', "ae")
        .replace('ö', "oe")
        .replace('ü', "ue")
        .replace('ß', "ss")
}
fn feldname(f: &DruckfeldDto<String>) -> &str {
    match &f.wert {
        DruckwertDto::Bekannt { wert } | DruckwertDto::Vorlaeufig { wert, .. } => wert,
        _ => &f.id,
    }
}

fn feld<T>(
    id: &str,
    beschriftung: &str,
    wert: Option<T>,
    pfad: &str,
    nachweis: Nachweisstatus,
) -> DruckfeldDto<T> {
    let wert = match (wert, nachweis) {
        (None, _) => DruckwertDto::Unbekannt {
            grund: "Keine Angabe vorhanden.".into(),
        },
        (Some(wert), Nachweisstatus::Bestaetigt) => DruckwertDto::Bekannt { wert },
        (Some(wert), Nachweisstatus::Vorlaeufig(hinweise)) => {
            DruckwertDto::Vorlaeufig { wert, hinweise }
        }
        (_, Nachweisstatus::Unbekannt(grund)) => DruckwertDto::Unbekannt { grund },
    };
    DruckfeldDto {
        id: id.into(),
        beschriftung: beschriftung.into(),
        einheit: None,
        wert,
        herkunft: vec![DruckherkunftDto {
            pfad: pfad.into(),
            quellen: vec![],
        }],
        schreibfeld: false,
    }
}
fn nicht_anwendbar<T>(id: &str, label: &str, grund: &str) -> DruckfeldDto<T> {
    let mut f = feld(id, label, None, "", Nachweisstatus::Bestaetigt);
    f.wert = DruckwertDto::NichtAnwendbar {
        grund: grund.into(),
    };
    f.herkunft.clear();
    f
}
fn einheit<T>(mut f: DruckfeldDto<T>, e: Druckeinheit) -> DruckfeldDto<T> {
    f.einheit = Some(e);
    f
}
fn quelle<T>(mut f: DruckfeldDto<T>, q: &Quellenreferenz) -> DruckfeldDto<T> {
    if let Some(h) = f.herkunft.first_mut() {
        h.quellen.push(q.clone());
    }
    f
}

impl Kontext<'_> {
    fn direkt<T>(&self, id: &str, label: &str, value: Option<T>, path: &str) -> DruckfeldDto<T> {
        feld(id, label, value, path, self.nachweis.direkt(path))
    }
    fn berechnet<T>(&self, id: &str, label: &str, value: Option<T>, path: &str) -> DruckfeldDto<T> {
        let mut f = feld(id, label, value, path, self.nachweis.berechnet(path));
        f.herkunft[0].quellen = self.nachweis.quellen(path);
        f
    }
    fn index(&self, r: &Katalogreferenz) -> Option<&Katalogindexeintrag> {
        let Katalogreferenz::Aufgeloest { katalogart, id, .. } = r else {
            return None;
        };
        let i = &self.paket.referenzindex;
        match katalogart {
            Katalogart::Rasse => &i.rasse,
            Katalogart::Rassenvariante => &i.rassenvariante,
            Katalogart::Kultur => &i.kultur,
            Katalogart::Kulturvariante => &i.kulturvariante,
            Katalogart::Profession => &i.profession,
            Katalogart::Professionsvariante => &i.professionsvariante,
            Katalogart::Merkmal => &i.merkmal,
            Katalogart::Sonderfertigkeit => &i.sonderfertigkeit,
            Katalogart::Fertigkeit => &i.fertigkeit,
            Katalogart::Ausruestung => &i.ausruestung,
            Katalogart::Altersgrundgruppe => &i.altersgrundgruppe,
            Katalogart::Zauber => &i.zauber,
            Katalogart::Repraesentation => &i.repraesentation,
            Katalogart::Ritual => &i.ritual,
            Katalogart::Tier => &i.tier,
            Katalogart::Tierausbildung => &i.tierausbildung,
            Katalogart::Tierfaehigkeit => &i.tierfaehigkeit,
            Katalogart::Vertrautenprofil => &i.vertrautenprofil,
            Katalogart::Tierregel => &i.tierregel,

            Katalogart::Liturgie => &i.liturgie,
            Katalogart::Tradition => &i.tradition,
            Katalogart::Weihe => &i.weihe,
            Katalogart::Professionsgruppe => return None,
        }
        .get(id)
    }
    fn katalog(
        &self,
        id: &str,
        label: &str,
        r: Option<&Katalogreferenz>,
        path: &str,
    ) -> DruckfeldDto<String> {
        let index = r.and_then(|r| self.index(r));
        let mut f = self.direkt(id, label, index.map(|i| i.anzeig_name.clone()), path);
        if let Some(i) = index {
            f = quelle(f, &i.quelle);
        } else if r.is_some() {
            f.wert = DruckwertDto::Unbekannt {
                grund: "Katalogreferenz ist nicht aufgelöst.".into(),
            };
        }
        f
    }

    fn wertezeile(
        &self,
        id: &str,
        label: &str,
        value: Option<&Wertzustand>,
        path: &str,
    ) -> DruckwertezeileDto {
        let mut basis = self.berechnet(
            &format!("{id}.basiswert"),
            "Basiswert",
            value.map(|v| v.basiswert),
            path,
        );
        let mut ende = self.berechnet(
            &format!("{id}.endwert"),
            "Endwert / Maximum",
            value.map(|v| v.endwert),
            path,
        );
        let mut mods = self.berechnet(
            &format!("{id}.modifikatoren"),
            "Modifikationen",
            value.map(|v| v.modifikatoren.clone()),
            path,
        );
        if let Some(v) = value {
            for m in &v.modifikatoren {
                basis = quelle(basis, &m.quelle);
                ende = quelle(ende, &m.quelle);
                mods = quelle(mods, &m.quelle);
            }
        }
        DruckwertezeileDto {
            id: id.into(),
            beschriftung: label.into(),
            basiswert: einheit(basis, Druckeinheit::Punkte),
            modifikatoren: mods,
            endwert: einheit(ende, Druckeinheit::Punkte),
        }
    }

    fn ausbildungszeit(&self) -> Option<DruckfeldDto<String>> {
        let held = &self.nachweis.held;
        let (profil, regel) = historische_ausbildung_im_pfad(held, self.paket)?;
        if let Some(lehre) = regel
            .regulaere_lehre
            .as_ref()
            .filter(|_| regel.ab_bf.is_none())
        {
            let jahr = held
                .ausbildungszeit
                .as_ref()
                .filter(|t| {
                    t.profil == profil.id
                        && (lehre.lehrplanerweiterung.is_some()
                            || lehre.frueherer_unterricht.is_some()
                            || lehre.gildenwechsel.is_some())
                })
                .and_then(|t| t.abschluss_bf);
            let mut name = jahr.map_or_else(
                || profil.anzeig_name.clone(),
                |jahr| format!("{} · Abschluss {jahr} BF", profil.anzeig_name),
            );
            if let Some(g) = &lehre.gildenwechsel {
                let ab = held
                    .ausbildungszeit
                    .as_ref()
                    .filter(|z| z.profil == profil.id)
                    .and_then(|z| z.aufnahme.as_ref()?.ab_stichtag);
                if let Some((stand, neu)) = g.stand(jahr, ab) {
                    name.push_str(&format!(" · {stand}"));
                    if neu {
                        name.push_str(&format!(" · {}", g.neues_geloebnis));
                    }
                }
            }
            return Some(quelle(
                self.direkt(
                    "identitaet.ausbildungszeit",
                    "Ausbildung",
                    Some(name),
                    "/auswahlen/professionsvarianten",
                ),
                &profil.quelle,
            ));
        }
        if let Some(konzil) = &regel.konzil {
            let zusatz = held
                .ausbildungszeit
                .as_ref()
                .filter(|z| z.profil == profil.id)
                .and_then(|z| z.zusaetzliche_lehrjahre);
            let jahre = zusatz.unwrap_or(konzil.uebliche_jahre);
            let zweig = held
                .auswahlen
                .as_ref()?
                .professionsvarianten
                .iter()
                .filter_map(referenz_id)
                .filter_map(|id| self.paket.kataloge.professionsvariante.get(id))
                .find(|p| {
                    matches!(&p.basisreferenz, Some(RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Professionsvariante, id
                }) if id == &profil.id)
                })?;
            let zeile = format!(
                "{} · {} · {jahre} zusätzliche Lehrjahre",
                profil.anzeig_name, zweig.anzeig_name
            );
            let pfad = if zusatz.is_some() {
                "/ausbildungszeit/zusaetzliche_lehrjahre"
            } else {
                "/auswahlen/professionsvarianten"
            };
            let mut feld = quelle(
                self.direkt(
                    "identitaet.ausbildungszeit",
                    "Ausbildung",
                    Some(zeile),
                    pfad,
                ),
                &profil.quelle,
            );
            if zweig.quelle != profil.quelle {
                feld = quelle(feld, &zweig.quelle);
            }
            return Some(feld);
        }
        let zeit = held.ausbildungszeit.as_ref()?;
        if profil.id != zeit.profil {
            return None;
        }
        let (jahr, spiel) = (zeit.abschluss_bf?, zeit.spielbeginn_bf?);
        let wahl = regel
            .schmerzschule
            .as_ref()
            .and(zeit.schmerzschule.as_ref());
        let grenze = match (jahr, zeit.vor_schliessung) {
            (j, Some(vor))
                if Some(j) == regel.schliessung_bf && regel.elementarschule.is_some() =>
            {
                if vor {
                    " vor dem Umsturz"
                } else {
                    " nach dem Umsturz"
                }
            }
            (j, Some(true)) if Some(j) == regel.schliessung_bf => " vor Schließung",
            (j, Some(false)) if Some(j) == regel.schliessung_bf => " nach Schließung",
            (j, _)
                if Some(j) == regel.ab_bf
                    && wahl.is_some_and(|w| w.nach_eroeffnung == Some(true)) =>
            {
                " nach Eröffnung"
            }
            _ => "",
        };
        let zweig = regel.gemeinsame_lehre.is_some() || regel.elementarschule.is_some();
        let schule = match (zweig, &profil.basisreferenz) {
            (
                true,
                Some(RegeldatenKatalogreferenz::Aufgeloest {
                    katalogart: Katalogart::Professionsvariante,
                    id,
                }),
            ) => self.paket.kataloge.professionsvariante.get(id),
            _ => None,
        };
        let mut zeile = format!("{} · Abschluss {jahr} BF{grenze}", profil.anzeig_name);
        if let Some(basis) = schule {
            zeile = format!("{} · {zeile}", basis.anzeig_name);
        }
        if let Some(w) = wahl {
            match w.weg {
                Some(Schulabschlussweg::PrivateVorbildung) => {
                    zeile.push_str(" · Private Vorbildung")
                }
                Some(Schulabschlussweg::NachFlucht) => {
                    zeile.push_str(" · Abschluss nach der Flucht");
                    if let Some(name) = w
                        .lehrmeister
                        .as_deref()
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                    {
                        zeile.push_str(" · Lehrmeister ");
                        zeile.push_str(name);
                    }
                }
                None => {}
            }
        }
        zeile.push_str(&format!(" · Spielbeginn {spiel} BF"));
        let mut ausbildung = quelle(
            self.direkt(
                "identitaet.ausbildungszeit",
                "Ausbildung",
                Some(zeile),
                "/auswahlen/profession/ausbildungszeit",
            ),
            &profil.quelle,
        );
        if let Some(basis) = schule.filter(|b| b.quelle != profil.quelle) {
            ausbildung = quelle(ausbildung, &basis.quelle);
        }
        Some(ausbildung)
    }

    fn stammdaten(&self, optionen: &DruckoptionenDto) -> DruckstammdatenDto {
        let h = &self.nachweis.held;
        let bio = h.biografie.as_ref();
        let mut texte = vec![
            self.direkt(
                "identitaet.name",
                "Name",
                text(bio.map(|b| &b.name)),
                "/biografie/name",
            ),
            self.direkt(
                "identitaet.geschlecht",
                "Geschlecht",
                h.geschlecht.map(|g| {
                    match g {
                        Geschlecht::Weiblich => "weiblich",
                        Geschlecht::Maennlich => "männlich",
                        Geschlecht::Divers => "divers",
                    }
                    .into()
                }),
                "/geschlecht",
            ),
            self.direkt(
                "identitaet.aussehen",
                "Aussehen",
                text(bio.and_then(|b| b.aussehen.as_ref())),
                "/biografie/aussehen",
            ),
            self.direkt(
                "ausgabe.datum",
                "Ausgabedatum",
                optionen.ausgabedatum.clone(),
                "/optionen/ausgabedatum",
            ),
        ];
        texte.extend(self.ausbildungszeit());
        if let Some((w, n)) = h.ausbildungszeit.as_ref().and_then(|zeit| {
            let (profil, regel) = historische_ausbildung_im_pfad(h, self.paket)?;
            if zeit.profil != profil.id {
                return None;
            }
            Some((
                zeit.aufnahme.as_ref()?.namenswahl.as_deref()?,
                regel.regulaere_lehre.as_ref()?.namenslehre.as_ref()?,
            ))
        }) {
            let grund = heldenprogramm_rule_engine::namen_mit_integra(w);
            let pfad = "/ausbildungszeit/aufnahme/namenswahl";
            for (art, titel, liste) in [
                ("grundwissen", "Wahre Namen", &grund),
                ("niedere", "Besitz · Niedere", &w.niedere),
                ("gehoernte", "Besitz · Gehörnte", &w.gehoernte),
            ] {
                if !liste.is_empty() {
                    let namen = liste
                        .iter()
                        .map(|(name, q)| format!("{name} {q}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    texte.push(quelle(
                        self.direkt(
                            &format!("namen.{art}"),
                            titel,
                            Some(namen),
                            &format!("{pfad}/{art}"),
                        ),
                        &n.quelle,
                    ));
                }
            }
            for (i, t) in w.thesen.iter().enumerate() {
                let info = format!(
                    "{} · {} · V {} · Q {}",
                    t.name,
                    self.paket
                        .referenzindex
                        .zauber
                        .get(&t.zauber)
                        .map_or_else(|| t.zauber.as_str(), |z| z.anzeig_name.as_str()),
                    t.verbreitung,
                    t.qualitaet
                );
                texte.push(quelle(
                    self.direkt(
                        &format!("these.{i}"),
                        "Konstruktionsthese",
                        Some(info),
                        &format!("{pfad}/thesen/{i}"),
                    ),
                    &n.thesenquelle,
                ));
            }
        }
        let rituale = &self.nachweis.ritualangebote;
        for (art, titel, angebote) in [
            ("enthalten", "Enthaltenes Ritual", &rituale.enthalten),
            ("verbilligt", "Verbilligtes Ritual", &rituale.verbilligt),
        ] {
            for r in angebote {
                if let Some(id) = referenz_id(r) {
                    texte.push(self.katalog(
                        &format!("ritual.{art}.{}", id.as_str()),
                        titel,
                        Some(r),
                        "/auswahlen/profession/ritualpaket",
                    ));
                }
            }
        }
        for (id, label) in [("haarfarbe", "Haarfarbe"), ("augenfarbe", "Augenfarbe")] {
            texte.push(
                self.berechnet(
                    &format!("identitaet.{id}"),
                    label,
                    h.aussehen
                        .as_ref()
                        .and_then(|a| a.tabellenwerte.get(&KatalogId::neu(id).unwrap()))
                        .cloned(),
                    &format!("/aussehen/tabellenwerte/{id}"),
                ),
            );
        }
        let zahlen = vec![
            einheit(
                self.berechnet(
                    "identitaet.alter",
                    "Alter",
                    h.alter.as_ref().map(|a| a.endalter),
                    "/alter",
                ),
                Druckeinheit::Jahre,
            ),
            einheit(
                self.berechnet(
                    "identitaet.groesse",
                    "Größe",
                    h.aussehen.as_ref().and_then(|a| a.groesse_cm).map(zahl),
                    "/aussehen/groesse_cm",
                ),
                Druckeinheit::Zentimeter,
            ),
            einheit(
                self.berechnet(
                    "identitaet.gewicht",
                    "Gewicht",
                    h.aussehen.as_ref().and_then(|a| a.gewicht_stein),
                    "/aussehen/gewicht_stein",
                ),
                Druckeinheit::Stein,
            ),
            einheit(
                self.direkt(
                    "identitaet.sozialstatus",
                    "Sozialstatus",
                    h.sozialstatus.as_ref().map(|s| zahl(s.gewaehlt)),
                    "/sozialstatus",
                ),
                Druckeinheit::Punkte,
            ),
            einheit(
                self.direkt(
                    "gp.start",
                    "Generierungspunkte",
                    Some(zahl(h.gp_konto.startwert)),
                    "/gp_konto/startwert",
                ),
                Druckeinheit::Gp,
            ),
            einheit(
                self.berechnet(
                    "gp.rest",
                    "Verbleibende Generierungspunkte",
                    Some(zahl(h.gp_konto.saldo)),
                    "/gp_konto/saldo",
                ),
                Druckeinheit::Gp,
            ),
            einheit(
                self.berechnet(
                    "erstellungs-ap.start",
                    "Start-AP",
                    h.ap_konto.as_ref().map(|a| zahl(a.startwert)),
                    "/ap_konto/startwert",
                ),
                Druckeinheit::Ap,
            ),
            einheit(
                self.berechnet(
                    "erstellungs-ap.rest",
                    "Verbleibende Erstellungs-AP",
                    h.ap_konto.as_ref().map(|a| zahl(a.saldo)),
                    "/ap_konto/saldo",
                ),
                Druckeinheit::Ap,
            ),
        ];
        let a = h.auswahlen.as_ref();
        let mut auswahlen = Vec::new();
        for (id, label, r, varianten) in [
            (
                "rasse",
                "Rasse",
                a.and_then(|a| a.rasse.as_ref()),
                a.map(|a| &a.rassenvarianten),
            ),
            (
                "kultur",
                "Kultur",
                a.and_then(|a| a.kultur.as_ref()),
                a.map(|a| &a.kulturvarianten),
            ),
            (
                "profession",
                "Profession",
                a.and_then(|a| a.profession.as_ref()),
                a.map(|a| &a.professionsvarianten),
            ),
        ] {
            auswahlen.push(DruckauswahlDto {
                id: id.into(),
                grund: None,
                name: self.katalog(
                    &format!("identitaet.{id}"),
                    label,
                    r,
                    &format!("/auswahlen/{id}"),
                ),
                varianten: varianten
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .map(|(n, r)| {
                        self.katalog(
                            &format!("identitaet.{id}.variante.{n}"),
                            "Variante",
                            Some(r),
                            &format!(
                                "/auswahlen/{}{n}",
                                match id {
                                    "rasse" => "rassenvarianten/",
                                    "kultur" => "kulturvarianten/",
                                    _ => "professionsvarianten/",
                                }
                            ),
                        )
                    })
                    .collect(),
            });
        }
        if let Some(a) = a {
            for (n, p) in a.weitere_professionen.iter().enumerate() {
                auswahlen.push(DruckauswahlDto {
                    id: format!("weitere-profession.{n}"),
                    grund: Some(p.grund),
                    name: self.katalog(
                        &format!("identitaet.weitere-profession.{n}"),
                        "Weitere Profession",
                        Some(&p.profession),
                        &format!("/auswahlen/weitere_professionen/{n}/profession"),
                    ),
                    varianten: p
                        .varianten
                        .iter()
                        .enumerate()
                        .map(|(v, r)| {
                            self.katalog(
                                &format!("identitaet.weitere-profession.{n}.variante.{v}"),
                                "Variante",
                                Some(r),
                                &format!("/auswahlen/weitere_professionen/{n}/varianten/{v}"),
                            )
                        })
                        .collect(),
                });
            }
        }
        let mut eigenschaften = Vec::new();
        for (e, id, label) in [
            (Eigenschaft::Mut, "mu", "MU"),
            (Eigenschaft::Klugheit, "kl", "KL"),
            (Eigenschaft::Intuition, "in", "IN"),
            (Eigenschaft::Charisma, "ch", "CH"),
            (Eigenschaft::Fingerfertigkeit, "ff", "FF"),
            (Eigenschaft::Gewandtheit, "ge", "GE"),
            (Eigenschaft::Konstitution, "ko", "KO"),
            (Eigenschaft::Koerperkraft, "kk", "KK"),
        ] {
            let v = h.eigenschaften.as_ref().and_then(|werte| werte.get(&e));
            let mut zeile = self.wertezeile(
                &format!("eigenschaft.{id}"),
                label,
                v,
                &format!("/eigenschaften/{label}"),
            );
            zeile.basiswert = einheit(
                self.direkt(
                    &format!("eigenschaft.{id}.basiswert"),
                    "Basiswert",
                    v.map(|v| v.basiswert),
                    &format!("/eigenschaften/{label}/basiswert"),
                ),
                Druckeinheit::Punkte,
            );
            eigenschaften.push(zeile);
        }
        let b = h.abgeleitete_werte.as_ref();
        let ressourcen = [
            (
                "le",
                "Lebensenergie (Maximum)",
                "lebensenergie",
                b.map(|b| &b.lebensenergie),
            ),
            (
                "au",
                "Ausdauer (Maximum)",
                "ausdauer",
                b.map(|b| &b.ausdauer),
            ),
            (
                "ae",
                "Astralenergie (Maximum)",
                "astralenergie",
                b.and_then(|b| b.astralenergie.as_ref()),
            ),
            (
                "ke",
                "Karmaenergie (Maximum)",
                "karmaenergie",
                b.and_then(|b| b.karmaenergie.as_ref()),
            ),
            (
                "mr",
                "Magieresistenz",
                "magieresistenz",
                b.map(|b| &b.magieresistenz),
            ),
            ("ini", "INI-Basis", "ini_basis", b.map(|b| &b.ini_basis)),
            ("at", "AT-Basis", "at_basis", b.map(|b| &b.at_basis)),
            ("pa", "PA-Basis", "pa_basis", b.map(|b| &b.pa_basis)),
            ("fk", "FK-Basis", "fk_basis", b.map(|b| &b.fk_basis)),
            (
                "wunde",
                "Wundschwelle",
                "wundschwelle",
                b.map(|b| &b.wundschwelle),
            ),
            (
                "gs",
                "Geschwindigkeit",
                "geschwindigkeit",
                b.map(|b| &b.geschwindigkeit),
            ),
        ]
        .into_iter()
        .map(|(id, label, path, v)| {
            let mut z = self.wertezeile(
                &format!("basis.{id}"),
                label,
                v,
                &format!("/abgeleitete_werte/{path}"),
            );
            if v.is_none()
                && matches!(id, "ae" | "ke")
                && matches!(
                    self.nachweis.berechnet("/abgeleitete_werte"),
                    Nachweisstatus::Bestaetigt
                )
            {
                z.basiswert = nicht_anwendbar(
                    &z.basiswert.id,
                    "Basiswert",
                    "Diese Ressource ist für den Helden nicht anwendbar.",
                );
                z.modifikatoren = nicht_anwendbar(
                    &z.modifikatoren.id,
                    "Modifikationen",
                    "Diese Ressource ist für den Helden nicht anwendbar.",
                );
                z.endwert = nicht_anwendbar(
                    &z.endwert.id,
                    "Maximum",
                    "Diese Ressource ist für den Helden nicht anwendbar.",
                );
            }
            if id == "gs" {
                z.basiswert.einheit = Some(Druckeinheit::SchrittProAktion);
                z.endwert.einheit = Some(Druckeinheit::SchrittProAktion);
            }
            z
        })
        .collect();
        DruckstammdatenDto {
            texte,
            zahlen,
            auswahlen,
            eigenschaften,
            ressourcen,
            merkmale: self.merkmale(),
            sonderfertigkeiten: self.sonderfertigkeiten(),
        }
    }

    fn hintergrund(&self, optionen: &DruckoptionenDto) -> Vec<DruckfeldDto<String>> {
        if !optionen.hintergrund {
            return vec![];
        }
        let h = &self.nachweis.held;
        let b = h.biografie.as_ref();
        let mut felder = vec![
            self.direkt(
                "identitaet.hintergrund",
                "Hintergrund",
                text(b.and_then(|b| b.hintergrund.as_ref())),
                "/biografie/hintergrund",
            ),
            self.direkt(
                "hintergrund.motivation",
                "Motivation",
                text(b.and_then(|b| b.motivation.as_ref())),
                "/biografie/motivation",
            ),
            self.direkt(
                "hintergrund.konzept",
                "Konzeptnotizen",
                text(h.konzept.as_ref().and_then(|k| k.notizen.as_ref())),
                "/konzept/notizen",
            ),
        ];
        if let Some(b) = b {
            for (id, antwort) in &b.zwanzig_fragen {
                felder.push(self.direkt(
                    &format!("hintergrund.frage.{id}"),
                    id,
                    text(Some(antwort)),
                    &format!("/biografie/zwanzig_fragen/{id}"),
                ));
            }
        }
        felder.retain(|f| !matches!(f.wert, DruckwertDto::Unbekannt { .. }));
        felder
    }
}

fn luecken() -> Vec<DrucklueckeDto> {
    [
        ("identitaet.stand", "Stand wird noch nicht modelliert."),
        ("identitaet.titel", "Titel wird noch nicht modelliert."),
        (
            "identitaet.geburt",
            "Geburtsdatum wird noch nicht modelliert.",
        ),
        (
            "eigenschaft.so.basiswert",
            "Sozialstatus besitzt keinen getrennten Basiswert.",
        ),
        (
            "eigenschaft.so.modifikatoren",
            "Sozialstatus besitzt keine getrennten Modifikationen.",
        ),
        ("ap.gesamt", "Laufende AP sind keine Erstellungs-AP."),
        (
            "ap.verbraucht",
            "Laufende AP-Ausgaben sind nicht modelliert.",
        ),
        ("ap.guthaben", "Laufendes AP-Guthaben ist nicht modelliert."),
        (
            "ressourcen.aktuell",
            "Aktuelle Ressourcenstände fehlen; ausgegeben werden Maxima.",
        ),
        (
            "kampf.waffen",
            "Waffeninstanzen, Rüstung und tatsächliche Behinderung fehlen.",
        ),
        (
            "besitz.aktuell",
            "Aktueller Besitz und laufendes Vermögen fehlen; Startangaben sind getrennt.",
        ),
    ]
    .into_iter()
    .map(|(id, grund)| DrucklueckeDto {
        feld_id: id.into(),
        grund: grund.into(),
        folgeaufgabe: "DOC-005".into(),
        schreibfeld: true,
    })
    .collect()
}
