import { Header } from "@/components/Header";
import { GeographicRevisionMap } from "@/components/visualizations/GeographicRevisionMap";
import { getGeographicAggregates } from "@/lib/api";
import { MapPin, ShieldAlert } from "lucide-react";

export default async function GeographyPage() {
  const aggregates = await getGeographicAggregates();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Geographic Revision Analysis" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="p-3.5 rounded-lg bg-[#151824] border border-[#292D40] flex items-start space-x-3 text-xs text-[#A1A6BA]">
          <ShieldAlert className="h-4 w-4 text-[#8B5CF6] flex-shrink-0 mt-0.5" />
          <div>
            <span className="font-semibold text-[#F1F2F7]">
              Privacy & Purpose Notice:{" "}
            </span>
            This page visualizes aggregate revision intensity by administrative
            area (Chicago Community Areas). It is a{" "}
            <strong>data revision rate map</strong>, NOT a crime-risk map. Exact
            incident locations are masked to prevent individual surveillance and
            honor privacy boundaries.
          </div>
        </div>

        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h2 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
              <MapPin className="h-4 w-4 text-[#8B5CF6]" />
              <span>Community Area Revision Rates</span>
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Normalized revision rates per 100 reported records across City of
              Chicago community areas
            </p>
          </div>
          <GeographicRevisionMap aggregates={aggregates} />
        </div>
      </div>
    </div>
  );
}
