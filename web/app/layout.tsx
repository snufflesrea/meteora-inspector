import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Analysis Print Studio",
  description: "Prepare, sign, and print professional analysis reports.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}