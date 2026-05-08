use actix_web::{HttpRequest, HttpResponse, route, web};
use bytes::Bytes;
use http::Method;

#[route("/api/{path:.*}", method = "GET", method = "POST", method = "PUT", method = "PATCH", method = "DELETE")]
pub async fn github_api(req: HttpRequest, path: web::Path<String>, body: Bytes) -> HttpResponse {
	let method = Method::from_bytes(req.method().as_str().as_bytes()).unwrap();
	let path = match req.uri().query() {
		Some(query) => format!("{}?{}", path.into_inner(), query),
		None => path.into_inner(),
	};
	let token = req
		.headers()
		.get("Authorization")
		.and_then(|value| value.to_str().ok())
		.and_then(|value| value.strip_prefix("Bearer "))
		.map(str::to_owned)
		.or_else(|| std::env::var("GITHUB_TOKEN").ok());
	let content_type = req
		.headers()
		.get("Content-Type")
		.and_then(|value| value.to_str().ok())
		.map(str::to_owned);

	let resp = match feno_github::api(
		reqwest::Client::new(),
		feno_github::Options {
			method,
			path,
			token,
			body: Some(body),
			content_type,
		},
	)
	.await
	{
		Ok(resp) => resp,
		Err(error) => {
			return HttpResponse::BadGateway().json(serde_json::json!({
				"message": error.to_string(),
			}));
		}
	};

	let status = actix_web::http::StatusCode::from_u16(resp.status().as_u16())
		.unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
	let content_type = resp
		.headers()
		.get("Content-Type")
		.and_then(|value| value.to_str().ok())
		.unwrap_or("application/json")
		.to_owned();
	let body = match resp.bytes().await {
		Ok(body) => body,
		Err(error) => {
			return HttpResponse::BadGateway().json(serde_json::json!({
				"message": error.to_string(),
			}));
		}
	};

	HttpResponse::build(status).content_type(content_type).body(body)
}
