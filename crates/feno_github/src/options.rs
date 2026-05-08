use http::Method;
use bytes::Bytes;

pub struct Options {
	pub method: Method,
	pub path: String,
	pub token: Option<String>,
	pub body: Option<Bytes>,
	pub content_type: Option<String>,
}
