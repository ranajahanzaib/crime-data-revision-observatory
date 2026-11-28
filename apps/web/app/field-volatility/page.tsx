import { Header } from "@/components/Header";
import { getFieldVolatility } from "@/lib/api";

export default async function FieldVolatilityPage() {
  const fields = await getFieldVolatility();

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Field Volatility Analytics" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-lg font-bold text-[#F1F2F7] tracking-tight">
              Field Volatility Rankings
            </h2>
            <p className="text-xs text-[#747B93] mt-0.5">
              Quantifying change frequency, distinct affected records, and null
              transitions across all monitored fields.
            </p>
          </div>
        </div>

        {/* Volatility Table */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] overflow-hidden">
          <table className="w-full text-left text-xs border-collapse">
            <thead className="bg-[#11131D] text-[#747B93] font-mono text-[11px] uppercase border-b border-[#222637]">
              <tr>
                <th className="p-3">FIELD NAME</th>
                <th className="p-3">TYPE</th>
                <th className="p-3">CLASSIFICATION</th>
                <th className="p-3">TOTAL CHANGES</th>
                <th className="p-3">AFFECTED RECORDS</th>
                <th className="p-3">CHANGES / RECORD</th>
                <th className="p-3">NULL → VALUE</th>
                <th className="p-3">VALUE → NULL</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-[#222637]">
              {fields.map((f) => (
                <tr
                  key={f.field_name}
                  className="hover:bg-[#191D2A] transition-colors"
                >
                  <td className="p-3 font-mono font-semibold text-[#F1F2F7]">
                    {f.field_name}
                  </td>
                  <td className="p-3 font-mono text-[#A1A6BA]">
                    {f.field_type}
                  </td>
                  <td className="p-3">
                    <span
                      className={`text-[10px] font-mono px-2 py-0.5 rounded border ${
                        f.is_substantive
                          ? "bg-[#8B5CF6]/15 text-[#C4B5FD] border-[#8B5CF6]/30"
                          : "bg-[#94A3B8]/15 text-[#94A3B8] border-[#94A3B8]/30"
                      }`}
                    >
                      {f.is_substantive ? "SUBSTANTIVE" : "METADATA"}
                    </span>
                  </td>
                  <td className="p-3 font-mono font-bold text-[#F1F2F7]">
                    {f.total_changes}
                  </td>
                  <td className="p-3 font-mono text-[#A1A6BA]">
                    {f.distinct_records_affected}
                  </td>
                  <td className="p-3 font-mono text-[#A78BFA]">
                    {f.change_rate_per_record.toFixed(2)}
                  </td>
                  <td className="p-3 font-mono text-[#2DD4BF]">
                    +{f.null_to_value_transitions}
                  </td>
                  <td className="p-3 font-mono text-[#F87171]">
                    -{f.value_to_null_transitions}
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
