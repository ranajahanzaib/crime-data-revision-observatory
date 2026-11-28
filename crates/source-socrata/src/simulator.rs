//! Deterministic Synthetic Source Simulator for Demonstration Mode and Integration Testing.

use chrono::{DateTime, Duration, TimeZone, Utc};
use domain::SourceCrimeRecord;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

const PRIMARY_TYPES: &[(&str, &str, &str)] = &[
    ("THEFT", "0810", "$500 AND UNDER"),
    ("THEFT", "0820", "OVER $500"),
    ("BATTERY", "0460", "SIMPLE"),
    ("BATTERY", "0486", "DOMESTIC BATTERY SIMPLE"),
    ("ASSAULT", "0560", "SIMPLE"),
    ("CRIMINAL DAMAGE", "1310", "TO PROPERTY"),
    ("BURGLARY", "0610", "FORCIBLE ENTRY"),
    ("MOTOR VEHICLE THEFT", "0910", "AUTOMOBILE"),
    ("ROBBERY", "031A", "ARMED - HANDGUN"),
    ("NARCOTICS", "1811", "POSSESSION: CANNABIS"),
    ("WEAPONS VIOLATION", "143A", "UNLAWFUL POSSESSION - HANDGUN"),
    ("DECEPTIVE PRACTICE", "1150", "CREDIT CARD FRAUD"),
];

const LOCATIONS: &[&str] = &[
    "STREET",
    "RESIDENCE",
    "APARTMENT",
    "SIDEWALK",
    "PARKING LOT / GARAGE",
    "SMALL RETAIL STORE",
    "RESTAURANT",
    "RESIDENCE - PORCH / HALLWAY",
    "VEHICLE NON-COMMERCIAL",
    "CTA TRAIN",
];

const BLOCKS: &[&str] = &[
    "043XX S COTTAGE GROVE AVE",
    "001XX N STATE ST",
    "008XX W BELMONT AVE",
    "024XX S MICHIGAN AVE",
    "051XX W MADISON ST",
    "015XX N MILWAUKEE AVE",
    "079XX S HALSTED ST",
    "033XX W 26TH ST",
    "064XX S ASHLAND AVE",
    "011XX S CANAL ST",
];

pub struct SyntheticSimulator {
    rng: StdRng,
    base_time: DateTime<Utc>,
}

impl SyntheticSimulator {
    pub fn new(seed: u64) -> Self {
        let rng = StdRng::seed_from_u64(seed);
        let base_time = Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap();
        Self { rng, base_time }
    }

    /// Generates a baseline dataset of N records representing the initial state.
    pub fn generate_baseline(&mut self, count: usize) -> Vec<SourceCrimeRecord> {
        let mut records = Vec::with_capacity(count);
        for i in 1..=count {
            let id = format!("{:08}", 13000000 + i);
            records.push(self.create_record(
                &id,
                self.base_time + Duration::hours((i * 4) as i64),
                false,
            ));
        }
        records
    }

    /// Simulates evolution round 1: additions and minor modifications.
    pub fn evolve_step_1(&mut self, baseline: &[SourceCrimeRecord]) -> Vec<SourceCrimeRecord> {
        let mut current = baseline.to_vec();

        // 1. Add 30 new records
        let start_id = 13000000 + current.len() + 1;
        for i in 0..30 {
            let id = format!("{:08}", start_id + i);
            current.push(self.create_record(
                &id,
                self.base_time + Duration::days(40 + (i as i64)),
                false,
            ));
        }

        // 2. Modify substantive fields on 20 existing records (e.g. arrest made, classification shift)
        for i in 0..20 {
            if let Some(rec) = current.get_mut(i * 3) {
                rec.arrest = Some(serde_json::json!(true));
                rec.updated_on = Some((self.base_time + Duration::days(42)).to_rfc3339());
                if i % 2 == 0 {
                    rec.primary_type = Some("ASSAULT".to_string());
                    rec.iucr = Some("0560".to_string());
                    rec.description = Some("AGGRAVATED: HANDGUN".to_string());
                }
            }
        }

        current
    }

