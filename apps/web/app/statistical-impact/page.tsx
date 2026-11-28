import { Header } from "@/components/Header";
import { CohortMatrix } from "@/components/visualizations/CohortMatrix";
import { getStatisticalImpact } from "@/lib/api";
import { BarChart3, HelpCircle } from "lucide-react";

export default async function StatisticalImpactPage() {
  const cells = await getStatisticalImpact();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Statistical Impact Analytics" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="p-3.5 rounded-lg bg-[#151824] border border-[#292D40] flex items-start space-x-3 text-xs text-[#A1A6BA]">
          <HelpCircle className="h-4 w-4 text-[#8B5CF6] flex-shrink-0 mt-0.5" />
          <div>
            <span className="font-semibold text-[#F1F2F7]">
              Key Analytical Question:{" "}
            </span>
            <strong>
              How would a historical crime statistic differ depending on when
              the dataset was observed?
            </strong>
            The matrix below measures changes in reported crime totals for
            historical incident years as the dataset evolved over observation
            dates.
          </div>
        </div>

        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h2 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
              <BarChart3 className="h-4 w-4 text-[#8B5CF6]" />
              <span>Two-Dimensional Divergence Cohort Matrix</span>
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Incident occurrence year vs observatory snapshot date showing net
              count revisions
            </p>
          </div>
          <CohortMatrix cells={cells} />
        </div>
      </div>
    </div>
  );
}
