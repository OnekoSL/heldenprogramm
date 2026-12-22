import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import type {
  RegelpaketwechselDto,
  WizardSnapshotDto,
} from "@heldenprogramm/contracts";
import { Regelpaketwechsel } from "./Regelpaketwechsel";

const { invokeMock, saveMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  saveMock: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
  Channel: class {
    constructor(public onmessage: (stand: [number, number]) => void) {}
  },
}));
vi.mock("./nativeDialogs", () => ({ save: saveMock }));

const snapshot = {
  sitzungsrevision: "31",
  paket_version: "0.1.0",
  heldenentwurf: { gp_konto: { saldo: 20 } },
} as WizardSnapshotDto;
const ziel = {
  dateiname: "neu.rulepack.json",
  referenz: {
    paket_version: "0.2.0",
    format_version: 2,
    schema_version: 8,
    regelversion: "dsa-4.1-wdh3",
    pruefsumme: { algorithmus: "sha256" as const, wert: "a".repeat(64) },
  },
};
const vorschau: RegelpaketwechselDto = {
  basisrevision: "31",
  ziel,
  bisher: { ...ziel.referenz, paket_version: "0.1.0" },
  differenzen: [{ bereich: "Generierungspunkte", vorher: "20", nachher: "13" }],
  erneute_freigaben: 1,
  snapshot: {
    ...snapshot,
    paket_version: "0.2.0",
    heldenentwurf: {
      ...snapshot.heldenentwurf,
      gp_konto: { waehrung: "gp", startwert: 110, buchungen: [], saldo: 13 },
    },
    pruefergebnisse: [],
    verworfene_folgeentscheidungen: [],
  },
};

beforeEach(() => {
  invokeMock.mockReset();
  saveMock.mockReset();
  invokeMock.mockImplementation((command: string) => {
    if (command === "regelpaketoptionen") return Promise.resolve([ziel]);
    if (command === "vorschau_regelpaketwechsel")
      return Promise.resolve(vorschau);
    throw new Error(command);
  });
});

it("lässt die Suche nach Paketen jederzeit abbrechen", async () => {
  invokeMock.mockImplementationOnce((_, { fortschritt }) => {
    fortschritt.onmessage([8, 114]);
    return new Promise(() => undefined);
  });
  const onBack = vi.fn();
  render(
    <Regelpaketwechsel
      snapshot={snapshot}
      onBack={onBack}
      onUpdate={vi.fn()}
    />,
  );
  expect(screen.getByRole("status")).toHaveTextContent("Lese Paket 8 von 114");
  expect(screen.queryByRole("group")).not.toBeInTheDocument();
  fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
  expect(onBack).toHaveBeenCalledOnce();
});

it("zeigt höhere Versionsnummern zuerst und filtert große Paketlisten", async () => {
  const liste = [4, 9, 10, 112, 111, 21, 33, 99, 100, 89, 15].map((n) => ({
    dateiname: `paket-${n}.rulepack.json`,
    referenz: { ...ziel.referenz, paket_version: `0.2.0-alpha.${n}` },
  }));
  invokeMock.mockResolvedValueOnce(liste);
  render(
    <Regelpaketwechsel
      snapshot={snapshot}
      onBack={vi.fn()}
      onUpdate={vi.fn()}
    />,
  );
  const suche = await screen.findByRole("searchbox");
  expect(screen.getAllByRole("button", { name: /alpha/ })[0]).toHaveTextContent(
    "alpha.112",
  );
  fireEvent.change(suche, { target: { value: "ALPHA.99" } });
  expect(screen.getAllByRole("button", { name: /alpha/ })).toHaveLength(1);
  fireEvent.click(screen.getByRole("button", { name: /alpha.99/ }));
  await waitFor(() =>
    expect(invokeMock).toHaveBeenCalledWith("vorschau_regelpaketwechsel", {
      ziel: liste[7],
      basisrevision: "31",
    }),
  );
});

