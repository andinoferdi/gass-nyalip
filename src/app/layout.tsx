import type { Metadata, Viewport } from "next";
import { Plus_Jakarta_Sans } from "next/font/google";
import "./globals.css";
import { ALAMAT, NAMA } from "./situs";

const huruf = Plus_Jakarta_Sans({
  subsets: ["latin"],
  display: "swap",
  variable: "--huruf",
});

export const metadata: Metadata = {
  metadataBase: new URL(ALAMAT),
  applicationName: NAMA,
  category: "game",
};

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  viewportFit: "cover",
  themeColor: "#0d1113",
  colorScheme: "dark",
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="id" className={huruf.variable}>
      <body>{children}</body>
    </html>
  );
}
