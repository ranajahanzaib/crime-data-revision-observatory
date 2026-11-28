import { Header } from "@/components/Header";
import { BatchTimeline } from "@/components/visualizations/BatchTimeline";
import { getRevisionBatches } from "@/lib/api";
import { AlertTriangle, Layers } from "lucide-react";

export default async function RevisionBatchesPage() {
  const batches = await getRevisionBatches();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Revision Batches & Burst Detection" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold text-[#F1F2F7] tracking-tight">
              Detected Revision Batches
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Identifying unusual statistical concentrations of revision events
              in source time vs detection time.
            </p>
          </div>
        </div>

        <div className="p-3.5 rounded-lg bg-[#151824] border border-[#292D40] flex items-start space-x-3 text-xs text-[#A1A6BA]">
          <AlertTriangle className="h-4 w-4 text-[#FBBF24] flex-shrink-0 mt-0.5" />
          <div>
            <span className="font-semibold text-[#F1F2F7]">
              Analytical Caution:{" "}
            </span>
            A burst in observatory detection timestamps following downtime or
            network interruption is an ingestion catch-up artifact, whereas a
            burst in source modification timestamps represents clustered
            administrative action by the agency.
          </div>
        </div>

        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h3 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
              <Layers className="h-4 w-4 text-[#8B5CF6]" />
              <span>Candidate Batch Windows</span>
            </h3>
          </div>
          <BatchTimeline batches={batches} />
        </div>
      </div>
    </div>
  );
}
