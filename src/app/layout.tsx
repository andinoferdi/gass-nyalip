import type { Metadata, Viewport } from "next";
import { Plus_Jakarta_Sans } from "next/font/google";
import "./globals.css";

const huruf = Plus_Jakarta_Sans({
  subsets: ["latin"],
  display: "swap",
  variable: "--huruf",
});

export const metadata: Metadata = {
  title: "Gass Nyalip · JLS Tulungono",
  description:
    "Adu cepat dengan Supri di Jalur Lintas Selatan Tulungono, Jawa Timur. Balapan 5,2 km dari Dlodo ke Sine.",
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
