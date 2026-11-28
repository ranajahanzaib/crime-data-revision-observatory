import { Header } from "@/components/Header";
import { LatencyHistogram } from "@/components/visualizations/LatencyHistogram";
import { getLatencyDistribution } from "@/lib/api";
import { Clock } from "lucide-react";

export default async function RevisionLatencyPage() {
  const latency = await getLatencyDistribution();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Revision Latency & Age Analytics" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        {/* Distinction Banner: Revision Age vs Detection Lag */}
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] space-y-1">
            <span className="text-[10px] font-mono text-[#60A5FA] uppercase tracking-wider">
              Temporal Dimension 1
            </span>
            <h3 className="text-sm font-bold text-[#F1F2F7]">Revision Age</h3>
            <p className="text-xs text-[#747B93]">
              Defined as{" "}
              <code className="text-[#A1A6BA]">
                Source Modification Time − Incident Occurrence Time
              </code>
              . Measures how old the incident was when law enforcement last
              updated it.
            </p>
            <div className="text-2xl font-mono font-bold text-[#60A5FA] pt-2">
              {latency.median_days.toFixed(1)}{" "}
              <span className="text-xs text-[#747B93] font-normal">
                days median
              </span>
            </div>
          </div>

          <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] space-y-1">
            <span className="text-[10px] font-mono text-[#2DD4BF] uppercase tracking-wider">
              Temporal Dimension 2
            </span>
            <h3 className="text-sm font-bold text-[#F1F2F7]">Detection Lag</h3>
            <p className="text-xs text-[#747B93]">
              Defined as{" "}
              <code className="text-[#A1A6BA]">
                Observatory Detection Time − Source Modification Time
              </code>
              . Measures ingestion responsiveness and synchronization lag.
            </p>
            <div className="text-2xl font-mono font-bold text-[#2DD4BF] pt-2">
              2.4{" "}
              <span className="text-xs text-[#747B93] font-normal">
                minutes median
              </span>
            </div>
          </div>
        </div>

        {/* Latency Distribution Histogram */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h2 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
              <Clock className="h-4 w-4 text-[#60A5FA]" />
              <span>Revision Age Distribution Histogram</span>
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Discrete bucket distribution of elapsed days between crime
              occurrence and subsequent record revisions
            </p>
          </div>
          <LatencyHistogram distribution={latency} height={260} />
        </div>
      </div>
    </div>
  );
}
