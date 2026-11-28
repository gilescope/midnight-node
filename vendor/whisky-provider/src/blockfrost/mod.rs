mod evaluator;
mod fetcher;
pub mod models;
mod submitter;
pub mod utils;
use std::collections::HashMap;

use whisky_common::*;

use reqwest::RequestBuilder;
use serde::Serialize;

#[derive(Debug, Clone)]
pub struct Blockfrost {
    project_id: String,
    http_client: reqwest::Client,
    pub base_url: String,
}

impl Blockfrost {
    pub fn new(project_id: String, network: String) -> Self { unreachable!() 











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

    async fn fetch_specific_script(&self, script_hash: &str) -> Result<models::Script, WError> { unreachable!() 












}
    async fn fetch_plutus_script_cbor(&self, script_hash: &str) -> Result<String, WError> { unreachable!() 













}

    async fn fetch_native_script_json(
        &self,
        script_hash: &str,
    ) -> Result<serde_json::Value, WError> { unreachable!() 













}
}

#[derive(Clone, Debug)]
pub struct BlockfrostProvider {
    pub blockfrost_client: Blockfrost,
}

impl BlockfrostProvider {
    pub fn new(api_key: &str, network: &str) -> BlockfrostProvider { unreachable!() 


}
}
