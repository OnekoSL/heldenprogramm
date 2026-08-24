import type { Heldenentwurf, Katalogreferenz } from "./generated";

export function referenzBezeichnung(referenz: Katalogreferenz): string {
  if (referenz.status === "aufgeloest") {
    return `${referenz.anzeig_name}@${referenz.katalogversion}`;
  }

  return referenz.erwartete_id === null
    ? referenz.anzeig_name
    : `${referenz.anzeig_name} (${referenz.erwartete_id})`;
}

export function istEntwurf(held: Heldenentwurf): boolean {
  return held.status === "entwurf";
}
