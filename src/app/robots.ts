import type { MetadataRoute } from "next";
import { ALAMAT } from "./situs";

export default function robots(): MetadataRoute.Robots {
  return {
    rules: { userAgent: "*", allow: "/" },
    sitemap: `${ALAMAT}/sitemap.xml`,
  };
}
