mod evaluator;
mod fetcher;
pub mod models;
mod submitter;
pub mod utils;
use whisky_common::*;

use maestro_rust_sdk::models::transactions::RedeemerEvaluation;
use reqwest::RequestBuilder;
use serde::Serialize;

#[derive(Debug, Clone)]
pub struct Maestro {
    api_key: String,
    http_client: reqwest::Client,
    pub base_url: String,
}

impl Maestro {
    pub fn new(api_key: String, network: String) -> Self { unreachable!() 











}

    async fn send_request(
        &self,
        req: RequestBuilder,
        response_body: &mut String,
    ) -> Result<(), Box<dyn std::error::Error>> { unreachable!() 















}

    pub async fn get(&self, url: &str) -> Result<String, WError> { unreachable!() 






}

    pub async fn post<T: Serialize>(&self, url: &str, body: T) -> Result<String, WError> { unreachable!() 














}
}

#[derive(Clone, Debug)]
pub struct MaestroProvider {
    pub maestro_client: Maestro,
}

impl MaestroProvider {
    pub fn new(api_key: &str, network: &str) -> MaestroProvider { unreachable!() 


}
}
