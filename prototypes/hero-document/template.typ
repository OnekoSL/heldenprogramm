#let data = json(sys.inputs.at("fixture"))
#set text(font: "Noto Sans", size: 10pt, lang: "de")
#set par(justify: false, leading: 0.5em)
#set document(title: data.title, author: "Heldenprogramm - neutrale Layoutprobe", date: none)
#let value(cell) = {
  if cell.state == "known" { cell.text }
  else if cell.state == "unknown" { "nicht bekannt" }
  else if cell.state == "not-applicable" { "entfällt" }
  else { "________________" }
}
#for (index, section) in data.sections.enumerate() {
  if index > 0 { pagebreak() }
  set page(
    paper: "a4",
    flipped: section.orientation == "landscape",
    margin: (inside: 15mm, outside: 12mm, top: 22mm, bottom: 20mm),
    binding: left,
    header-ascent: 4mm,
    footer-descent: 2mm,
    header: text(size: 9pt)[#data.hero · #section.title · Fortsetzungen mit gleichem Kopf],
    footer: align(right)[#text(size: 9pt)[Muster · Seite #context counter(page).display("1")]],
  )
  heading(level: 1, section.title)
  text(size: 10pt, section.subtitle)
  v(4mm)
  for block in section.blocks {
    heading(level: 2, block.title)
    set text(size: 9pt)
    table(
      columns: block.widths.map(w => w * 1mm),
      inset: (x: 1.5mm, y: 1.5mm),
      stroke: 0.35pt + luma(160),
      fill: none,
      table.header(repeat: true, ..block.headers.map(h => text(weight: "bold", h))),
      ..block.rows.flatten().map(c => table.cell(breakable: true, value(c))),
    )
    v(3mm)
  }
}
