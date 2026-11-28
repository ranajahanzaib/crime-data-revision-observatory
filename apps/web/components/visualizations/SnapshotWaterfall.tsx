"use client";

import { SnapshotComparisonSummary } from "@/lib/types";

interface SnapshotWaterfallProps {
  summary: SnapshotComparisonSummary;
}

export function SnapshotWaterfall({ summary }: SnapshotWaterfallProps) {
  const steps = [
    {
      label: "Snapshot A (Start)",
      value: summary.records_in_a,
      color: "bg-[#81879B]",
      text: "text-[#81879B]",
    },
    {
      label: "Added Records (+)",
      value: summary.added_in_b,
      color: "bg-[#2DD4BF]",
      text: "text-[#2DD4BF]",
      isDelta: true,
    },
    {
      label: "Confirmed Missing (-)",
      value: -summary.missing_in_b,
      color: "bg-[#F87171]",
      text: "text-[#F87171]",
      isDelta: true,
    },
    {
      label: "Substantively Modified",
      value: summary.modified_between,
      color: "bg-[#FBBF24]",
      text: "text-[#FBBF24]",
    },
    {
      label: "Snapshot B (End)",
      value: summary.records_in_b,
      color: "bg-[#8B5CF6]",
      text: "text-[#A78BFA]",
    },
  ];

  const maxVal = Math.max(summary.records_in_a, summary.records_in_b, 1);

  return (
    <div className="space-y-4">
      <div className="space-y-2.5">
        {steps.map((s) => {
          const absVal = Math.abs(s.value);
          const widthPct = Math.min((absVal / maxVal) * 100, 100);
          return (
            <div key={s.label} className="space-y-1">
              <div className="flex items-center justify-between text-xs">
                <span className="text-[#A1A6BA] font-medium">{s.label}</span>
                <span className={`font-mono font-semibold ${s.text}`}>
                  {s.isDelta && s.value > 0
                    ? `+${s.value}`
                    : s.value.toLocaleString()}
                </span>
              </div>
              <div className="w-full h-3 rounded bg-[#11131D] overflow-hidden">
                <div
                  className={`h-full rounded ${s.color} transition-all duration-300`}
                  style={{ width: `${Math.max(widthPct, 4)}%` }}
                />
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
