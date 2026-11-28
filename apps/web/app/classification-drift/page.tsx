import { Header } from "@/components/Header";
import { ClassificationMatrix } from "@/components/visualizations/ClassificationMatrix";
import { ClassificationSankey } from "@/components/visualizations/ClassificationSankey";
import {
  getClassificationMatrix,
  getClassificationTransitions,
} from "@/lib/api";
import { GitCompare, Info } from "lucide-react";

export default async function ClassificationDriftPage() {
  const [transitions, matrix] = await Promise.all([
    getClassificationTransitions(),
    getClassificationMatrix(),
  ]);

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Classification Drift Analytics" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        {/* Methodological Context Note */}
        <div className="p-3.5 rounded-lg bg-[#151824] border border-[#292D40] flex items-start space-x-3 text-xs text-[#A1A6BA]">
          <Info className="h-4 w-4 text-[#8B5CF6] flex-shrink-0 mt-0.5" />
          <div>
            <span className="font-semibold text-[#F1F2F7]">
              Methodological Note:{" "}
            </span>
            Classification revisions represent administrative and investigative
            updates in source records over time. A reclassification from Theft
            to Robbery or Battery to Assault reflects dataset evolution, not
            proof that previous reporting was improper.
          </div>
        </div>

        {/* Sankey Flow Diagram */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="flex items-center justify-between border-b border-[#222637] pb-3">
            <div>
              <h2 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
                <GitCompare className="h-4 w-4 text-[#8B5CF6]" />
                <span>Classification Transition Flows</span>
              </h2>
              <p className="text-xs text-[#747B93] mt-0.5">
                Ribbon width is proportional to transition volume between prior
                and subsequent classifications
              </p>
            </div>
          </div>
          <ClassificationSankey transitions={transitions} height={320} />
        </div>

        {/* Transition Matrix Heatmap */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="flex items-center justify-between border-b border-[#222637] pb-3">
            <div>
              <h2 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider">
                Classification Transition Matrix
              </h2>
              <p className="text-xs text-[#747B93] mt-0.5">
                Cell intensity corresponds to observed reclassification volume
                between category pairs
              </p>
            </div>
          </div>
          <ClassificationMatrix cells={matrix} />
        </div>
      </div>
    </div>
  );
}
