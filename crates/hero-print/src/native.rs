use super::*;
use heldenprogramm_contracts::{AusgabeaktionDto, PdfSeitenprofil};
use heldenprogramm_hero_pdf::PdfAbbruchsignal;
use std::{cell::RefCell, mem::size_of};
use windows::{
    core::{w, PCWSTR},
    Data::Pdf::{PdfDocument, PdfPageRenderOptions},
    Graphics::Imaging::{
        BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat, BitmapTransform, ColorManagementMode,
        ExifOrientationMode,
    },
    Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream},
    Win32::{
        Foundation::{GlobalFree, HGLOBAL, HWND},
        Graphics::Gdi::*,
        Storage::Xps::*,
        System::{Memory::*, WinRT::*},
        UI::Controls::Dialogs::*,
    },
    UI::Color,
};

fn error(e: windows::core::Error) -> Fehler {
    Fehler::Windows {
        meldung: e.to_string(),
    }
}
fn fail(s: &str) -> Fehler {
    Fehler::Windows { meldung: s.into() }
}

struct Apartment;
impl Apartment {
    fn new(sta: bool) -> Result<Self, Fehler> {
        unsafe {
            RoInitialize(if sta {
                RO_INIT_SINGLETHREADED
            } else {
                RO_INIT_MULTITHREADED
            })
            .map_err(error)?;
        }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe {
            RoUninitialize();
        }
    }
}

fn stream(bytes: &[u8]) -> Result<InMemoryRandomAccessStream, Fehler> {
    let s = InMemoryRandomAccessStream::new().map_err(error)?;
    let w = DataWriter::CreateDataWriter(&s).map_err(error)?;
    w.WriteBytes(bytes).map_err(error)?;
    w.StoreAsync().map_err(error)?.join().map_err(error)?;
    w.DetachStream().map_err(error)?;
    s.Seek(0).map_err(error)?;
    Ok(s)
}
fn document(bytes: &[u8]) -> Result<PdfDocument, Fehler> {
    PdfDocument::LoadFromStreamAsync(&stream(bytes)?)
        .map_err(error)?
        .join()
        .map_err(error)
}
fn infos(d: &PdfDocument) -> Result<Vec<AusgabeseiteDto>, Fehler> {
    (0..d.PageCount().map_err(error)?)
        .map(|n| {
            let p = d.GetPage(n).map_err(error)?;
            let s = p.Size().map_err(error)?;
            p.Close().map_err(error)?;
            Ok(AusgabeseiteDto {
                nummer: n + 1,
                breite_mm: s.Width as f64 * 25.4 / 96.0,
                hoehe_mm: s.Height as f64 * 25.4 / 96.0,
            })
        })
        .collect()
}
pub fn seiten(bytes: &[u8]) -> Result<Vec<AusgabeseiteDto>, Fehler> {
    let _apartment = Apartment::new(false)?;
    infos(&document(bytes)?)
}
fn render(d: &PdfDocument, nummer: u32, breite: u32) -> Result<InMemoryRandomAccessStream, Fehler> {
    if nummer == 0 || nummer > d.PageCount().map_err(error)? {
        return Err(fail("Unbekannte PDF-Seite."));
    }
    let p = d.GetPage(nummer - 1).map_err(error)?;
    let o = PdfPageRenderOptions::new().map_err(error)?;
    o.SetDestinationWidth(breite).map_err(error)?;
    o.SetIsIgnoringHighContrast(true).map_err(error)?;
    o.SetBackgroundColor(Color {
        A: 255,
        R: 255,
        G: 255,
        B: 255,
    })
    .map_err(error)?;
    let s = InMemoryRandomAccessStream::new().map_err(error)?;
    p.RenderWithOptionsToStreamAsync(&s, &o)
        .map_err(error)?
        .join()
        .map_err(error)?;
    p.Close().map_err(error)?;
    s.Seek(0).map_err(error)?;
    Ok(s)
}
pub fn seitenbild(bytes: &[u8], nummer: u32, breite: u32) -> Result<Vec<u8>, Fehler> {
    if !(100..=3400).contains(&breite) {
        return Err(fail(
            "Die Vorschaubreite muss zwischen 100 und 3400 Pixel liegen.",
        ));
    }
    let _apartment = Apartment::new(false)?;
    let s = render(&document(bytes)?, nummer, breite)?;
    let len = u32::try_from(s.Size().map_err(error)?)
        .map_err(|_| fail("Das Vorschaubild ist zu groß."))?;
    if len > 32 * 1024 * 1024 {
        return Err(fail("Das Vorschaubild ist zu groß."));
    }
    let reader =
        DataReader::CreateDataReader(&s.GetInputStreamAt(0).map_err(error)?).map_err(error)?;
    reader
        .LoadAsync(len)
        .map_err(error)?
        .join()
        .map_err(error)?;
    let mut data = vec![0; len as usize];
    reader.ReadBytes(&mut data).map_err(error)?;
    Ok(data)
}

