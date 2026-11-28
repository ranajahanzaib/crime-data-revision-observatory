"use client";

import {
  Activity,
  AlertOctagon,
  BarChart3,
  BookOpen,
  Camera,
  Clock,
  Database,
  FileSpreadsheet,
  GitCompare,
  History,
  Layers,
  LayoutDashboard,
  MapPin,
  RefreshCw,
  Settings,
  ShieldCheck,
  TrendingUp,
} from "lucide-react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import React from "react";

interface NavItem {
  title: string;
  href: string;
  icon: React.ComponentType<{ className?: string }>;
}

interface NavGroup {
  label: string;
  items: NavItem[];
}

const NAV_GROUPS: NavGroup[] = [
  {
    label: "WORKSPACE",
    items: [
      { title: "Overview", href: "/", icon: LayoutDashboard },
      { title: "Activity", href: "/activity", icon: Activity },
      { title: "Revision Explorer", href: "/revisions", icon: History },
      { title: "Record Explorer", href: "/records", icon: FileSpreadsheet },
    ],
  },
  {
    label: "ANALYTICS",
    items: [
      {
        title: "Field Volatility",
        href: "/field-volatility",
        icon: TrendingUp,
      },
      {
        title: "Classification Drift",
        href: "/classification-drift",
        icon: GitCompare,
      },
      { title: "Revision Latency", href: "/revision-latency", icon: Clock },
      { title: "Revision Batches", href: "/revision-batches", icon: Layers },
      { title: "Geography", href: "/geography", icon: MapPin },
      {
        title: "Statistical Impact",
        href: "/statistical-impact",
        icon: BarChart3,
      },
    ],
  },
  {
    label: "HISTORY",
    items: [
      { title: "Snapshots", href: "/snapshots", icon: Camera },
      {
        title: "Compare Snapshots",
        href: "/snapshots/compare",
        icon: GitCompare,
      },
    ],
  },
  {
    label: "OPERATIONS",
    items: [
      { title: "Synchronization", href: "/sync", icon: RefreshCw },
      { title: "Reconciliation", href: "/reconciliation", icon: ShieldCheck },
      { title: "Data Quality", href: "/data-quality", icon: AlertOctagon },
      { title: "Dataset Catalog", href: "/catalog", icon: Database },
    ],
  },
  {
    label: "RESOURCES",
    items: [
      { title: "Methodology", href: "/methodology", icon: BookOpen },
      { title: "Settings", href: "/settings", icon: Settings },
    ],
  },
];

export function Sidebar() {
  const pathname = usePathname();

  return (
    <aside className="w-64 bg-[#11131D] border-r border-[#222637] flex flex-col flex-shrink-0 select-none">
      {/* Branding Header */}
      <div className="h-14 px-4 border-b border-[#222637] flex items-center justify-between">
        <Link href="/" className="flex items-center space-x-2.5">
          <div className="h-7 w-7 rounded bg-[#8B5CF6]/15 border border-[#8B5CF6]/40 flex items-center justify-center">
            <span className="h-2.5 w-2.5 rounded-full bg-[#8B5CF6] shadow-[0_0_8px_#8B5CF6]" />
          </div>
          <div>
            <div className="text-[13px] font-semibold text-[#F1F2F7] tracking-tight leading-tight">
              Revision Observatory
            </div>
            <div className="text-[10px] text-[#747B93] leading-none">
              Public Record Evolution
            </div>
          </div>
        </Link>
        <span className="text-[9px] font-mono px-1.5 py-0.5 rounded bg-[#191D2A] border border-[#292D40] text-[#A1A6BA]">
          v0.1.0
        </span>
      </div>

      {/* Navigation Links */}
      <div className="flex-1 overflow-y-auto px-3 py-3 space-y-5">
        {NAV_GROUPS.map((group) => (
          <div key={group.label} className="space-y-1">
            <div className="px-2 text-[10px] font-medium tracking-wider text-[#5A6178] uppercase">
              {group.label}
            </div>
            <div className="space-y-0.5">
              {group.items.map((item) => {
                const isActive = pathname === item.href;
                const Icon = item.icon;
                return (
                  <Link
                    key={item.href}
                    href={item.href}
                    className={`flex items-center justify-between px-2.5 py-1.5 rounded-md text-[13px] transition-colors ${
                      isActive
                        ? "bg-[#191D2A] text-[#F1F2F7] font-medium border border-[#292D40] shadow-sm"
                        : "text-[#A1A6BA] hover:text-[#F1F2F7] hover:bg-[#151824]"
                    }`}
                  >
                    <div className="flex items-center space-x-2.5 truncate">
                      <Icon
                        className={`h-4 w-4 flex-shrink-0 ${
                          isActive ? "text-[#A78BFA]" : "text-[#747B93]"
                        }`}
                      />
                      <span className="truncate">{item.title}</span>
                    </div>
                    {isActive && (
                      <span className="h-1.5 w-1.5 rounded-full bg-[#8B5CF6]" />
                    )}
                  </Link>
                );
              })}
            </div>
          </div>
        ))}
      </div>

      {/* Footer Service Status */}
      <div className="p-3 border-t border-[#222637] bg-[#0E1018]/60 text-[11px] space-y-1.5">
        <div className="flex items-center justify-between text-[#A1A6BA]">
          <span className="flex items-center space-x-1.5">
            <span className="h-2 w-2 rounded-full bg-emerald-500 animate-pulse" />
            <span>API Service</span>
          </span>
          <span className="font-mono text-[10px] text-emerald-400">
            ONLINE :8080
          </span>
        </div>
        <div className="flex items-center justify-between text-[#747B93] text-[10px] font-mono">
          <span>GEN: 4</span>
          <span>CHIC-CRIMES</span>
        </div>
      </div>
    </aside>
  );
}
