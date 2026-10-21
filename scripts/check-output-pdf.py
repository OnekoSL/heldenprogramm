"""Check selected sections against the actual PDF, independently of layout ordering."""
import hashlib
import json
import re
import sys
from pathlib import Path
import pymupdf

root = Path(sys.argv[1])
names = {"besitz-kampf": ["Besitz", "Kampf"], "talente": ["Talente"]}
results = []
for name, expected in names.items():
    data = (root / f"{name}.pdf").read_bytes()
    proof = json.loads((root / f"{name}.json").read_text(encoding="utf-8"))
    assert hashlib.sha256(data).hexdigest() == proof["pdf_sha256"]
    pdf = pymupdf.open(stream=data, filetype="pdf")
    text = "\n".join(page.get_text() for page in pdf)
    titles = []
    pages = []
    for n, page in enumerate(pdf):
        assert abs(page.rect.width - 595.276) < 0.5
        assert abs(page.rect.height - 841.89) < 0.5
        spans = [s for b in page.get_text("dict")["blocks"]
                 for l in b.get("lines", []) for s in l["spans"] if s["text"].strip()]
        assert spans, "Unbeabsichtigte Leerseite"
        for s in spans:
            assert s["size"] >= 8.99, "Schrift unter 9 pt"
            assert "NotoSans" in s["font"], "Fremde Schrift"
            if abs(s["size"] - 14) < 0.1 and s["text"] in ["Stammdaten", "Talente", "Kampf", "Besitz"]:
                titles.append(s["text"])
        for font in page.get_fonts(full=True):
            assert pdf.extract_font(font[0])[3], "Schrift nicht eingebettet"
        page_text = page.get_text()
        assert f"Seite {n+1}" in page_text
        assert "ENTWURF" in page_text
        # Reordered duplex content must follow the new physical page position.
        left, right = (15, 12) if name == "besitz-kampf" and n % 2 == 0 else (12, 15) if name == "besitz-kampf" else (12, 12)
        # Span boxes can include trailing spaces; inspect non-space character boxes.
        for b in page.get_text("rawdict")["blocks"]:
            for l in b.get("lines", []):
                for s in l["spans"]:
                    for c in s["chars"]:
                        if c["c"].strip():
                            assert c["bbox"][0] >= left * 72 / 25.4 - 0.5
                            assert c["bbox"][2] <= page.rect.width - right * 72 / 25.4 + 0.5
        pages.append({"seite": n+1, "text_sha256": hashlib.sha256(page_text.encode()).hexdigest()})
    assert titles == expected, f"Abschnittsfolge: {titles} statt {expected}"
    assert "Erstellungs-AP" not in text, "Nicht ausgewählte Stammdaten enthalten"
    if name == "talente":
        assert "Erstellungsbudget" not in text
        assert "Talentkampfwerte" not in text
    else:
        assert "Erstellungsbudget" in text
        assert "Talentkampfwerte" in text
    # Every rendered block must retain its complete ordered text, including appendices.
    compact = re.sub(r"\s+", "", text).replace("\u00ad", "")
    for section in proof["layout"]["sections"]:
        for block in section["blocks"]:
            for value in [block["title"], block["paragraph"], *block["headers"], *[c for row in block["rows"] for c in row]]:
                assert re.sub(r"\s+", "", value).replace("\u00ad", "") in compact, value
    (root / f"{name}-text.txt").write_text(text, encoding="utf-8")
    results.append({"profil": name, "abschnitte": titles, "seiten": pages, "pdf_sha256": proof["pdf_sha256"]})
(root / "pdf-pruefung.json").write_text(json.dumps({"version": 1, "bestanden": True, "profile": results}, ensure_ascii=False, indent=2)+"\n", encoding="utf-8")
print("DOC-004: tatsächliche PDF-Texte, Abschnittsfolge, Duplexränder und Schriften geprüft.")
