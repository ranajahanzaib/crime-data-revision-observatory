# Revision Ledger & State Machine

The revision ledger records every observed change to crime records published by the City of Chicago.

## Mutation Event Classifications

The engine categorizes mutations into explicit types:

| Event Type                 | Substantive | Description                                                                             |
| -------------------------- | ----------- | --------------------------------------------------------------------------------------- |
| `RECORD_ADDED`             | Yes         | Record observed for the very first time after baseline establishment.                   |
| `FIELD_MODIFIED`           | Yes         | One or more business fields (IUCR, description, coordinates, arrest, domestic) changed. |
| `METADATA_UPDATED`         | No          | Only `updated_on` timestamp changed; payload hash remains identical.                    |
| `RECORD_MISSING_CANDIDATE` | Yes         | Record was expected but missing in one synchronization pass.                            |
| `RECORD_MISSING_CONFIRMED` | Yes         | Record remained missing across 2 or more consecutive reconciliation scans.              |
| `RECORD_REAPPEARED`        | Yes         | A record previously marked missing candidate or confirmed reappeared in source.         |
| `RECORD_UNCHANGED`         | No          | Incoming record matches stored payload hash and full hash exactly.                      |

## State Transition Matrix

```
       [ Unobserved ]
             |
             | Initial Bootstrap
             v
       ( PRESENT ) <------------------------------------+
         |       \                                      |
         |        \ 1st Missing Scan                    | Reappeared
         |         v                                    |
Substantive |    ( MISSING_CANDIDATE )                  |
Mutation |         |                                    |
         |         | 2nd Consecutive Missing Scan       |
         v         v                                    |
       ( PRESENT )    ( MISSING_CONFIRMED ) ------------+
```

## Field Diff Categories

Differences are tracked per field and assigned to a specific category:

- **Classification**: `primary_type`, `description`, `iucr`, `fbi_code`
- **Geographic**: `block`, `district`, `ward`, `community_area`, `latitude`, `longitude`, `x_coordinate`, `y_coordinate`
- **Status**: `arrest`, `domestic`
- **Temporal**: `date` (incident occurrence date)
- **Metadata**: `updated_on`
- **Structural**: `id`, `case_number`
