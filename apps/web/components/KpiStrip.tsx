import { OverviewKpi } from "@/lib/types";
import {
  Clock,
  Database,
  EyeOff,
  FileEdit,
  History,
  Shield,
} from "lucide-react";

interface KpiStripProps {
  kpi: OverviewKpi;
}

export function KpiStrip({ kpi }: KpiStripProps) {
  const cards = [
    {
      label: "Current Observed Records",
      value: kpi.current_records.toLocaleString(),
      subtext: `Baseline: ${kpi.baseline_records.toLocaleString()}`,
      icon: Database,
      color: "text-[#2DD4BF]",
      bg: "bg-[#2DD4BF]/10",
      border: "border-[#2DD4BF]/20",
    },
    {
      label: "Observed Revision Events",
      value: kpi.total_revisions.toLocaleString(),
      subtext: `${kpi.total_field_changes.toLocaleString()} field changes`,
      icon: History,
      color: "text-[#A78BFA]",
      bg: "bg-[#A78BFA]/10",
      border: "border-[#A78BFA]/20",
    },
    {
      label: "Modified Records",
      value: kpi.substantively_modified_records.toLocaleString(),
      subtext: `${(kpi.modified_record_share * 100).toFixed(1)}% modified share`,
      icon: FileEdit,
      color: "text-[#FBBF24]",
      bg: "bg-[#FBBF24]/10",
      border: "border-[#FBBF24]/20",
    },
    {
      label: "Confirmed Missing",
      value: kpi.confirmed_missing.toLocaleString(),
      subtext: `${kpi.missing_candidates} pending candidates`,
      icon: EyeOff,
      color: "text-[#F87171]",
      bg: "bg-[#F87171]/10",
      border: "border-[#F87171]/20",
    },
    {
      label: "Median Revision Age",
      value: `${kpi.median_revision_age_days.toFixed(1)} d`,
      subtext: "Reported incident to revision",
      icon: Clock,
      color: "text-[#60A5FA]",
      bg: "bg-[#60A5FA]/10",
      border: "border-[#60A5FA]/20",
    },
    {
      label: "Median Detection Lag",
      value: `${(kpi.median_detection_lag_seconds / 60).toFixed(1)} m`,
      subtext: "Source update to detection",
      icon: Shield,
      color: "text-[#94A3B8]",
      bg: "bg-[#94A3B8]/10",
      border: "border-[#94A3B8]/20",
    },
  ];

  return (
    <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3">
      {cards.map((c) => {
        const Icon = c.icon;
        return (
          <div
            key={c.label}
            className="p-3.5 rounded-lg bg-[#151824] border border-[#222637] flex flex-col justify-between hover:border-[#292D40] transition-colors"
          >
            <div className="flex items-center justify-between">
              <span className="text-[11px] font-medium text-[#747B93] truncate">
                {c.label}
              </span>
              <div className={`p-1.5 rounded-md ${c.bg} border ${c.border}`}>
                <Icon className={`h-3.5 w-3.5 ${c.color}`} />
              </div>
            </div>
            <div className="mt-2.5">
              <div className="text-xl font-bold font-mono tracking-tight text-[#F1F2F7] tabular-nums">
                {c.value}
              </div>
              <div className="text-[11px] text-[#A1A6BA] mt-0.5 truncate">
                {c.subtext}
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
