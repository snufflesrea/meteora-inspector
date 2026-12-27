import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Meteora Transaction Analysis",
  description: "Analyse Meteora signature transactions",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}