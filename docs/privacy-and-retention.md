# Privacy, Ethical Boundaries & Data Retention

The Crime Data Revision Observatory is committed to civil liberties, responsible data governance, and strict privacy protections.

## Non-Surveillance Architecture

1. **No Exact Geographic Pinpointing**: The platform strictly refuses to provide pinpoint street-level incident maps or heatmaps of living residents. All geographic analytics are aggregated to administrative units (77 Chicago Community Areas and 22 Police Districts).
2. **Individual Obfuscation**: The platform avoids displaying identifiable victim information or unredacted domestic violence specifics.
3. **No Inference of Guilt**: Published records represent administrative police paperwork; an arrest or incident report is never conflated with guilt or conviction.

## Data Retention and Compaction Policy

- **Active Window**: All historical versions within the active retention window (default: 36 months) are preserved with full field-level diffs in Parquet partitions.
- **Compaction**: A monthly compaction job merges small temporal parquet part-files into consolidated, columnar-optimized Parquet segments, reclaiming storage while maintaining verifiable SHA-256 and BLAKE3 checksums.
