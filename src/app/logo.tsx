import { AKU, KOTAK, SUPRI } from "./logo-jalur";

// The name as it is drawn: white is the player, the bar of the G is Supri.
export function Logo() {
  return (
    <>
      <svg className="logo" viewBox={KOTAK} aria-hidden="true">
        <path fill="currentColor" d={AKU} />
        <path fill="var(--supri)" d={SUPRI} />
      </svg>
      <span className="terbaca">Gass Nyalip</span>
    </>
  );
}
