//! Official City of Chicago Socrata API client.

use chrono::{DateTime, Utc};
use domain::{ObservatoryError, Result, SourceCrimeRecord};
use reqwest::{header, Client, StatusCode};
use std::time::Duration;
use tracing::{debug, warn};

pub const CHICAGO_CRIMES_RESOURCE: &str = "https://data.cityofchicago.org/resource/ijzp-q8t2.json";
pub const CHICAGO_CRIMES_METADATA: &str = "https://data.cityofchicago.org/api/views/ijzp-q8t2.json";

#[derive(Clone, Debug)]
pub struct SocrataConfig {
    pub resource_url: String,
    pub metadata_url: String,
    pub app_token: Option<String>,
    pub request_timeout: Duration,
    pub batch_size: usize,
    pub max_retries: u32,
    pub lookback_window: Duration,
}

impl Default for SocrataConfig {
    fn default() -> Self {
        Self {
            resource_url: CHICAGO_CRIMES_RESOURCE.to_string(),
            metadata_url: CHICAGO_CRIMES_METADATA.to_string(),
            app_token: std::env::var("SOCRATA_APP_TOKEN").ok(),
            request_timeout: Duration::from_secs(45),
            batch_size: 5000,
            max_retries: 4,
            lookback_window: Duration::from_secs(86400 * 2), // 2 days lookback
        }
    }
}

pub struct SocrataClient {
    client: Client,
    config: SocrataConfig,
}

impl SocrataClient {
    pub fn new(config: SocrataConfig) -> Result<Self> {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            header::USER_AGENT,
            header::HeaderValue::from_static("CrimeDataRevisionObservatory/1.0"),
        );
        if let Some(token) = &config.app_token {
            if let Ok(val) = header::HeaderValue::from_str(token) {
                headers.insert("X-App-Token", val);
            }
        }

        let client = Client::builder()
            .default_headers(headers)
            .timeout(config.request_timeout)
            .build()
            .map_err(|e| ObservatoryError::SourceError(e.to_string()))?;

        Ok(Self { client, config })
    }

    /// Fetches a batch using keyset pagination with stable ordering by `(updated_on, id)`.
    pub async fn fetch_incremental_batch(
        &self,
        checkpoint_time: Option<DateTime<Utc>>,
        checkpoint_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SourceCrimeRecord>> {
        let limit = if limit == 0 {
            self.config.batch_size
        } else {
            limit
        };
        let mut url = format!(
            "{}?$limit={}&$order=updated_on ASC, id ASC",
            self.config.resource_url, limit
        );

        if let Some(t) = checkpoint_time {
            // Overlapping lookback
            let adjusted_time = t - self.config.lookback_window;
            let time_str = adjusted_time.format("%Y-%m-%dT%H:%M:%S.000").to_string();

            if let Some(cid) = checkpoint_id {
                let where_clause = format!(
                    "&$where=updated_on > '{}' OR (updated_on = '{}' AND id > '{}')",
                    time_str, time_str, cid
                );
                url.push_str(&where_clause);
            } else {
                let where_clause = format!("&$where=updated_on >= '{}'", time_str);
                url.push_str(&where_clause);
            }
        }

        self.execute_with_retry(&url).await
    }

    /// Fetches initial bootstrap records starting from offset or earliest records.
    pub async fn fetch_bootstrap_batch(
        &self,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<SourceCrimeRecord>> {
        let limit = if limit == 0 {
            self.config.batch_size
        } else {
            limit
        };
        let url = format!(
            "{}?$limit={}&$offset={}&$order=updated_on ASC, id ASC",
            self.config.resource_url, limit, offset
        );
        self.execute_with_retry(&url).await
    }

    /// Retrieves dataset metadata from Socrata views API.
    pub async fn fetch_dataset_metadata(&self) -> Result<serde_json::Value> {
        let resp = self
            .client
            .get(&self.config.metadata_url)
            .send()
            .await
            .map_err(|e| ObservatoryError::SourceError(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(ObservatoryError::SourceError(format!(
                "Failed to fetch metadata, status: {}",
                resp.status()
            )));
        }

        resp.json()
            .await
            .map_err(|e| ObservatoryError::SourceError(e.to_string()))
    }

    async fn execute_with_retry(&self, url: &str) -> Result<Vec<SourceCrimeRecord>> {
        let mut attempt = 0;
        let mut delay = Duration::from_millis(500);

        loop {
            attempt += 1;
            debug!(attempt, url, "Sending Socrata request");

            match self.client.get(url).send().await {
                Ok(resp) => {
                    let status = resp.status();
                    if status.is_success() {
                        let records: Vec<SourceCrimeRecord> = resp.json().await.map_err(|e| {
                            ObservatoryError::SourceError(format!("JSON decode error: {e}"))
                        })?;
                        return Ok(records);
                    } else if status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
                        if attempt >= self.config.max_retries {
                            return Err(ObservatoryError::SourceError(format!(
                                "HTTP {status} exceeded max retries for {url}"
                            )));
                        }
                        warn!(status = %status, attempt, "Retrying Socrata request after delay");
                        tokio::time::sleep(delay).await;
                        delay *= 2;
                    } else {
                        return Err(ObservatoryError::SourceError(format!(
                            "HTTP {status} fetching from {url}"
                        )));
                    }
                }
                Err(e) => {
                    if attempt >= self.config.max_retries {
                        return Err(ObservatoryError::SourceError(format!("Network error: {e}")));
                    }
                    warn!(error = %e, attempt, "Network failure, retrying");
                    tokio::time::sleep(delay).await;
                    delay *= 2;
                }
            }
        }
    }
}
