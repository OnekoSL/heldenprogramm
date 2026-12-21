import type { ReactNode, Ref } from "react";
import type {
  AppInfoDto,
  HeldendateisitzungDto,
} from "@heldenprogramm/contracts";
import type { ThemeMode } from "./theme";

interface KopfProps {
  appInfo: AppInfoDto | null;
  datei: HeldendateisitzungDto;
  themeMode: ThemeMode;
  onThemeChange: (mode: ThemeMode) => void;
  busy: boolean;
  onOpen: () => Promise<void>;
  onImport: () => Promise<void>;
  onSave: () => Promise<boolean>;
  onSaveAs: () => Promise<boolean>;
}

export interface EditorProps {
  kopf: KopfProps;
  hinweise: ReactNode;
  formularSchutz: Ref<() => Promise<boolean>>;
}

export function Dokumentkopf({
  appInfo,
  datei,
  themeMode,
  onThemeChange,
  busy,
  onOpen,
  onImport,
  onSave,
  onSaveAs,
  titel,
  platzhalter,
  metadaten,
  children,
}: KopfProps & {
  titel: string;
  platzhalter: string;
  metadaten: ReactNode;
  children?: ReactNode;
}) {
  return (
    <header className="topbar">
      <div className="brand-block">
        <span className="brand-mark" aria-hidden="true">
          H
        </span>
        <div>
          <p className="eyebrow">{appInfo?.name ?? "Heldenprogramm"}</p>
          <h1>{titel}</h1>
        </div>
      </div>
      <dl className="runtime-meta">{metadaten}</dl>
      <div className="file-controls" aria-label="Heldendatei">
        <span className="file-name" title={datei.dateiname ?? undefined}>
          {datei.dateiname ?? platzhalter}
          {datei.ungespeichert && <strong> · Ungespeichert</strong>}
          {datei.migrationen.length > 0 && (
            <em> · von Format v{datei.migrationen[0].von} migriert</em>
          )}
        </span>
        <div className="file-buttons">
          {children}
          <button type="button" disabled={busy} onClick={() => void onOpen()}>
            Öffnen
          </button>
          <button type="button" disabled={busy} onClick={() => void onImport()}>
            HLD importieren
          </button>
          <button type="button" disabled={busy} onClick={() => void onSave()}>
            Speichern
          </button>
          <button type="button" disabled={busy} onClick={() => void onSaveAs()}>
            Speichern unter
          </button>
        </div>
      </div>
      <label className="theme-control">
        <span>Darstellung</span>
        <select
          value={themeMode}
          onChange={(event) => onThemeChange(event.target.value as ThemeMode)}
        >
          <option value="system">System</option>
          <option value="light">Hell</option>
          <option value="dark">Dunkel</option>
        </select>
      </label>
    </header>
  );
}
