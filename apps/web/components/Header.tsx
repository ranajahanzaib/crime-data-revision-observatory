"use client";

import { triggerSeedDemo } from "@/lib/api";
import { Calendar, Download, RefreshCw, Search } from "lucide-react";
import { useState } from "react";

interface HeaderProps {
  title?: string;
  onOpenSearch?: () => void;
}

export function Header({ title = "Observatory", onOpenSearch }: HeaderProps) {
  const [isSeeding, setIsSeeding] = useState(false);

  const handleSeed = async () => {
    setIsSeeding(true);
    await triggerSeedDemo();
    setTimeout(() => {
      setIsSeeding(false);
      window.location.reload();
    }, 800);
  };

  return (
    <header className="h-14 px-6 border-b border-[#222637] bg-[#11131D]/80 backdrop-blur flex items-center justify-between sticky top-0 z-30">
      <div className="flex items-center space-x-3">
        <span className="text-xs font-mono text-[#747B93] uppercase">
          chicago-crimes
        </span>
        <span className="text-[#3E455E]">/</span>
        <h1 className="text-sm font-semibold text-[#F1F2F7] tracking-tight">
          {title}
        </h1>
      </div>

      <div className="flex items-center space-x-3">
        {/* Search trigger */}
        <button
          onClick={onOpenSearch}
          className="h-8 px-3 rounded-md bg-[#151824] border border-[#292D40] text-xs text-[#747B93] hover:text-[#A1A6BA] flex items-center space-x-2 transition-colors"
        >
          <Search className="h-3.5 w-3.5" />
          <span className="hidden sm:inline">Search records, events...</span>
          <kbd className="hidden sm:inline-block font-mono text-[10px] bg-[#1D2132] px-1.5 py-0.5 rounded border border-[#2F344B]">
            ⌘K
          </kbd>
        </button>

        {/* Date Range Badge */}
        <div className="hidden md:flex items-center space-x-1.5 px-2.5 py-1 rounded-md bg-[#151824] border border-[#292D40] text-xs text-[#A1A6BA]">
          <Calendar className="h-3.5 w-3.5 text-[#8B5CF6]" />
          <span className="font-mono text-[11px]">Last 90 Days</span>
        </div>

        {/* Re-seed Simulator Trigger */}
        <button
          onClick={handleSeed}
          disabled={isSeeding}
          className="h-8 px-2.5 rounded-md bg-[#1E192B] border border-[#3B2F5C] text-xs text-[#C4B5FD] hover:text-[#F1F2F7] hover:bg-[#28213D] flex items-center space-x-1.5 transition-colors disabled:opacity-50"
          title="Re-run deterministic simulation rounds"
        >
          <RefreshCw
            className={`h-3.5 w-3.5 ${isSeeding ? "animate-spin" : ""}`}
          />
          <span className="hidden sm:inline">Advance Simulation</span>
        </button>

        {/* Export CSV action */}
        <a
          href="/api/v1/exports/revisions"
          download
          className="h-8 px-2.5 rounded-md bg-[#191D2A] border border-[#292D40] text-xs text-[#A1A6BA] hover:text-[#F1F2F7] hover:bg-[#202438] flex items-center space-x-1.5 transition-colors"
        >
          <Download className="h-3.5 w-3.5 text-[#A1A6BA]" />
          <span className="hidden sm:inline">Export</span>
        </a>
      </div>
    </header>
  );
}
