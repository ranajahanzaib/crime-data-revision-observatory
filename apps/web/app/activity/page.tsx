import { Header } from "@/components/Header";
import { getRevisions } from "@/lib/api";

export default async function ActivityPage() {
  const data = await getRevisions(50, 0);

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Live Revision Activity" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold text-[#F1F2F7] tracking-tight">
              Real-Time Revision Stream
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Audited log of every observed event detected across
              synchronization and reconciliation runs.
            </p>
          </div>
        </div>

        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] divide-y divide-[#222637]">
          {data.items.map((rev) => (
            <div
              key={rev.event_id}
              className="py-3 flex flex-wrap items-center justify-between gap-3 text-xs"
            >
              <div className="space-y-1">
                <div className="flex items-center space-x-2">
                  <span className="font-mono font-bold text-[#F1F2F7]">
                    #{rev.record_id}
                  </span>
                  <span
                    className={`text-[9px] font-mono px-2 py-0.5 rounded border uppercase ${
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
                  <span className="font-mono text-[11px] text-[#A78BFA]">
                    Version {rev.event_sequence}
                  </span>
                </div>
                <div className="flex items-center space-x-2 text-[#747B93] text-[11px]">
                  <span>{rev.changed_field_count} changed fields</span>
                  <span>•</span>
                  <span>
                    Categories: {rev.revision_categories.join(", ") || "None"}
                  </span>
                </div>
              </div>

              <div className="text-right font-mono text-[11px] text-[#A1A6BA]">
                <div>
                  Detected: {new Date(rev.detected_at).toLocaleString()}
                </div>
                <div className="text-[10px] text-[#747B93]">
                  Sync Run: {rev.sync_run_id.slice(0, 8)}...
                </div>
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
