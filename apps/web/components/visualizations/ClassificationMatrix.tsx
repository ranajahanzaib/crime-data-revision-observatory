"use client";

import { ClassificationMatrixCell } from "@/lib/types";

interface ClassificationMatrixProps {
  cells: ClassificationMatrixCell[];
}

export function ClassificationMatrix({ cells }: ClassificationMatrixProps) {
  const fromClasses = Array.from(new Set(cells.map((c) => c.from_class)));
  const toClasses = Array.from(new Set(cells.map((c) => c.to_class)));
  const maxVal = Math.max(...cells.map((c) => c.count), 1);

  const getCellCount = (from: string, to: string) => {
    return (
      cells.find((c) => c.from_class === from && c.to_class === to)?.count || 0
    );
  };

  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs border-collapse">
        <thead>
          <tr>
            <th className="p-2 text-left font-mono text-[10px] text-[#747B93] bg-[#11131D] border border-[#222637]">
              FROM \ TO
            </th>
            {toClasses.map((to) => (
              <th
                key={to}
                className="p-2 text-center font-mono text-[10px] text-[#A1A6BA] bg-[#11131D] border border-[#222637] truncate max-w-[100px]"
              >
                {to}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {fromClasses.map((from) => (
            <tr key={from}>
              <td className="p-2 font-mono text-[11px] font-medium text-[#A1A6BA] bg-[#11131D]/50 border border-[#222637] truncate max-w-[140px]">
                {from}
              </td>
              {toClasses.map((to) => {
                const count = getCellCount(from, to);
                const intensity = count > 0 ? Math.min(count / maxVal, 1.0) : 0;
                return (
                  <td
                    key={to}
                    className="p-2 text-center font-mono text-[11px] border border-[#222637] transition-colors"
                    style={{
                      backgroundColor:
                        count > 0
                          ? `rgba(139, 92, 246, ${0.15 + intensity * 0.7})`
                          : "transparent",
                      color: count > 0 ? "#F1F2F7" : "#5A6178",
                    }}
                    title={`${from} → ${to}: ${count} revisions`}
                  >
                    {count > 0 ? count : "-"}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
