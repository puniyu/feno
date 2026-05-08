use actix_web::{App, HttpServer};
use feno_actix_web::github_api;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
	HttpServer::new(|| App::new().service(github_api))
		.bind(("127.0.0.1", 8080))?
		.run()
		.await
}
