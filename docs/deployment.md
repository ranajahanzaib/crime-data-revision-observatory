# Deployment & Production Operations

The Crime Data Revision Observatory is engineered to run comfortably on a single machine or VM (e.g. 4-8 vCPUs, 16GB RAM, NVMe storage) without sprawling distributed infrastructure.

## System Prerequisites

- Docker 24+ and Docker Compose v2+
- Or bare-metal: Rust 1.85+, Node.js 22+, SQLite 3.40+, DuckDB 1.2+

## Single-Machine Production Topology

```
+---------------------------------------------------------+
|                  Reverse Proxy (Caddy / Nginx)          |
|                  Port 80/443 (TLS Termination)          |
+----------------------------+----------------------------+
                             |
         +-------------------+-------------------+
         |                                       |
         v                                       v
+------------------------+             +------------------+
|  Next.js Web (Port 3000)|             |  Axum API (8080) |
+------------------------+             +--------+---------+
                                                |
                                    +-----------+-----------+
                                    |                       |
                                    v                       v
                           +-----------------+     +-----------------+
                           | Parquet Storage |     | SQLite Metadata |
                           | (/app/data)     |     | (metadata.db)   |
                           +-----------------+     +-----------------+
```

## Running with Docker Compose

```bash
# Clone the repository
git clone https://github.com/ranajahanzaib/crime-data-revision-observatory.git
cd crime-data-revision-observatory

# Copy environment template
cp .env.example .env

# Build and start all services
docker compose up -d --build

# Check status
docker compose ps
docker compose logs -f api
```
