import { Header } from "@/components/Header";
import { getReconciliationRuns } from "@/lib/api";

export default async function ReconciliationPage() {
  const runs = await getReconciliationRuns();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Reconciliation Observability" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold text-[#F1F2F7] tracking-tight">
              Reconciliation Audit Log
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Auditing exhaustive identity & content fingerprint scans to detect
              silent modifications and missing records.
            </p>
          </div>
        </div>

        {/* Missing Record Lifecycle Explanation */}
        <div className="p-4 rounded-xl bg-[#151824] border border-[#222637] space-y-3">
          <h3 className="text-xs font-semibold text-[#F1F2F7] uppercase tracking-wider">
            Missing Record Lifecycle Protocol
          </h3>
          <div className="flex flex-wrap items-center gap-2 text-xs font-mono">
            <span className="px-2.5 py-1 rounded bg-[#2DD4BF]/10 text-[#2DD4BF] border border-[#2DD4BF]/30">
              PRESENT
            </span>
            <span className="text-[#747B93]">→ (1 scan absence) →</span>
            <span className="px-2.5 py-1 rounded bg-[#FBBF24]/10 text-[#FBBF24] border border-[#FBBF24]/30">
              MISSING CANDIDATE
            </span>
            <span className="text-[#747B93]">→ (2+ qualifying scans) →</span>
            <span className="px-2.5 py-1 rounded bg-[#F87171]/10 text-[#F87171] border border-[#F87171]/30">
              MISSING CONFIRMED
            </span>
            <span className="text-[#747B93]">
              → (observed in source again) →
            </span>
            <span className="px-2.5 py-1 rounded bg-[#60A5FA]/10 text-[#60A5FA] border border-[#60A5FA]/30">
              REAPPEARED
            </span>
          </div>
        </div>

        {/* Reconciliation Runs Table */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] overflow-hidden">
          <table className="w-full text-left text-xs border-collapse">
            <thead className="bg-[#11131D] text-[#747B93] font-mono text-[11px] uppercase border-b border-[#222637]">
              <tr>
                <th className="p-3">RUN ID</th>
                <th className="p-3">SCOPE</th>
                <th className="p-3">STATUS</th>
                <th className="p-3">EXAMINED</th>
                <th className="p-3">CANDIDATES</th>
                <th className="p-3">CONFIRMED MISSING</th>
                <th className="p-3">REAPPEARED</th>
                <th className="p-3">SILENT MODS</th>
                <th className="p-3">COVERAGE</th>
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
                  <td className="p-3 font-mono text-[#A78BFA]">{r.scope}</td>
                  <td className="p-3">
                    <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-400 border border-emerald-500/30">
                      {r.status}
                    </span>
                  </td>
                  <td className="p-3 font-mono text-[#F1F2F7]">
                    {r.records_examined}
                  </td>
                  <td className="p-3 font-mono text-[#FBBF24]">
                    {r.missing_candidates_detected}
                  </td>
                  <td className="p-3 font-mono text-[#F87171]">
                    {r.missing_confirmed_detected}
                  </td>
                  <td className="p-3 font-mono text-[#60A5FA]">
                    +{r.reappeared_records_detected}
                  </td>
                  <td className="p-3 font-mono text-[#A78BFA]">
                    {r.silent_modifications_detected}
                  </td>
                  <td className="p-3 font-mono text-emerald-400">
                    {(r.coverage_ratio * 100).toFixed(0)}%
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
