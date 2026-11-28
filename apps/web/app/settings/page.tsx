"use client";

import { Header } from "@/components/Header";
import { triggerSeedDemo } from "@/lib/api";
import { Check, Database, RefreshCw } from "lucide-react";
import { useState } from "react";

export default function SettingsPage() {
  const [isResetting, setIsResetting] = useState(false);
  const [isDone, setIsDone] = useState(false);

  const handleResetSimulation = async () => {
    setIsResetting(true);
    await triggerSeedDemo();
    setIsResetting(false);
    setIsDone(true);
    setTimeout(() => setIsDone(false), 3000);
  };

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Observatory Settings" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h2 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
              <Database className="h-4 w-4 text-[#8B5CF6]" />
              <span>Demonstration Simulator Controls</span>
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Re-seed deterministic baseline records and historical evolution
              rounds through the real pipeline.
            </p>
          </div>

          <div className="flex items-center justify-between pt-2">
            <div>
              <span className="text-xs font-semibold text-[#F1F2F7] block">
                Reset & Re-seed Simulation
              </span>
              <span className="text-[11px] text-[#A1A6BA]">
                Executes baseline bootstrap, incremental additions, burst
                revisions, missing records, and full reconciliation.
              </span>
            </div>
            <button
              onClick={handleResetSimulation}
              disabled={isResetting}
              className="h-8 px-4 rounded-md bg-[#8B5CF6] text-white text-xs font-semibold hover:bg-[#7C3AED] transition-colors flex items-center space-x-1.5 disabled:opacity-50"
            >
              {isDone ? (
                <>
                  <Check className="h-3.5 w-3.5" />
                  <span>Seeded!</span>
                </>
              ) : (
                <>
                  <RefreshCw
                    className={`h-3.5 w-3.5 ${isResetting ? "animate-spin" : ""}`}
                  />
                  <span>
                    {isResetting ? "Seeding..." : "Execute Simulation"}
                  </span>
                </>
              )}
            </button>
          </div>
        </div>

        {/* Storage Configuration */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-3">
          <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
            Storage Engine Status
          </h3>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs font-mono">
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                HISTORICAL STORAGE
              </span>
              <span className="text-[#2DD4BF] font-semibold">
                Apache Parquet (ZSTD)
              </span>
            </div>
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                ANALYTICAL ENGINE
              </span>
              <span className="text-[#A78BFA] font-semibold">DuckDB v1.2</span>
            </div>
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                OPERATIONAL STORE
              </span>
              <span className="text-[#FBBF24] font-semibold">SQLite WAL</span>
            </div>
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                HASH ALGORITHM
              </span>
              <span className="text-[#60A5FA] font-semibold">BLAKE3 (v1)</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
