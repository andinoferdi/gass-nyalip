import type { MetadataRoute } from "next";
import { ALAMAT } from "./situs";

export default function sitemap(): MetadataRoute.Sitemap {
  return [{ url: `${ALAMAT}/` }, { url: `${ALAMAT}/tentang` }];
}
