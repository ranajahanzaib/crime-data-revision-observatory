"use client";

import { Header } from "@/components/Header";
import { Search } from "lucide-react";
import { useState } from "react";

export default function RecordExplorerPage() {
  const [recordId, setRecordId] = useState("13500124");
  const [activeTab, setActiveTab] = useState<"timeline" | "version_compare">(
    "timeline",
  );

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Record Explorer" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        {/* Record Search Bar */}
        <div className="flex items-center space-x-3 bg-[#151824] p-3 rounded-xl border border-[#222637]">
          <Search className="h-4 w-4 text-[#747B93]" />
          <input
            type="text"
            value={recordId}
            onChange={(e) => setRecordId(e.target.value)}
            placeholder="Enter Record ID (e.g. 13500124)..."
            className="flex-1 bg-transparent text-sm text-[#F1F2F7] placeholder-[#747B93] focus:outline-none font-mono"
          />
          <button className="h-8 px-4 rounded-md bg-[#8B5CF6] text-white text-xs font-semibold hover:bg-[#7C3AED] transition-colors">
            Lookup Record
          </button>
        </div>

        {/* Current State Summary Card */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#222637] pb-4">
            <div className="space-y-1">
              <div className="flex items-center space-x-2.5">
                <h2 className="text-lg font-bold font-mono text-[#F1F2F7]">
                  #{recordId}
                </h2>
                <span className="px-2 py-0.5 rounded text-[10px] font-mono bg-emerald-500/10 text-emerald-400 border border-emerald-500/30 uppercase">
                  PRESENT
                </span>
                <span className="px-2 py-0.5 rounded text-[10px] font-mono bg-[#8B5CF6]/15 text-[#C4B5FD] border border-[#8B5CF6]/30">
                  Version 3
                </span>
              </div>
              <p className="text-xs text-[#747B93]">
                Case Number:{" "}
                <strong className="font-mono text-[#A1A6BA]">JH500124</strong> •
                Primary Type:{" "}
                <strong className="text-[#F1F2F7]">ROBBERY</strong>
              </p>
            </div>

            <div className="flex items-center space-x-2">
              <button
                onClick={() => setActiveTab("timeline")}
                className={`px-3 py-1.5 rounded-md text-xs font-medium transition-colors ${
                  activeTab === "timeline"
                    ? "bg-[#191D2A] text-white border border-[#292D40]"
                    : "text-[#747B93] hover:text-white"
                }`}
              >
                Historical Timeline
              </button>
              <button
                onClick={() => setActiveTab("version_compare")}
                className={`px-3 py-1.5 rounded-md text-xs font-medium transition-colors ${
                  activeTab === "version_compare"
                    ? "bg-[#191D2A] text-white border border-[#292D40]"
                    : "text-[#747B93] hover:text-white"
                }`}
              >
                Version Diff
              </button>
            </div>
          </div>

          {/* Current Monitored Attributes Grid */}
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs font-mono">
            <div className="p-2.5 rounded bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                IUCR CODE
              </span>
              <span className="text-[#F1F2F7] font-semibold">
                031A (ARMED - HANDGUN)
              </span>
            </div>
            <div className="p-2.5 rounded bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                ARREST MADE
              </span>
              <span className="text-[#2DD4BF] font-semibold">TRUE</span>
            </div>
            <div className="p-2.5 rounded bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">LOCATION</span>
              <span className="text-[#F1F2F7]">SIDEWALK</span>
            </div>
            <div className="p-2.5 rounded bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                COMMUNITY AREA
              </span>
              <span className="text-[#A78BFA] font-semibold">#32 (Loop)</span>
            </div>
          </div>
        </div>

        {/* Timeline Visualization */}
        {activeTab === "timeline" ? (
          <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-6">
            <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
              Observed State Trajectory
            </h3>

            <div className="relative pl-6 space-y-8 before:absolute before:left-2 before:top-2 before:bottom-2 before:w-0.5 before:bg-[#222637]">
              {/* Event 1: Baseline */}
              <div className="relative space-y-1.5">
                <span className="absolute -left-6 top-1 h-3.5 w-3.5 rounded-full bg-[#81879B] border-2 border-[#11131D]" />
                <div className="flex items-center space-x-2">
                  <span className="text-xs font-semibold text-[#F1F2F7]">
                    Baseline Observation
                  </span>
                  <span className="text-[10px] font-mono text-[#747B93]">
                    May 01, 2024
                  </span>
                </div>
                <p className="text-xs text-[#A1A6BA]">
                  Initial record established in observatory baseline. Primary
                  type: <strong className="text-white">THEFT</strong>, arrest:
                  false.
                </p>
              </div>

              {/* Event 2: Classification Change */}
              <div className="relative space-y-1.5">
                <span className="absolute -left-6 top-1 h-3.5 w-3.5 rounded-full bg-[#A78BFA] border-2 border-[#11131D]" />
                <div className="flex items-center space-x-2">
                  <span className="text-xs font-semibold text-[#A78BFA]">
                    Classification Revision
                  </span>
                  <span className="text-[10px] font-mono text-[#747B93]">
                    May 18, 2024
                  </span>
                </div>
                <p className="text-xs text-[#A1A6BA]">
                  Reclassified from{" "}
                  <span className="line-through text-[#F87171]">THEFT</span> to{" "}
                  <span className="text-[#2DD4BF] font-semibold">ROBBERY</span>.
                  Description amended to ARMED - HANDGUN.
                </p>
              </div>

              {/* Event 3: Arrest Update */}
              <div className="relative space-y-1.5">
                <span className="absolute -left-6 top-1 h-3.5 w-3.5 rounded-full bg-[#FBBF24] border-2 border-[#11131D]" />
                <div className="flex items-center space-x-2">
                  <span className="text-xs font-semibold text-[#FBBF24]">
                    Arrest Status Modified
                  </span>
                  <span className="text-[10px] font-mono text-[#747B93]">
                    June 02, 2024
                  </span>
                </div>
                <p className="text-xs text-[#A1A6BA]">
                  Arrest flag flipped from{" "}
                  <span className="text-[#F87171]">false</span> to{" "}
                  <span className="text-[#2DD4BF] font-semibold">true</span>.
                </p>
              </div>
            </div>
          </div>
        ) : (
          /* Side by Side Version Diff */
          <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
            <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
              Comparing Version 1 (Baseline) vs Version 3 (Current)
            </h3>
            <table className="w-full text-xs font-mono border-collapse">
              <thead className="bg-[#11131D] text-[#747B93] text-[10px] uppercase border-b border-[#222637]">
                <tr>
                  <th className="p-3 text-left">FIELD</th>
                  <th className="p-3 text-left">VERSION 1 (BASELINE)</th>
                  <th className="p-3 text-left">VERSION 3 (CURRENT)</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#222637]">
                <tr>
                  <td className="p-3 font-semibold text-[#F1F2F7]">
                    primary_type
                  </td>
                  <td className="p-3 text-[#F87171]">THEFT</td>
                  <td className="p-3 text-[#2DD4BF] font-semibold">ROBBERY</td>
                </tr>
                <tr>
                  <td className="p-3 font-semibold text-[#F1F2F7]">iucr</td>
                  <td className="p-3 text-[#F87171]">0810</td>
                  <td className="p-3 text-[#2DD4BF] font-semibold">031A</td>
                </tr>
                <tr>
                  <td className="p-3 font-semibold text-[#F1F2F7]">arrest</td>
                  <td className="p-3 text-[#F87171]">false</td>
                  <td className="p-3 text-[#2DD4BF] font-semibold">true</td>
                </tr>
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
