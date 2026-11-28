import { DemonstrationBanner } from "@/components/DemonstrationBanner";
import { Sidebar } from "@/components/Sidebar";
import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Crime Data Revision Observatory",
  description:
    "Observe how public records evolve. Data intelligence platform for government crime data versioning, temporal analytics, and revision auditability.",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" className="h-full antialiased dark">
      <body className="min-h-full flex flex-col bg-[#0F1018] text-[#F1F2F7] font-sans">
        <DemonstrationBanner />
        <div className="flex-1 flex overflow-hidden">
          <Sidebar />
          <main className="flex-1 flex flex-col min-w-0 overflow-y-auto">
            {children}
          </main>
        </div>
      </body>
    </html>
  );
}
