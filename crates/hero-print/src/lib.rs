//! Windows PDF presentation and explicit native printing; no rule evaluation.
use heldenprogramm_contracts::{AusgabefehlerDto as Fehler, AusgabeseiteDto};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};

#[cfg(windows)]
mod native;
#[cfg(windows)]
pub use native::{drucke, seiten, seitenbild};

pub fn fingerabdruck(path: &Path) -> Result<Option<String>, Fehler> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(format!("{:x}", Sha256::digest(bytes)))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(Fehler::Datei {
            meldung: "Die Zieldatei kann nicht gelesen werden.".into(),
        }),
    }
}

/// Write alongside the destination, verify the confirmed target immediately before replacement.
pub fn speichere_pdf(path: &Path, bytes: &[u8], erwartet: &Option<String>) -> Result<(), Fehler> {
    if !path.is_absolute()
        || path
            .extension()
            .is_none_or(|v| !v.eq_ignore_ascii_case("pdf"))
        || !bytes.starts_with(b"%PDF-")
    {
        return Err(Fehler::Datei {
            meldung: "Ein absoluter PDF-Zielpfad und gültige PDF-Daten sind erforderlich.".into(),
        });
    }
    let io = |_| Fehler::Datei {
        meldung:
            "Die PDF-Datei konnte nicht gespeichert werden. Das bisherige Ziel bleibt erhalten."
                .into(),
    };
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().ok_or_else(|| io(()))?)
        .map_err(|_| io(()))?;
    temp.write_all(bytes).map_err(|_| io(()))?;
    temp.as_file().sync_all().map_err(|_| io(()))?;
    if &fingerabdruck(path)? != erwartet {
        return Err(Fehler::ZieldateiGeaendert);
    }
    if erwartet.is_none() {
        temp.persist_noclobber(path)
            .map_err(|_| Fehler::ZieldateiGeaendert)?;
    } else {
        temp.persist(path).map_err(|_| io(()))?;
    }
    Ok(())
}

pub fn pruefe_seitenauswahl(seiten: &[u32], anzahl: usize, duplex: bool) -> Result<(), Fehler> {
    if seiten.is_empty() || seiten.iter().any(|n| *n == 0 || *n as usize > anzahl) {
        return Err(Fehler::Optionen {
            meldung: "Ungültiger Druckseitenbereich.".into(),
        });
    }
    if duplex
        && seiten
            .iter()
            .enumerate()
            .any(|(i, n)| (*n as usize - 1) % 2 != i % 2)
    {
        return Err(Fehler::Optionen { meldung: "Für Duplex müssen Vorder- und Rückseiten zusammenpassen. Bitte zusammenhängende Bereiche mit ungerader Startseite wählen.".into() });
    }
    Ok(())
}

pub fn pruefe_a4(s: &AusgabeseiteDto) -> Result<(), Fehler> {
    let (kurz, lang) = (s.breite_mm.min(s.hoehe_mm), s.breite_mm.max(s.hoehe_mm));
    if (kurz - 210.0).abs() > 0.5 || (lang - 297.0).abs() > 0.5 {
        return Err(Fehler::Optionen {
            meldung: "Es werden ausschließlich A4-Seiten gedruckt.".into(),
        });
    }
    Ok(())
}

pub fn pruefe_kopien(anzahl: i16, sortiert: bool, duplex_layout: bool) -> Result<(), Fehler> {
    if anzahl < 1 || (anzahl > 1 && duplex_layout && !sortiert) {
        return Err(Fehler::Optionen {
            meldung: "Bitte mindestens eine Kopie wählen. Mehrere Kopien mit Duplexrändern müssen sortiert gedruckt werden, damit die Innenränder passen.".into(),
        });
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn seiten(_: &[u8]) -> Result<Vec<AusgabeseiteDto>, Fehler> {
    Err(Fehler::Windows {
        meldung: "Die PDF-Vorschau benötigt Windows.".into(),
    })
}
#[cfg(not(windows))]
pub fn seitenbild(_: &[u8], _: u32, _: u32) -> Result<Vec<u8>, Fehler> {
    Err(Fehler::Windows {
        meldung: "Die PDF-Vorschau benötigt Windows.".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn datei_wird_nur_nach_passender_bestaetigung_ersetzt() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("bogen.pdf");
        let a = b"%PDF-1.7\nalt";
        let b = b"%PDF-1.7\nneu";
        speichere_pdf(&p, a, &None).unwrap();
        assert_eq!(fs::read(&p).unwrap(), a);
        assert_eq!(speichere_pdf(&p, b, &None), Err(Fehler::ZieldateiGeaendert));
        let fingerprint = fingerabdruck(&p).unwrap();
        speichere_pdf(&p, b, &fingerprint).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b);
        assert_eq!(
            speichere_pdf(&p, a, &fingerprint),
            Err(Fehler::ZieldateiGeaendert)
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    #[test]
    fn duplex_erhaelt_vorder_und_rueckseite() {
        assert!(pruefe_seitenauswahl(&[3, 4, 7, 8], 8, true).is_ok());
        assert!(pruefe_seitenauswahl(&[2, 3], 8, true).is_err());
        assert!(pruefe_seitenauswahl(&[1, 3], 8, true).is_err());
        assert!(pruefe_seitenauswahl(&[2, 3], 8, false).is_ok());
        assert!(pruefe_seitenauswahl(&[0], 8, false).is_err());
        assert!(pruefe_kopien(2, false, true).is_err());
        assert!(pruefe_kopien(2, true, true).is_ok());
        assert!(pruefe_kopien(2, false, false).is_ok());
        assert!(pruefe_kopien(0, true, false).is_err());
    }
}
