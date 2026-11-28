"use client";

import { StatisticalImpactCohortCell } from "@/lib/types";

interface CohortMatrixProps {
  cells: StatisticalImpactCohortCell[];
}

export function CohortMatrix({ cells }: CohortMatrixProps) {
  const years = Array.from(new Set(cells.map((c) => c.incident_year))).sort(
    (a, b) => b - a,
  );
  const obsDates = Array.from(
    new Set(cells.map((c) => c.observation_date)),
  ).sort((a, b) => new Date(a).getTime() - new Date(b).getTime());

  const getCell = (year: number, date: string) => {
    return cells.find(
      (c) => c.incident_year === year && c.observation_date === date,
    );
  };

  return (
    <div className="overflow-x-auto">
      <table className="w-full text-xs border-collapse">
        <thead>
          <tr>
            <th className="p-2.5 text-left font-mono text-[10px] text-[#747B93] bg-[#11131D] border border-[#222637]">
              INCIDENT YEAR
            </th>
            {obsDates.map((d) => (
              <th
                key={d}
                className="p-2.5 text-center font-mono text-[10px] text-[#A1A6BA] bg-[#11131D] border border-[#222637]"
              >
                {new Date(d).toLocaleDateString(undefined, {
                  month: "short",
                  day: "numeric",
                })}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {years.map((year) => (
            <tr key={year}>
              <td className="p-2.5 font-mono text-xs font-semibold text-[#F1F2F7] bg-[#11131D]/60 border border-[#222637]">
                {year}
              </td>
              {obsDates.map((date) => {
                const c = getCell(year, date);
                if (!c)
                  return <td key={date} className="border border-[#222637]" />;

                const isPositive = c.net_change > 0;
                const isNegative = c.net_change < 0;

                return (
                  <td
                    key={date}
                    className="p-2.5 text-center font-mono text-xs border border-[#222637] transition-colors hover:bg-[#1D2132]"
                  >
                    <div className="font-semibold text-[#F1F2F7]">
                      {c.current_observed_count.toLocaleString()}
                    </div>
                    <div
                      className={`text-[10px] mt-0.5 ${
                        isPositive
                          ? "text-[#2DD4BF]"
                          : isNegative
                            ? "text-[#F87171]"
                            : "text-[#747B93]"
                      }`}
                    >
                      {isPositive ? `+${c.net_change}` : c.net_change}{" "}
                      <span>
                        (
                        {c.percentage_change > 0
                          ? `+${c.percentage_change}%`
                          : `${c.percentage_change}%`}
                        )
                      </span>
                    </div>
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
