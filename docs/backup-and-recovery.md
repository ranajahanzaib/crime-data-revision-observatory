# Backup, Restore & Disaster Recovery

The Observatory uses a decoupled storage design:

1. Operational Metadata in SQLite (`data/metadata.sqlite`)
2. Columnar Record & Revision Ledger in compressed Parquet files (`data/records`, `data/revisions`, `data/diffs`)

## Backup Procedures

### 1. SQLite Online Backup

Using SQLite's atomic vacuum / backup API:

```bash
sqlite3 data/metadata.sqlite ".backup 'backup/metadata_$(date +%Y%m%d_%H%M%S).sqlite'"
```

### 2. Parquet Ledger Backup

Because Parquet partition files are immutable once published, incremental backups can use `rsync` or cloud object storage sync (`rclone` or `aws s3 sync`):

```bash
rsync -avz --exclude 'staging' data/ backup/data/
```

## Restore Protocol

1. Restore Parquet directory structure to target location.
2. Restore `metadata.sqlite`.
3. Run ledger verification:

```bash
observatory verify --dataset chicago-crimes
```

4. Rebuild DuckDB analytical indices:

```bash
observatory rebuild-aggregates
```
