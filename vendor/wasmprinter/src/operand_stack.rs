use crate::{Config, PrintTermcolor, Printer};
use wasmparser::{
    BinaryReader, Frame, OperatorsReader, Payload, Result, ValType, ValidPayload,
    ValidatorResources, WasmFeatures,
};

pub struct Validator {
    validator: wasmparser::Validator,
    last_function: Option<FuncValidator>,
}

impl Validator {
    pub fn new() -> Option<Validator> { unreachable!() 




}

    pub fn payload(&mut self, payload: &Payload<'_>) -> Result<()> { unreachable!() 











}

    pub fn next_func(&mut self) -> Option<FuncValidator> { unreachable!() 

}
}

pub struct FuncValidator {
    validator: wasmparser::FuncValidator<ValidatorResources>,
    push_count: u32,
}

impl FuncValidator {
    pub fn read_locals(&mut self, mut reader: BinaryReader<'_>) -> Result<()> { unreachable!() 

}

    pub fn visit_operator(&mut self, reader: &OperatorsReader<'_>, is_end: bool) -> Result<()> { unreachable!() 













}

    pub fn visualize_operand_stack(&self, use_color: bool) -> crate::Result<String> { unreachable!() 





























































}
}
