# Crime Data Revision Observatory — Web Dashboard

The web interface for the **Crime Data Revision Observatory** is an enterprise-grade analytics dashboard designed to explore, inspect, and visualize the temporal evolution of Chicago public safety records.

Built with **Next.js 16 (App Router)**, **React 19**, **TypeScript**, **Tailwind CSS**, and **D3.js**.

---

## Features

- **Executive Overview Dashboard (`/`)**: Real-time KPI telemetry, 30-day revision velocity, batch anomaly spikes, and incident distribution charts.
- **Revision Ledger Explorer (`/revisions`)**: Virtualized infinite ledger displaying granular record mutations, BLAKE3 fingerprint transitions, and side-by-side JSON diffs.
- **Classification Drift & Sinks (`/drift`)**: Reclassification matrix, Markov transition probabilities, and net category inflow/outflow charts.
- **Snapshot Time Machine & Comparison (`/compare`)**: Point-in-time state comparisons across any two historical observation timestamps.
- **Reconciliation & Integrity Audit (`/reconciliation`)**: Detection of missing record candidates, confirmed disappearances, and reappearance lifecycles.
- **Methodology & Epistemological Boundaries (`/methodology`)**: Explicit documentation of the Seven Independent Timestamps, observational boundaries, and data integrity limits.

---

## Technology Stack

| Layer                        | Technology                                               |
| ---------------------------- | -------------------------------------------------------- |
| Framework                    | Next.js 16 (App Router)                                  |
| Runtime & Language           | React 19, TypeScript                                     |
| Styling                      | Tailwind CSS                                             |
| Visualization                | D3.js (Histograms, Sankey/Drift, Multi-axis time series) |
| Data Fetching                | TanStack Query v5                                        |
| Data Tables & Virtualization | TanStack Table v9, TanStack Virtual v3                   |
| Icons                        | Lucide React                                             |
| Testing                      | Vitest, React Testing Library, Playwright E2E            |

---

## Development Setup

### Prerequisites

- Node.js >= 20.x or 22.x
- pnpm >= 9.x / 12.x
- Running Observatory REST API (default `http://localhost:8080`)

### Installation

```bash
# Install dependencies
pnpm install

# Start local Next.js development server
pnpm dev
```

The application will be accessible at [http://localhost:3000](http://localhost:3000).

### Environment Configuration

Configure the backend API URL in `.env.local` or environment variables:

```bash
NEXT_PUBLIC_API_URL=http://localhost:8080
```

---

## Available Scripts

| Script     | Command         | Purpose                                              |
| ---------- | --------------- | ---------------------------------------------------- |
| `dev`      | `pnpm dev`      | Starts Next.js development server with hot-reloading |
| `build`    | `pnpm build`    | Compiles type-checked production bundle              |
| `start`    | `pnpm start`    | Runs the production-optimized Next.js server         |
| `test`     | `pnpm test`     | Runs unit and component tests via Vitest             |
| `test:e2e` | `pnpm test:e2e` | Executes end-to-end multi-viewport Playwright suite  |
| `lint`     | `pnpm lint`     | Runs ESLint analysis across TypeScript & JSX files   |

---

## Testing & Verification

```bash
# Run Vitest component tests
pnpm test

# Run Playwright E2E tests across desktop and mobile viewports
pnpm test:e2e
```
