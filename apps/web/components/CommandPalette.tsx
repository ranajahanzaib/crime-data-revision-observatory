"use client";

import { ArrowRight, Search, X } from "lucide-react";
import { useRouter } from "next/navigation";
import { useEffect, useState } from "react";

interface CommandPaletteProps {
  isOpen: boolean;
  onClose: () => void;
}

export function CommandPalette({ isOpen, onClose }: CommandPaletteProps) {
  const router = useRouter();
  const [query, setQuery] = useState("");

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key === "k") {
        e.preventDefault();
        if (isOpen) onClose();
        else onClose(); // parent handles toggle
      }
      if (e.key === "Escape" && isOpen) {
        onClose();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const quickLinks = [
    { title: "Overview Dashboard", href: "/", category: "Navigation" },
    { title: "Revision Explorer", href: "/revisions", category: "Navigation" },
    { title: "Record Explorer", href: "/records", category: "Navigation" },
    {
      title: "Classification Drift (Sankey)",
      href: "/classification-drift",
      category: "Analytics",
    },
    {
      title: "Field Volatility",
      href: "/field-volatility",
      category: "Analytics",
    },
    {
      title: "Revision Latency & Age",
      href: "/revision-latency",
      category: "Analytics",
    },
    {
      title: "Compare Snapshots",
      href: "/snapshots/compare",
      category: "History",
    },
    {
      title: "Data Quality & Quarantine",
      href: "/data-quality",
      category: "Operations",
    },
    {
      title: "Methodology & Disclaimers",
      href: "/methodology",
      category: "Resources",
    },
  ];

  const filtered = quickLinks.filter((l) =>
    l.title.toLowerCase().includes(query.toLowerCase()),
  );

  return (
    <div className="fixed inset-0 z-50 bg-black/60 backdrop-blur-sm flex items-start justify-center pt-20 px-4">
      <div className="w-full max-w-lg rounded-xl bg-[#151824] border border-[#292D40] shadow-2xl overflow-hidden animate-in fade-in zoom-in-95 duration-100">
        <div className="p-3 border-b border-[#222637] flex items-center space-x-2.5">
          <Search className="h-4 w-4 text-[#747B93]" />
          <input
            type="text"
            placeholder="Type a command or search records..."
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            autoFocus
            className="flex-1 bg-transparent text-sm text-[#F1F2F7] placeholder-[#747B93] focus:outline-none"
          />
          <button
            onClick={onClose}
            className="p-1 rounded text-[#747B93] hover:text-[#F1F2F7] hover:bg-[#191D2A]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="max-h-80 overflow-y-auto p-2 space-y-1">
          {filtered.length === 0 ? (
            <div className="p-6 text-center text-xs text-[#747B93]">
              No results found for &ldquo;{query}&rdquo;
            </div>
          ) : (
            filtered.map((item) => (
              <button
                key={item.href}
                onClick={() => {
                  router.push(item.href);
                  onClose();
                }}
                className="w-full px-3 py-2 rounded-lg text-left text-xs text-[#F1F2F7] hover:bg-[#1D2132] flex items-center justify-between group transition-colors"
              >
                <div className="flex items-center space-x-2.5">
                  <span className="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-[#191D2A] text-[#747B93] border border-[#222637]">
                    {item.category}
                  </span>
                  <span>{item.title}</span>
                </div>
                <ArrowRight className="h-3 w-3 text-[#747B93] opacity-0 group-hover:opacity-100 transition-opacity" />
              </button>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
