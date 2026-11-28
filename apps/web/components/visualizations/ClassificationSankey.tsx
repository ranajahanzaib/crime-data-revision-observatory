"use client";

import { ClassificationTransition } from "@/lib/types";
import * as d3 from "d3";
import { useEffect, useRef } from "react";

interface ClassificationSankeyProps {
  transitions: ClassificationTransition[];
  height?: number;
}

export function ClassificationSankey({
  transitions,
  height = 340,
}: ClassificationSankeyProps) {
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!containerRef.current || !transitions || transitions.length === 0)
      return;

    const container = containerRef.current;
    container.innerHTML = "";

    const width = container.clientWidth;
    const margin = { top: 20, right: 120, bottom: 20, left: 120 };
    const innerWidth = width - margin.left - margin.right;
    const innerHeight = height - margin.top - margin.bottom;

    const svg = d3
      .select(container)
      .append("svg")
      .attr("width", width)
      .attr("height", height)
      .attr("class", "font-sans");

    const g = svg
      .append("g")
      .attr("transform", `translate(${margin.left},${margin.top})`);

    // Extract unique source and target nodes
    const sourceNodes = Array.from(
      new Set(transitions.map((t) => t.source_classification)),
    );
    const targetNodes = Array.from(
      new Set(transitions.map((t) => t.target_classification)),
    );

    const yScaleSource = d3
      .scaleBand()
      .domain(sourceNodes)
      .range([0, innerHeight])
      .padding(0.2);

    const yScaleTarget = d3
      .scaleBand()
      .domain(targetNodes)
      .range([0, innerHeight])
      .padding(0.2);

    const maxCount = d3.max(transitions, (t) => t.count) || 1;
    const strokeScale = d3.scaleLinear().domain([1, maxCount]).range([2, 16]);

    // Draw Source Nodes
    sourceNodes.forEach((s) => {
      const yPos = yScaleSource(s) || 0;
      g.append("rect")
        .attr("x", 0)
        .attr("y", yPos)
        .attr("width", 8)
        .attr("height", yScaleSource.bandwidth())
        .attr("fill", "#8B5CF6")
        .attr("rx", 2);

      g.append("text")
        .attr("x", -12)
        .attr("y", yPos + yScaleSource.bandwidth() / 2)
        .attr("text-anchor", "end")
        .attr("dominant-baseline", "middle")
        .attr("fill", "#A1A6BA")
        .attr("font-size", "11px")
        .attr("font-family", "monospace")
        .text(s);
    });

    // Draw Target Nodes
    targetNodes.forEach((t) => {
      const yPos = yScaleTarget(t) || 0;
      g.append("rect")
        .attr("x", innerWidth - 8)
        .attr("y", yPos)
        .attr("width", 8)
        .attr("height", yScaleTarget.bandwidth())
        .attr("fill", "#2DD4BF")
        .attr("rx", 2);

      g.append("text")
        .attr("x", innerWidth + 12)
        .attr("y", yPos + yScaleTarget.bandwidth() / 2)
        .attr("text-anchor", "start")
        .attr("dominant-baseline", "middle")
        .attr("fill", "#A1A6BA")
        .attr("font-size", "11px")
        .attr("font-family", "monospace")
        .text(t);
    });

    // Draw Flow Ribbons (Cubic Bezier curves)
    transitions.forEach((trans) => {
      const y1 =
        (yScaleSource(trans.source_classification) || 0) +
        yScaleSource.bandwidth() / 2;
      const y2 =
        (yScaleTarget(trans.target_classification) || 0) +
        yScaleTarget.bandwidth() / 2;
      const strokeWidth = strokeScale(trans.count);

      const path = d3.path();
      path.moveTo(8, y1);
      path.bezierCurveTo(
        innerWidth * 0.45,
        y1,
        innerWidth * 0.55,
        y2,
        innerWidth - 8,
        y2,
      );

      g.append("path")
        .attr("d", path.toString())
        .attr("fill", "none")
        .attr("stroke", "#A78BFA")
        .attr("stroke-width", strokeWidth)
        .attr("stroke-opacity", 0.35)
        .attr(
          "class",
          "hover:stroke-opacity-90 hover:stroke-[#C4B5FD] transition-all cursor-pointer",
        )
        .append("title")
        .text(
          `${trans.source_classification} → ${trans.target_classification}: ${trans.count} transitions`,
        );
    });
  }, [transitions, height]);

  return (
    <div className="w-full overflow-x-auto">
      <div ref={containerRef} className="min-w-[500px]" style={{ height }} />
      <div className="flex items-center justify-between px-4 text-[11px] text-[#747B93] border-t border-[#222637] pt-2">
        <span>Prior Classification (Baseline)</span>
        <span>Subsequent Classification (Revised)</span>
      </div>
    </div>
  );
}
