mod api;
mod client;
mod error;
mod player;
mod scraper;
mod updater;

// Public re-exports
pub use api::Category;
pub use client::Client;
pub use error::{PhubError, Result};
pub use player::{download_video, open_in_browser, play_video, Quality};
pub use scraper::Video;
pub use updater::read_local_hash;
