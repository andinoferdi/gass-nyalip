import type { Metadata } from "next";

// Every address and sentence that search engines and link previews get, in one place.
export const ALAMAT = "https://gass-nyalip.vercel.app";
export const NAMA = "Gass Nyalip";
export const JUDUL = "Gass Nyalip: game balap JLS di browser";
export const URAIAN =
  "Supri sudah di depan. Kejar dia 5,2 km di jalur pantai selatan, lewati truk dan motor, lalu salip sebelum Pantai Sine. Gratis, langsung di browser.";

// Link previews are cached by address: raise v when the picture changes.
const GAMBAR = {
  url: "/opengraph-image.jpg?v=2",
  width: 1200,
  height: 630,
  alt: "Logo Gass Nyalip dan kalimat Supri sudah di depan, dengan mobil merah Supri di depan mobil putih pemain, di tikungan jalur pantai selatan dalam game Gass Nyalip.",
};

export const bagikan = (
  judul: string,
  uraian: string,
  jalan: string,
): Metadata => ({
  title: { absolute: judul },
  description: uraian,
  alternates: { canonical: jalan },
  openGraph: {
    type: "website",
    locale: "id_ID",
    siteName: NAMA,
    title: judul,
    description: uraian,
    url: jalan,
    images: GAMBAR,
  },
  twitter: {
    card: "summary_large_image",
    title: judul,
    description: uraian,
    images: GAMBAR,
  },
});
