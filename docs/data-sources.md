# Data Sources & Socrata API Integration

The primary dataset ingested by the Revision Observatory is the official City of Chicago public safety records dataset.

## Primary Source Specification

- **Portal**: City of Chicago Open Data Portal
- **Dataset Title**: Crimes - 2001 to Present
- **Dataset Identifier**: `ijzp-q8t2`
- **Resource URL**: `https://data.cityofchicago.org/resource/ijzp-q8t2.json`
- **View Metadata URL**: `https://data.cityofchicago.org/api/views/ijzp-q8t2.json`
- **Primary Identity**: `id` (Socrata internal unique numeric identifier)
- **Secondary Reference**: `case_number` (Police incident report tracking number; not guaranteed unique across historical amendments)

## Monitored Fields

| Field Name             | Type          | Description                                                     |
| ---------------------- | ------------- | --------------------------------------------------------------- |
| `id`                   | String / Long | Unique record identifier                                        |
| `case_number`          | String        | CPD Case Number (e.g. `JH123456`)                               |
| `date`                 | Timestamp     | Incident date and time (ISO-8601 UTC)                           |
| `block`                | String        | Obfuscated block-level street address (e.g. `001XX N STATE ST`) |
| `iucr`                 | String        | Illinois Uniform Crime Reporting 4-digit code                   |
| `primary_type`         | String        | High-level FBI/UCR crime category (e.g. `BATTERY`, `THEFT`)     |
| `description`          | String        | Sub-classification description                                  |
| `location_description` | String        | Premises type (e.g. `SIDEWALK`, `RESIDENCE`, `CTA BUS`)         |
| `arrest`               | Boolean       | True if an arrest was made at observation time                  |
| `domestic`             | Boolean       | True if classified under domestic violence definitions          |
| `beat`                 | String        | Police beat number                                              |
| `district`             | String        | Police district (1 through 31)                                  |
| `ward`                 | String / Int  | Chicago City Council ward (1 through 50)                        |
| `community_area`       | String / Int  | Chicago Community Area number (1 through 77)                    |
| `fbi_code`             | String        | FBI Crime classification code                                   |
| `x_coordinate`         | Double        | State Plane Illinois East coordinate (feet)                     |
| `y_coordinate`         | Double        | State Plane Illinois East coordinate (feet)                     |
| `latitude`             | Double        | WGS84 Latitude (~41.6 to 42.1)                                  |
| `longitude`            | Double        | WGS84 Longitude (~ -87.9 to -87.5)                              |
| `updated_on`           | Timestamp     | Source-reported modification timestamp                          |
