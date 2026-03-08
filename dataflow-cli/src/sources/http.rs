// Phase 4 — HTTP data source (async)
//
// Learning concepts:
// - `async fn` — non-blocking functions
// - `reqwest` — HTTP client crate
// - `.await` — wait for an async operation to complete
// - Why HTTP requires async: I/O takes time; async lets other tasks run

use crate::{Record, error::DataError};

/// A data source that fetches records from a remote HTTP endpoint.
///
/// The endpoint must return a JSON array of Record objects.
pub struct HttpSource {
    url: String,
}

impl HttpSource {
    pub fn new(url: String) -> Self {
        Self { url }
    }

    /// Async load — must be called from an async context (inside tokio runtime).
    ///
    /// We can't use the `DataSource` trait here directly because traits
    /// don't support async methods in stable Rust yet without the
    /// `async-trait` crate. So this is a separate async method.
    pub async fn load_async(&self) -> Result<Vec<Record>, DataError> {
        // `reqwest::get` sends an HTTP GET request.
        // `.await` suspends this function until the response arrives.
        let response = reqwest::get(&self.url).await?;

        // `.json::<Vec<Record>>()` parses the response body as JSON.
        // The turbofish `::<Vec<Record>>` tells serde what type to expect.
        let records = response.json::<Vec<Record>>().await?;

        Ok(records)
    }
}

// We still implement the sync DataSource trait for type compatibility,
// but it blocks the thread. In a real app you'd use async-trait crate.
// This shows the tradeoff between simplicity and correctness.
impl super::DataSource for HttpSource {
    fn name(&self) -> &str {
        &self.url
    }

    fn load(&self) -> Result<Vec<Record>, DataError> {
        // Build a tokio runtime to block on the async function.
        // This is the "sync wrapper around async" pattern.
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| DataError::Custom(format!("Failed to create runtime: {}", e)))?;
        rt.block_on(self.load_async())
    }
}
