import { Header } from "@/components/Header";
import { SnapshotWaterfall } from "@/components/visualizations/SnapshotWaterfall";
import { getSnapshotComparison, getSnapshots } from "@/lib/api";
import { ArrowRight, GitCompare } from "lucide-react";

export default async function CompareSnapshotsPage() {
  const [snapshots, comparison] = await Promise.all([
    getSnapshots(),
    getSnapshotComparison(),
  ]);

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Compare Snapshots" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        {/* Snapshot Selectors */}
        <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] flex flex-wrap items-center justify-between gap-4">
          <div className="space-y-1">
            <span className="text-[10px] font-mono text-[#747B93] uppercase block">
              REFERENCE SNAPSHOT A
            </span>
            <div className="font-mono text-xs font-semibold text-[#F1F2F7] px-3 py-1.5 rounded bg-[#11131D] border border-[#292D40]">
              Generation 1 (
              {new Date(comparison.snapshot_a_date).toLocaleDateString()}) • 200
              records
            </div>
          </div>

          <div className="flex items-center text-[#8B5CF6]">
            <ArrowRight className="h-5 w-5" />
          </div>

          <div className="space-y-1">
            <span className="text-[10px] font-mono text-[#747B93] uppercase block">
              TARGET SNAPSHOT B
            </span>
            <div className="font-mono text-xs font-semibold text-[#F1F2F7] px-3 py-1.5 rounded bg-[#11131D] border border-[#292D40]">
              Generation 4 (Current) • 248 records
            </div>
          </div>
        </div>

        {/* Waterfall Decomposition */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h2 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
              <GitCompare className="h-4 w-4 text-[#8B5CF6]" />
              <span>Waterfall Decomposition of Dataset Evolution</span>
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Net endpoint differences vs intervening gross modifications
              between selected observation dates
            </p>
          </div>
          <SnapshotWaterfall summary={comparison} />
        </div>

        {/* Difference Summary Cards */}
        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
          <div className="p-3.5 rounded-lg bg-[#151824] border border-[#222637]">
            <span className="text-[10px] text-[#747B93] block font-mono">
              NET COUNT DIFFERENCE
            </span>
            <span className="text-xl font-bold font-mono text-[#2DD4BF]">
              +{comparison.net_count_difference}
            </span>
          </div>
          <div className="p-3.5 rounded-lg bg-[#151824] border border-[#222637]">
            <span className="text-[10px] text-[#747B93] block font-mono">
              SUBSTANTIVELY MODIFIED
            </span>
            <span className="text-xl font-bold font-mono text-[#FBBF24]">
              {comparison.modified_between}
            </span>
          </div>
          <div className="p-3.5 rounded-lg bg-[#151824] border border-[#222637]">
            <span className="text-[10px] text-[#747B93] block font-mono">
              CLASSIFICATION DRIFT
            </span>
            <span className="text-xl font-bold font-mono text-[#A78BFA]">
              {comparison.classification_shifts}
            </span>
          </div>
          <div className="p-3.5 rounded-lg bg-[#151824] border border-[#222637]">
            <span className="text-[10px] text-[#747B93] block font-mono">
              GROSS INTERMEDIATE EVENTS
            </span>
            <span className="text-xl font-bold font-mono text-[#F1F2F7]">
              {comparison.gross_events_between}
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
