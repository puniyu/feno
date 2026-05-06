use actix_web::{App, HttpServer, web};
use feno_actix_web::github_api;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
	HttpServer::new(|| App::new().route("/api/{path:.*}", web::get().to(github_api)))
		.bind(("127.0.0.1", 8080))?
		.run()
		.await
}
