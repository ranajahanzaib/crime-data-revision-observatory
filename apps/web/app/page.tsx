import { Header } from "@/components/Header";
import { KpiStrip } from "@/components/KpiStrip";
import { ClassificationSankey } from "@/components/visualizations/ClassificationSankey";
import { LatencyHistogram } from "@/components/visualizations/LatencyHistogram";
import { RevisionActivityChart } from "@/components/visualizations/RevisionActivityChart";
import {
  getClassificationTransitions,
  getFieldVolatility,
  getLatencyDistribution,
  getOverviewKpis,
  getRevisions,
  getTimeSeries,
} from "@/lib/api";
import { ArrowRight, Clock, Shield, TrendingUp } from "lucide-react";
import Link from "next/link";

export default async function OverviewPage() {
  const [kpi, timeSeries, revisionsData, fields, transitions, latencyDist] =
    await Promise.all([
      getOverviewKpis(),
      getTimeSeries(),
      getRevisions(10, 0),
      getFieldVolatility(),
      getClassificationTransitions(),
      getLatencyDistribution(),
    ]);

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Overview Dashboard" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        {/* KPI Strip */}
        <KpiStrip kpi={kpi} />

        {/* 2-Column Main Layout */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          {/* Main Chart Column (2 cols) */}
          <div className="lg:col-span-2 space-y-6">
            {/* Revision Activity Stacked Bar Chart */}
            <div className="p-4 rounded-xl bg-[#151824] border border-[#222637]">
              <div className="flex items-center justify-between pb-3 border-b border-[#222637]">
                <div>
                  <h2 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
                    Revision Activity Over Time
                  </h2>
                  <p className="text-[11px] text-[#747B93] mt-0.5">
                    Stacked observation volume by event category across
                    detection dates
                  </p>
                </div>
                <Link
                  href="/activity"
                  className="text-xs text-[#A78BFA] hover:text-[#C4B5FD] flex items-center space-x-1"
                >
                  <span>Activity View</span>
                  <ArrowRight className="h-3 w-3" />
                </Link>
              </div>

              <div className="pt-4">
                <RevisionActivityChart data={timeSeries} height={260} />
              </div>
            </div>

            {/* Classification Transitions Sankey Preview */}
            <div className="p-4 rounded-xl bg-[#151824] border border-[#222637]">
              <div className="flex items-center justify-between pb-3 border-b border-[#222637]">
                <div>
                  <h2 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
                    Observed Classification Drift
                  </h2>
                  <p className="text-[11px] text-[#747B93] mt-0.5">
                    Flow trajectories from initial baseline classification to
                    revised classification
                  </p>
                </div>
                <Link
                  href="/classification-drift"
                  className="text-xs text-[#A78BFA] hover:text-[#C4B5FD] flex items-center space-x-1"
                >
                  <span>Transition Matrix</span>
                  <ArrowRight className="h-3 w-3" />
                </Link>
              </div>

              <div className="pt-4">
                <ClassificationSankey
                  transitions={transitions.slice(0, 6)}
                  height={260}
                />
              </div>
            </div>

            {/* Field Volatility & Latency Split */}
            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              {/* Field Changes Table */}
              <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] flex flex-col justify-between">
                <div>
                  <div className="flex items-center justify-between pb-2 border-b border-[#222637]">
                    <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-1.5">
                      <TrendingUp className="h-3.5 w-3.5 text-[#2DD4BF]" />
                      <span>Volatile Fields</span>
                    </h3>
                    <Link
                      href="/field-volatility"
                      className="text-[11px] text-[#A78BFA] hover:underline"
                    >
                      All Fields
                    </Link>
                  </div>
                  <div className="divide-y divide-[#222637] pt-1">
                    {fields.slice(0, 4).map((f) => (
                      <div
                        key={f.field_name}
                        className="py-2 flex items-center justify-between text-xs"
                      >
                        <div>
                          <span className="font-mono font-medium text-[#F1F2F7]">
                            {f.field_name}
                          </span>
                          <span className="block text-[10px] text-[#747B93] font-mono">
                            {f.distinct_records_affected} records affected
                          </span>
                        </div>
                        <div className="text-right font-mono">
                          <span className="text-sm font-bold text-[#F1F2F7]">
                            {f.total_changes}
                          </span>
                          <span className="block text-[10px] text-[#A1A6BA]">
                            changes
                          </span>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              </div>

              {/* Revision Age Histogram */}
              <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] flex flex-col justify-between">
                <div>
                  <div className="flex items-center justify-between pb-2 border-b border-[#222637]">
                    <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-1.5">
                      <Clock className="h-3.5 w-3.5 text-[#60A5FA]" />
                      <span>Revision Age Distribution</span>
                    </h3>
                    <Link
                      href="/revision-latency"
                      className="text-[11px] text-[#A78BFA] hover:underline"
                    >
                      Cohorts
                    </Link>
                  </div>
                  <div className="pt-2">
                    <LatencyHistogram distribution={latencyDist} height={180} />
                  </div>
                </div>
              </div>
            </div>
          </div>

          {/* Right Activity Panel (1 col) */}
          <div className="space-y-6">
            {/* Live Activity Stream */}
            <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] flex flex-col h-full">
              <div className="flex items-center justify-between pb-3 border-b border-[#222637]">
                <div className="flex items-center space-x-2">
                  <span className="h-2 w-2 rounded-full bg-emerald-500 animate-pulse" />
                  <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
                    Recent Revisions
                  </h3>
                </div>
                <Link
                  href="/revisions"
                  className="text-xs text-[#A78BFA] hover:text-[#C4B5FD] flex items-center space-x-1"
                >
                  <span>Explorer</span>
                  <ArrowRight className="h-3 w-3" />
                </Link>
              </div>

              <div className="divide-y divide-[#222637] flex-1 overflow-y-auto max-h-[560px] pt-1">
                {revisionsData.items.map((rev) => (
                  <div
                    key={rev.event_id}
                    className="py-2.5 space-y-1 hover:bg-[#191D2A] px-2 rounded-md transition-colors"
                  >
                    <div className="flex items-center justify-between text-xs">
                      <span className="font-mono text-[11px] font-semibold text-[#F1F2F7]">
                        #{rev.record_id}
                      </span>
                      <span
                        className={`text-[9px] font-mono px-1.5 py-0.5 rounded border uppercase ${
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
                    </div>

                    <div className="flex items-center justify-between text-[11px] text-[#A1A6BA]">
                      <span>{rev.changed_field_count} fields changed</span>
                      <span className="font-mono text-[10px] text-[#747B93]">
                        {new Date(rev.detected_at).toLocaleTimeString([], {
                          hour: "2-digit",
                          minute: "2-digit",
                        })}
                      </span>
                    </div>

                    <div className="flex flex-wrap gap-1 pt-0.5">
                      {rev.revision_categories.map((cat) => (
                        <span
                          key={cat}
                          className="text-[9px] font-mono text-[#A78BFA] bg-[#8B5CF6]/10 px-1 rounded"
                        >
                          {cat}
                        </span>
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            </div>

            {/* Health & Synchronization Status Card */}
            <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] space-y-3">
              <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-1.5">
                <Shield className="h-3.5 w-3.5 text-emerald-400" />
                <span>Observatory Integrity</span>
              </h3>
              <div className="space-y-2 text-xs">
                <div className="flex items-center justify-between text-[#A1A6BA]">
                  <span>Last Sync Run:</span>
                  <span className="font-mono text-emerald-400">
                    Completed (45s)
                  </span>
                </div>
                <div className="flex items-center justify-between text-[#A1A6BA]">
                  <span>Reconciliation:</span>
                  <span className="font-mono text-[#F1F2F7]">
                    100% Coverage (Full)
                  </span>
                </div>
                <div className="flex items-center justify-between text-[#A1A6BA]">
                  <span>Checksum Verification:</span>
                  <span className="font-mono text-[#A78BFA]">
                    BLAKE3 Verified
                  </span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
