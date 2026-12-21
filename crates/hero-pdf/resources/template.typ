#let data = json("layout.json")
#set text(font: "Noto Sans", size: 10pt, lang: "de", fallback: false)
#set par(justify: false, leading: 0.45em)
#set document(title: "Heldendokument", author: "Heldenprogramm", date: none)
#set heading(numbering: none)
#show heading.where(level: 1): set text(size: 14pt)
#show heading.where(level: 2): set text(size: 11pt)
#for (n, section) in data.sections.enumerate() {
  if n > 0 { pagebreak() }
  let anchor = label("section-" + str(n))
  set page(paper: "a4", flipped: section.landscape,
    margin: if data.duplex { (inside: 15mm, outside: 12mm, top: 22mm, bottom: 20mm) }
      else { (left: 12mm, right: 12mm, top: 22mm, bottom: 20mm) },
    binding: left, header-ascent: 4mm, footer-descent: 2mm,
    header: context text(size: 9pt)[#data.header · #section.title#if counter(page).get().first() > counter(page).at(anchor).first() { " · Fortsetzung" }],
    footer: text(size: 9pt)[#if data.draft { strong("ENTWURF · ") }#section.title #h(1fr) #context [Seite #counter(page).display("1")]],
  )
  [#heading(level: 1, section.title)#anchor]
  if data.draft { text(weight: "bold", size: 10pt, "ENTWURF - Angaben und Hinweise beachten."); parbreak() }
  for item in section.blocks {
    if item.drawing {
      // Measure from the previous table so the frame cannot displace its own anchor.
      let end = label("before-drawing-" + str(n))
      [#block(height: 0pt, above: 0pt, below: 0pt)[]#end]
      context {
        let height = if section.landscape { 210mm } else { 297mm }
        let room = height - 20mm - query(end).first().location().position().y - 3mm
        let boxheight = if room < 11mm { 36mm } else { calc.min(room, 36mm) }
        block(breakable: false, above: 2mm)[
          #grid(columns: (46mm, 1fr), align: left + horizon,
            text(size: 10pt, weight: "bold", item.title),
            rect(width: 100%, height: boxheight, stroke: 0.35pt + luma(160)))
        ]
      }
    } else if item.writing > 0 {
      block(breakable: false)[
        #heading(level: 2, item.title)
        #if item.paragraph != "" { text(item.paragraph); parbreak() }
        #for i in range(item.writing) { block(height: 7mm, width: 100%, below: 0pt, stroke: (bottom: 0.35pt + luma(180)))[] }
      ]
    } else {
      heading(level: 2, item.title)
      if item.paragraph != "" { text(item.paragraph); parbreak() }
    }
    if item.headers.len() > 0 {
      set text(size: 9pt)
      table(columns: item.widths.map(w => w * 1fr), inset: (x: 1.5mm, y: 1.5mm),
        stroke: (x: none, y: 0.35pt + luma(140)), fill: none,
        table.header(repeat: true, ..item.headers.map(h => text(weight: "bold", h))),
        ..item.rows.flatten().map(c => table.cell(breakable: true, text(c))),
      )
    }
  }
}
