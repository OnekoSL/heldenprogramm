//! Offline PDF service. No hero state, rule evaluation or application commands.
mod layout;
use heldenprogramm_contracts::Ausgabeabschnitt;
use heldenprogramm_contracts::{HeldendokumentDto, PdfRenderfehlerDto as Fehler, PdfoptionenDto};
pub use layout::{Drucklayout, Feldnachweis};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

const MANIFEST: &str = include_str!("../resources/manifest.json");

#[derive(Clone, Default)]
pub struct PdfAbbruchsignal(Arc<AtomicBool>);
impl PdfAbbruchsignal {
    pub fn abbrechen(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn abgebrochen(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Clone)]
pub struct Rendererressourcen {
    root: PathBuf,
    temp_parent: Option<PathBuf>,
}
impl Rendererressourcen {
    pub fn laden(root: &Path) -> Result<Self, Fehler> {
        let root = root.canonicalize().map_err(|_| Fehler::RessourceFehlt {
            datei: "PDF-Ressourcenverzeichnis".into(),
        })?;
        let result = Self {
            root,
            temp_parent: None,
        };
        result.pruefe()?;
        Ok(result)
    }
    fn pruefe(&self) -> Result<Manifest, Fehler> {
        let bytes = self.lese("manifest.json")?;
        if bytes != MANIFEST.as_bytes() {
            return Err(Fehler::RessourceAbweichend {
                datei: "manifest.json".into(),
            });
        }
        let manifest: Manifest = serde_json::from_str(MANIFEST).expect("versioniertes Manifest");
        for file in &manifest.files {
            if sha(&self.lese(&file.path)?) != file.sha256 {
                return Err(Fehler::RessourceAbweichend {
                    datei: file.path.clone(),
                });
            }
        }
        Ok(manifest)
    }
    fn lese(&self, name: &str) -> Result<Vec<u8>, Fehler> {
        fs::read(self.root.join(name)).map_err(|_| Fehler::RessourceFehlt { datei: name.into() })
    }
}
#[derive(Deserialize)]
struct Manifest {
    layout_version: String,
    typst_version: String,
    files: Vec<Ressource>,
}
#[derive(Deserialize)]
struct Ressource {
    path: String,
    sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfRendernachweis {
    pub version: u8,
    pub druckvertrag: String,
    pub layout_version: String,
    pub typst_version: String,
    pub ressourcen_sha256: String,
    pub eingabe_sha256: String,
    pub pdf_sha256: String,
    pub optionen: PdfoptionenDto,
    pub layout: Drucklayout,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abschnitte: Option<Vec<Ausgabeabschnitt>>,
}
pub struct PdfArtefakt {
    pub bytes: Vec<u8>,
    pub nachweis: PdfRendernachweis,
}

pub fn rendere_heldendokument_pdf(
    dokument: &HeldendokumentDto,
    optionen: &PdfoptionenDto,
    ressourcen: &Rendererressourcen,
    abbruch: &PdfAbbruchsignal,
) -> Result<PdfArtefakt, Fehler> {
    render(
        dokument,
        optionen,
        ressourcen,
        abbruch,
        Duration::from_secs(60),
    )
}

/// Ordered section selection is independent of the version-1 document contract.
pub fn rendere_heldendokument_auswahl_pdf(
    d: &HeldendokumentDto,
    o: &PdfoptionenDto,
    auswahl: &[Ausgabeabschnitt],
    r: &Rendererressourcen,
    a: &PdfAbbruchsignal,
) -> Result<PdfArtefakt, Fehler> {
    if a.abgebrochen() {
        return Err(Fehler::Abgebrochen);
    }
    if d.sprache != "de" {
        return Err(Fehler::Vertragsabweichung {
            detail: "Nur deutsche Druckdatensätze werden unterstützt.".into(),
        });
    }
    let manifest = r.pruefe()?;
    let layout = layout::aufbauen_auswahl(d, o, auswahl)?;
    let mut artefakt = render_layout(d, o, r, a, Duration::from_secs(60), manifest, layout)?;
    artefakt.nachweis.abschnitte = Some(auswahl.to_vec());
    Ok(artefakt)
}

fn render(
    d: &HeldendokumentDto,
    o: &PdfoptionenDto,
    r: &Rendererressourcen,
    a: &PdfAbbruchsignal,
    limit: Duration,
) -> Result<PdfArtefakt, Fehler> {
    if a.abgebrochen() {
        return Err(Fehler::Abgebrochen);
    }
    if d.sprache != "de" {
        return Err(Fehler::Vertragsabweichung {
            detail: "Nur deutsche Druckdatensätze werden unterstützt.".into(),
        });
    }
    let manifest = r.pruefe()?;
    let layout = layout::aufbauen(d, o)?;
    render_layout(d, o, r, a, limit, manifest, layout)
}

fn render_layout(
    d: &HeldendokumentDto,
    o: &PdfoptionenDto,
    r: &Rendererressourcen,
    a: &PdfAbbruchsignal,
    limit: Duration,
    manifest: Manifest,
    layout: Drucklayout,
) -> Result<PdfArtefakt, Fehler> {
    let ranges: Vec<[u32; 2]> = serde_json::from_slice(&r.lese("glyphs.json")?).map_err(|_| {
        Fehler::RessourceAbweichend {
            datei: "glyphs.json".into(),
        }
    })?;
    for text in layout.texte() {
        for c in text.chars() {
            if matches!(c, '\n' | '\r' | '\t') {
                continue;
            }
            if !ranges
                .iter()
                .any(|[start, end]| *start <= c as u32 && c as u32 <= *end)
            {
                return Err(Fehler::ZeichenNichtDarstellbar {
                    zeichen: format!("U+{:04X}", c as u32),
                });
            }
        }
    }
    let mut builder = tempfile::Builder::new();
    builder.prefix("heldenprogramm-pdf-");
    let temp = match &r.temp_parent {
        Some(parent) => builder.tempdir_in(parent),
        None => builder.tempdir(),
    }
    .map_err(|_| Fehler::Dateifehler)?;
    for file in &manifest.files {
        if file.path == "typst.exe" {
            continue;
        }
        let target = temp.path().join(&file.path);
        fs::create_dir_all(target.parent().expect("Ressourcenpfad"))
            .map_err(|_| Fehler::Dateifehler)?;
        fs::copy(r.root.join(&file.path), target).map_err(|_| Fehler::Dateifehler)?;
    }
    fs::write(
        temp.path().join("layout.json"),
        serde_json::to_vec(&layout).map_err(|_| Fehler::Dateifehler)?,
    )
    .map_err(|_| Fehler::Dateifehler)?;
    fs::create_dir(temp.path().join("packages")).map_err(|_| Fehler::Dateifehler)?;
    let errors =
        fs::File::create(temp.path().join("stderr.txt")).map_err(|_| Fehler::Dateifehler)?;
    let mut command = Command::new(r.root.join("typst.exe"));
    command
        .current_dir(temp.path())
        .args([
            "compile",
            "--format",
            "pdf",
            "--pdf-standard",
            "1.7",
            "--ignore-system-fonts",
            "--ignore-embedded-fonts",
            "--creation-timestamp",
            "0",
            "--root",
            ".",
            "--font-path",
            "fonts",
            "--package-path",
            "packages",
            "--package-cache-path",
            "packages",
            "template.typ",
            "document.pdf",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(errors);
    for key in [
        "TYPST_ROOT",
        "TYPST_FONT_PATHS",
        "TYPST_FEATURES",
        "TYPST_PACKAGE_PATH",
        "TYPST_PACKAGE_CACHE_PATH",
        "SOURCE_DATE_EPOCH",
    ] {
        command.env_remove(key);
    }
    let status = run(&mut command, a, limit)?;
    if !status.success() {
        let raw = fs::read_to_string(temp.path().join("stderr.txt")).unwrap_or_default();
        let detail = raw.replace(&temp.path().to_string_lossy().to_string(), "PDF-Auftrag");
        return Err(Fehler::KompilierungFehlgeschlagen {
            detail: detail.chars().take(4000).collect(),
        });
    }
    let bytes = fs::read(temp.path().join("document.pdf")).map_err(|_| Fehler::Dateifehler)?;
    if !bytes.starts_with(b"%PDF-1.7") {
        return Err(Fehler::KompilierungFehlgeschlagen {
            detail: "Keine PDF-1.7-Ausgabe erhalten.".into(),
        });
    }
    let nachweis = PdfRendernachweis {
        version: 1,
        druckvertrag: "1".into(),
        layout_version: manifest.layout_version,
        typst_version: manifest.typst_version,
        ressourcen_sha256: sha(MANIFEST.as_bytes()),
        eingabe_sha256: sha(&serde_json::to_vec(d).map_err(|_| Fehler::Dateifehler)?),
        pdf_sha256: sha(&bytes),
        optionen: o.clone(),
        layout,
        abschnitte: None,
    };
    temp.close().map_err(|_| Fehler::Dateifehler)?;
    Ok(PdfArtefakt { bytes, nachweis })
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
struct Prozess(Child);
impl Drop for Prozess {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn run(
    command: &mut Command,
    a: &PdfAbbruchsignal,
    limit: Duration,
) -> Result<std::process::ExitStatus, Fehler> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = Prozess(command.spawn().map_err(|_| Fehler::StartFehlgeschlagen)?);
    let start = Instant::now();
    loop {
        if a.abgebrochen() {
            return Err(Fehler::Abgebrochen);
        }
        if start.elapsed() >= limit {
            return Err(Fehler::Zeitlimit);
        }
        if let Some(status) = child
            .0
            .try_wait()
            .map_err(|_| Fehler::StartFehlgeschlagen)?
        {
            return Ok(status);
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

#[cfg(test)]
mod tests;
