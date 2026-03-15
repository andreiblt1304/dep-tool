use axum::http::{HeaderMap, HeaderValue};
use reqwest::{RequestBuilder, header::ACCEPT};

pub mod release;
pub mod tag;

pub const GH_BASE_URL: &str = "https://api.github.com";
pub const GH_HEADER: (&str, &str) = ("X-GitHub-Api-Version", "2026-03-10");
pub const ACCEPT_HEADER_VAL: &str = "application/vnd.github+json";

enum GhResource {
    Tags,
    Issues,
    Releases,
}

impl GhResource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tags => "/tags",
            Self::Issues => "/issues",
            Self::Releases => "/releases",
        }
    }
}

fn build_request(client: &reqwest::Client, secret: &String, url: &String) -> RequestBuilder {
    let (gh_header_key, gh_header_val) = GH_HEADER;
    let mut header_map = HeaderMap::new();
    header_map.insert(ACCEPT, HeaderValue::from_str(ACCEPT_HEADER_VAL).unwrap());
    header_map.insert(gh_header_key, HeaderValue::from_str(gh_header_val).unwrap());
    header_map.insert("User-Agent", HeaderValue::from_str("dep-tool").unwrap());

    client.get(url).headers(header_map).bearer_auth(secret)
}
