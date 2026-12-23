import type { Metadata, Viewport } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Gass Nyalip · Jalur Kidul",
  description:
    "Adu cepat dengan Nico di Jalur Kidul, lintasan fiktif di Gunungkidul. Lewati kampung sehabis hujan dan turuni tikungan karst menuju teluk nelayan.",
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
