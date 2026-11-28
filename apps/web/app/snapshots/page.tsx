import { Header } from "@/components/Header";
import { getSnapshots } from "@/lib/api";
import { GitCompare } from "lucide-react";
import Link from "next/link";

export default async function SnapshotsPage() {
  const snapshots = await getSnapshots();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Snapshot Explorer" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold text-[#F1F2F7] tracking-tight">
              Observation Snapshots
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Immutable snapshot generations published through the atomic
              publication protocol.
            </p>
          </div>
          <Link
            href="/snapshots/compare"
            className="h-8 px-3 rounded-md bg-[#8B5CF6] text-white text-xs font-semibold flex items-center space-x-1.5 hover:bg-[#7C3AED] transition-colors"
          >
            <GitCompare className="h-3.5 w-3.5" />
            <span>Compare Snapshots</span>
          </Link>
        </div>

        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] overflow-hidden">
          <table className="w-full text-left text-xs border-collapse">
            <thead className="bg-[#11131D] text-[#747B93] font-mono text-[11px] uppercase border-b border-[#222637]">
              <tr>
                <th className="p-3">GENERATION</th>
                <th className="p-3">OBSERVED AT</th>
                <th className="p-3">RECORDS</th>
                <th className="p-3">REVISION EVENTS</th>
                <th className="p-3">STATUS</th>
                <th className="p-3">STORAGE FOOTPRINT</th>
                <th className="p-3">CHECKSUM</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#222637]">
              {snapshots.map((s) => (
                <tr
                  key={s.manifest_id}
                  className="hover:bg-[#191D2A] transition-colors"
                >
                  <td className="p-3 font-mono font-bold text-[#A78BFA]">
                    Gen {s.generation}
                  </td>
                  <td className="p-3 font-mono text-[#F1F2F7]">
                    {new Date(s.observed_at).toLocaleString()}
                  </td>
                  <td className="p-3 font-mono font-semibold text-[#F1F2F7]">
                    {s.record_count.toLocaleString()}
                  </td>
                  <td className="p-3 font-mono text-[#A1A6BA]">
                    {s.revision_event_count.toLocaleString()}
                  </td>
                  <td className="p-3">
                    <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-400 border border-emerald-500/30">
                      {s.reconciliation_status}
                    </span>
                  </td>
                  <td className="p-3 font-mono text-[#A1A6BA]">
                    {(s.storage_footprint_bytes / 1024).toFixed(1)} KB
                  </td>
                  <td className="p-3 font-mono text-[10px] text-[#747B93] truncate max-w-[120px]">
                    {s.checksum}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
