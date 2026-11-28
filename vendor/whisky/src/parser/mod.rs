use std::collections::{HashMap, HashSet};

use whisky_common::{Fetcher, TxBuilderBody, TxParsable, TxTester, UTxO, WError};
use whisky_csl::WhiskyCSL;

pub struct TxParser {
    pub fetcher: Option<Box<dyn Fetcher>>,
    pub serializer: Box<dyn TxParsable>,
}

impl TxParser {
    pub fn new(fetcher: Option<Box<dyn Fetcher>>) -> Self { unreachable!() 




}

    pub async fn parse(
        &mut self,
        tx_hex: &str,
        provided_utxos: &[UTxO],
    ) -> Result<&mut Self, WError> { unreachable!() 
























































}

    pub fn to_tester(&self) -> TxTester { unreachable!() 

}

    pub fn get_builder_body(&self) -> TxBuilderBody { unreachable!() 

}

    pub fn get_builder_body_without_change(&self) -> TxBuilderBody { unreachable!() 

}
}
