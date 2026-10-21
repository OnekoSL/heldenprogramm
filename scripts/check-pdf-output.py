"""Inspect the actual PDF. Visual approval is deliberately a separate step."""
import hashlib
import json
import re
import sys
from collections import Counter
from pathlib import Path
import pymupdf

def digest(data):
    return hashlib.sha256(data).hexdigest()

def normalized(text):
    return re.sub(r"\s+", "", text).replace("\u00ad", "")

def inspect(directory):
    directory = Path(directory)
    report = json.loads((directory / "rendernachweis.json").read_text(encoding="utf-8"))
    pdf_bytes = (directory / "heldendokument.pdf").read_bytes()
    assert digest(pdf_bytes) == report["pdf_sha256"], "PDF checksum differs"
    doc = pymupdf.open(stream=pdf_bytes, filetype="pdf")
    texts = [p.get_text() for p in doc]
    complete = normalized(" ".join(texts))
    tokens = re.findall(r"\w+", " ".join(texts))
    errors = []
    expected_tokens = Counter()

    def retained(text):
        if normalized(text) in complete:
            return True
        cursor = 0
        for word in re.findall(r"\w+", text):
            try:
                cursor = tokens.index(word, cursor) + 1
            except ValueError:
                return False
        return True

    for section in report["layout"]["sections"]:
        for block in section["blocks"]:
            for text in [block["title"], block["paragraph"], *block["headers"], *[c for row in block["rows"] for c in row]]:
                expected_tokens.update(re.findall(r"\w+", text.replace("\u00ad", "")))
                if text and not retained(text):
                    errors.append("Text fehlt: " + text[:120])
    actual_tokens = Counter(re.findall(r"\w+", " ".join(texts).replace("\u00ad", "")))
    for token, count in expected_tokens.items():
        if actual_tokens[token] < count:
            errors.append(f"Textvorkommen fehlen: {token}: {actual_tokens[token]} statt mindestens {count}")
    pages = []
    mm = 72 / 25.4
    for n, page in enumerate(doc):
        width, height = page.rect.width, page.rect.height
        if abs(min(width,height)-595.276)>0.5 or abs(max(width,height)-841.89)>0.5:
            errors.append(f"Seite {n+1}: nicht A4")
        spans = []
        for block in page.get_text("rawdict")["blocks"]:
            for line in block.get("lines",[]):
                for raw in line["spans"]:
                    chars=[c for c in raw["chars"] if c["c"].strip()]
                    if chars:
                        spans.append({**raw,"text":"".join(c["c"] for c in raw["chars"]),"bbox":(min(c["bbox"][0] for c in chars),min(c["bbox"][1] for c in chars),max(c["bbox"][2] for c in chars),max(c["bbox"][3] for c in chars))})
        if not spans:
            errors.append(f"Seite {n+1}: leer")
            continue
        if not any(22*mm-0.5 <= (s["bbox"][1]+s["bbox"][3])/2 <= height-20*mm+0.5 for s in spans):
            errors.append(f"Seite {n+1}: kein beschrifteter Inhalt zwischen Kopf und Fuß")
        left, right = 12*mm, 12*mm
        if report["layout"]["duplex"]:
            left,right = (15*mm,12*mm) if n%2==0 else (12*mm,15*mm)
        for s in spans:
            x0,y0,x1,y1=s["bbox"]
            if s["size"]<8.99: errors.append(f"Seite {n+1}: Schrift kleiner als 9 pt")
            if "NotoSans" not in s["font"]: errors.append(f"Seite {n+1}: fremde Schrift")
            if x0<left-0.5 or x1>width-right+0.5 or y0<12*mm-0.5 or y1>height-12*mm+0.5:
                errors.append(f"Seite {n+1}: Druckrand verletzt ({s['text'][:45]})")
        for font in page.get_fonts(full=True):
            if not doc.extract_font(font[0])[3]: errors.append(f"Seite {n+1}: Schrift nicht eingebettet")
        if f"Seite {n+1}" not in texts[n]: errors.append(f"Seite {n+1}: Seitenzahl fehlt")
        if report["layout"]["draft"] and "ENTWURF" not in texts[n]: errors.append(f"Seite {n+1}: Entwurf nicht markiert")
        pix=page.get_pixmap(matrix=pymupdf.Matrix(1,1),alpha=False)
        pages.append({"page":n+1,"width_pt":round(width,3),"height_pt":round(height,3),"orientation":"portrait" if height>width else "landscape","text_sha256":digest(texts[n].encode()),"pixels_sha256":digest(pix.samples),"minimum_font_pt":min(s["size"] for s in spans)})
    # The four core sections start on distinct pages and remain ordered.
    starts=[]
    for title in ["Stammdaten","Talente","Kampf","Besitz"]:
        candidates=[i for i,t in enumerate(texts) if title in t.splitlines()[:5]]
        if not candidates: errors.append("Kernabschnitt fehlt: "+title)
        else: starts.append(min(candidates))
    if len(starts)==4 and (starts!=sorted(starts) or len(set(starts))!=4): errors.append("Kernabschnittsfolge abweichend")
    section_starts = []
    for section in report["layout"]["sections"]:
        for n, page in enumerate(doc):
            if any(abs(s["size"] - 14) < 0.1 and s["text"] == section["title"]
                   for b in page.get_text("dict")["blocks"] for l in b.get("lines", []) for s in l["spans"]):
                section_starts.append(n)
                break
    if len(section_starts) != len(report["layout"]["sections"]):
        errors.append("Abschnittsüberschrift fehlt")
    for n, text in enumerate(texts):
        if n not in section_starts and "Fortsetzung" not in text:
            errors.append(f"Seite {n+1}: Fortsetzungskennzeichen fehlt")
    result={"version":1,"passed":not errors,"pdf_sha256":digest(pdf_bytes),"pages":pages,"errors":errors}
    (directory/"pdf-pruefung.json").write_text(json.dumps(result,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    (directory/"pdf-text.txt").write_text("\n\f\n".join(texts),encoding="utf-8")
    return result

if __name__=="__main__":
    result=inspect(sys.argv[1])
    print(json.dumps({"pages":len(result["pages"]),"passed":result["passed"],"errors":result["errors"]},ensure_ascii=False))
    sys.exit(0 if result["passed"] else 1)
