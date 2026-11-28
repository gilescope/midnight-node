use super::config::Config;
use reqwest::RequestBuilder;
use serde::Serialize;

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

    pub async fn get(&self, url: &str) -> Result<String, Box<dyn std::error::Error>> { unreachable!() 




}

    pub async fn post<T: Serialize>(
        &self,
        url: &str,
        body: T,
    ) -> Result<String, Box<dyn std::error::Error>> { unreachable!() 











}
}
