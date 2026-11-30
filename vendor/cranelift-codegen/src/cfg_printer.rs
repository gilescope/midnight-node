//! The `CFGPrinter` utility.

use alloc::vec::Vec;
use core::fmt::{Display, Formatter, Result, Write};

use crate::entity::SecondaryMap;
use crate::flowgraph::{BlockPredecessor, ControlFlowGraph};
use crate::ir::Function;
use crate::write::{FuncWriter, PlainWriter};

/// A utility for pretty-printing the CFG of a `Function`.
pub struct CFGPrinter<'a> {
    func: &'a Function,
    cfg: ControlFlowGraph,
}

/// A utility for pretty-printing the CFG of a `Function`.
impl<'a> CFGPrinter<'a> {
    /// Create a new CFGPrinter.
    pub fn new(func: &'a Function) -> Self { unreachable!() 




}

    /// Write the CFG for this function to `w`.
    pub fn write(&self, w: &mut dyn Write) -> Result { unreachable!() 




}

    fn header(&self, w: &mut dyn Write) -> Result { unreachable!() 





}

    fn block_nodes(&self, w: &mut dyn Write) -> Result { unreachable!() 



















}

    fn cfg_connections(&self, w: &mut dyn Write) -> Result { unreachable!() 










}
}

impl<'a> Display for CFGPrinter<'a> {
    fn fmt(&self, f: &mut Formatter) -> Result { unreachable!() 

}
}
