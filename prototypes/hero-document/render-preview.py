"""Generate review images only from the PDF actually produced by a renderer."""
import sys
from pathlib import Path
import pymupdf
from PIL import Image, ImageDraw

source, target = map(Path, sys.argv[1:])
target.mkdir(parents=True, exist_ok=True)
pdf = pymupdf.open(source)
for number, page in enumerate(pdf, 1):
    page.get_pixmap(matrix=pymupdf.Matrix(1.5, 1.5), alpha=False).save(target / f"page-{number:02}.png")
for start in range(1, len(pdf)+1, 2):
    images = [Image.open(target / f"page-{n:02}.png") for n in range(start, min(start+2, len(pdf)+1))]
    canvas = Image.new("RGB", (sum(i.width for i in images), max(i.height for i in images)+30), "white")
    draw=ImageDraw.Draw(canvas)
    x=0
    for n, image in enumerate(images, start):
        canvas.paste(image,(x,30))
        draw.text((x+10,8),f"{source.stem}: Seite {n}",fill="black")
        x+=image.width
    canvas.save(target / f"review-{start:02}.png")