struct Printer {
    dialog: PRINTDLGEXW,
}
impl Drop for Printer {
    fn drop(&mut self) {
        unsafe {
            if !self.dialog.hDC.is_invalid() {
                let _ = DeleteDC(self.dialog.hDC);
            }
            if !self.dialog.hDevMode.is_invalid() {
                let _ = GlobalFree(Some(self.dialog.hDevMode));
            }
            if !self.dialog.hDevNames.is_invalid() {
                let _ = GlobalFree(Some(self.dialog.hDevNames));
            }
        }
    }
}
struct GlobalLockGuard(HGLOBAL);
impl Drop for GlobalLockGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = GlobalUnlock(self.0);
        }
    }
}
struct PrintJob {
    dc: HDC,
    finished: bool,
}
impl Drop for PrintJob {
    fn drop(&mut self) {
        if !self.finished {
            unsafe {
                AbortDoc(self.dc);
            }
        }
    }
}
thread_local! { static ABORT: RefCell<Option<PdfAbbruchsignal>> = const { RefCell::new(None) }; }
unsafe extern "system" fn abort_proc(_: HDC, _: i32) -> windows::core::BOOL {
    ABORT
        .with(|s| {
            !s.borrow()
                .as_ref()
                .is_some_and(PdfAbbruchsignal::abgebrochen)
        })
        .into()
}

/// Own STA thread for the native modal dialog; the main window remains its owner.
pub fn drucke(
    bytes: Vec<u8>,
    owner: isize,
    profil: PdfSeitenprofil,
    cancel: PdfAbbruchsignal,
    aktuell: impl Fn() -> bool + Send + 'static,
) -> Result<AusgabeaktionDto, Fehler> {
    std::thread::spawn(move || print(&bytes, owner, profil, &cancel, &aktuell))
        .join()
        .map_err(|_| fail("Der Windows-Druckdienst wurde beendet."))?
}
fn print(
    bytes: &[u8],
    owner: isize,
    profil: PdfSeitenprofil,
    cancel: &PdfAbbruchsignal,
    aktuell: &dyn Fn() -> bool,
) -> Result<AusgabeaktionDto, Fehler> {
    let pages = seiten(bytes)?;
    for p in &pages {
        pruefe_a4(p)?;
    }
    let mut ranges = [PRINTPAGERANGE::default(); 32];
    let mut printer = Printer {
        dialog: PRINTDLGEXW {
            lStructSize: size_of::<PRINTDLGEXW>() as u32,
            hwndOwner: HWND(owner as *mut _),
            Flags: PD_RETURNDC | PD_NOSELECTION | PD_NOCURRENTPAGE | PD_USEDEVMODECOPIESANDCOLLATE,
            nMinPage: 1,
            nMaxPage: pages.len() as u32,
            nCopies: 1,
            nMaxPageRanges: ranges.len() as u32,
            lpPageRanges: ranges.as_mut_ptr(),
            nStartPage: START_PAGE_GENERAL,
            ..Default::default()
        },
    };
    unsafe {
        // The native dialog pumps its STA. Do not synchronously wait for WinRT
        // PDF operations here: their completion needs an unblocked apartment.
        let _dialog_apartment = Apartment::new(true)?;
        PrintDlgExW(&mut printer.dialog).map_err(error)?;
    }
    if printer.dialog.dwResultAction != PD_RESULT_PRINT {
        return Ok(AusgabeaktionDto::Abgebrochen);
    }
    if cancel.abgebrochen() {
        return Err(Fehler::Abgebrochen);
    }
    if !aktuell() {
        return Err(Fehler::Veraltet);
    }
    let selected: Vec<u32> = if printer.dialog.Flags.contains(PD_PAGENUMS) {
        if printer.dialog.nPageRanges as usize > ranges.len()
            || ranges[..printer.dialog.nPageRanges as usize]
                .iter()
                .any(|r| {
                    r.nFromPage == 0 || r.nFromPage > r.nToPage || r.nToPage > pages.len() as u32
                })
        {
            return Err(fail("Ungültiger Druckseitenbereich."));
        }
        ranges[..printer.dialog.nPageRanges as usize]
            .iter()
            .flat_map(|r| r.nFromPage..=r.nToPage)
            .collect()
    } else {
        (1..=pages.len() as u32).collect()
    };
    pruefe_seitenauswahl(&selected, pages.len(), profil == PdfSeitenprofil::Duplex)?;
    unsafe {
        let mode = GlobalLock(printer.dialog.hDevMode) as *mut DEVMODEW;
        if mode.is_null() {
            return Err(fail("Der Drucker liefert keine Seiteneinstellungen."));
        }
        let _lock = GlobalLockGuard(printer.dialog.hDevMode);
        let copies = if (*mode).dmFields.contains(DM_COPIES) {
            (*mode).Anonymous1.Anonymous1.dmCopies
        } else {
            printer.dialog.nCopies as i16
        };
        let collated = (*mode).dmFields.contains(DM_COLLATE) && (*mode).dmCollate == DMCOLLATE_TRUE;
        pruefe_kopien(copies, collated, profil == PdfSeitenprofil::Duplex)?;
    }
    spool_bytes(bytes, &selected, &mut printer, cancel, aktuell, None)
}

