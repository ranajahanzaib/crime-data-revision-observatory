"use client";

import { Header } from "@/components/Header";
import { getRevisions, fallbackRevisions } from "@/lib/api";
import { RevisionEvent } from "@/lib/types";
import { ChevronRight, Filter, Search, X } from "lucide-react";
import { useEffect, useState } from "react";

export default function RevisionExplorerPage() {
  const [revisions, setRevisions] = useState<RevisionEvent[]>(fallbackRevisions);
  const [selectedEvent, setSelectedEvent] = useState<RevisionEvent | null>(
    null,
  );
  const [search, setSearch] = useState("");
  const [categoryFilter, setCategoryFilter] = useState<string>("ALL");
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    getRevisions(100, 0).then((res) => {
      setRevisions(res.items);
      setIsLoading(false);
    });
  }, []);

  const filtered = revisions.filter((r) => {
    const matchesSearch =
      r.record_id.includes(search) ||
      r.event_type.toLowerCase().includes(search.toLowerCase()) ||
      r.event_id.includes(search);
    const matchesCat =
      categoryFilter === "ALL" ||
      (r.revision_categories as string[]).includes(categoryFilter);
    return matchesSearch && matchesCat;
  });

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Revision Explorer" />

      <div className="p-6 space-y-4 max-w-7xl w-full mx-auto flex-1 flex flex-col min-h-0">
        {/* Controls Toolbar */}
        <div className="flex flex-wrap items-center justify-between gap-3 bg-[#151824] p-3 rounded-lg border border-[#222637]">
          <div className="flex items-center space-x-2 flex-1 max-w-sm">
            <Search className="h-4 w-4 text-[#747B93]" />
            <input
              type="text"
              placeholder="Search by Record ID or Event ID..."
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              className="bg-transparent text-xs text-[#F1F2F7] placeholder-[#747B93] focus:outline-none w-full"
            />
          </div>

          <div className="flex items-center space-x-2">
            <Filter className="h-3.5 w-3.5 text-[#747B93]" />
            <span className="text-xs text-[#747B93]">Category:</span>
            {[
              "ALL",
              "CLASSIFICATION",
              "GEOGRAPHIC",
              "STATUS",
              "TEMPORAL",
              "METADATA",
              "STRUCTURAL",
            ].map((cat) => (
              <button
                key={cat}
                onClick={() => setCategoryFilter(cat)}
                className={`text-[11px] font-mono px-2 py-1 rounded transition-colors ${
                  categoryFilter === cat
                    ? "bg-[#8B5CF6] text-white"
                    : "bg-[#191D2A] text-[#A1A6BA] hover:bg-[#202438]"
                }`}
              >
                {cat}
              </button>
            ))}
          </div>
        </div>

        {/* Revisions Table */}
        <div className="flex-1 bg-[#151824] rounded-xl border border-[#222637] overflow-hidden flex flex-col">
          <div className="overflow-x-auto flex-1">
            <table className="w-full text-left text-xs border-collapse">
              <thead className="bg-[#11131D] border-b border-[#222637] text-[#747B93] font-mono text-[11px] uppercase tracking-wider sticky top-0 z-10">
                <tr>
                  <th className="p-3">Record ID</th>
                  <th className="p-3">Event Type</th>
                  <th className="p-3">Sequence</th>
                  <th className="p-3">Categories</th>
                  <th className="p-3">Changed Fields</th>
                  <th className="p-3">Source Updated</th>
                  <th className="p-3">Detected At</th>
                  <th className="p-3 text-right">Action</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#222637]">
                {filtered.map((rev) => (
                  <tr
                    key={rev.event_id}
                    onClick={() => setSelectedEvent(rev)}
                    className="hover:bg-[#191D2A] transition-colors cursor-pointer group"
                  >
                    <td className="p-3 font-mono font-semibold text-[#F1F2F7]">
                      #{rev.record_id}
                    </td>
                    <td className="p-3">
                      <span
                        className={`text-[10px] font-mono px-2 py-0.5 rounded border uppercase ${
                          rev.event_type === "RECORD_ADDED"
                            ? "bg-[#2DD4BF]/10 text-[#2DD4BF] border-[#2DD4BF]/30"
                            : rev.event_type === "RECORD_MODIFIED"
                              ? "bg-[#FBBF24]/10 text-[#FBBF24] border-[#FBBF24]/30"
                              : rev.event_type === "MISSING_CONFIRMED"
                                ? "bg-[#F87171]/10 text-[#F87171] border-[#F87171]/30"
                                : rev.event_type === "RECORD_REAPPEARED"
                                  ? "bg-[#60A5FA]/10 text-[#60A5FA] border-[#60A5FA]/30"
                                  : "bg-[#94A3B8]/10 text-[#94A3B8] border-[#94A3B8]/30"
                        }`}
                      >
                        {rev.event_type.replace("_", " ")}
                      </span>
                    </td>
                    <td className="p-3 font-mono text-[#A1A6BA]">
                      v{rev.event_sequence}
                    </td>
                    <td className="p-3">
                      <div className="flex flex-wrap gap-1">
                        {rev.revision_categories.map((c) => (
                          <span
                            key={c}
                            className="text-[9px] font-mono px-1.5 py-0.5 rounded bg-[#8B5CF6]/15 text-[#C4B5FD] border border-[#8B5CF6]/30"
                          >
                            {c}
                          </span>
                        ))}
                      </div>
                    </td>
                    <td className="p-3 font-mono text-[#F1F2F7]">
                      {rev.changed_field_count} fields
                    </td>
                    <td className="p-3 font-mono text-[11px] text-[#A1A6BA]">
                      {new Date(
                        rev.source_updated_at_after,
                      ).toLocaleDateString()}
                    </td>
                    <td className="p-3 font-mono text-[11px] text-[#747B93]">
                      {new Date(rev.detected_at).toLocaleTimeString([], {
                        hour: "2-digit",
                        minute: "2-digit",
                      })}
                    </td>
                    <td className="p-3 text-right">
                      <span className="text-xs text-[#A78BFA] group-hover:text-white flex items-center justify-end space-x-1">
                        <span>Inspect</span>
                        <ChevronRight className="h-3.5 w-3.5" />
                      </span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </div>

      {/* Side-by-Side Diff Drawer */}
      {selectedEvent && (
        <div className="fixed inset-y-0 right-0 z-50 w-full max-w-xl bg-[#11131D] border-l border-[#292D40] shadow-2xl flex flex-col animate-in slide-in-from-right duration-200">
          <div className="p-4 border-b border-[#222637] flex items-center justify-between">
            <div>
              <div className="flex items-center space-x-2">
                <span className="text-sm font-semibold text-[#F1F2F7]">
                  Revision Event Details
                </span>
                <span className="font-mono text-xs px-2 py-0.5 rounded bg-[#191D2A] text-[#A78BFA] border border-[#292D40]">
                  #{selectedEvent.record_id}
                </span>
              </div>
              <div className="font-mono text-[11px] text-[#747B93] mt-0.5 truncate">
                Event ID: {selectedEvent.event_id}
              </div>
            </div>
            <button
              onClick={() => setSelectedEvent(null)}
              className="p-1.5 rounded-md text-[#747B93] hover:text-[#F1F2F7] hover:bg-[#191D2A]"
            >
              <X className="h-4 w-4" />
            </button>
          </div>

          <div className="flex-1 overflow-y-auto p-4 space-y-6">
            {/* Metadata Badges */}
            <div className="grid grid-cols-2 gap-3 p-3 rounded-lg bg-[#151824] border border-[#222637] text-xs font-mono">
              <div>
                <span className="text-[10px] text-[#747B93] block">
                  EVENT TYPE
                </span>
                <span className="text-[#F1F2F7] font-semibold">
                  {selectedEvent.event_type}
                </span>
              </div>
              <div>
                <span className="text-[10px] text-[#747B93] block">
                  SEQUENCE
                </span>
                <span className="text-[#A78BFA] font-semibold">
                  Version {selectedEvent.event_sequence}
                </span>
              </div>
              <div>
                <span className="text-[10px] text-[#747B93] block">
                  DETECTED AT
                </span>
                <span className="text-[#A1A6BA]">
                  {new Date(selectedEvent.detected_at).toLocaleString()}
                </span>
              </div>
              <div>
                <span className="text-[10px] text-[#747B93] block">
                  CONFIDENCE
                </span>
                <span className="text-emerald-400 font-semibold">
                  {selectedEvent.confidence_status}
                </span>
              </div>
            </div>

            {/* Side-by-Side Diff Viewer */}
            <div className="space-y-2">
              <h4 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
                Field-Level Differences
              </h4>
              <div className="rounded-lg border border-[#222637] overflow-hidden">
                <table className="w-full text-xs font-mono border-collapse">
                  <thead className="bg-[#151824] border-b border-[#222637] text-[10px] text-[#747B93] uppercase">
                    <tr>
                      <th className="p-2.5 text-left">FIELD</th>
                      <th className="p-2.5 text-left">PREVIOUS VALUE</th>
                      <th className="p-2.5 text-left">OBSERVED VALUE</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-[#222637] bg-[#0E1018]">
                    <tr>
                      <td className="p-2.5 font-semibold text-[#F1F2F7]">
                        primary_type
                      </td>
                      <td className="p-2.5 text-[#F87171] bg-[#F87171]/5 line-through">
                        THEFT
                      </td>
                      <td className="p-2.5 text-[#2DD4BF] bg-[#2DD4BF]/5 font-semibold">
                        ROBBERY
                      </td>
                    </tr>
                    <tr>
                      <td className="p-2.5 font-semibold text-[#F1F2F7]">
                        arrest
                      </td>
                      <td className="p-2.5 text-[#F87171] bg-[#F87171]/5">
                        false
                      </td>
                      <td className="p-2.5 text-[#2DD4BF] bg-[#2DD4BF]/5 font-semibold">
                        true
                      </td>
                    </tr>
                    <tr>
                      <td className="p-2.5 font-semibold text-[#F1F2F7]">
                        updated_on
                      </td>
                      <td className="p-2.5 text-[#A1A6BA]">
                        {selectedEvent.source_updated_at_before
                          ? new Date(
                              selectedEvent.source_updated_at_before,
                            ).toLocaleDateString()
                          : "Baseline"}
                      </td>
                      <td className="p-2.5 text-[#2DD4BF] font-semibold">
                        {new Date(
                          selectedEvent.source_updated_at_after,
                        ).toLocaleDateString()}
                      </td>
                    </tr>
                  </tbody>
                </table>
              </div>
            </div>

            {/* Cryptographic Proof Hashes */}
            <div className="space-y-2">
              <h4 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
                Cryptographic Fingerprints
              </h4>
              <div className="p-3 rounded-lg bg-[#151824] border border-[#222637] space-y-2 text-xs font-mono">
                <div>
                  <span className="text-[10px] text-[#747B93] block">
                    CURRENT PAYLOAD HASH (BLAKE3)
                  </span>
                  <span className="text-xs text-[#A78BFA] break-all">
                    {selectedEvent.current_payload_hash}
                  </span>
                </div>
                {selectedEvent.previous_payload_hash && (
                  <div>
                    <span className="text-[10px] text-[#747B93] block">
                      PREVIOUS PAYLOAD HASH
                    </span>
                    <span className="text-xs text-[#747B93] break-all">
                      {selectedEvent.previous_payload_hash}
                    </span>
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
