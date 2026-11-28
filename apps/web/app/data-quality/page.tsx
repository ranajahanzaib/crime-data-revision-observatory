import { Header } from "@/components/Header";

const incidents = [
  {
    incident_id: "dq-001",
    rule: "UNPARSEABLE_COORDINATES",
    severity: "WARNING",
    record_id: "13500999",
    description:
      "Latitude string 'NaN' could not be parsed to valid f64 coordinate.",
    detected_at: "2026-11-28T06:00:00Z",
  },
  {
    incident_id: "dq-002",
    rule: "FUTURE_TIMESTAMP_DRIFT",
    severity: "INFO",
    record_id: "13500998",
    description:
      "Source reported updated_on timestamp 12 minutes ahead of system clock.",
    detected_at: "2026-11-27T11:00:00Z",
  },
];

export default function DataQualityPage() {
  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Data Quality & Quarantine" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold text-[#F1F2F7] tracking-tight">
              Ingestion Quality Guardrails
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Automated audit of schema conformance, coordinate sanitization,
              and quarantined records.
            </p>
          </div>
        </div>

        {/* Incidents Table */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] overflow-hidden">
          <table className="w-full text-left text-xs border-collapse">
            <thead className="bg-[#11131D] text-[#747B93] font-mono text-[11px] uppercase border-b border-[#222637]">
              <tr>
                <th className="p-3">INCIDENT ID</th>
                <th className="p-3">RULE NAME</th>
                <th className="p-3">SEVERITY</th>
                <th className="p-3">RECORD ID</th>
                <th className="p-3">DESCRIPTION</th>
                <th className="p-3">DETECTED AT</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#222637]">
              {incidents.map((inc) => (
                <tr
                  key={inc.incident_id}
                  className="hover:bg-[#191D2A] transition-colors"
                >
                  <td className="p-3 font-mono font-semibold text-[#F1F2F7]">
                    {inc.incident_id}
                  </td>
                  <td className="p-3 font-mono text-[#A78BFA]">{inc.rule}</td>
                  <td className="p-3">
                    <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-amber-500/10 text-amber-400 border border-amber-500/30">
                      {inc.severity}
                    </span>
                  </td>
                  <td className="p-3 font-mono text-[#F1F2F7]">
                    #{inc.record_id}
                  </td>
                  <td className="p-3 text-[#A1A6BA] max-w-md">
                    {inc.description}
                  </td>
                  <td className="p-3 font-mono text-[11px] text-[#747B93]">
                    {new Date(inc.detected_at).toLocaleString()}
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