it("zeigt den Vergleich und verwirft ihn beim Abbrechen ohne Übernahme", async () => {
  const onBack = vi.fn();
  const onUpdate = vi.fn();
  render(
    <Regelpaketwechsel
      snapshot={snapshot}
      onBack={onBack}
      onUpdate={onUpdate}
    />,
  );
  fireEvent.click(await screen.findByRole("button", { name: /0.2.0/ }));
  expect(await screen.findByText("Verbleibende GP: 20 → 13")).toBeVisible();
  expect(screen.getByText(/1 Freigabe/)).toBeVisible();
  fireEvent.click(screen.getByRole("button", { name: "Abbrechen" }));
  expect(onBack).toHaveBeenCalledOnce();
  expect(onUpdate).not.toHaveBeenCalled();
  expect(
    invokeMock.mock.calls.some(([c]) => c === "uebernehme_regelpaketwechsel"),
  ).toBe(false);
});

it("meldet laufende Berechnungen an den Schließschutz und hebt ihn beim Verlassen auf", async () => {
  const onBusyChange = vi.fn();
  const ansicht = render(
    <Regelpaketwechsel
      snapshot={snapshot}
      onBack={vi.fn()}
      onUpdate={vi.fn()}
      onBusyChange={onBusyChange}
    />,
  );
  const zielknopf = await screen.findByRole("button", { name: /0.2.0/ });
  invokeMock.mockReturnValueOnce(new Promise(() => undefined));
  fireEvent.click(zielknopf);
  await waitFor(() => expect(onBusyChange).toHaveBeenLastCalledWith(true));
  expect(screen.getByRole("button", { name: "Abbrechen" })).toBeDisabled();
  ansicht.unmount();
  expect(onBusyChange).toHaveBeenLastCalledWith(false);
});

it("behält den Vergleich beim Speicherabbruch und überträgt erst die erfolgreiche neue Datei", async () => {
  const onBack = vi.fn();
  const onUpdate = vi.fn();
  render(
    <Regelpaketwechsel
      snapshot={snapshot}
      onBack={onBack}
      onUpdate={onUpdate}
    />,
  );
  fireEvent.click(await screen.findByRole("button", { name: /0.2.0/ }));
  const uebernehmen = await screen.findByRole("button", {
    name: "Übernehmen und als neue Datei speichern",
  });
  saveMock.mockResolvedValueOnce(null);
  fireEvent.click(uebernehmen);
  await waitFor(() => expect(uebernehmen).toBeEnabled());
  expect(onUpdate).not.toHaveBeenCalled();
  expect(onBack).not.toHaveBeenCalled();
  saveMock.mockResolvedValueOnce("C:\\Helden\\Neue Datei.json");
  const datei = {
    dateiname: "Neue Datei.held.json",
    gebunden: true,
    ungespeichert: false,
    aus_sicherung: false,
    migrationen: [],
  };
  invokeMock.mockResolvedValueOnce({
    status: "bereit",
    dokument: { art: "wizard", snapshot: vorschau.snapshot },
    datei,
  });
  fireEvent.click(uebernehmen);
  await waitFor(() =>
    expect(onUpdate).toHaveBeenCalledWith(vorschau.snapshot, datei),
  );
  expect(invokeMock).toHaveBeenLastCalledWith("uebernehme_regelpaketwechsel", {
    ziel,
    basisrevision: "31",
    neuerPfad: "C:\\Helden\\Neue Datei.held.json",
  });
  expect(onBack).toHaveBeenCalledOnce();
});

it("erhält die bisherige Sitzung bei abgewiesener Übernahme", async () => {
  const onBack = vi.fn();
  const onUpdate = vi.fn();
  render(
    <Regelpaketwechsel
      snapshot={snapshot}
      onBack={onBack}
      onUpdate={onUpdate}
    />,
  );
  fireEvent.click(await screen.findByRole("button", { name: /0.2.0/ }));
  const uebernehmen = await screen.findByRole("button", {
    name: "Übernehmen und als neue Datei speichern",
  });
  saveMock.mockResolvedValueOnce("C:\\Helden\\Alt.held.json");
  invokeMock.mockResolvedValueOnce({
    status: "fehler",
    fehler: {
      code: "ziel-existiert",
      meldung: "Bitte einen neuen Dateinamen wählen.",
      pfaddetail: null,
    },
  });
  fireEvent.click(uebernehmen);
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Bitte einen neuen Dateinamen wählen.",
  );
  expect(onUpdate).not.toHaveBeenCalled();
  expect(onBack).not.toHaveBeenCalled();
});