    /// Simulates evolution round 2: metadata updates, missing records, and batch bursts.
    pub fn evolve_step_2(&mut self, previous: &[SourceCrimeRecord]) -> Vec<SourceCrimeRecord> {
        let mut current = previous.to_vec();

        // 1. Metadata-only update on 15 records (only updated_on advances)
        for i in 5..20 {
            if let Some(rec) = current.get_mut(i) {
                rec.updated_on = Some((self.base_time + Duration::days(48)).to_rfc3339());
            }
        }

        // 2. Simulate 5 records disappearing (missing candidates)
        if current.len() > 25 {
            current.remove(22);
            current.remove(15);
            current.remove(8);
        }

        // 3. Simulate a batch revision burst: 25 records modified simultaneously with the same updated_on
        let burst_time = (self.base_time + Duration::days(50)).to_rfc3339();
        for i in 30..55 {
            if let Some(rec) = current.get_mut(i) {
                rec.location_description = Some("CTA PLATFORM".to_string());
                rec.domestic = Some(serde_json::json!(true));
                rec.updated_on = Some(burst_time.clone());
            }
        }

        current
    }

    /// Simulates evolution round 3: missing records return (reappearance) & state reversals (A -> B -> A).
    pub fn evolve_step_3(
        &mut self,
        previous: &[SourceCrimeRecord],
        original_baseline: &[SourceCrimeRecord],
    ) -> Vec<SourceCrimeRecord> {
        let mut current = previous.to_vec();

        // 1. Reappear one previously missing record from baseline
        if let Some(orig) = original_baseline.get(8) {
            let mut reappeared = orig.clone();
            reappeared.updated_on = Some((self.base_time + Duration::days(55)).to_rfc3339());
            current.push(reappeared);
        }

        // 2. State reversal on record 0: change primary_type back to original baseline
        if let (Some(cur_rec), Some(orig_rec)) = (current.get_mut(0), original_baseline.first()) {
            cur_rec.primary_type = orig_rec.primary_type.clone();
            cur_rec.iucr = orig_rec.iucr.clone();
            cur_rec.description = orig_rec.description.clone();
            cur_rec.updated_on = Some((self.base_time + Duration::days(56)).to_rfc3339());
        }

        current
    }

    fn create_record(
        &mut self,
        id: &str,
        incident_date: DateTime<Utc>,
        is_modified: bool,
    ) -> SourceCrimeRecord {
        let p_idx = self.rng.random_range(0..PRIMARY_TYPES.len());
        let (primary, iucr, desc) = PRIMARY_TYPES[p_idx];
        let loc = LOCATIONS[self.rng.random_range(0..LOCATIONS.len())];
        let block = BLOCKS[self.rng.random_range(0..BLOCKS.len())];

        let case_num = format!("JH{:06}", self.rng.random_range(100000..999999));
        let arrest = self.rng.random_bool(0.25);
        let domestic = self.rng.random_bool(0.15);
        let ward = self.rng.random_range(1..=50);
        let community_area = self.rng.random_range(1..=77);
        let district = format!("{:03}", self.rng.random_range(1..=25));
        let beat = format!("{}1", district);

        let lat = 41.64 + self.rng.random_range(0.0..0.38);
        let lon = -87.90 + self.rng.random_range(0.0..0.38);

        let updated_time = if is_modified {
            incident_date + Duration::days(self.rng.random_range(2..10))
        } else {
            incident_date + Duration::hours(12)
        };

        SourceCrimeRecord {
            id: id.to_string(),
            case_number: Some(case_num),
            date: Some(incident_date.to_rfc3339()),
            block: Some(block.to_string()),
            iucr: Some(iucr.to_string()),
            primary_type: Some(primary.to_string()),
            description: Some(desc.to_string()),
            location_description: Some(loc.to_string()),
            arrest: Some(serde_json::json!(arrest)),
            domestic: Some(serde_json::json!(domestic)),
            beat: Some(beat),
            district: Some(district),
            ward: Some(serde_json::json!(ward)),
            community_area: Some(serde_json::json!(community_area)),
            fbi_code: Some("06".to_string()),
            x_coordinate: Some(serde_json::json!(1180000.0)),
            y_coordinate: Some(serde_json::json!(1870000.0)),
            year: Some(serde_json::json!(incident_date.format("%Y").to_string())),
            updated_on: Some(updated_time.to_rfc3339()),
            latitude: Some(serde_json::json!(lat)),
            longitude: Some(serde_json::json!(lon)),
            location: None,
        }
    }
}
