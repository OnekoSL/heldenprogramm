use std::{
    fmt,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use heldenprogramm_hero_file::{
    lade_heldendatei, serialisiere_heldendatei, GeladeneHeldendatei, Heldendatei, Heldendateifehler,
};
use sha2::{Digest, Sha256};
use tempfile::Builder;

pub const MAX_HELDENDATEI_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dateifingerabdruck([u8; 32]);

impl Dateifingerabdruck {
    pub fn aus_bytes(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    pub fn als_hex(&self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeleseneHeldendatei {
    pub geladen: GeladeneHeldendatei,
    pub fingerabdruck: Dateifingerabdruck,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GespeicherteHeldendatei {
    pub fingerabdruck: Dateifingerabdruck,
    pub sicherung_angelegt: bool,
}

#[derive(Debug)]
pub enum Heldenspeicherfehler {
    PfadNichtAbsolut,
    EndungUngueltig,
    ElternverzeichnisFehlt,
    DateiFehlt,
    ZielExistiert,
    KeineRegulaereDatei,
    DateiZuGross { groesse: u64, maximum: u64 },
    Lesen(io::Error),
    Heldendatei(Heldendateifehler),
    ZielNichtGueltig(Heldendateifehler),
    ExternGeaendert,
    Serialisierung(Heldendateifehler),
    Temporaerdatei(io::Error),
    Schreiben(io::Error),
    Synchronisieren(io::Error),
    AtomarerAustausch(io::Error),
}

impl fmt::Display for Heldenspeicherfehler {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PfadNichtAbsolut => formatter.write_str("Heldendateipfad muss absolut sein"),
            Self::EndungUngueltig => {
                formatter.write_str("Heldendateipfad muss auf .held.json enden")
            }
            Self::ElternverzeichnisFehlt => {
                formatter.write_str("Elternverzeichnis der Heldendatei existiert nicht")
            }
            Self::DateiFehlt => formatter.write_str("Heldendatei existiert nicht"),
            Self::ZielExistiert => {
                formatter.write_str("Für den Regelpaketwechsel ist eine neue Datei erforderlich")
            }
            Self::KeineRegulaereDatei => {
                formatter.write_str("Heldendateipfad verweist nicht auf eine reguläre Datei")
            }
            Self::DateiZuGross { groesse, maximum } => write!(
                formatter,
                "Heldendatei ist mit {groesse} Bytes größer als das Limit von {maximum} Bytes"
            ),
            Self::Lesen(error) => write!(
                formatter,
                "Heldendatei konnte nicht gelesen werden: {error}"
            ),
            Self::Heldendatei(error) => write!(formatter, "Heldendatei ist ungültig: {error}"),
            Self::ZielNichtGueltig(error) => write!(
                formatter,
                "Vorhandenes Speicherziel ist keine gültige Heldendatei: {error}"
            ),
            Self::ExternGeaendert => formatter
                .write_str("Heldendatei wurde seit dem Öffnen außerhalb der Anwendung verändert"),
            Self::Serialisierung(error) => {
                write!(
                    formatter,
                    "Heldendatei konnte nicht serialisiert werden: {error}"
                )
            }
            Self::Temporaerdatei(error) => write!(
                formatter,
                "Temporäre Heldendatei konnte nicht angelegt werden: {error}"
            ),
            Self::Schreiben(error) => {
                write!(
                    formatter,
                    "Heldendatei konnte nicht geschrieben werden: {error}"
                )
            }
            Self::Synchronisieren(error) => write!(
                formatter,
                "Heldendatei konnte nicht auf den Datenträger synchronisiert werden: {error}"
            ),
            Self::AtomarerAustausch(error) => {
                write!(
                    formatter,
                    "Heldendatei konnte nicht atomar ersetzt werden: {error}"
                )
            }
        }
    }
}

impl std::error::Error for Heldenspeicherfehler {}

pub fn sicherungspfad(pfad: &Path) -> PathBuf {
    let mut name = pfad.as_os_str().to_os_string();
    name.push(".bak");
    PathBuf::from(name)
}

pub fn lade_heldendatei_von_pfad(pfad: &Path) -> Result<GeleseneHeldendatei, Heldenspeicherfehler> {
    pruefe_heldendateipfad(pfad)?;
    lade_datei(pfad)
}

pub fn lade_sicherung_von_pfad(
    ursprungspfad: &Path,
) -> Result<GeleseneHeldendatei, Heldenspeicherfehler> {
    pruefe_heldendateipfad(ursprungspfad)?;
    lade_datei(&sicherungspfad(ursprungspfad))
}

fn pruefe_groesse(groesse: u64) -> Result<(), Heldenspeicherfehler> {
    if groesse > MAX_HELDENDATEI_BYTES {
        return Err(Heldenspeicherfehler::DateiZuGross {
            groesse,
            maximum: MAX_HELDENDATEI_BYTES,
        });
    }
    Ok(())
}

fn lade_datei(pfad: &Path) -> Result<GeleseneHeldendatei, Heldenspeicherfehler> {
    let metadata = fs::metadata(pfad).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            Heldenspeicherfehler::DateiFehlt
        } else {
            Heldenspeicherfehler::Lesen(error)
        }
    })?;
    if !metadata.is_file() {
        return Err(Heldenspeicherfehler::KeineRegulaereDatei);
    }
    pruefe_groesse(metadata.len())?;

    let datei = File::open(pfad).map_err(Heldenspeicherfehler::Lesen)?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    datei
        .take(MAX_HELDENDATEI_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(Heldenspeicherfehler::Lesen)?;
    pruefe_groesse(bytes.len() as u64)?;

    let geladen = lade_heldendatei(&bytes).map_err(Heldenspeicherfehler::Heldendatei)?;
    Ok(GeleseneHeldendatei {
        geladen,
        fingerabdruck: Dateifingerabdruck::aus_bytes(&bytes),
    })
}

pub fn speichere_heldendatei_atomar(
    pfad: &Path,
    dokument: &Heldendatei,
    erwarteter_fingerabdruck: Option<&Dateifingerabdruck>,
) -> Result<GespeicherteHeldendatei, Heldenspeicherfehler> {
    speichere_mit_hook(pfad, dokument, erwarteter_fingerabdruck, |_| Ok(()))
}

/// Veröffentlicht eine neue Datei atomar, ohne ein inzwischen entstandenes
/// Speicherziel zu überschreiben. Ein vorheriges exists() genügt dafür nicht.
pub fn speichere_neue_heldendatei_atomar(
    pfad: &Path,
    dokument: &Heldendatei,
) -> Result<GespeicherteHeldendatei, Heldenspeicherfehler> {
    pruefe_heldendateipfad(pfad)?;
    let parent = pfad
        .parent()
        .filter(|p| p.is_dir())
        .ok_or(Heldenspeicherfehler::ElternverzeichnisFehlt)?;
    let (temporaer, fingerabdruck) = schreibe_temporaer(parent, dokument, |_| Ok(()))?;
    temporaer.persist_noclobber(pfad).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            Heldenspeicherfehler::ZielExistiert
        } else {
            Heldenspeicherfehler::AtomarerAustausch(error.error)
        }
    })?;
    Ok(GespeicherteHeldendatei {
        fingerabdruck,
        sicherung_angelegt: false,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Speicherphase {
    TemporaerdateiAngelegt,
    Geschrieben,
    Synchronisiert,
    VorAustausch,
}

fn schreibe_temporaer(
    parent: &Path,
    dokument: &Heldendatei,
    mut hook: impl FnMut(Speicherphase) -> io::Result<()>,
) -> Result<(tempfile::NamedTempFile, Dateifingerabdruck), Heldenspeicherfehler> {
    let bytes = serialisiere_heldendatei(dokument).map_err(Heldenspeicherfehler::Serialisierung)?;
    pruefe_groesse(bytes.len() as u64)?;
    let fingerabdruck = Dateifingerabdruck::aus_bytes(&bytes);
    let mut temporaer = Builder::new()
        .prefix(".heldenprogramm-")
        .suffix(".held.json.tmp")
        .tempfile_in(parent)
        .map_err(Heldenspeicherfehler::Temporaerdatei)?;
    hook(Speicherphase::TemporaerdateiAngelegt).map_err(Heldenspeicherfehler::Schreiben)?;
    temporaer
        .write_all(&bytes)
        .map_err(Heldenspeicherfehler::Schreiben)?;
    hook(Speicherphase::Geschrieben).map_err(Heldenspeicherfehler::Schreiben)?;
    temporaer
        .as_file()
        .sync_all()
        .map_err(Heldenspeicherfehler::Synchronisieren)?;
    hook(Speicherphase::Synchronisiert).map_err(Heldenspeicherfehler::Synchronisieren)?;
    Ok((temporaer, fingerabdruck))
}

fn speichere_mit_hook<F>(
    pfad: &Path,
    dokument: &Heldendatei,
    erwarteter_fingerabdruck: Option<&Dateifingerabdruck>,
    mut hook: F,
) -> Result<GespeicherteHeldendatei, Heldenspeicherfehler>
where
    F: FnMut(Speicherphase) -> io::Result<()>,
{
    pruefe_heldendateipfad(pfad)?;
    let parent = pfad
        .parent()
        .filter(|parent| parent.is_dir())
        .ok_or(Heldenspeicherfehler::ElternverzeichnisFehlt)?;
    let vorhanden = pfad.exists();
    if vorhanden {
        let gelesen = lade_datei(pfad).map_err(|error| match error {
            Heldenspeicherfehler::Heldendatei(error) => {
                Heldenspeicherfehler::ZielNichtGueltig(error)
            }
            anderer => anderer,
        })?;
        if erwarteter_fingerabdruck.is_some_and(|erwartet| erwartet != &gelesen.fingerabdruck) {
            return Err(Heldenspeicherfehler::ExternGeaendert);
        }
    } else if erwarteter_fingerabdruck.is_some() {
        return Err(Heldenspeicherfehler::ExternGeaendert);
    }

    let (temporaer, fingerabdruck) = schreibe_temporaer(parent, dokument, &mut hook)?;
    let mut temporaer = temporaer.into_temp_path();
    hook(Speicherphase::VorAustausch).map_err(Heldenspeicherfehler::AtomarerAustausch)?;

    atomar_ersetzen(&temporaer, pfad, vorhanden)?;
    temporaer.disable_cleanup(true);

    Ok(GespeicherteHeldendatei {
        fingerabdruck,
        sicherung_angelegt: vorhanden,
    })
}

fn pruefe_heldendateipfad(pfad: &Path) -> Result<(), Heldenspeicherfehler> {
    if !pfad.is_absolute() {
        return Err(Heldenspeicherfehler::PfadNichtAbsolut);
    }
    let name = pfad
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !name.ends_with(".held.json") {
        return Err(Heldenspeicherfehler::EndungUngueltig);
    }
    Ok(())
}

#[cfg(windows)]
fn atomar_ersetzen(
    temporaer: &Path,
    ziel: &Path,
    vorhanden: bool,
) -> Result<(), Heldenspeicherfehler> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, ReplaceFileW, MOVEFILE_WRITE_THROUGH, REPLACE_FILE_FLAGS,
    };

    fn breit(pfad: &Path) -> Vec<u16> {
        pfad.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    let temporaer_breit = breit(temporaer);
    let ziel_breit = breit(ziel);
    let erfolgreich = unsafe {
        if vorhanden {
            let sicherung_breit = breit(&sicherungspfad(ziel));
            ReplaceFileW(
                ziel_breit.as_ptr(),
                temporaer_breit.as_ptr(),
                sicherung_breit.as_ptr(),
                0 as REPLACE_FILE_FLAGS,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        } else {
            MoveFileExW(
                temporaer_breit.as_ptr(),
                ziel_breit.as_ptr(),
                MOVEFILE_WRITE_THROUGH,
            )
        }
    };
    if erfolgreich == 0 {
        Err(Heldenspeicherfehler::AtomarerAustausch(
            io::Error::last_os_error(),
        ))
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn atomar_ersetzen(
    temporaer: &Path,
    ziel: &Path,
    vorhanden: bool,
) -> Result<(), Heldenspeicherfehler> {
    if vorhanden {
        let sicherung = sicherungspfad(ziel);
        let sicherung_temp = ziel.with_extension("held.json.bak.tmp");
        fs::copy(ziel, &sicherung_temp).map_err(Heldenspeicherfehler::AtomarerAustausch)?;
        fs::rename(temporaer, ziel).map_err(Heldenspeicherfehler::AtomarerAustausch)?;
        fs::rename(sicherung_temp, sicherung).map_err(Heldenspeicherfehler::AtomarerAustausch)
    } else {
        fs::rename(temporaer, ziel).map_err(Heldenspeicherfehler::AtomarerAustausch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;

    const V3: &[u8] = include_bytes!("../../hero-file/tests/fixtures/aktuell-v3.held.json");

    fn dokument() -> Heldendatei {
        lade_heldendatei(V3).expect("gültiges Fixture").dokument
    }

    #[test]
    fn beide_speicherwege_beachten_die_lesegrenze_vor_dem_schreiben() {
        let temp = tempfile::tempdir().unwrap();
        let pfad = temp.path().join("grenze.held.json");
        let neu = temp.path().join("neu.held.json");
        let json = std::str::from_utf8(V3).unwrap().replace(
            r#""biografie": null"#,
            r#""biografie": {"name":"","aussehen":null,"hintergrund":null,"motivation":null,"zwanzig_fragen":{}}"#,
        );
        let mut d = lade_heldendatei(json.as_bytes()).unwrap().dokument;
        let rest = MAX_HELDENDATEI_BYTES as usize - serialisiere_heldendatei(&d).unwrap().len();
        d.heldenentwurf_mut()
            .unwrap()
            .biografie
            .as_mut()
            .unwrap()
            .name = "a".repeat(rest);
        fs::write(&pfad, V3).unwrap();
        let grenze = speichere_heldendatei_atomar(&pfad, &d, None).unwrap();
        assert_eq!(fs::metadata(&pfad).unwrap().len(), MAX_HELDENDATEI_BYTES);
        assert_eq!(
            lade_heldendatei_von_pfad(&pfad).unwrap().fingerabdruck,
            grenze.fingerabdruck
        );
        d.heldenentwurf_mut()
            .unwrap()
            .biografie
            .as_mut()
            .unwrap()
            .name
            .push('b');
        for ergebnis in [
            speichere_heldendatei_atomar(&pfad, &d, Some(&grenze.fingerabdruck)),
            speichere_neue_heldendatei_atomar(&neu, &d),
        ] {
            assert!(
                matches!(ergebnis, Err(Heldenspeicherfehler::DateiZuGross {groesse, ..}) if groesse == MAX_HELDENDATEI_BYTES+1)
            );
        }
        assert!(!neu.exists());
        assert_eq!(fs::read(sicherungspfad(&pfad)).unwrap(), V3);
        assert_eq!(
            lade_heldendatei_von_pfad(&pfad).unwrap().fingerabdruck,
            grenze.fingerabdruck
        );
    }

    #[test]
    fn first_save_and_load_are_deterministic() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("Änne Held.held.json");
        let result = speichere_heldendatei_atomar(&path, &dokument(), None).unwrap();
        assert!(!result.sicherung_angelegt);
        assert!(!sicherungspfad(&path).exists());
        let loaded = lade_heldendatei_von_pfad(&path).unwrap();
        assert_eq!(loaded.fingerabdruck, result.fingerabdruck);
        assert_eq!(loaded.geladen.dokument, dokument());
    }

    #[test]
    fn neue_datei_ueberschreibt_weder_held_noch_fremde_datei() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("Paketwechsel.held.json");
        let dokument = dokument();
        let ergebnis = speichere_neue_heldendatei_atomar(&path, &dokument).unwrap();
        assert_eq!(
            lade_heldendatei_von_pfad(&path).unwrap().fingerabdruck,
            ergebnis.fingerabdruck
        );
        let original = fs::read(&path).unwrap();
        assert!(matches!(
            speichere_neue_heldendatei_atomar(&path, &dokument),
            Err(Heldenspeicherfehler::ZielExistiert)
        ));
        assert_eq!(fs::read(&path).unwrap(), original);
        fs::write(&path, b"fremde datei").unwrap();
        assert!(matches!(
            speichere_neue_heldendatei_atomar(&path, &dokument),
            Err(Heldenspeicherfehler::ZielExistiert)
        ));
        assert_eq!(fs::read(&path).unwrap(), b"fremde datei");
        assert!(!sicherungspfad(&path).exists());
    }

    #[test]
    fn overwrite_keeps_exactly_the_immediately_previous_valid_file() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("held.held.json");
        fs::write(&path, V3).unwrap();
        let original = fs::read(&path).unwrap();
        let mut changed = dokument();
        changed.heldenentwurf_mut().unwrap().gp_konto.saldo = 109;
        let first = speichere_heldendatei_atomar(&path, &changed, None).unwrap();
        assert!(first.sicherung_angelegt);
        assert_eq!(fs::read(sicherungspfad(&path)).unwrap(), original);

        let previous = fs::read(&path).unwrap();
        changed.heldenentwurf_mut().unwrap().gp_konto.saldo = 108;
        speichere_heldendatei_atomar(&path, &changed, None).unwrap();
        assert_eq!(fs::read(sicherungspfad(&path)).unwrap(), previous);
    }

    #[test]
    fn damaged_target_is_never_overwritten() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("held.held.json");
        fs::write(&path, b"kaputt").unwrap();
        let error = speichere_heldendatei_atomar(&path, &dokument(), None).unwrap_err();
        assert!(matches!(error, Heldenspeicherfehler::ZielNichtGueltig(_)));
        assert_eq!(fs::read(&path).unwrap(), b"kaputt");
        assert!(!sicherungspfad(&path).exists());
    }

    #[test]
    fn external_change_is_detected() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("held.held.json");
        fs::write(&path, V3).unwrap();
        let loaded = lade_heldendatei_von_pfad(&path).unwrap();
        let mut changed = dokument();
        changed.heldenentwurf_mut().unwrap().gp_konto.saldo = 107;
        let external = serialisiere_heldendatei(&changed).unwrap();
        fs::write(&path, &external).unwrap();

        let error = speichere_heldendatei_atomar(&path, &dokument(), Some(&loaded.fingerabdruck))
            .unwrap_err();
        assert!(matches!(error, Heldenspeicherfehler::ExternGeaendert));
        assert_eq!(fs::read(&path).unwrap(), external);
    }

    #[test]
    fn injected_failures_leave_target_and_backup_untouched() {
        for phase in [
            Speicherphase::TemporaerdateiAngelegt,
            Speicherphase::Geschrieben,
            Speicherphase::Synchronisiert,
            Speicherphase::VorAustausch,
        ] {
            let temp = tempfile::tempdir().unwrap();
            let path = temp.path().join("held.held.json");
            let backup = sicherungspfad(&path);
            fs::write(&path, V3).unwrap();
            fs::write(&backup, b"vorherige sicherung").unwrap();
            let error = speichere_mit_hook(&path, &dokument(), None, |current| {
                if current == phase {
                    Err(io::Error::other("simulierter Abbruch"))
                } else {
                    Ok(())
                }
            })
            .unwrap_err();
            assert!(matches!(
                error,
                Heldenspeicherfehler::Schreiben(_)
                    | Heldenspeicherfehler::Synchronisieren(_)
                    | Heldenspeicherfehler::AtomarerAustausch(_)
            ));
            assert_eq!(fs::read(&path).unwrap(), V3);
            assert_eq!(fs::read(&backup).unwrap(), b"vorherige sicherung");
            assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 2);
        }
    }

    #[test]
    fn path_and_size_limits_are_enforced() {
        assert!(matches!(
            lade_heldendatei_von_pfad(Path::new("relative.held.json")),
            Err(Heldenspeicherfehler::PfadNichtAbsolut)
        ));
        let temp = tempfile::tempdir().unwrap();
        let wrong = temp.path().join("held.json");
        assert!(matches!(
            speichere_heldendatei_atomar(&wrong, &dokument(), None),
            Err(Heldenspeicherfehler::EndungUngueltig)
        ));
        let huge = temp.path().join("gross.held.json");
        let file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&huge)
            .unwrap();
        file.set_len(MAX_HELDENDATEI_BYTES + 1).unwrap();
        assert!(matches!(
            lade_heldendatei_von_pfad(&huge),
            Err(Heldenspeicherfehler::DateiZuGross { .. })
        ));
    }
}
