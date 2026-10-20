"""DOC-001 artifact check. Requires PyMuPDF; no source rulebooks are read.

Usage: check-pdfs.py fixture.json first.pdf second.pdf report.json
Checks extracted content, geometry, embedding, minimum size and repeated output.
Visual approval is recorded separately; this program cannot grant it.
"""
import hashlib
import json
import re
import sys
from pathlib import Path
import pymupdf


def normalized(text):
    return re.sub(r"\s+", "", text).replace("\u00ad", "")


def inspect(path, fixture):
    doc = pymupdf.open(path)
    complete = normalized("".join(page.get_text() for page in doc))
    tokens = re.findall(r"\w+", " ".join(page.get_text() for page in doc))

    def retained(text):
        if normalized(text) in complete:
            return True
        # Repeated table heads and page footers interrupt a long cell. Its words
        # must still occur in order, including all unique paragraph markers.
        cursor = 0
        for word in re.findall(r"\w+", text):
            try:
                cursor = tokens.index(word, cursor) + 1
            except ValueError:
                return False
        return True
    expected = []
    for section in fixture["sections"]:
        expected += [section["title"], section["subtitle"]]
        for block in section["blocks"]:
            expected += [block["title"], *block["headers"]]
            for row in block["rows"]:
                expected += [c["text"] for c in row if c["state"] == "known"]
    missing = sorted(set(t for t in expected if not retained(t)))
    errors = ["Missing text: " + t[:100] for t in missing]
    pages = []
    for index, page in enumerate(doc):
        width, height = page.rect.width, page.rect.height
        if abs(min(width, height) - 595.276) > 0.5 or abs(max(width, height) - 841.89) > 0.5:
            errors.append(f"Page {index+1}: not A4")
        spans = [s for b in page.get_text("dict")["blocks"] for line in b.get("lines", []) for s in line["spans"] if s["text"].strip()]
        if not spans:
            errors.append(f"Page {index+1}: empty")
        mm = 72 / 25.4
        inside, outside = 15 * mm, 12 * mm
        left, right = (inside, outside) if index % 2 == 0 else (outside, inside)
        for span in spans:
            if span["size"] < 8.98:  # Chromium rounds CSS points by < 0.01 pt.
                errors.append(f"Page {index+1}: font smaller than 9 pt")
            if "NotoSans" not in span["font"]:
                errors.append(f"Page {index+1}: unexpected font {span['font']}")
            x0, y0, x1, y1 = span["bbox"]
            if min(x0, y0) < 0 or x1 > width + 0.5 or y1 > height + 0.5:
                errors.append(f"Page {index+1}: text outside page")
            if x0 < left-0.5 or x1 > width-right+0.5 or y0 < outside-0.5 or y1 > height-outside+0.5:
                errors.append(f"Page {index+1}: text violates print margin")
        if min(s["bbox"][0] for s in spans) > left+6:
            errors.append(f"Page {index+1}: duplex left margin not demonstrated")
        footers = [s for s in spans if "Muster · Seite" in s["text"]]
        if footers:
            headers = [s for s in spans if "Fortsetzungen mit gleichem Kopf" in s["text"]]
            body = [s for s in spans if s not in headers and s not in footers]
            if not headers or min(s["bbox"][1] for s in body) < max(s["bbox"][3] for s in headers) + 2:
                errors.append(f"Page {index+1}: page header touches body")
            if max(s["bbox"][3] for s in body) > min(s["bbox"][1] for s in footers) - 2:
                errors.append(f"Page {index+1}: page footer touches body")
        for font in page.get_fonts(full=True):
            if not doc.extract_font(font[0])[3]:
                errors.append(f"Page {index+1}: font not embedded")
        pixmap = page.get_pixmap(matrix=pymupdf.Matrix(1, 1), alpha=False)
        pages.append({
            "page": index + 1, "width_pt": round(width, 3), "height_pt": round(height, 3),
            "orientation": "portrait" if height > width else "landscape",
            "text_sha256": hashlib.sha256(page.get_text().encode()).hexdigest(),
            "pixels_sha256": hashlib.sha256(pixmap.samples).hexdigest(),
            "minimum_font_pt": min(s["size"] for s in spans),
        })
    if {p["orientation"] for p in pages} != {"portrait", "landscape"}:
        errors.append("Mixed orientation not demonstrated")
    return {"sha256": hashlib.sha256(Path(path).read_bytes()).hexdigest(), "pages": pages, "errors": errors}


if __name__ == "__main__":
    fixture_file, first, second, report_file = sys.argv[1:]
    fixture = json.loads(Path(fixture_file).read_text(encoding="utf-8"))
    a, b = inspect(first, fixture), inspect(second, fixture)
    repeated = a["pages"] == b["pages"]
    report = {"version": 1, "first": a, "second": b, "repeated_page_content": repeated,
              "byte_equal": a["sha256"] == b["sha256"], "passed": not a["errors"] and not b["errors"] and repeated}
    Path(report_file).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"pages": len(a["pages"]), "passed": report["passed"], "byte_equal": report["byte_equal"], "errors": a["errors"] + b["errors"]}, ensure_ascii=False))
    sys.exit(0 if report["passed"] else 1)
