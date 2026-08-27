import { useEffect, useState } from "react";

export type ThemeMode = "system" | "light" | "dark";

const STORAGE_KEY = "heldenprogramm.theme";

function gespeichertesTheme(): ThemeMode {
  const gespeichert = localStorage.getItem(STORAGE_KEY);
  return gespeichert === "light" || gespeichert === "dark"
    ? gespeichert
    : "system";
}

export function useTheme() {
  const [mode, setMode] = useState<ThemeMode>(gespeichertesTheme);

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const anwenden = () => {
      const resolved =
        mode === "system" ? (media.matches ? "dark" : "light") : mode;
      document.documentElement.dataset.theme = resolved;
      document.documentElement.style.colorScheme = resolved;
    };
    anwenden();
    media.addEventListener("change", anwenden);
    return () => media.removeEventListener("change", anwenden);
  }, [mode]);

  const waehleTheme = (theme: ThemeMode) => {
    if (theme === "system") {
      localStorage.removeItem(STORAGE_KEY);
    } else {
      localStorage.setItem(STORAGE_KEY, theme);
    }
    setMode(theme);
  };

  return { mode, waehleTheme };
}
