import { Header } from "@/components/Header";
import { AlertTriangle, BookOpen, Clock } from "lucide-react";

export default function MethodologyPage() {
  const timestamps = [
    {
      name: "Incident Occurrence Time (date)",
      meaning:
        "When the reported incident is alleged to have taken place in the physical world.",
    },
    {
      name: "Source Modification Time (updated_on)",
      meaning:
        "When the law enforcement agency's records management system last updated this record.",
    },
    {
      name: "Observatory Ingestion Time (ingested_at)",
      meaning:
        "When the observatory's HTTP scraper retrieved the record batch from the Socrata portal.",
    },
    {
      name: "First Observation Time (first_observed_at)",
      meaning:
        "The timestamp when the observatory first witnessed this record identity.",
    },
    {
      name: "Most Recent Observation Time (last_observed_at)",
      meaning:
        "The latest synchronization run during which this exact record state was witnessed.",
    },
    {
      name: "Revision Detection Time (detected_at)",
      meaning:
        "When the revision engine computed a fingerprint divergence and committed the revision event.",
    },
    {
      name: "Reconciliation Confirmation Time (confirmed_at)",
      meaning:
        "When consecutive complete scans satisfied the policy threshold to confirm record absence.",
    },
  ];

  const limitations = [
    "Historical revision tracking begins when the observatory starts collecting data.",
    "Initial records represent a baseline, not newly reported crimes.",
    "Do not infer previous field values from updated_on.",
    "Do not claim to observe revisions that happened before monitoring began.",
    "Multiple source modifications between synchronization runs may collapse into one observed change.",
    "An observed disappearance is not necessarily an official deletion.",
    "A classification change is not proof that the previous classification was incorrect.",
    "A source update is not necessarily a verified correction.",
    "A record addition is not necessarily a newly occurring crime.",
    "Published crime records are not equivalent to convictions or verified criminal responsibility.",
    "Revision frequency is not inherently a measure of government misconduct.",
  ];

  return (
    <div className="flex-1 flex flex-col min-h-0 bg-[#0F1018]">
      <Header title="Scientific & Methodological Framework" />

      <div className="p-6 space-y-6 max-w-7xl w-full mx-auto">
        {/* Project Mission */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-3">
          <div className="flex items-center space-x-2">
            <BookOpen className="h-5 w-5 text-[#8B5CF6]" />
            <h2 className="text-base font-bold text-[#F1F2F7]">
              Observatory Mission & Scientific Integrity
            </h2>
          </div>
          <p className="text-xs text-[#A1A6BA] leading-relaxed">
            The Crime Data Revision Observatory is a{" "}
            <strong>
              data observability, historical versioning, temporal analytics, and
              transparency platform
            </strong>
            . Its primary subject of inquiry is the{" "}
            <strong>evolution of the dataset itself</strong> rather than the
            frequency of crime. It observes and models public record revisions
            with cryptographic auditability.
          </p>
        </div>

        {/* 7 Non-Interchangeable Timestamps */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h3 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2">
              <Clock className="h-4 w-4 text-[#60A5FA]" />
              <span>The Seven Non-Interchangeable Temporal Coordinates</span>
            </h3>
            <p className="text-xs text-[#747B93] mt-0.5">
              These timestamps must never be conflated or substituted for one
              another.
            </p>
          </div>

          <div className="divide-y divide-[#222637]">
            {timestamps.map((t, idx) => (
              <div
                key={t.name}
                className="py-2.5 flex items-start space-x-3 text-xs"
              >
                <span className="font-mono text-[#8B5CF6] font-bold w-6">
                  {idx + 1}.
                </span>
                <div>
                  <strong className="text-[#F1F2F7] font-mono block">
                    {t.name}
                  </strong>
                  <span className="text-[#A1A6BA]">{t.meaning}</span>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Critical Methodological Limitations */}
        <div className="p-5 rounded-xl bg-[#151824] border border-[#222637] space-y-4">
          <div className="border-b border-[#222637] pb-3">
            <h3 className="text-sm font-semibold text-[#F1F2F7] uppercase tracking-wider flex items-center space-x-2 text-[#FBBF24]">
              <AlertTriangle className="h-4 w-4" />
              <span>Critical Methodological Caveats & Data Limitations</span>
            </h3>
          </div>

          <ul className="space-y-2 text-xs text-[#A1A6BA] list-disc list-inside">
            {limitations.map((lim, idx) => (
              <li key={idx} className="leading-relaxed">
                <span className="text-[#F1F2F7]">{lim}</span>
              </li>
            ))}
          </ul>
        </div>
      </div>
    </div>
  );
}
