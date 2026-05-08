mod options;
pub use options::Options;
use reqwest::Client;

const API_URL: &str = "https://api.github.com";

pub async fn api(client: Client, options: Options) -> reqwest::Result<reqwest::Response> {
	let url = format!("{}/{}", API_URL, options.path);
	let mut req = client.request(options.method, url);
	if let Some(token) = options.token { req = req.bearer_auth(token) }
	if let Some(content_type) = options.content_type { req = req.header("Content-Type", content_type) }
	if let Some(body) = options.body { req = req.body(body) }
	req = req.header("Accept", "application/vnd.github.v3+json");
	req = req.header("User-Agent", "feno");
	req = req.header("X-GitHub-Api-Version", "2026-03-10");
	req.send().await
}
