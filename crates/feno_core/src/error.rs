use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("HTTP API request failed")]
    Request {
        #[source]
        source: reqwest::Error,
        url: String,
        status: Option<u16>,
    }
}