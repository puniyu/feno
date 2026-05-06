mod types;
pub use types::*;
mod error;
pub use error::Error;
use std::sync::LazyLock;



static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);
pub fn client() -> &'static reqwest::Client {
    &CLIENT
}