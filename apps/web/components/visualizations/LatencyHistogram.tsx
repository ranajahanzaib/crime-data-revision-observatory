"use client";

import { LatencyDistribution } from "@/lib/types";
import * as d3 from "d3";
import { useEffect, useRef } from "react";

interface LatencyHistogramProps {
  distribution: LatencyDistribution;
  height?: number;
}

export function LatencyHistogram({
  distribution,
  height = 240,
}: LatencyHistogramProps) {
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!containerRef.current || !distribution.buckets) return;

    const container = containerRef.current;
    container.innerHTML = "";

    const width = container.clientWidth;
    const margin = { top: 15, right: 20, bottom: 35, left: 40 };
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

    const x = d3
      .scaleBand()
      .domain(distribution.buckets.map((b) => b.label))
      .range([0, innerWidth])
      .padding(0.3);

    const maxCount = d3.max(distribution.buckets, (b) => b.count) || 10;
    const y = d3
      .scaleLinear()
      .domain([0, maxCount * 1.15])
      .nice()
      .range([innerHeight, 0]);

    // Gridlines
    g.append("g")
      .call(
        d3
          .axisLeft(y)
          .ticks(4)
          .tickSize(-innerWidth)
          .tickFormat(() => ""),
      )
      .selectAll("line")
      .attr("stroke", "#222637")
      .attr("stroke-dasharray", "3 3");

    // X Axis
    g.append("g")
      .attr("transform", `translate(0,${innerHeight})`)
      .call(d3.axisBottom(x).tickSize(0))
      .selectAll("text")
      .attr("fill", "#747B93")
      .attr("font-size", "10px")
      .attr("font-family", "monospace")
      .attr("dy", "12px");

    // Y Axis
    g.append("g")
      .call(d3.axisLeft(y).ticks(4).tickSize(0))
      .selectAll("text")
      .attr("fill", "#747B93")
      .attr("font-size", "10px")
      .attr("font-family", "monospace");

    g.selectAll(".domain").remove();

    // Bars
    g.selectAll(".bar")
      .data(distribution.buckets)
      .join("rect")
      .attr("class", "bar cursor-pointer hover:opacity-80 transition-opacity")
      .attr("x", (b) => x(b.label) || 0)
      .attr("y", (b) => y(b.count))
      .attr("width", x.bandwidth())
      .attr("height", (b) => innerHeight - y(b.count))
      .attr("fill", "#60A5FA")
      .attr("rx", 3)
      .append("title")
      .text(
        (b) => `${b.label}: ${b.count} revisions (${b.percentage.toFixed(1)}%)`,
      );

    // Add labels on bars
    g.selectAll(".label")
      .data(distribution.buckets)
      .join("text")
      .attr("x", (b) => (x(b.label) || 0) + x.bandwidth() / 2)
      .attr("y", (b) => y(b.count) - 5)
      .attr("text-anchor", "middle")
      .attr("fill", "#A1A6BA")
      .attr("font-size", "10px")
      .attr("font-family", "monospace")
      .text((b) => b.count);
  }, [distribution, height]);

  return (
    <div className="w-full">
      <div ref={containerRef} className="w-full" style={{ height }} />
      <div className="flex items-center justify-between px-2 pt-2 text-[11px] text-[#A1A6BA] border-t border-[#222637]">
        <span>
          Median:{" "}
          <strong className="font-mono text-[#F1F2F7]">
            {distribution.median_days} d
          </strong>
        </span>
        <span>
          P75:{" "}
          <strong className="font-mono text-[#F1F2F7]">
            {distribution.p75_days} d
          </strong>
        </span>
        <span>
          P90:{" "}
          <strong className="font-mono text-[#F1F2F7]">
            {distribution.p90_days} d
          </strong>
        </span>
        <span>
          P95:{" "}
          <strong className="font-mono text-[#F1F2F7]">
            {distribution.p95_days} d
          </strong>
        </span>
      </div>
    </div>
  );
}
