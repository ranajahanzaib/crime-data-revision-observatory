# Data Quality & Anomaly Detection

Data quality monitoring detects source irregularities, transmission gaps, and anomalous update behaviors.

## Monitored Quality Incidents

1. **Mass Deletion / Disappearance Anomalies**: Triggered when the percentage of missing records during a single reconciliation run exceeds the safety threshold (>1%).
2. **Volatile Record Flutter**: Flags individual records undergoing three or more mutations within any 7-day period.
3. **Classification Reversals**: Detects circular reclassifications ($A \to B \to A$) within a 30-day window.
4. **Coordinate Bounds Violations**: Flags records whose geographic coordinates fall outside Cook County / City of Chicago administrative boundaries.
5. **Timestamp Sequence Inversion**: Flags records whose reported `updated_on` timestamp is earlier than `date` (incident occurrence).
