use crate::{Output, TxBuilderBody, TxIn, WError};

mod extra_signatories;
mod inputs;
mod mints;
mod outputs;
mod validity_range;

#[derive(Clone)]
pub struct TxTester {
    pub tx_body: TxBuilderBody,
    pub inputs_evaluating: Vec<TxIn>,
    pub outputs_evaluating: Vec<Output>,
    pub traces: Option<WError>,
}

impl TxTester {
    pub fn new(tx_body: &TxBuilderBody) -> Self { unreachable!() 






}

    pub fn add_trace(&mut self, func_name: &str, message: &str) { unreachable!() 






}

    pub fn success(&self) -> bool { unreachable!() 

}

    pub fn errors(&self) -> String { unreachable!() 





}
}
