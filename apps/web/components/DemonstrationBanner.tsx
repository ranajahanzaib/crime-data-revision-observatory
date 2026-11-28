export function DemonstrationBanner() {
  return (
    <div className="bg-[#1E192B] border-b border-[#3B2F5C] px-4 py-2 flex items-center justify-between text-xs text-[#D8B4FE]">
      <div className="flex items-center space-x-2">
        <span className="flex h-2 w-2 rounded-full bg-[#A855F7] animate-pulse" />
        <span className="font-semibold uppercase tracking-wider text-[#E9D5FF] px-1.5 py-0.5 rounded bg-[#4C1D95]/40 border border-[#6B21A8]/50">
          Demonstration Mode
        </span>
        <span className="text-[#C4B5FD]">
          Displaying synthetic historical revision ledger passing through the
          real ingestion and reconciliation pipeline.
        </span>
      </div>
      <div className="flex items-center space-x-3 text-[11px] text-[#A78BFA]">
        <span>Isolated Cohort: Chicago Crimes (ijzp-q8t2)</span>
        <span>•</span>
        <span>4 Observation Generations</span>
      </div>
    </div>
  );
}
