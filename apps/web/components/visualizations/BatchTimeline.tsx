"use client";

import { RevisionBatchCandidate } from "@/lib/types";
import { Layers } from "lucide-react";

interface BatchTimelineProps {
  batches: RevisionBatchCandidate[];
}

export function BatchTimeline({ batches }: BatchTimelineProps) {
  return (
    <div className="space-y-3">
      {batches.map((b) => (
        <div
          key={b.batch_id}
          className="p-3.5 rounded-lg bg-[#151824] border border-[#222637] hover:border-[#8B5CF6]/40 transition-colors space-y-2"
        >
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-2">
              <div className="p-1 rounded bg-[#8B5CF6]/20 border border-[#8B5CF6]/30 text-[#A78BFA]">
                <Layers className="h-3.5 w-3.5" />
              </div>
              <span className="text-xs font-semibold text-[#F1F2F7]">
                Batch Revision Burst ({b.event_count} events)
              </span>
            </div>
            <span className="font-mono text-[10px] px-2 py-0.5 rounded bg-[#191D2A] text-[#A78BFA] border border-[#292D40]">
              {b.dominant_category}
            </span>
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-4 gap-2 text-xs font-mono text-[#A1A6BA] pt-1">
            <div>
              <span className="text-[10px] text-[#747B93] block">Records</span>
              <span className="text-[#F1F2F7] font-semibold">
                {b.distinct_records}
              </span>
            </div>
            <div>
              <span className="text-[10px] text-[#747B93] block">
                Median Age
              </span>
              <span className="text-[#F1F2F7] font-semibold">
                {b.median_revision_age_days.toFixed(1)} d
              </span>
            </div>
            <div>
              <span className="text-[10px] text-[#747B93] block">
                Burst Origin
              </span>
              <span className="text-[#FBBF24] font-semibold">
                {b.source_time_burst ? "Source-Side Update" : "Detection Scan"}
              </span>
            </div>
            <div>
              <span className="text-[10px] text-[#747B93] block">
                Window Start
              </span>
              <span className="text-[#F1F2F7] text-[11px]">
                {new Date(b.window_start).toLocaleDateString()}
              </span>
            </div>
          </div>
        </div>
      ))}
    </div>
  );
}
