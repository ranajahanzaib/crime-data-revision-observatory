# Frontend UI Design & Visualization Specifications

The Observatory frontend is built for clarity, precision, and data transparency.

## Design Philosophy

- **Background Palette**: Deep dark navy tones (`#0F1018`, `#11131D`, `#151824`) providing high contrast for analytical charts.
- **Accents**: Controlled electric purple (`#8B5CF6`) and cyan accents for interactive highlights.
- **Typography**: Clean sans-serif for UI labels and Geist Mono tabular numerals for record IDs, timestamps, and counts.
- **Dense Data Layout**: Information-dense cards with compact KPI strips and side-by-side diff drawers.

## Core Visualization Components

1. **Revision Activity Area/Bar Chart (`RevisionActivityChart`)**: D3.js dual-axis visualization showing daily/weekly additions vs. substantive modifications vs. metadata touches.
2. **Classification Sankey Diagram (`ClassificationSankey`)**: Interactive D3 flow diagram depicting how records transition between source and target crime categories.
3. **Classification Drift Matrix (`ClassificationMatrix`)**: Heatmap matrix showing transition probabilities between all primary crime categories.
4. **Latency Histogram (`LatencyHistogram`)**: Logarithmic/binned distribution of revision latency from incident occurrence to revision detection.
5. **Cohort Survival Matrix (`CohortMatrix`)**: Heatmap matrix tracking revision probabilities by incident month across observation intervals.
6. **Snapshot Comparison Waterfall (`SnapshotWaterfall`)**: Visual breakdown of baseline records, additions, reclassifications, and missing records between two generations.
