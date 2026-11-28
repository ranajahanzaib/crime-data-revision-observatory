# Analytics Methodology & Metrics

The Observatory provides continuous temporal analytics over record mutations, classification shifts, and reporting delays.

## Core Observability Metrics

### 1. Revision Latency Distribution

The temporal difference between when an incident allegedly occurred (`occurred_at`) and when a revision was first observed (`detected_at`):
$$\text{Latency} = \text{detected\_at} - \text{occurred\_at}$$

Categorized into standard analytical tiers:

- Under 24 hours
- 1 to 7 days
- 8 to 30 days
- 31 to 90 days
- 91 to 365 days
- Greater than 1 year (Historical retroactive revisions)

### 2. Classification Drift Transition Probability

Quantifies the likelihood of a record initially classified under category $C_i$ drifting to category $C_j$:
$$P(C_i \to C_j) = \frac{\text{Count of revisions from } C_i \text{ to } C_j}{\sum_k \text{Count of revisions from } C_i \text{ to } C_k}$$

Visualized via interactive D3 Sankey flow diagrams.

### 3. Field Volatility Index

Measures the frequency of modifications for each attribute relative to total revisions:
$$\text{Volatility}(F) = \frac{\text{Count of mutations involving field } F}{\text{Total substantive revision events}}$$

### 4. Cohort Survival Analysis

Groups incidents by their occurrence cohort (e.g., Year-Month) and tracks the cumulative revision probability over observation intervals:
$$S(t) = \prod_{t_i \le t} \left( 1 - \frac{d_i}{n_i} \right)$$
Where $d_i$ represents records modified at interval $i$, and $n_i$ represents records remaining unmodified.
