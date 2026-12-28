import { Game } from "./game";
import { ALAMAT, bagikan, JUDUL, NAMA, URAIAN } from "./situs";

export const metadata = bagikan(JUDUL, URAIAN, "/");

const DATA = {
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "WebSite",
      name: NAMA,
      alternateName: "GassNyalip",
      url: `${ALAMAT}/`,
      inLanguage: "id",
    },
    {
      "@type": ["VideoGame", "WebApplication"],
      name: NAMA,
      url: `${ALAMAT}/`,
      image: `${ALAMAT}/opengraph-image.jpg`,
      description: URAIAN,
      genre: "Balapan",
      playMode: ["SinglePlayer", "MultiPlayer"],
      gamePlatform: "Web browser",
      applicationCategory: "GameApplication",
      browserRequirements: "WebGPU or WebGL 2",
      inLanguage: "id",
      offers: { "@type": "Offer", price: 0, priceCurrency: "IDR" },
    },
  ],
};

export default function Home() {
  return (
    <>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{
          __html: JSON.stringify(DATA).replace(/</g, "\\u003c"),
        }}
      />
      <Game />
    </>
  );
}
