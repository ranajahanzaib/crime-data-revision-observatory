# Data Model & Storage Specifications

The storage model separates immutable versioned records, revision mutations, and operational metadata.

## Arrow & Parquet Schema (`records`)

```text
Field Name            Arrow Type                Nullable
---------------------------------------------------------
record_id             Utf8                      false
case_number           Utf8                      true
incident_date         Timestamp(Microsecond, UTC) true
block                 Utf8                      true
iucr                  Utf8                      false
primary_type          Utf8                      false
description           Utf8                      false
location_description  Utf8                      true
arrest                Boolean                   false
domestic              Boolean                   false
beat                  Utf8                      true
district              Utf8                      true
ward                  Int32                     true
community_area        Int32                     true
fbi_code              Utf8                      true
x_coordinate          Float64                   true
y_coordinate          Float64                   true
latitude              Float64                   true
longitude             Float64                   true
source_updated_at     Timestamp(Microsecond, UTC) false
ingested_at           Timestamp(Microsecond, UTC) false
valid_from            Timestamp(Microsecond, UTC) false
valid_to              Timestamp(Microsecond, UTC) true
is_current            Boolean                   false
version_number        Int64                     false
payload_hash          Utf8                      false
full_hash             Utf8                      false
```

## Revision Events Schema (`revisions`)

```text
Field Name                 Arrow Type                Nullable
--------------------------------------------------------------
event_id                   Utf8                      false
dataset_id                 Utf8                      false
record_id                  Utf8                      false
event_type                 Utf8                      false
event_sequence             Int64                     false
sync_run_id                Utf8                      false
previous_version_id        Utf8                      true
current_version_id         Utf8                      false
previous_payload_hash      Utf8                      true
current_payload_hash       Utf8                      false
source_updated_at_before   Timestamp(Microsecond, UTC) true
source_updated_at_after    Timestamp(Microsecond, UTC) false
detected_at                Timestamp(Microsecond, UTC) false
observed_at                Timestamp(Microsecond, UTC) false
incident_date              Timestamp(Microsecond, UTC) true
changed_field_count        UInt64                    false
revision_categories        Utf8                      false
schema_version             Utf8                      false
confidence_status          Utf8                      false
```
