import { Header } from "@/components/Header";
import { Database, ExternalLink } from "lucide-react";

export default function CatalogPage() {
  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Dataset Catalog" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#222637] pb-4">
            <div>
              <div className="flex items-center space-x-2">
                <Database className="h-5 w-5 text-[#8B5CF6]" />
                <h2 className="text-base font-bold text-[#F1F2F7]">
                  Crimes - 2001 to Present
                </h2>
                <span className="text-xs font-mono px-2 py-0.5 rounded bg-[#191D2A] text-[#2DD4BF] border border-[#292D40]">
                  ACTIVE OBSERVATION
                </span>
              </div>
              <p className="text-xs text-[#747B93] mt-1">
                Official City of Chicago open data portal resource powered by
                Socrata Open Data API (SODA).
              </p>
            </div>

            <a
              href="https://data.cityofchicago.org/Public-Safety/Crimes-2001-to-Present/ijzp-q8t2"
              target="_blank"
              rel="noopener noreferrer"
              className="h-8 px-3 rounded-md bg-[#191D2A] border border-[#292D40] text-xs text-[#A1A6BA] hover:text-[#F1F2F7] flex items-center space-x-1.5 transition-colors"
            >
              <span>Source Dataset</span>
              <ExternalLink className="h-3 w-3" />
            </a>
          </div>

          <div className="grid grid-cols-2 sm:grid-cols-4 gap-4 text-xs font-mono">
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                IDENTIFIER
              </span>
              <span className="text-[#F1F2F7] font-semibold">ijzp-q8t2</span>
            </div>
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                PUBLISHER
              </span>
              <span className="text-[#F1F2F7]">Chicago Police Dept</span>
            </div>
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                PRIMARY IDENTITY
              </span>
              <span className="text-[#2DD4BF] font-semibold">
                id (Record ID)
              </span>
            </div>
            <div className="p-3 rounded-lg bg-[#11131D] border border-[#222637]">
              <span className="text-[10px] text-[#747B93] block">
                TEMPORAL WATERMARK
              </span>
              <span className="text-[#A78BFA] font-semibold">updated_on</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
