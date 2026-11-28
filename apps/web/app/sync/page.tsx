import { Header } from "@/components/Header";
import { getSyncRuns } from "@/lib/api";

export default async function SyncRunsPage() {
  const runs = await getSyncRuns();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Synchronization Observability" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold text-[#F1F2F7] tracking-tight">
              Synchronization Execution Runs
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Audit log of incremental synchronization runs, keyset pagination
              checkpoints, and download throughput.
            </p>
          </div>
        </div>

        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] overflow-hidden">
          <table className="w-full text-left text-xs border-collapse">
            <thead className="bg-[#11131D] text-[#747B93] font-mono text-[11px] uppercase border-b border-[#222637]">
              <tr>
                <th className="p-3">RUN ID</th>
                <th className="p-3">TYPE</th>
                <th className="p-3">STATUS</th>
                <th className="p-3">STARTED</th>
                <th className="p-3">DURATION</th>
                <th className="p-3">RETRIEVED</th>
                <th className="p-3">ADDED</th>
                <th className="p-3">MODIFIED</th>
                <th className="p-3">METADATA</th>
                <th className="p-3">UNCHANGED</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#222637]">
              {runs.map((r) => (
                <tr
                  key={r.run_id}
                  className="hover:bg-[#191D2A] transition-colors"
                >
                  <td className="p-3 font-mono font-semibold text-[#F1F2F7]">
                    {r.run_id}
                  </td>
                  <td className="p-3 font-mono text-[#A1A6BA]">{r.run_type}</td>
                  <td className="p-3">
                    <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-400 border border-emerald-500/30">
                      {r.status}
                    </span>
                  </td>
                  <td className="p-3 font-mono text-[11px] text-[#A1A6BA]">
                    {new Date(r.started_at).toLocaleString()}
                  </td>
                  <td className="p-3 font-mono text-[#F1F2F7]">
                    {(r.duration_ms || 0) / 1000}s
                  </td>
                  <td className="p-3 font-mono text-[#F1F2F7]">
                    {r.records_retrieved}
                  </td>
                  <td className="p-3 font-mono text-[#2DD4BF]">
                    +{r.records_added}
                  </td>
                  <td className="p-3 font-mono text-[#FBBF24]">
                    {r.records_modified}
                  </td>
                  <td className="p-3 font-mono text-[#94A3B8]">
                    {r.metadata_updates}
                  </td>
                  <td className="p-3 font-mono text-[#747B93]">
                    {r.records_unchanged}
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
