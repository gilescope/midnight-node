//! Printer for ISLE language.

use std::{io::Write, vec};

use crate::ast::*;

/// Print ISLE definitions.
pub fn print<W: Write>(defs: &[Def], width: usize, out: &mut W) -> std::io::Result<()> { unreachable!() 








}

/// Print a single ISLE node.
pub fn print_node<N: ToSExpr, W: Write>(
    node: &N,
    width: usize,
    out: &mut W,
) -> std::io::Result<()> { unreachable!() 



}

/// S-expression representation of ISLE source code prior to printing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SExpr {
    /// Atom is a plain string to be printed.
    Atom(String),
    /// A binding for an ISLE structure, e.g. `x @ (...)`.
    Binding(String, Box<SExpr>),
    /// A parenthesized list of S-expressions, e.g. `(x y z)`.
    List(Vec<SExpr>),
}

/// Trait for converting ISLE definitions to S-expressions.
pub trait ToSExpr {
    /// Convert the given value to an S-expression.
    fn to_sexpr(&self) -> SExpr;
}

impl SExpr {
    fn atom<S: ToString>(atom: S) -> Self { unreachable!() 

}

    fn list(items: &[impl ToSExpr]) -> Self { unreachable!() 

}

    fn tagged(tag: &str, items: &[impl ToSExpr]) -> Self { unreachable!() 



}
}

struct Printer<'a, W: Write> {
    out: &'a mut W,
    col: usize,
    indent: usize,
    width: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Wrapping {
    Wrap,
    SingleLine,
}

impl<'a, W: Write> Printer<'a, W> {
    fn new(out: &'a mut W, width: usize) -> Self { unreachable!() 






}

    fn print(&mut self, sexpr: &SExpr) -> std::io::Result<()> { unreachable!() 

}

    fn print_wrapped(&mut self, sexpr: &SExpr, wrapping: Wrapping) -> std::io::Result<()> { unreachable!() 

































}

    // Would the expressions fit in the current line?
    fn fits(&self, sexpr: &SExpr) -> bool { unreachable!() 






















}

    fn put(&mut self, s: &str) -> std::io::Result<()> { unreachable!() 



}

    fn nl(&mut self) -> std::io::Result<()> { unreachable!() 






}
}

impl ToSExpr for Def {
    fn to_sexpr(&self) -> SExpr { unreachable!() 













}
}

impl ToSExpr for Type {
    fn to_sexpr(&self) -> SExpr { unreachable!() 
















}
}

impl ToSExpr for Rule {
    fn to_sexpr(&self) -> SExpr { unreachable!() 



















}
}

impl ToSExpr for Extractor {
    fn to_sexpr(&self) -> SExpr { unreachable!() 













}
}

impl ToSExpr for Decl {
    fn to_sexpr(&self) -> SExpr { unreachable!() 























}
}

impl ToSExpr for Spec {
    fn to_sexpr(&self) -> SExpr { unreachable!() 


















}
}

impl ToSExpr for Model {
    fn to_sexpr(&self) -> SExpr { unreachable!() 


}
}

impl ToSExpr for Form {
    fn to_sexpr(&self) -> SExpr { unreachable!() 








}
}

impl ToSExpr for Instantiation {
    fn to_sexpr(&self) -> SExpr { unreachable!() 













}
}

impl ToSExpr for Extern {
    fn to_sexpr(&self) -> SExpr { unreachable!() 




























}
}

impl ToSExpr for Converter {
    fn to_sexpr(&self) -> SExpr { unreachable!() 












}
}

impl ToSExpr for TypeValue {
    fn to_sexpr(&self) -> SExpr { unreachable!() 










}
}

impl ToSExpr for Variant {
    fn to_sexpr(&self) -> SExpr { unreachable!() 








}
}

impl ToSExpr for Field {
    fn to_sexpr(&self) -> SExpr { unreachable!() 


}
}

impl ToSExpr for ModelValue {
    fn to_sexpr(&self) -> SExpr { unreachable!() 










}
}

impl ToSExpr for ModelType {
    fn to_sexpr(&self) -> SExpr { unreachable!() 









}
}

impl ToSExpr for Signature {
    fn to_sexpr(&self) -> SExpr { unreachable!() 











}
}

impl ToSExpr for SpecExpr {
    fn to_sexpr(&self) -> SExpr { unreachable!() 


















}
}

impl ToSExpr for SpecOp {
    fn to_sexpr(&self) -> SExpr { unreachable!() 






















































}
}

impl ToSExpr for Pattern {
    fn to_sexpr(&self) -> SExpr { unreachable!() 


























}
}

impl ToSExpr for IfLet {
    fn to_sexpr(&self) -> SExpr { unreachable!() 










}
}

impl ToSExpr for Expr {
    fn to_sexpr(&self) -> SExpr { unreachable!() 

















}
}

impl ToSExpr for LetDef {
    fn to_sexpr(&self) -> SExpr { unreachable!() 







}
}

impl ToSExpr for Ident {
    fn to_sexpr(&self) -> SExpr { unreachable!() 


}
}
