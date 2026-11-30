//! Disassembly support for pulley bytecode.

use crate::decode::*;
use crate::imms::*;
use crate::regs::*;
use alloc::string::String;
use core::fmt::Write;

/// A Pulley bytecode disassembler.
///
/// This is implemented as an `OpVisitor`, where you pass a `Disassembler` to a
/// `Decoder` in order to disassemble instructions from a bytecode stream.
///
/// Alternatively, you can use the `Disassembler::disassemble_all` method to
/// disassemble a complete bytecode stream.
pub struct Disassembler<'a> {
    raw_bytecode: &'a [u8],
    bytecode: SafeBytecodeStream<'a>,
    disas: String,
    start_offset: usize,
    start: usize,
    temp: String,
    offsets: bool,
    hexdump: bool,
    br_tables: bool,
}

impl<'a> Disassembler<'a> {
    /// Disassemble every instruction in the given bytecode stream.
    pub fn disassemble_all(bytecode: &'a [u8]) -> Result<String> { unreachable!() 



}

    /// Create a new `Disassembler` that can be used to incrementally
    /// disassemble instructions from the given bytecode stream.
    pub fn new(bytecode: &'a [u8]) -> Self { unreachable!() 











}

    /// Whether to prefix each instruction's disassembly with its offset.
    ///
    /// True by default.
    pub fn offsets(&mut self, offsets: bool) -> &mut Self { unreachable!() 


}

    /// Whether to include a hexdump of the bytecode in the disassembly.
    ///
    /// True by default.
    pub fn hexdump(&mut self, hexdump: bool) -> &mut Self { unreachable!() 


}

    /// Whether to include branche tables in the disassembly.
    ///
    /// True by default.
    pub fn br_tables(&mut self, enable: bool) -> &mut Self { unreachable!() 


}

    /// Configures the offset that this function starts from, if it doesn't
    /// start from 0.
    ///
    /// This can possibly be useful when a single function at a time is being
    /// disassembled.
    pub fn start_offset(&mut self, offset: usize) -> &mut Self { unreachable!() 


}

    /// Get the disassembly thus far.
    pub fn disas(&self) -> &str { unreachable!() 

}

    fn disas_op(&mut self, mnemonic: &str, operands: &[&dyn Disas]) { unreachable!() 








}

    fn disas_br_table32(&mut self, reg: XReg, amt: u32) { unreachable!() 










}
}

/// Anything inside an instruction that can be disassembled: registers,
/// immediates, etc...
trait Disas {
    fn disas(&self, position: usize, disas: &mut String);
}

impl Disas for XReg {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for FReg {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for VReg {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for i8 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for i16 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for i32 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for i64 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for i128 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for u8 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for u16 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for u32 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for u64 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for u128 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for PcRelOffset {
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 








}
}

impl Disas for U6 {
    fn disas(&self, _position: usize, disas: &mut String) { unreachable!() 

}
}

fn disas_list<T: Disas>(position: usize, disas: &mut String, iter: impl IntoIterator<Item = T>) { unreachable!() 








}

impl<D, S1, S2> Disas for BinaryOperands<D, S1, S2>
where
    D: Reg + Disas,
    S1: Reg + Disas,
    S2: Reg + Disas,
{
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 





}
}

impl<D, S1> Disas for BinaryOperands<D, S1, U6>
where
    D: Reg + Disas,
    S1: Reg + Disas,
{
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 





}
}

impl<R: Reg + Disas> Disas for UpperRegSet<R> {
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 

}
}

impl Disas for AddrO32 {
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 



}
}

impl Disas for AddrZ {
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 



}
}

impl Disas for AddrG32 {
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 







}
}

impl Disas for AddrG32Bne {
    fn disas(&self, position: usize, disas: &mut String) { unreachable!() 









}
}

macro_rules! impl_disas {
    (
        $(
            $( #[$attr:meta] )*
                $snake_name:ident = $name:ident $( {
                $(
                    $( #[$field_attr:meta] )*
                    $field:ident : $field_ty:ty
                ),*
            } )? ;
        )*
    ) => {
        $(
            impl_disas!(@one $snake_name = $name $( { $($field: $field_ty),* } )?);
        )*
    };

    // Diassembling `br_table` is a bit special as it has trailing byte after
    // the opcode of the branch table itself.
    (
        @one br_table32 = BrTable32 $( {
            $(
                $field:ident : $field_ty:ty
            ),*
        } )?
    ) => {
        fn br_table32(&mut self $( $( , $field : $field_ty )* )? ) {
            self.disas_br_table32($($($field),*)?)
        }
    };

    // All other opcodes other than `br_table` are handled in the same manner.
    (
        @one $snake_name:ident = $name:ident $( {
            $(
                $field:ident : $field_ty:ty
            ),*
        } )?
    ) => {
        fn $snake_name(&mut self $( $( , $field : $field_ty )* )? ) {
            self.disas_op(stringify!($snake_name), &[$($(&$field),*)?])
        }
    };
}

impl<'a> OpVisitor for Disassembler<'a> {
    type BytecodeStream = SafeBytecodeStream<'a>;

    fn bytecode(&mut self) -> &mut Self::BytecodeStream { unreachable!() 

}

    type Return = ();

    fn before_visit(&mut self) { unreachable!() 

}

    fn after_visit(&mut self) { unreachable!() 



















}

    for_each_op!(impl_disas);
}

impl ExtendedOpVisitor for Disassembler<'_> {
    for_each_extended_op!(impl_disas);
}
