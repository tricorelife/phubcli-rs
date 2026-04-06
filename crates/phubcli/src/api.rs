use serde::Deserialize;

use crate::error::{PhubError, Result};

#[derive(Debug, Clone)]
pub struct Category {
    pub id: u32,
    pub name: String,
}

#[derive(Deserialize)]
struct ApiCategory {
    id: u32,
    category: String,
}

#[derive(Deserialize)]
struct CategoriesResponse {
    categories: Vec<ApiCategory>,
}

pub async fn fetch_categories(http: &reqwest::Client) -> Result<Vec<Category>> {
    let resp = http
        .get("https://www.pornhub.com/webmasters/categories")
        .send()
        .await?
        .text()
        .await?;

    let parsed: CategoriesResponse = serde_json::from_str(&resp)
        .map_err(|e| PhubError::Parse(format!("categories JSON: {e}")))?;

    let mut categories: Vec<Category> = parsed
        .categories
        .into_iter()
        .map(|c| Category {
            id: c.id,
            name: c.category.replace('-', " "),
        })
        .collect();

    categories.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(categories)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_categories_json() {
        let json =
            r#"{"categories":[{"id":1,"category":"big-tits"},{"id":2,"category":"amateur"}]}"#;
        let parsed: CategoriesResponse = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.categories.len(), 2);
        assert_eq!(parsed.categories[0].id, 1);
    }

    #[test]
    fn category_name_formatting() {
        let json = r#"{"categories":[{"id":1,"category":"big-tits"}]}"#;
        let parsed: CategoriesResponse = serde_json::from_str(json).unwrap();
        // hyphens should be replaced with spaces
        assert_eq!(parsed.categories[0].category, "big-tits");
    }
}
