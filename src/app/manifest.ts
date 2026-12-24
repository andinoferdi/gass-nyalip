import type { MetadataRoute } from "next";
import { NAMA, URAIAN } from "./situs";

export default function manifest(): MetadataRoute.Manifest {
  return {
    name: NAMA,
    short_name: NAMA,
    description: URAIAN,
    lang: "id",
    start_url: "/",
    display: "fullscreen",
    background_color: "#0d1113",
    theme_color: "#0d1113",
    icons: [
      { src: "/ikon/192.png", sizes: "192x192", type: "image/png" },
      { src: "/ikon/512.png", sizes: "512x512", type: "image/png" },
      {
        src: "/ikon/penuh-512.png",
        sizes: "512x512",
        type: "image/png",
        purpose: "maskable",
      },
    ],
  };
}
