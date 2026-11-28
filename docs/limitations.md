# Methodological and Epistemological Boundaries

The Crime Data Revision Observatory is a **data intelligence and record transparency instrument**. It does not measure true criminal incidents in society; it measures the institutional capture, classification, and revision of public records over time.

## The Seven Distinct Temporal Dimensions

The platform strictly differentiates seven temporal markers that are never conflated:

1. **Incident Occurrence Time (`occurred_at`)**: The estimated date and time an alleged event occurred in Chicago, as recorded on the police incident report.
2. **Source-Reported Last Modification Time (`source_updated_at`)**: The timestamp reported by the Socrata dataset indicating when the City of Chicago updated the record.
3. **Observatory Ingestion Time (`ingested_at`)**: The exact system time when the Observatory fetched the record from the external API.
4. **First Observation Time (`first_observed_at`)**: The earliest moment the Observatory confirmed the presence of this record.
5. **Most Recent Observation Time (`last_observed_at`)**: The latest synchronization run in which the record was actively observed.
6. **Revision Detection Time (`detected_at`)**: The precise timestamp when the Observatory identified a delta between the stored state and incoming state.
7. **Reconciliation Confirmation Time (`confirmed_at`)**: The time at which missing record candidate status transitioned to confirmed absence or reappearance.

## Critical Limitations & Non-Inferences

- **Baseline versus Additions**: Historical tracking begins when the Observatory initializes. Initial baseline records represent an established snapshot, _never_ newly occurring crimes.
- **Timestamp Modifications**: Source modification of `updated_on` without payload changes is classified as `METADATA_UPDATED`, not substantive modification.
- **Absence versus Official Deletion**: An observed record disappearance indicates omission from the published dataset; it is _not_ legal proof of an expungement or official deletion.
- **Classification Changes**: A classification modification (e.g., THEFT to ROBBERY) is an institutional record update; it is _not_ proof that the original classification was fraudulent or erroneous.
- **Revision Frequency**: Revision volume reflects institutional administrative workflows, data cleaning, or detective investigations, _not_ inherently government misconduct.
