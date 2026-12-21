use heldenprogramm_contracts::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feldnachweis {
    pub id: String,
    pub zeile: String,
    pub abschnitt: String,
    pub status: String,
    pub text: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drucklayout {
    pub header: String,
    pub draft: bool,
    pub duplex: bool,
    pub sections: Vec<Abschnitt>,
    pub felder: Vec<Feldnachweis>,
}
impl Drucklayout {
    pub(crate) fn texte(&self) -> Vec<&str> {
        let mut texts = vec![self.header.as_str()];
        for s in &self.sections {
            texts.push(&s.title);
            for b in &s.blocks {
                texts.extend([b.title.as_str(), b.paragraph.as_str()]);
                texts.extend(b.headers.iter().map(String::as_str));
                texts.extend(b.rows.iter().flatten().map(String::as_str));
            }
        }
        texts
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Abschnitt {
    pub title: String,
    pub landscape: bool,
    pub blocks: Vec<Block>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub title: String,
    pub paragraph: String,
    pub headers: Vec<String>,
    pub widths: Vec<u8>,
    pub rows: Vec<Vec<String>>,
    pub writing: u8,
    #[serde(default)]
    pub drawing: bool,
}
fn table(title: &str, headers: &[&str], widths: &[u8], rows: Vec<Vec<String>>) -> Block {
    Block {
        title: title.into(),
        paragraph: String::new(),
        headers: headers.iter().map(|s| (*s).into()).collect(),
        widths: widths.to_vec(),
        rows,
        writing: 0,
        drawing: false,
    }
}
fn writing(title: &str, paragraph: &str, lines: u8) -> Block {
    Block {
        title: title.into(),
        paragraph: paragraph.into(),
        headers: vec![],
        widths: vec![],
        rows: vec![],
        writing: lines,
        drawing: false,
    }
}
fn section(title: &str) -> Abschnitt {
    Abschnitt {
        title: title.into(),
        landscape: false,
        blocks: vec![],
    }
}

trait Anzeige {
    fn anzeige(&self) -> String;
}
macro_rules! simple { ($($t:ty),*) => { $(impl Anzeige for $t {fn anzeige(&self)->String { display(&serde_json::to_value(self).expect("Druckwert")) }})* }; }
simple!(
    String,
    bool,
    Fachzahl,
    i32,
    u16,
    u32,
    Vec<Wertbeitrag>,
    DruckprobeDto,
    EffektiveBehinderung
);
impl Anzeige for Steigerungsspalte {
    fn anzeige(&self) -> String {
        match self {
            Self::APlus => "A+",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
        }
        .into()
    }
}
impl Anzeige for Sprachrolle {
    fn anzeige(&self) -> String {
        match self {
            Self::Muttersprache => "Muttersprache",
            Self::Zweitsprache => "Zweitsprache",
            Self::Lehrsprache => "Lehrsprache",
            Self::Weitere => "Weitere Sprache",
        }
        .into()
    }
}

#[derive(Default)]
struct Bau {
    felder: Vec<Feldnachweis>,
    hinweise: Vec<(String, Vec<String>)>,
    quellen: Vec<(String, Vec<String>)>,
    abschnitt: String,
}
fn add(items: &mut Vec<(String, Vec<String>)>, text: String, label: String) -> usize {
    let n = items
        .iter()
        .position(|(s, _)| *s == text)
        .unwrap_or_else(|| {
            items.push((text, vec![]));
            items.len() - 1
        });
    if !items[n].1.contains(&label) {
        items[n].1.push(label);
    }
    n + 1
}
impl Bau {
    fn field<T: Anzeige>(&mut self, row: &str, f: &DruckfeldDto<T>) -> String {
        let label = format!("{}: {}", self.abschnitt, f.beschriftung);
        let (status, mut text) = match &f.wert {
            DruckwertDto::Bekannt { wert } => ("bekannt", wert.anzeige()),
            DruckwertDto::Vorlaeufig { wert, hinweise } => {
                let mut refs = Vec::new();
                for h in hinweise {
                    let reference =
                        format!("[{}]", add(&mut self.hinweise, h.clone(), label.clone()));
                    if !refs.contains(&reference) {
                        refs.push(reference);
                    }
                }
                let refs = refs.join(" ");
                ("vorlaeufig", format!("{}* {refs}", wert.anzeige()))
            }
            DruckwertDto::Unbekannt { grund } => (
                "unbekannt",
                format!(
                    "? [{}]",
                    add(&mut self.hinweise, grund.clone(), label.clone())
                ),
            ),
            DruckwertDto::NichtAnwendbar { .. } => ("nicht-anwendbar", "entfällt".into()),
        };
        if matches!(
            f.wert,
            DruckwertDto::Bekannt { .. } | DruckwertDto::Vorlaeufig { .. }
        ) {
            if let Some(e) = &f.einheit {
                let unit = match e {
                    Druckeinheit::Punkte => "",
                    Druckeinheit::Gp => "GP",
                    Druckeinheit::Ap => "AP",
                    Druckeinheit::Jahre => "Jahre",
                    Druckeinheit::Zentimeter => "cm",
                    Druckeinheit::Stein => "Stein",
                    Druckeinheit::Silbertaler => "Silbertaler",
                    Druckeinheit::Stueck => "Stück",
                    Druckeinheit::SchrittProAktion => "Schritt/Aktion",
                };
                if !unit.is_empty() {
                    text.push(' ');
                    text.push_str(unit);
                }
            }
        }
        for h in &f.herkunft {
            for q in &h.quellen {
                add(&mut self.quellen, quelle(q), label.clone());
            }
        }
        self.felder.push(Feldnachweis {
            id: f.id.clone(),
            zeile: row.into(),
            abschnitt: self.abschnitt.clone(),
            status: status.into(),
            text: text.clone(),
        });
        text
    }
    fn werte(&mut self, title: &str, rows: &[DruckwertezeileDto]) -> Block {
        table(
            title,
            &["Wert", "Basis", "Beiträge", "Ergebnis"],
            &[32, 15, 38, 20],
            rows.iter()
                .map(|r| {
                    vec![
                        r.beschriftung.clone(),
                        self.field(&r.id, &r.basiswert),
                        self.field(&r.id, &r.modifikatoren),
                        self.field(&r.id, &r.endwert),
                    ]
                })
                .collect(),
        )
    }
    fn besitz(&mut self, title: &str, rows: &[DruckbesitzzeileDto]) -> Block {
        let rows = rows
            .iter()
            .map(|r| {
                vec![
                    self.field(&r.id, &r.name),
                    self.field(&r.id, &r.anzahl),
                    self.field(&r.id, &r.gesamtpreis),
                    r.notiz.clone().unwrap_or_default(),
                ]
            })
            .collect();
        table(
            title,
            &["Gegenstand", "Anzahl", "Preis / Betrag", "Notiz"],
            &[40, 16, 25, 30],
            rows,
        )
    }
}

fn display(v: &Value) -> String {
    match v {
        Value::Null => "entfällt".into(),
        Value::Bool(v) => if *v { "ja" } else { "nein" }.into(),
        Value::Number(v) => v.to_string().trim_end_matches(".0").replace('.', ","),
        Value::String(v) => v.clone(),
        Value::Array(values) => {
            if values.is_empty() {
                "keine".into()
            } else {
                values.iter().map(display).collect::<Vec<_>>().join("; ")
            }
        }
        Value::Object(v) => {
            if v.contains_key("ursprung_id") {
                return format!(
                    "{}: {}",
                    wort(v["art"].as_str().unwrap()),
                    display(&v["wert"])
                );
            }
            match v.get("art").and_then(Value::as_str) {
                Some("keine") => "keine".into(),
                Some("linear") => format!("{} × BE - {}", v["faktor"], v["freibetrag"]),
                Some("eigenschaften") => v["eigenschaften"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_uppercase())
                    .collect::<Vec<_>>()
                    .join("/"),
                Some("ritualabhaengig") => "ritualabhängig".into(),
                Some("boolean") => display(&v["wert"]),
                Some("stufe") => format!("Stufe {}", display(&v["wert"])),
                Some("integer" | "spezialisierung") => display(&v["wert"]),
                _ => v
                    .iter()
                    .map(|(k, v)| format!("{}: {}", wort(k), display(v)))
                    .collect::<Vec<_>>()
                    .join("; "),
            }
        }
    }
}
fn wort(s: &str) -> String {
    match s {
        "a-plus" => "A+",
        "a" => "A",
        "b" => "B",
        "c" => "C",
        "d" => "D",
        "e" => "E",
        "f" => "F",
        "g" => "G",
        "h" => "H",
        "rasse" => "Rasse",
        "kultur" => "Kultur",
        "profession" => "Profession",
        "vorteil" => "Vorteil",
        "nachteil" => "Nachteil",
        "sonderfertigkeit" => "Sonderfertigkeit",
        "regel" => "Regel",
        "manuell" => "Manuell",
        "muttersprache" => "Muttersprache",
        "zweitsprache" => "Zweitsprache",
        "lehrsprache" => "Lehrsprache",
        "weitere" => "Weitere Sprache",
        _ => s,
    }
    .into()
}
fn quelle(q: &Quellenreferenz) -> String {
    let page = |v: &Vec<Seitenbereich>| {
        v.iter()
            .map(|p| {
                if p.von == p.bis {
                    p.von.to_string()
                } else {
                    format!("{}–{}", p.von, p.bis)
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut s = q.quelle_id.as_str().to_owned();
    if !q.buchseiten.is_empty() {
        s.push_str(&format!(", Buchseite {}", page(&q.buchseiten)));
    }
    if !q.pdf_seiten.is_empty() {
        s.push_str(&format!(", PDF-Seite {}", page(&q.pdf_seiten)));
    }
    if let Some(h) = &q.hinweis {
        if !h.starts_with("Engine-Registry:") {
            s.push_str(&format!("; {h}"));
        }
    }
    s
}
fn gruppe(g: Druckfertigkeitsgruppe) -> &'static str {
    match g {
        Druckfertigkeitsgruppe::Gaben => "Gaben",
        Druckfertigkeitsgruppe::Kampf => "Kampftalente",
        Druckfertigkeitsgruppe::Koerper => "Körperliche Talente",
        Druckfertigkeitsgruppe::Gesellschaft => "Gesellschaft",
        Druckfertigkeitsgruppe::Natur => "Natur",
        Druckfertigkeitsgruppe::Wissen => "Wissen",
        Druckfertigkeitsgruppe::Handwerk => "Handwerk",
        Druckfertigkeitsgruppe::Sprache => "Sprachen",
        Druckfertigkeitsgruppe::Schrift => "Schriften",
        Druckfertigkeitsgruppe::UebernatuerlicheBegabung => "Übernatürliche Begabungen",
        Druckfertigkeitsgruppe::Ritualkenntnis => "Ritualkenntnisse",
        Druckfertigkeitsgruppe::Liturgiekenntnis => "Liturgiekenntnisse",
        Druckfertigkeitsgruppe::Ungeklaert => "Ungeklärte Fertigkeiten",
    }
}
fn known_text(f: &DruckfeldDto<String>) -> Option<&str> {
    match &f.wert {
        DruckwertDto::Bekannt { wert } | DruckwertDto::Vorlaeufig { wert, .. } => Some(wert),
        _ => None,
    }
}

pub(crate) fn aufbauen(
    d: &HeldendokumentDto,
    o: &PdfoptionenDto,
) -> Result<Drucklayout, PdfRenderfehlerDto> {
    aufbauen_auswahl(d, o, &Ausgabeabschnitt::ALLE)
}

pub(crate) fn aufbauen_auswahl(
    d: &HeldendokumentDto,
    o: &PdfoptionenDto,
    auswahl: &[Ausgabeabschnitt],
) -> Result<Drucklayout, PdfRenderfehlerDto> {
    if auswahl.is_empty()
        || auswahl
            .iter()
            .enumerate()
            .any(|(i, s)| auswahl[..i].contains(s))
    {
        return Err(PdfRenderfehlerDto::Vertragsabweichung {
            detail: "Ungültige Abschnittsauswahl.".into(),
        });
    }
    let mut b = Bau::default();
    let mut sections = Vec::new();
    if auswahl.contains(&Ausgabeabschnitt::Stammdaten) {
        let mut s = section("Stammdaten");
        b.abschnitt = s.title.clone();
        let mut person = Vec::new();
        for f in &d.stammdaten.texte {
            if f.id == "ausgabe.datum" && d.optionen.ausgabedatum.is_none() {
                continue;
            }
            person.push(vec![f.beschriftung.clone(), b.field(&f.id, f)]);
        }
        for f in &d.stammdaten.auswahlen {
            let mut value = b.field(&f.id, &f.name);
            for v in &f.varianten {
                value.push_str(&format!("\nVariante: {}", b.field(&f.id, v)));
            }
            if let Some(g) = f.grund {
                value.push_str(&format!(
                    "\n{}",
                    match g {
                        WeitereProfessionsgrund::Veteran => "Veteran",
                        WeitereProfessionsgrund::BreitgefaecherteBildung =>
                            "Breitgefächerte Bildung",
                    }
                ));
            }
            person.push(vec![f.name.beschriftung.clone(), value]);
        }
        let zahlen: Vec<_> = d
            .stammdaten
            .zahlen
            .iter()
            .map(|f| vec![f.beschriftung.clone(), b.field(&f.id, f)])
            .collect();
        let paired = (0..person.len().max(zahlen.len()))
            .map(|n| {
                let mut row = person
                    .get(n)
                    .cloned()
                    .unwrap_or_else(|| vec![String::new(), String::new()]);
                row.extend(
                    zahlen
                        .get(n)
                        .cloned()
                        .unwrap_or_else(|| vec![String::new(), String::new()]),
                );
                row
            })
            .collect();
        s.blocks.push(table(
            "Person, Herkunft und Erstellung",
            &["Angabe", "Eintrag", "Angabe", "Wert"],
            &[19, 32, 28, 21],
            paired,
        ));
        s.blocks
            .push(b.werte("Eigenschaften", &d.stammdaten.eigenschaften));
        s.blocks
            .push(b.werte("Ressourcenmaxima und Basiswerte", &d.stammdaten.ressourcen));
        s.blocks.push(table(
            "Vor- und Nachteile",
            &["Art", "Bezeichnung", "Ausprägung"],
            &[20, 55, 25],
            d.stammdaten
                .merkmale
                .iter()
                .map(|m| {
                    vec![
                        match m.art {
                            Merkmalsart::Vorteil => "Vorteil",
                            Merkmalsart::Nachteil => "Nachteil",
                        }
                        .into(),
                        format!(
                            "{}{}",
                            b.field(&m.id, &m.name),
                            if m.magisch { " (magisch)" } else { "" }
                        ),
                        display(&serde_json::to_value(&m.auspraegung).unwrap()),
                    ]
                })
                .collect(),
        ));
        if d.schreibbereiche.iter().any(|id| id == "identitaet.bild") {
            let title = "Bild / Zeichen / Wappen";
            s.blocks.push(Block {
                drawing: true,
                ..writing(title, "", 0)
            });
            b.felder.push(Feldnachweis {
                id: "identitaet.bild".into(),
                zeile: "identitaet.bild".into(),
                abschnitt: s.title.clone(),
                status: "luecke".into(),
                text: title.into(),
            });
        }
        sections.push(s);
    }
    if auswahl.contains(&Ausgabeabschnitt::Talente) {
        let mut s = section("Talente");
        b.abschnitt = s.title.clone();
        s.blocks.push(writing("Fertigkeiten", "B = Basistalent. Angegeben sind Talentwerte; tatsächliche Behinderung und Waffenwerte sind darin nicht vorweggenommen.",0));
        let mut start = 0;
        while start < d.talente.len() {
            let g = d.talente[start].gruppe;
            let end = start
                + d.talente[start..]
                    .iter()
                    .take_while(|t| t.gruppe == g)
                    .count();
            let rows = d.talente[start..end]
                .iter()
                .map(|t| {
                    let mut name = b.field(&t.id, &t.name);
                    if t.basis_talent {
                        name.push_str(" (B)");
                    }
                    let extra = if matches!(
                        g,
                        Druckfertigkeitsgruppe::Sprache | Druckfertigkeitsgruppe::Schrift
                    ) {
                        let mut e = format!("Komplexität: {}", b.field(&t.id, &t.komplexitaet));
                        {
                            e.push_str(&format!("\n{}", b.field(&t.id, &t.sprachrolle)));
                        }
                        e
                    } else {
                        b.field(&t.id, &t.behinderungsregel)
                    };
                    vec![
                        name,
                        b.field(&t.id, &t.probe),
                        b.field(&t.id, &t.spalte),
                        b.field(&t.id, &t.wert),
                        extra,
                    ]
                })
                .collect();
            s.blocks.push(table(
                gruppe(g),
                &["Fertigkeit", "Probe", "Spalte", "Wert", "BE / Zusatz"],
                &[37, 22, 10, 12, 24],
                rows,
            ));
            start = end;
        }
        if let Some(zauber) = &d.zauber {
            for (haus, titel) in [(true, "Hauszauber"), (false, "Weitere Zauber")] {
                let rows = zauber
                    .iter()
                    .filter(|z| z.hauszauber == haus)
                    .map(|z| {
                        vec![
                            b.field(&z.id, &z.name),
                            b.field(&z.id, &z.repraesentation),
                            b.field(&z.id, &z.probe),
                            b.field(&z.id, &z.spalte),
                            b.field(&z.id, &z.wert),
                        ]
                    })
                    .collect::<Vec<_>>();
                if !rows.is_empty() {
                    s.blocks.push(table(
                        titel,
                        &["Zauber", "Repräsentation", "Probe", "Spalte", "ZfW"],
                        &[38, 23, 22, 12, 10],
                        rows,
                    ));
                }
            }
        }
        s.blocks.push(table(
            "Erworbene Sonderfertigkeiten",
            &["Bezeichnung / Variante", "Kategorie", "Einsetzbar"],
            &[60, 20, 20],
            d.stammdaten
                .sonderfertigkeiten
                .iter()
                .map(|sf| {
                    let mut name = b.field(&sf.id, &sf.name);
                    if let Some(v) = &sf.variante {
                        // Manche Katalognamen enthalten die gewählte Variante
                        // bereits. Abweichende Werte und Hinweise bleiben sichtbar.
                        let variante = b.field(&sf.id, v);
                        if !matches!(v.wert, DruckwertDto::Bekannt { .. })
                            || !name.ends_with(&format!(" ({variante})"))
                        {
                            name.push('\n');
                            name.push_str(&variante);
                        }
                    }
                    vec![
                        name,
                        sf.kategorie
                            .as_ref()
                            .map(|v| display(&serde_json::to_value(v).unwrap()).replace('-', " "))
                            .unwrap_or_else(|| "nicht bekannt".into()),
                        b.field(&sf.id, &sf.einsetzbar),
                    ]
                })
                .collect(),
        ));
        s.blocks.push(writing("Eigene Ergänzungen", "", 3));
        sections.push(s);
    }
    if auswahl.contains(&Ausgabeabschnitt::Kampf) {
        let mut s = section("Kampf");
        b.abschnitt = s.title.clone();
        let basis: Vec<_> = d
            .stammdaten
            .ressourcen
            .iter()
            .filter(|r| {
                [
                    "basis.at",
                    "basis.pa",
                    "basis.fk",
                    "basis.ini",
                    "basis.wunde",
                    "basis.gs",
                ]
                .contains(&r.id.as_str())
            })
            .cloned()
            .collect();
        s.blocks.push(b.werte("Basiswerte", &basis));
        for (modus, titel, spalten, breiten) in [
            (
                Kampfmodus::Nahkampf,
                "Talentkampfwerte: Nahkampf",
                &["Talent", "TaW", "AT-Anteil", "PA-Anteil", "AT", "PA"][..],
                &[38, 10, 13, 13, 13, 13][..],
            ),
            (
                Kampfmodus::Fernkampf,
                "Talentkampfwerte: Fernkampf",
                &["Talent", "TaW", "FK"][..],
                &[70, 15, 15][..],
            ),
            (
                Kampfmodus::ReineAttacke,
                "Talentkampfwerte: Reine Attacke",
                &["Talent", "TaW", "AT"][..],
                &[70, 15, 15][..],
            ),
        ] {
            let zeilen = d
                .kampf
                .iter()
                .filter(|k| k.modus == modus)
                .map(|k| {
                    let mut zeile = vec![b.field(&k.id, &k.name), b.field(&k.id, &k.talentwert)];
                    match modus {
                        Kampfmodus::Nahkampf => zeile.extend([
                            b.field(&k.id, &k.at_anteil),
                            b.field(&k.id, &k.pa_anteil),
                            b.field(&k.id, &k.attacke),
                            b.field(&k.id, &k.parade),
                        ]),
                        Kampfmodus::Fernkampf => zeile.push(b.field(&k.id, &k.fernkampf)),
                        Kampfmodus::ReineAttacke => zeile.push(b.field(&k.id, &k.attacke)),
                    }
                    zeile
                })
                .collect::<Vec<_>>();
            if modus != Kampfmodus::ReineAttacke || !zeilen.is_empty() {
                s.blocks.push(table(titel, spalten, breiten, zeilen));
            }
        }
        s.blocks.push(writing("Waffen, Rüstung und tatsächliche Behinderung","Handschriftliche Einträge. Individuelle Ausrüstungszustände sind noch nicht erfasst; die Talentkampfwerte ersetzen keine Waffenwerte.",4));
        s.blocks.push(writing("Aktuelle Ressourcen und Kampfnotizen","Aktuelle Lebens-, Ausdauer-, Astral- und Karmapunkte sind nicht erfasst. Die Stammdaten nennen ausschließlich Maxima.",3));
        sections.push(s);
    }
    if auswahl.contains(&Ausgabeabschnitt::Besitz) {
        let mut s = section("Besitz");
        b.abschnitt = s.title.clone();
        s.blocks.push(table(
            "Erstellungsbudget",
            &["Angabe", "Betrag"],
            &[65, 35],
            d.besitz
                .startbudget
                .iter()
                .map(|f| vec![f.beschriftung.clone(), b.field(&f.id, f)])
                .collect(),
        ));
        s.blocks.push(b.besitz(
            "Startausrüstung aus der Profession",
            &d.besitz.startausruestung,
        ));
        s.blocks
            .push(b.besitz("Einkaufsliste bei Erstellung", &d.besitz.einkaufsliste));
        s.blocks.push(b.besitz(
            "Besonderer Besitz bei Erstellung",
            &d.besitz.besonderer_besitz,
        ));
        s.blocks.push(writing("Laufender Besitz und Vermögen","Handschriftliche Einträge. Startangaben sind kein bestätigter aktueller Bestand und kein laufender Kontostand.",5));
        s.blocks.push(writing("Notizen", "", 3));
        sections.push(s);
    }
    sections.sort_by_key(|s| auswahl.iter().position(|a| a.titel() == s.title).unwrap());
    if d.optionen.hintergrund && !d.hintergrund.is_empty() {
        let mut s = section("Hintergrund");
        b.abschnitt = s.title.clone();
        for f in &d.hintergrund {
            s.blocks
                .push(writing(&f.beschriftung, &b.field(&f.id, f), 0));
        }
        sections.push(s);
    }
    b.abschnitt = "Hinweise".into();
    for h in &d.hinweise {
        add(
            &mut b.hinweise,
            h.meldung.clone(),
            "Gesamter Entwurf".into(),
        );
    }
    for gap in &d.luecken {
        let bereich = match gap.feld_id.as_str() {
            "ressourcen.aktuell" | "kampf.waffen" => Ausgabeabschnitt::Kampf,
            "besitz.aktuell" => Ausgabeabschnitt::Besitz,
            _ => Ausgabeabschnitt::Stammdaten,
        };
        if !auswahl.contains(&bereich) {
            continue;
        }

        let label = match gap.feld_id.as_str() {
            "identitaet.stand" => "Stand",
            "identitaet.titel" => "Titel",
            "identitaet.geburt" => "Geburtsdatum",
            "eigenschaft.so.basiswert" => "Sozialstatus: Basis",
            "eigenschaft.so.modifikatoren" => "Sozialstatus: Beiträge",
            "ap.gesamt" => "Laufende AP gesamt",
            "ap.verbraucht" => "Laufende AP verbraucht",
            "ap.guthaben" => "Laufendes AP-Guthaben",
            "ressourcen.aktuell" => "Aktuelle Ressourcen",
            "kampf.waffen" => "Waffen und Rüstung",
            "besitz.aktuell" => "Aktueller Besitz",
            _ => {
                return Err(PdfRenderfehlerDto::Vertragsabweichung {
                    detail: "Unbekannte Datenlücke im Druckvertrag.".into(),
                })
            }
        };
        let n = add(&mut b.hinweise, gap.grund.clone(), label.into());
        b.felder.push(Feldnachweis {
            id: gap.feld_id.clone(),
            zeile: gap.feld_id.clone(),
            abschnitt: "Hinweise".into(),
            status: "luecke".into(),
            text: format!("[{n}] {}", gap.grund),
        });
    }
    let mut s = section("Hinweise");
    s.blocks.push(writing("Zeichen und Datenstand","0 = bekannter Wert; ? = unbekannt; * = vorläufig; entfällt = nicht anwendbar. Schreibflächen sind keine bestätigten Werte.",0));
    for (n, (text, labels)) in b.hinweise.iter().enumerate() {
        s.blocks.push(writing(
            &format!("[{}] {}", n + 1, labels.join("; ")),
            text,
            0,
        ));
    }
    let mut info = format!(
        "Druckvertrag 1 · Layout 1 · Regelpaket {}",
        d.regelpaket.paket_version.as_str()
    );
    if let Some(date) = &d.optionen.ausgabedatum {
        info.push_str(&format!("\nAusgabedatum: {date}"));
    }
    s.blocks.push(writing("Dokumentstand", &info, 0));
    sections.push(s);
    if o.quellenanhang && !b.quellen.is_empty() {
        let mut s = section("Quellennachweise");
        for (text, labels) in &b.quellen {
            s.blocks.push(writing(&labels.join("; "), text, 0));
        }
        sections.push(s);
    }
    let name = d
        .stammdaten
        .texte
        .iter()
        .find(|f| f.id == "identitaet.name")
        .and_then(known_text)
        .unwrap_or("Unbenannter Entwurf");
    let header = if name.chars().count() > 45 {
        format!("{}...", name.chars().take(42).collect::<String>())
    } else {
        name.into()
    };
    Ok(Drucklayout {
        header,
        draft: d.entwurf,
        duplex: o.seitenprofil == PdfSeitenprofil::Duplex,
        sections,
        felder: b.felder,
    })
}
