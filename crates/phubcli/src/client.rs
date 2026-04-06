use crate::api::{fetch_categories, Category};
use crate::error::Result;
use crate::scraper::{fetch_search, fetch_videos_by_category, Video};
use crate::updater::check_update_remote;

pub struct Client {
    pub(crate) http: reqwest::Client,
}

impl Client {
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .user_agent("Mozilla/5.0")
            .build()
            .expect("failed to build HTTP client");
        Self { http }
    }

    pub async fn categories(&self) -> Result<Vec<Category>> {
        fetch_categories(&self.http).await
    }

    pub async fn videos_by_category(&self, id: u32, page: u32) -> Result<Vec<Video>> {
        fetch_videos_by_category(&self.http, id, page).await
    }

    pub async fn search(&self, query: &str, page: u32) -> Result<Vec<Video>> {
        fetch_search(&self.http, query, page).await
    }

    /// Returns true when a newer version is available on GitHub.
    /// `local_hash` is the commit hash stored in the version file.
    pub async fn check_update(&self, local_hash: &str) -> Result<bool> {
        check_update_remote(&self.http, local_hash).await
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}
