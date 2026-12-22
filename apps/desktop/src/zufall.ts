/** Gleichverteilter Wurf von 1 bis einschließlich maximum. */
export function sichereZufallszahl(maximum: number): number {
  const bereich = 0x1_0000_0000;
  const grenze = bereich - (bereich % maximum);
  const wert = new Uint32Array(1);
  do crypto.getRandomValues(wert);
  while (wert[0] >= grenze);
  return (wert[0] % maximum) + 1;
}
