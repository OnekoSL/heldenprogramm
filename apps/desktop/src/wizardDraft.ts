import type {
  WizardAenderungDto,
  WizardFormularDto,
  WizardPaketentscheidungDto,
  WizardPaketformularDto,
  WizardPaketwahlgruppeDto,
} from "@heldenprogramm/contracts";

export function festePunkteJeOption(gruppe: WizardPaketwahlgruppeDto) {
  const { punktebudget, maximum, maximum_pro_option } = gruppe;
  if (punktebudget === null) return null;
  if (maximum === 1 && (maximum_pro_option ?? punktebudget) >= punktebudget)
    return punktebudget;
  // Nur bei vollständig ausgeschöpften Obergrenzen ist auch eine
  // Mehrfachwahl eindeutig.
  return maximum_pro_option !== null &&
    maximum * maximum_pro_option === punktebudget
    ? maximum_pro_option
    : null;
}

export function mitFestenPunkten(
  wahl: WizardPaketentscheidungDto,
  punkte: number | null,
): WizardPaketentscheidungDto {
  if (punkte === null) return wahl;
  return {
    ...wahl,
    punkteverteilung: Object.fromEntries(
      wahl.gewaehlt.map(({ id }) => [id, punkte]),
    ),
  };
}

function paketentwurf(formular: WizardPaketformularDto) {
  const auswahl = formular.aktuelle_auswahl;
  return {
    ...auswahl,
    paketwahlen: auswahl.paketwahlen.map((wahl) => {
      const gruppe = formular.wahlgruppen.find(
        (g) =>
          g.id === wahl.wahlgruppen_id &&
          g.ursprung.id === wahl.ursprung.id &&
          g.ursprung.katalogart === wahl.ursprung.katalogart,
      );
      return gruppe
        ? mitFestenPunkten(wahl, festePunkteJeOption(gruppe))
        : wahl;
    }),
  };
}

export function istPaketauswahl(
  entwurf: WizardAenderungDto | null,
): entwurf is Extract<
  WizardAenderungDto,
  { schritt: "paketauswahl" | "professionszeit" }
> {
  return (
    entwurf?.schritt === "paketauswahl" ||
    entwurf?.schritt === "professionszeit"
  );
}

export function erstelleFormularentwurf(
  formular: WizardFormularDto,
): WizardAenderungDto | null {
  switch (formular.typ) {
    case "hinweis":
      return null;
    case "paketauswahl":
      if (formular.formular.historische_ausbildung?.zeit) {
        return {
          schritt: "professionszeit",
          auswahl: paketentwurf(formular.formular),
          zeit: formular.formular.historische_ausbildung.zeit,
        };
      }
      return {
        schritt: "paketauswahl",
        auswahl: paketentwurf(formular.formular),
      };
    case "konzept":
      return {
        schritt: "konzept",
        rolle: formular.rolle,
        notizen: formular.notizen,
        geschlecht: formular.geschlecht ?? "divers",
      };
    case "rasse":
      return {
        schritt: "rasse",
        id: formular.option.id,
        wuerfe: Object.fromEntries(
          formular.wuerfe.map((wurf) => [wurf.id, wurf.aktuelle_ergebnisse]),
        ),
      };
    case "kultur":
      return {
        schritt: "kultur",
        id: formular.option.id,
        fertigkeit:
          formular.gewaehlte_fertigkeit ??
          formular.fernkampf_optionen[0]?.id ??
          "",
      };
    case "profession":
      return { schritt: "profession", id: formular.option.id };
    case "eigenschaften-und-sozialstatus":
      return {
        schritt: "eigenschaften-und-sozialstatus",
        basiswerte: formular.basiswerte,
        sozialstatus: formular.sozialstatus ?? formular.sozialstatus_minimum,
      };
    case "vor-nachteile-und-sonderfertigkeiten":
      return {
        schritt: "vor-nachteile-und-sonderfertigkeiten",
        veteran: formular.veteran,
        gebildet: formular.gebildet,
        punkte_nachteile: Object.fromEntries(
          formular.punktnachteile.map((m) => [m.option.id, m.eigene_punkte]),
        ),
        ...(formular.besitzvorteil && {
          besonderer_besitz_stufe: formular.besitzvorteil.stufe,
        }),
        ...(formular.merkmalsangebot?.sprachbegabung && {
          sprachbegabung: formular.merkmalsangebot.sprachbegabung.gewaehlt,
        }),
        ...(formular.ersatzverbilligungen?.length && {
          ersatzverbilligungen: formular.ersatzverbilligungen.map(
            (gruppe) => gruppe.aktuelle_wahl,
          ),
        }),
      };
    case "start-ap-fertigkeiten-zauber-und-alter":
      return {
        schritt: "start-ap-fertigkeiten-zauber-und-alter",
        alterswahl: formular.alterswahl ?? {
          art: "frei",
          alter: formular.minimum,
        },
      };
    case "abgeleitete-werte":
      return { schritt: "abgeleitete-werte" };
    case "kampfwerte":
      return {
        schritt: "kampfwertaufteilung",
        aufteilungen: formular.angebote
          .filter(({ werte }) => werte.modus === "nahkampf")
          .map(({ talent, werte }) => ({
            talent: talent.id,
            at_anteil: werte.at_anteil,
            pa_anteil: werte.pa_anteil,
          })),
      };
    case "ausruestung":
      return {
        schritt: "ausruestung",
        ...(formular.besitzwahl && {
          besitzwahl: {
            gegenstand: formular.besitzwahl.gewaehlt,
            freigaben: [],
          },
        }),
      };
    case "persoenlichkeit":
      return {
        schritt: "persoenlichkeit",
        name: formular.name,
        aussehen: formular.aussehen,
        hintergrund: formular.hintergrund,
        motivation: formular.motivation,
      };
    case "abschluss":
      return null;
  }
}
