"use client";

import { GeographicAggregate } from "@/lib/types";

interface GeographicRevisionMapProps {
  aggregates: GeographicAggregate[];
}

export function GeographicRevisionMap({
  aggregates,
}: GeographicRevisionMapProps) {
  const maxRate = Math.max(
    ...aggregates.map((a) => a.revision_rate_per_100_records),
    1,
  );

  return (
    <div className="space-y-3">
      <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
        {aggregates.map((area) => {
          const barWidth = (area.revision_rate_per_100_records / maxRate) * 100;
          return (
            <div
              key={area.area_id}
              className="p-3 rounded-lg bg-[#151824] border border-[#222637] space-y-2 hover:border-[#292D40] transition-colors"
            >
              <div className="flex items-center justify-between">
                <div className="flex items-center space-x-2 truncate">
                  <span className="font-mono text-[10px] px-1.5 py-0.5 rounded bg-[#191D2A] text-[#A78BFA] border border-[#292D40]">
                    #{area.area_id}
                  </span>
                  <span className="text-xs font-semibold text-[#F1F2F7] truncate">
                    {area.area_name || `Area ${area.area_id}`}
                  </span>
                </div>
                <div className="text-xs font-mono font-bold text-[#F1F2F7]">
                  {area.revision_rate_per_100_records.toFixed(1)}%{" "}
                  <span className="text-[10px] text-[#747B93] font-normal">
                    revised
                  </span>
                </div>
              </div>

              {/* Progress rate bar */}
              <div className="w-full h-1.5 rounded-full bg-[#11131D] overflow-hidden">
                <div
                  className="h-full rounded-full bg-[#8B5CF6]"
                  style={{ width: `${barWidth}%` }}
                />
              </div>

              <div className="flex items-center justify-between text-[11px] text-[#A1A6BA] font-mono pt-1">
                <span>
                  {area.revised_records} / {area.total_records} records
                </span>
                <span>{area.classification_changes} class shifts</span>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
