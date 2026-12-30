// IDs are the local MP3 filenames without extensions. Allow a short pause
// after each full recording before the room accepts the next one.
export const reactions = [
  { id: "minggir", label: "Minggir", text: "Minggir!", ms: 7800 },
  { id: "ngakak", label: "Ngakak", text: "[Ngakak]", ms: 3850 },
  { id: "gak-respect", label: "Gak Respect", text: "Gak respect!", ms: 4750 },
  { id: "nyocot", label: "Nyocot", text: "[Nyocot]", ms: 12050 },
  { id: "pujian", label: "Pujian", text: "[Pujian]", ms: 9100 },
  { id: "takutnye", label: "Takutnye", text: "Takutnye!", ms: 2250 },
  { id: "hihuu", label: "Hihuu", text: "Hihuu!", ms: 1000 },
];

// The horn has its own control and cooldown, independent of speaking turns.
export const horn = { id: "klakson", label: "Klakson", text: "[Klakson]", ms: 1650 };
