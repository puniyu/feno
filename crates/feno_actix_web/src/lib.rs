use actix_web::{HttpResponse, web};
use reqwest::Client;

pub async fn github_api(path: web::Path<String>) -> HttpResponse {
	let client = Client::new();
    let resp = feno_github::api(client, feno_github::Options {
        path: path.into_inner(),
        token: None,
    })
    .await
    .unwrap();

    let status = actix_web::http::StatusCode::from_u16(resp.status().as_u16())
        .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);
    let body = resp.text().await.unwrap_or_default();

    HttpResponse::build(status).content_type("application/json").body(body)
}