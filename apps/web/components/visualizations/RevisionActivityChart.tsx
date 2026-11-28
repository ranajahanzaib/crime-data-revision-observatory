"use client";

import { RevisionTimeSeriesPoint } from "@/lib/types";
import * as d3 from "d3";
import { useEffect, useRef, useState } from "react";

interface RevisionActivityChartProps {
  data: RevisionTimeSeriesPoint[];
  height?: number;
}

interface StackDataPoint extends RevisionTimeSeriesPoint {
  date: Date;
  [key: string]: unknown;
}

export function RevisionActivityChart({
  data,
  height = 280,
}: RevisionActivityChartProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [tooltip, setTooltip] = useState<{
    visible: boolean;
    x: number;
    y: number;
    point: RevisionTimeSeriesPoint | null;
  }>({ visible: false, x: 0, y: 0, point: null });

  useEffect(() => {
    if (!containerRef.current || !data || data.length === 0) return;

    const container = containerRef.current;
    container.innerHTML = "";

    const width = container.clientWidth;
    const margin = { top: 20, right: 20, bottom: 35, left: 45 };
    const innerWidth = width - margin.left - margin.right;
    const innerHeight = height - margin.top - margin.bottom;

    const svg = d3
      .select(container)
      .append("svg")
      .attr("width", width)
      .attr("height", height)
      .attr("class", "overflow-visible font-sans");

    const g = svg
      .append("g")
      .attr("transform", `translate(${margin.left},${margin.top})`);

    // Parse dates and stack keys
    const stackKeys = [
      "additions",
      "modifications",
      "metadata_updates",
      "missing_confirmed",
      "reappearances",
    ];
    const colors: Record<string, string> = {
      additions: "#2DD4BF",
      modifications: "#FBBF24",
      metadata_updates: "#94A3B8",
      missing_confirmed: "#F87171",
      reappearances: "#60A5FA",
    };

    const parsedData = data.map((d) => ({
      ...d,
      date: new Date(d.bucket),
    }));

    const x = d3
      .scaleBand()
      .domain(parsedData.map((d) => d.date.toISOString()))
      .range([0, innerWidth])
      .padding(0.28);

    const stack = d3.stack<StackDataPoint>().keys(stackKeys);
    const series = stack(parsedData);

    const maxY = d3.max(series, (layer) => d3.max(layer, (d) => d[1])) || 10;

    const y = d3
      .scaleLinear()
      .domain([0, maxY * 1.1])
      .nice()
      .range([innerHeight, 0]);

    // Subtle horizontal grid lines
    g.append("g")
      .attr("class", "grid")
      .call(
        d3
          .axisLeft(y)
          .ticks(5)
          .tickSize(-innerWidth)
          .tickFormat(() => ""),
      )
      .selectAll("line")
      .attr("stroke", "#222637")
      .attr("stroke-dasharray", "3 3");

    // X Axis
    g.append("g")
      .attr("transform", `translate(0,${innerHeight})`)
      .call(
        d3
          .axisBottom(x)
          .tickFormat((d) => d3.timeFormat("%b %d")(new Date(d as string)))
          .tickSize(0),
      )
      .selectAll("text")
      .attr("fill", "#747B93")
      .attr("font-size", "10px")
      .attr("font-family", "monospace")
      .attr("dy", "12px");

    // Y Axis
    g.append("g")
      .call(d3.axisLeft(y).ticks(5).tickSize(0))
      .selectAll("text")
      .attr("fill", "#747B93")
      .attr("font-size", "10px")
      .attr("font-family", "monospace")
      .attr("dx", "-4px");

    // Remove domain lines
    g.selectAll(".domain").remove();

    // Bars
    g.selectAll(".layer")
      .data(series)
      .join("g")
      .attr("class", "layer")
      .attr("fill", (d) => colors[d.key])
      .selectAll("rect")
      .data((d) => d)
      .join("rect")
      .attr("x", (d) => x(d.data.date.toISOString()) || 0)
      .attr("y", (d) => y(d[1]))
      .attr("height", (d) => Math.max(0, y(d[0]) - y(d[1])))
      .attr("width", x.bandwidth())
      .attr("rx", 2)
      .attr("class", "cursor-pointer transition-opacity hover:opacity-80")
      .on("mouseenter", (event, d) => {
        const [xPos, yPos] = d3.pointer(event, container);
        setTooltip({
          visible: true,
          x: xPos,
          y: yPos - 10,
          point: d.data,
        });
      })
      .on("mouseleave", () => {
        setTooltip((t) => ({ ...t, visible: false }));
      });
  }, [data, height]);

  return (
    <div className="relative w-full">
      <div ref={containerRef} className="w-full" style={{ height }} />

      {/* Interactive Tooltip */}
      {tooltip.visible && tooltip.point && (
        <div
          className="absolute z-20 pointer-events-none rounded-md bg-[#191D2A] border border-[#292D40] p-2.5 shadow-xl text-xs space-y-1"
          style={{
            left: `${tooltip.x}px`,
            top: `${tooltip.y - 110}px`,
            transform: "translateX(-50%)",
          }}
        >
          <div className="text-[11px] font-mono text-[#A1A6BA] border-b border-[#222637] pb-1">
            {new Date(tooltip.point.bucket).toLocaleDateString(undefined, {
              month: "short",
              day: "numeric",
              year: "numeric",
            })}
          </div>
          <div className="space-y-0.5 pt-0.5 text-[11px]">
            <div className="flex justify-between space-x-4">
              <span className="text-[#2DD4BF]">Additions:</span>
              <span className="font-mono text-[#F1F2F7]">
                {tooltip.point.additions}
              </span>
            </div>
            <div className="flex justify-between space-x-4">
              <span className="text-[#FBBF24]">Modifications:</span>
              <span className="font-mono text-[#F1F2F7]">
                {tooltip.point.modifications}
              </span>
            </div>
            <div className="flex justify-between space-x-4">
              <span className="text-[#94A3B8]">Metadata updates:</span>
              <span className="font-mono text-[#F1F2F7]">
                {tooltip.point.metadata_updates}
              </span>
            </div>
            <div className="flex justify-between space-x-4">
              <span className="text-[#F87171]">Missing confirmed:</span>
              <span className="font-mono text-[#F1F2F7]">
                {tooltip.point.missing_confirmed}
              </span>
            </div>
            <div className="flex justify-between space-x-4">
              <span className="text-[#60A5FA]">Reappearances:</span>
              <span className="font-mono text-[#F1F2F7]">
                {tooltip.point.reappearances}
              </span>
            </div>
          </div>
        </div>
      )}

      {/* Restrained Legend */}
      <div className="flex flex-wrap items-center justify-center gap-4 pt-2 text-[11px] text-[#A1A6BA]">
        <div className="flex items-center space-x-1.5">
          <span className="h-2 w-2 rounded-sm bg-[#2DD4BF]" />
          <span>Additions</span>
        </div>
        <div className="flex items-center space-x-1.5">
          <span className="h-2 w-2 rounded-sm bg-[#FBBF24]" />
          <span>Modifications</span>
        </div>
        <div className="flex items-center space-x-1.5">
          <span className="h-2 w-2 rounded-sm bg-[#94A3B8]" />
          <span>Metadata Updates</span>
        </div>
        <div className="flex items-center space-x-1.5">
          <span className="h-2 w-2 rounded-sm bg-[#F87171]" />
          <span>Missing Confirmed</span>
        </div>
        <div className="flex items-center space-x-1.5">
          <span className="h-2 w-2 rounded-sm bg-[#60A5FA]" />
          <span>Reappearances</span>
        </div>
      </div>
    </div>
  );
}
