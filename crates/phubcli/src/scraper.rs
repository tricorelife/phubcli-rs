use std::collections::HashSet;

use scraper::{Html, Selector};

use crate::error::{PhubError, Result};

#[derive(Debug, Clone)]
pub struct Video {
    pub viewkey: String,
    pub title: String,
}

fn extract_videos(html: &str) -> Vec<Video> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("a[href*='view_video.php?viewkey=']").unwrap();

    let mut seen: HashSet<String> = HashSet::new();
    let mut videos = Vec::new();

    for el in document.select(&selector) {
        let href = el.value().attr("href").unwrap_or("");
        let title = el.value().attr("title").unwrap_or("").trim().to_string();

        if title.is_empty() {
            continue;
        }

        let viewkey = match extract_viewkey(href) {
            Some(k) => k,
            None => continue,
        };

        if seen.contains(&viewkey) {
            continue;
        }
        seen.insert(viewkey.clone());
        videos.push(Video { viewkey, title });
    }

    videos
}

fn extract_viewkey(href: &str) -> Option<String> {
    let key = href.split("viewkey=").nth(1)?;
    let key = key.split('&').next().unwrap_or(key);
    if key.is_empty() {
        return None;
    }
    Some(key.to_string())
}

pub async fn fetch_videos_by_category(
    http: &reqwest::Client,
    category_id: u32,
    page: u32,
) -> Result<Vec<Video>> {
    let url = format!(
        "https://www.pornhub.com/video?c={}&page={}",
        category_id, page
    );
    let html = http
        .get(&url)
        .send()
        .await
        .map_err(PhubError::Http)?
        .text()
        .await
        .map_err(PhubError::Http)?;

    Ok(extract_videos(&html))
}

pub async fn fetch_search(http: &reqwest::Client, query: &str, page: u32) -> Result<Vec<Video>> {
    let url = "https://www.pornhub.com/video/search";
    let html = http
        .get(url)
        .query(&[("search", query), ("page", &page.to_string())])
        .send()
        .await
        .map_err(PhubError::Http)?
        .text()
        .await
        .map_err(PhubError::Http)?;

    let keywords: Vec<String> = query.split_whitespace().map(|k| k.to_lowercase()).collect();

    let videos = extract_videos(&html)
        .into_iter()
        .filter(|v| {
            let title_lower = v.title.to_lowercase();
            keywords.iter().any(|k| title_lower.contains(k.as_str()))
        })
        .collect();

    Ok(videos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_viewkey_basic() {
        assert_eq!(
            extract_viewkey("/view_video.php?viewkey=abc123"),
            Some("abc123".to_string())
        );
    }

    #[test]
    fn extract_viewkey_with_extra_params() {
        assert_eq!(
            extract_viewkey("/view_video.php?viewkey=abc123&foo=bar"),
            Some("abc123".to_string())
        );
    }

    #[test]
    fn extract_videos_from_fixture() {
        let html = r#"<html><body>
            <a href="/view_video.php?viewkey=ph111" title="Hot Video One">Watch</a>
            <a href="/view_video.php?viewkey=ph222" title="Cool Video Two">Watch</a>
            <a href="/view_video.php?viewkey=ph111" title="Hot Video One">Dup</a>
        </body></html>"#;

        let videos = extract_videos(html);
        assert_eq!(videos.len(), 2);
        assert_eq!(videos[0].viewkey, "ph111");
        assert_eq!(videos[1].viewkey, "ph222");
    }

    // ── Network tests (run manually with: cargo test -- --ignored) ──────────

    #[tokio::test]
    #[ignore]
    async fn network_categories() {
        let client = crate::client::Client::new();
        let cats = client.categories().await.expect("categories() failed");
        assert!(!cats.is_empty(), "expected at least one category");
        println!("categories count: {}", cats.len());
        println!("first: {:?}", cats[0]);
    }

    #[tokio::test]
    #[ignore]
    async fn network_search() {
        let client = crate::client::Client::new();
        let videos = client.search("amateur", 1).await.expect("search() failed");
        println!("search results: {}", videos.len());
        if let Some(v) = videos.first() {
            println!("first result: {} / {}", v.viewkey, v.title);
        }
    }

    #[tokio::test]
    #[ignore]
    async fn network_videos_by_category() {
        let client = crate::client::Client::new();
        // category 14 = Amateur (stable)
        let videos = client
            .videos_by_category(14, 1)
            .await
            .expect("videos_by_category() failed");
        println!("videos count: {}", videos.len());
        if let Some(v) = videos.first() {
            println!("first: {} / {}", v.viewkey, v.title);
        }
    }
}
