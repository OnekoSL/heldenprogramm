#[path = "../../hero-document/tests/common/mod.rs"]
mod common;
use heldenprogramm_contracts::*;
use heldenprogramm_hero_document::projiziere_heldendokument;
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("Ausgabeverzeichnis fehlt")?,
    );
    fs::create_dir_all(&output)?;
    let p = common::paket();
    let mut h = common::vollstaendiger_held(&p);
    h.id = serde_json::from_str("\"01900000-0000-7000-8000-000000000003\"")?;
    let project = |h| {
        projiziere_heldendokument(
            &Heldendatei::neu(h, &p.manifest).unwrap(),
            &p,
            &DruckoptionenDto::default(),
        )
        .unwrap()
    };
    let save = |name: &str, d: &HeldendokumentDto| {
        fs::write(
            output.join(format!("{name}.json")),
            serde_json::to_vec_pretty(d).unwrap(),
        )
    };
    let d = project(h.clone());
    save("referenz", &d)?;
    let mut empty = Heldenentwurf::neu(p.manifest.regelversion.clone(), common::profil());
    empty.id = h.id.clone();
    save("entwurf", &project(empty))?;
    h.eigenschaften = None;
    save("fehlende-grundlagen", &project(h))?;
    let mut long = d.clone();
    long.stammdaten.texte[0].wert = DruckwertDto::Bekannt {
        wert: "Änne von den Sieben Brücken und den weit entfernten Küsten des Nordens".into(),
    };
    let original = long.talente[0].clone();
    for n in 0..80 {
        let mut row = original.clone();
        row.id = format!("qa-{n}");
        row.name.wert = DruckwertDto::Bekannt {
            wert: format!("Zusatzfertigkeit {n:03}"),
        };
        long.talente.push(row);
    }
    long.optionen.hintergrund = true;
    long.hintergrund=vec![DruckfeldDto{id:"hintergrund.konzept".into(),beschriftung:"Langtext und Sonderzeichen".into(),einheit:None,wert:DruckwertDto::Bekannt{wert:(0..70).map(|n|format!("Absatz {n:03}: Äpfel, Öl, Grüße, Größe und Füße. #include(\"fremd.typ\") ist hier nur Text. Eine Reise mit vielen Beobachtungen und Erinnerungen.\n\n")).collect()},herkunft:vec![],schreibfeld:false}];
    long.besitz.einkaufsliste.push(DruckbesitzzeileDto {
        id:"qa-ueberlange-tabellenzeile".into(),
        name:DruckfeldDto{id:"einkauf.name".into(),beschriftung:"Gegenstand".into(),einheit:None,wert:DruckwertDto::Bekannt{wert:(0..28).map(|n|format!("Zellenabsatz {n:03}: Ein sehr ausführlich beschriebener Gegenstand mit allen Einzelheiten. Dieser Eintrag läuft über mehr als eine Seite.\n\n")).collect()},herkunft:vec![],schreibfeld:false},
        anzahl:DruckfeldDto{id:"einkauf.anzahl".into(),beschriftung:"Anzahl".into(),einheit:None,wert:DruckwertDto::Bekannt{wert:1},herkunft:vec![],schreibfeld:false},
        gesamtpreis:DruckfeldDto{id:"einkauf.preis".into(),beschriftung:"Preis".into(),einheit:Some(Druckeinheit::Silbertaler),wert:DruckwertDto::Bekannt{wert:Fachzahl::neu(0.0)?},herkunft:vec![],schreibfeld:false},notiz:None,
    });
    save("langtext", &long)?;
    let mut invalid = d.clone();
    invalid.entwurf = true;
    invalid.stammdaten.zahlen[0].wert = DruckwertDto::Vorlaeufig {
        wert: Fachzahl::neu(999.0)?,
        hinweise: vec!["Neutraler Testwert überschreitet eine Grenze.".into()],
    };
    save("vorlaeufig", &invalid)?;
    save("duplex", &d)?;
    save("quellen", &d)?;
    let mut gabe = d.clone();
    let mut row = gabe.talente[0].clone();
    row.id = "qa-neutrale-gabe".into();
    row.gruppe = Druckfertigkeitsgruppe::Gaben;
    row.name.id = "gaben.name".into();
    row.name.wert = DruckwertDto::Bekannt {
        wert: "Neutrale Gabe".into(),
    };
    row.wert.id = "gaben.wert".into();
    row.wert.wert = DruckwertDto::Bekannt { wert: 0 };
    gabe.talente.insert(0, row);
    save("gaben", &gabe)?;
    println!("Acht neutrale Druckdatensätze erzeugt.");
    Ok(())
}
