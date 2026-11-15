import type { WizardSnapshotDto } from "@heldenprogramm/contracts";

// A delayed IPC reply must not replace a more recent MCP event.
export function istAktuellerWizardstand(
  neu: WizardSnapshotDto,
  alt: WizardSnapshotDto,
): boolean {
  return (
    !neu.sitzungsrevision ||
    !alt.sitzungsrevision ||
    BigInt(neu.sitzungsrevision) >= BigInt(alt.sitzungsrevision)
  );
}
