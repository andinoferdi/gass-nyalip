import type { Metadata, Viewport } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Gass Nyalip · JLS Tulungagung",
  description:
    "Adu cepat dengan Nico di Jalur Lintas Selatan Tulungagung, Jawa Timur. Dari Dlodo ke Klatak lewat Sine, Brumbun, dan Gemah.",
};

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  viewportFit: "cover",
  themeColor: "#0a0d12",
  colorScheme: "dark",
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="id">
      <body>{children}</body>
    </html>
  );
}
