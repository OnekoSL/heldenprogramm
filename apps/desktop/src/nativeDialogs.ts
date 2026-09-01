import {
  message as tauriMessage,
  open as tauriOpen,
  save as tauriSave,
  type MessageDialogOptions,
  type MessageDialogResult,
  type OpenDialogOptions,
  type SaveDialogOptions,
} from "@tauri-apps/plugin-dialog";

declare global {
  interface Window {
    __wdio_mocks__?: Record<
      string,
      (args: Record<string, unknown>) => unknown | Promise<unknown>
    >;
    __TAURI__?: {
      core: {
        invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
      };
    };
  }
}

function e2eInvoke<T>(
  command: string,
  args: Record<string, unknown>,
): Promise<T> | null {
  if (import.meta.env.MODE !== "e2e") return null;
  const mock = window.__wdio_mocks__?.[command];
  if (mock) return Promise.resolve(mock(args) as T);
  const invoke = window.__TAURI__?.core.invoke;
  if (!invoke) throw new Error("Die E2E-Tauri-API ist nicht verfügbar.");
  return invoke<T>(command, args);
}

export function save(options?: SaveDialogOptions): Promise<string | null> {
  return (
    e2eInvoke<string | null>("plugin:dialog|save", { options }) ??
    tauriSave(options)
  );
}

export function open(
  options?: OpenDialogOptions & { directory?: false; multiple?: false },
): Promise<string | null> {
  return (
    e2eInvoke<string | null>("plugin:dialog|open", { options }) ??
    tauriOpen(options)
  );
}

export function message(
  text: string,
  options?: string | MessageDialogOptions,
): Promise<MessageDialogResult> {
  return (
    e2eInvoke<MessageDialogResult>("plugin:dialog|message", {
      message: text,
      options,
    }) ?? tauriMessage(text, options)
  );
}