fn spool_bytes(
    bytes: &[u8],
    selected: &[u32],
    printer: &mut Printer,
    cancel: &PdfAbbruchsignal,
    aktuell: &dyn Fn() -> bool,
    output: Option<&[u16]>,
) -> Result<AusgabeaktionDto, Fehler> {
    let _pdf_apartment = Apartment::new(false)?;
    let doc = document(bytes)?;
    let pages = infos(&doc)?;
    spool(&doc, &pages, selected, printer, cancel, aktuell, output)
}

fn spool(
    doc: &PdfDocument,
    pages: &[AusgabeseiteDto],
    selected: &[u32],
    printer: &mut Printer,
    cancel: &PdfAbbruchsignal,
    aktuell: &dyn Fn() -> bool,
    output: Option<&[u16]>,
) -> Result<AusgabeaktionDto, Fehler> {
    unsafe {
        let mode = GlobalLock(printer.dialog.hDevMode) as *mut DEVMODEW;
        if mode.is_null() {
            return Err(fail("Der Drucker liefert keine Seiteneinstellungen."));
        }
        let _lock = GlobalLockGuard(printer.dialog.hDevMode);
        if (*mode).Anonymous1.Anonymous1.dmPaperSize != DMPAPER_A4 as i16 {
            return Err(fail(
                "Bitte im Druckdialog A4 auswählen. Es wird nicht automatisch verkleinert.",
            ));
        }
        if (*mode).dmFields.contains(DM_SCALE) && (*mode).Anonymous1.Anonymous1.dmScale != 100 {
            return Err(fail("Bitte im Druckdialog 100 % Skalierung einstellen."));
        }
        if (*mode).dmFields.contains(DM_NUP) && (*mode).Anonymous2.dmNup != DMNUP_ONEUP {
            return Err(fail("Bitte eine Dokumentseite pro Blattseite einstellen."));
        }
        // Driver owns copies/collation. The application emits each selected page exactly once.
        let first = &pages[(selected[0] - 1) as usize];
        (*mode).dmFields |= DM_ORIENTATION;
        (*mode).Anonymous1.Anonymous1.dmOrientation = if first.breite_mm > first.hoehe_mm {
            DMORIENT_LANDSCAPE as i16
        } else {
            DMORIENT_PORTRAIT as i16
        };
        let dc = ResetDCW(printer.dialog.hDC, mode);
        if dc.is_invalid() {
            return Err(fail("Die Druckerausrichtung konnte nicht gesetzt werden."));
        }
        printer.dialog.hDC = dc;
        ABORT.with(|s| *s.borrow_mut() = Some(cancel.clone()));
        if SetAbortProc(dc, Some(abort_proc)) <= 0 {
            return Err(fail("Der Druckabbruch konnte nicht eingerichtet werden."));
        }
        let info = DOCINFOW {
            cbSize: size_of::<DOCINFOW>() as i32,
            lpszDocName: w!("Heldenprogramm – Heldendokument"),
            lpszOutput: output.map(|v| PCWSTR(v.as_ptr())).unwrap_or(PCWSTR::null()),
            ..Default::default()
        };
        if StartDocW(dc, &info) <= 0 {
            return Err(fail("Der Druckauftrag konnte nicht gestartet werden."));
        }
        let mut job = PrintJob {
            dc,
            finished: false,
        };
        for &n in selected {
            if cancel.abgebrochen() {
                return Err(Fehler::Abgebrochen);
            }
            if !aktuell() {
                return Err(Fehler::Veraltet);
            }
            let p = &pages[(n - 1) as usize];
            (*mode).Anonymous1.Anonymous1.dmOrientation = if p.breite_mm > p.hoehe_mm {
                DMORIENT_LANDSCAPE as i16
            } else {
                DMORIENT_PORTRAIT as i16
            };
            let dc = ResetDCW(printer.dialog.hDC, mode);
            if dc.is_invalid() {
                return Err(fail(
                    "Der Drucker unterstützt den Ausrichtungswechsel nicht.",
                ));
            }
            printer.dialog.hDC = dc;
            job.dc = dc;
            if SetAbortProc(dc, Some(abort_proc)) <= 0 {
                return Err(fail("Der Druckabbruch konnte nicht eingerichtet werden."));
            }
            let dx = GetDeviceCaps(Some(dc), LOGPIXELSX);
            let dy = GetDeviceCaps(Some(dc), LOGPIXELSY);
            let ox = GetDeviceCaps(Some(dc), PHYSICALOFFSETX);
            let oy = GetDeviceCaps(Some(dc), PHYSICALOFFSETY);
            let pw = GetDeviceCaps(Some(dc), PHYSICALWIDTH);
            let ph = GetDeviceCaps(Some(dc), PHYSICALHEIGHT);
            let rw = GetDeviceCaps(Some(dc), HORZRES);
            let rh = GetDeviceCaps(Some(dc), VERTRES);
            if dx <= 0
                || dy <= 0
                || ox.max(pw - rw - ox) as f64 * 25.4 / dx as f64 > 12.0
                || oy.max(ph - rh - oy) as f64 * 25.4 / dy as f64 > 12.0
            {
                return Err(fail(
                    "Der bedruckbare Bereich reicht für die Dokumentränder nicht aus.",
                ));
            }
            if (pw as f64 * 25.4 / dx as f64 - p.breite_mm).abs() > 2.0
                || (ph as f64 * 25.4 / dy as f64 - p.hoehe_mm).abs() > 2.0
            {
                return Err(fail(
                    "Die tatsächliche Druckerseite entspricht nicht dem A4-Dokument.",
                ));
            }
            let image = render(doc, n, (p.breite_mm / 25.4 * 600.0).round() as u32)?;
            let decoder = BitmapDecoder::CreateAsync(&image)
                .map_err(error)?
                .join()
                .map_err(error)?;
            let width = (p.breite_mm / 25.4 * 600.0).round() as u32;
            let height = (p.hoehe_mm / 25.4 * 600.0).round() as u32;
            let transform = BitmapTransform::new().map_err(error)?;
            transform.SetScaledWidth(width).map_err(error)?;
            transform.SetScaledHeight(height).map_err(error)?;
            let pixels = decoder
                .GetPixelDataTransformedAsync(
                    BitmapPixelFormat::Bgra8,
                    BitmapAlphaMode::Ignore,
                    &transform,
                    ExifOrientationMode::IgnoreExifOrientation,
                    ColorManagementMode::DoNotColorManage,
                )
                .map_err(error)?
                .join()
                .map_err(error)?
                .DetachPixelData()
                .map_err(error)?;
            if cancel.abgebrochen() {
                return Err(Fehler::Abgebrochen);
            }
            if !aktuell() {
                return Err(Fehler::Veraltet);
            }
            let bitmap = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    biHeight: -(height as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            if StartPage(dc) <= 0 {
                return Err(fail("Eine Druckseite konnte nicht begonnen werden."));
            }
            let result = StretchDIBits(
                dc,
                -ox,
                -oy,
                (p.breite_mm / 25.4 * dx as f64).round() as i32,
                (p.hoehe_mm / 25.4 * dy as f64).round() as i32,
                0,
                0,
                width as i32,
                height as i32,
                Some(pixels.as_ptr().cast()),
                &bitmap,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            if result <= 0 || EndPage(dc) <= 0 {
                return Err(fail("Eine Druckseite konnte nicht übertragen werden."));
            }
        }
        if EndDoc(job.dc) <= 0 {
            return Err(fail("Der Druckauftrag konnte nicht abgeschlossen werden."));
        }
        job.finished = true;
    }
    Ok(AusgabeaktionDto::AnWindowsUebergeben)
}

#[cfg(test)]
mod tests {
    use super::*;
    // Exercises the production spooler only against the named virtual PDF printer.
    // Native-dialog acceptance remains separate and cannot be inferred from this test.
    #[test]
    fn microsoft_pdf_druckt_tatsaechliche_pdf_seite_in_originalgroesse() {
        let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.cache/doc003/referenz/heldendokument.pdf");
        let bytes = fs::read(input).expect("Zuerst pnpm docs:pdf:check ausführen");
        assert!(!seiten(&bytes).unwrap().is_empty());
        // Same MTA -> scoped STA dialog -> MTA sequence as production. Keeping
        // the STA alive during PDF work used to hang before the first page.
        {
            let _dialog_apartment = Apartment::new(true).unwrap();
        }
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("druck.pdf");
        let output: Vec<u16> = path
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(Some(0))
            .collect();
        unsafe {
            let mem = GlobalAlloc(GHND, size_of::<DEVMODEW>()).unwrap();
            let mode = GlobalLock(mem) as *mut DEVMODEW;
            *mode = DEVMODEW::default();
            (*mode).dmSize = size_of::<DEVMODEW>() as u16;
            (*mode).dmFields = DM_PAPERSIZE | DM_ORIENTATION | DM_COPIES | DM_SCALE;
            (*mode).Anonymous1.Anonymous1.dmPaperSize = DMPAPER_A4 as i16;
            (*mode).Anonymous1.Anonymous1.dmOrientation = DMORIENT_PORTRAIT as i16;
            (*mode).Anonymous1.Anonymous1.dmCopies = 1;
            (*mode).Anonymous1.Anonymous1.dmScale = 100;
            let dc = CreateDCW(
                w!("WINSPOOL"),
                w!("Microsoft Print to PDF"),
                PCWSTR::null(),
                Some(mode),
            );
            let _ = GlobalUnlock(mem);
            let mut printer = Printer {
                dialog: PRINTDLGEXW {
                    hDC: dc,
                    hDevMode: mem,
                    ..Default::default()
                },
            };
            assert!(
                !dc.is_invalid(),
                "Microsoft Print to PDF muss installiert sein"
            );
            assert_eq!(
                spool_bytes(
                    &bytes,
                    &[1],
                    &mut printer,
                    &PdfAbbruchsignal::default(),
                    &|| true,
                    Some(&output)
                )
                .unwrap(),
                AusgabeaktionDto::AnWindowsUebergeben
            );
        }
        let printed = fs::read(&path).unwrap();
        let info = seiten(&printed).unwrap();
        assert_eq!(info.len(), 1);
        pruefe_a4(&info[0]).unwrap();
        if let Some(out) = std::env::var_os("HELDENPROGRAMM_OUTPUT_QA_DIR") {
            let out = std::path::PathBuf::from(out);
            fs::create_dir_all(&out).unwrap();
            fs::write(out.join("windows-spool.pdf"), printed).unwrap();
        }
    }
}
