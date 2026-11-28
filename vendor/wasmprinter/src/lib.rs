//! A crate to convert a WebAssembly binary to its textual representation in the
//! WebAssembly Text Format (WAT).
//!
//! This crate is intended for developer toolchains and debugging, supporting
//! human-readable versions of a wasm binary. This can also be useful when
//! developing wasm toolchain support in Rust for various purposes like testing
//! and debugging and such.

#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_auto_cfg))]

use anyhow::{Context, Result, anyhow, bail};
use operator::{OpPrinter, OperatorSeparator, OperatorState, PrintOperator, PrintOperatorFolded};
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io;
use std::marker;
use std::mem;
use std::path::Path;
use wasmparser::*;

const MAX_LOCALS: u32 = 50000;
const MAX_NESTING_TO_PRINT: u32 = 50;
const MAX_WASM_FUNCTIONS: u32 = 1_000_000;
const MAX_WASM_FUNCTION_SIZE: u32 = 128 * 1024;

#[cfg(feature = "component-model")]
mod component;
#[cfg(feature = "validate")]
mod operand_stack;
#[cfg(not(feature = "validate"))]
mod operand_stack_disabled;
#[cfg(not(feature = "validate"))]
use operand_stack_disabled as operand_stack;
mod operator;
mod print;

pub use self::print::*;

/// Reads a WebAssembly `file` from the filesystem and then prints it into an
/// in-memory `String`.
pub fn print_file(file: impl AsRef<Path>) -> Result<String> { unreachable!() 



}

/// Prints an in-memory `wasm` binary blob into an in-memory `String` which is
/// its textual representation.
pub fn print_bytes(wasm: impl AsRef<[u8]>) -> Result<String> { unreachable!() 



}

/// Configuration used to print a WebAssembly binary.
///
/// This structure is used to control the overal structure of how wasm binaries
/// are printed and tweaks various ways that configures the output.
#[derive(Debug)]
pub struct Config {
    print_offsets: bool,
    print_skeleton: bool,
    name_unnamed: bool,
    fold_instructions: bool,
    indent_text: String,
    print_operand_stack: bool,
}

impl Default for Config {
    fn default() -> Self { unreachable!() 








}
}

/// This structure is the actual structure that prints WebAssembly binaries.
struct Printer<'cfg, 'env> {
    config: &'cfg Config,
    result: &'cfg mut (dyn Print + 'env),
    nesting: u32,
    line: usize,
    group_lines: Vec<usize>,
    code_section_hints: Vec<(u32, Vec<(usize, BranchHint)>)>,
}

#[derive(Default)]
struct CoreState {
    types: Vec<Option<SubType>>,
    funcs: u32,
    func_to_type: Vec<Option<u32>>,
    memories: u32,
    tags: u32,
    tag_to_type: Vec<Option<u32>>,
    globals: u32,
    tables: u32,
    #[cfg(feature = "component-model")]
    modules: u32,
    #[cfg(feature = "component-model")]
    instances: u32,
    func_names: NamingMap<u32, NameFunc>,
    local_names: NamingMap<(u32, u32), NameLocal>,
    label_names: NamingMap<(u32, u32), NameLabel>,
    type_names: NamingMap<u32, NameType>,
    field_names: NamingMap<(u32, u32), NameField>,
    tag_names: NamingMap<u32, NameTag>,
    table_names: NamingMap<u32, NameTable>,
    memory_names: NamingMap<u32, NameMemory>,
    global_names: NamingMap<u32, NameGlobal>,
    element_names: NamingMap<u32, NameElem>,
    data_names: NamingMap<u32, NameData>,
    #[cfg(feature = "component-model")]
    module_names: NamingMap<u32, NameModule>,
    #[cfg(feature = "component-model")]
    instance_names: NamingMap<u32, NameInstance>,
}

/// A map of index-to-name for tracking what are the contents of the name
/// section.
///
/// The type parameter `T` is either `u32` for most index-based maps or a `(u32,
/// u32)` for label/local maps where there are two levels of indices.
///
/// The type parameter `K` is a static description/namespace for what kind of
/// item is contained within this map. That's used by some helper methods to
/// synthesize reasonable names automatically.
struct NamingMap<T, K> {
    index_to_name: HashMap<T, Naming>,
    _marker: marker::PhantomData<K>,
}

impl<T, K> Default for NamingMap<T, K> {
    fn default() -> NamingMap<T, K> { unreachable!() 




}
}

#[derive(Default)]
#[cfg(feature = "component-model")]
struct ComponentState {
    types: u32,
    funcs: u32,
    instances: u32,
    components: u32,
    values: u32,
    type_names: NamingMap<u32, NameType>,
    func_names: NamingMap<u32, NameFunc>,
    component_names: NamingMap<u32, NameComponent>,
    instance_names: NamingMap<u32, NameInstance>,
    value_names: NamingMap<u32, NameValue>,
}

struct State {
    encoding: Encoding,
    name: Option<Naming>,
    core: CoreState,
    #[cfg(feature = "component-model")]
    component: ComponentState,
    custom_section_place: Option<(&'static str, usize)>,
    // `custom_section_place` stores the text representation of the location where
    // a custom section should be serialized in the binary format.
    // The tuple elements are a str (e.g. "after elem") and the line number
    // where the custom section place was set. `update_custom_section_place` won't
    // update the custom section place unless the line number changes; this prevents
    // printing a place "after xxx" where the xxx section doesn't appear in the text format
    // (e.g. because it was present but empty in the binary format).
}

impl State {
    fn new(encoding: Encoding) -> Self { unreachable!() 








}
}

struct Naming {
    name: String,
    kind: NamingKind,
}

enum NamingKind {
    DollarName,
    DollarQuotedName,
    SyntheticPrefix(String),
}

impl Config {
    /// Creates a new [`Config`] object that's ready to start printing wasm
    /// binaries to strings.
    pub fn new() -> Self { unreachable!() 

}

    /// Whether or not to print binary offsets of each item as comments in the
    /// text format whenever a newline is printed.
    pub fn print_offsets(&mut self, print: bool) -> &mut Self { unreachable!() 


}

    /// Whether or not to print only a "skeleton" which skips function bodies,
    /// data segment contents, element segment contents, etc.
    pub fn print_skeleton(&mut self, print: bool) -> &mut Self { unreachable!() 


}

    /// Assign names to all unnamed items.
    ///
    /// If enabled then any previously unnamed item will have a name synthesized
    /// that looks like `$#func10` for example. The leading `#` indicates that
    /// it's `wasmprinter`-generated. The `func` is the namespace of the name
    /// and provides extra context about the item when referenced. The 10 is the
    /// local index of the item.
    ///
    /// Note that if the resulting text output is converted back to binary the
    /// resulting `name` custom section will not be the same as before.
    pub fn name_unnamed(&mut self, enable: bool) -> &mut Self { unreachable!() 


}

    /// Print instructions in folded form where possible.
    ///
    /// This will cause printing to favor the s-expression (parenthesized) form
    /// of WebAssembly instructions. For example this output would be generated
    /// for a simple `add` function:
    ///
    /// ```wasm
    /// (module
    ///     (func $foo (param i32 i32) (result i32)
    ///         (i32.add
    ///             (local.get 0)
    ///             (local.get 1))
    ///     )
    /// )
    /// ```
    pub fn fold_instructions(&mut self, enable: bool) -> &mut Self { unreachable!() 


}

    /// Print the operand stack types within function bodies,
    /// flagging newly pushed operands when color output is enabled. E.g.:
    ///
    /// ```wasm
    /// (module
    ///   (type (;0;) (func))
    ///   (func (;0;) (type 0)
    ///     i32.const 4
    ///     ;; [i32]
    ///     i32.const 5
    ///     ;; [i32 i32]
    ///     i32.add
    ///     ;; [i32]
    ///     drop
    ///     ;; []
    ///   )
    /// )
    /// ```
    #[cfg(feature = "validate")]
    pub fn print_operand_stack(&mut self, enable: bool) -> &mut Self { unreachable!() 


}

    /// Select the string to use when indenting.
    ///
    /// The indent allowed here are arbitrary and unchecked. You should enter
    /// blank text like `" "` or `"\t"`, rather than something like `"(;;)"`.
    ///
    /// The default setting is double spaces `" "`
    pub fn indent_text(&mut self, text: impl Into<String>) -> &mut Self { unreachable!() 


}

    /// Print a WebAssembly binary.
    ///
    /// This function takes an entire `wasm` binary blob and prints it to the
    /// `result` in the WebAssembly Text Format.
    pub fn print(&self, wasm: &[u8], result: &mut impl Print) -> Result<()> { unreachable!() 









}

    /// Get the line-by-line WAT disassembly for the given Wasm, along with the
    /// binary offsets for each line.
    pub fn offsets_and_lines<'a>(
        &self,
        wasm: &[u8],
        storage: &'a mut String,
    ) -> Result<impl Iterator<Item = (Option<usize>, &'a str)> + 'a> {
        struct TrackingPrint<'a> {
            dst: &'a mut String,
            lines: Vec<usize>,
            line_offsets: Vec<Option<usize>>,
        }

        impl Print for TrackingPrint<'_> {
            fn write_str(&mut self, s: &str) -> io::Result<()> {
                self.dst.push_str(s);
                Ok(())
            }
            fn start_line(&mut self, offset: Option<usize>) {
                self.lines.push(self.dst.len());
                self.line_offsets.push(offset);
            }
        }

        let mut output = TrackingPrint {
            dst: storage,
            lines: Vec::new(),
            line_offsets: Vec::new(),
        };
        self.print(wasm, &mut output)?;

        let TrackingPrint {
            dst,
            lines,
            line_offsets,
        } = output;
        let end = dst.len();
        let dst = &dst[..];
        let mut offsets = line_offsets.into_iter();
        let mut lines = lines.into_iter().peekable();

        Ok(std::iter::from_fn(move || {
            let offset = offsets.next()?;
            let i = lines.next()?;
            let j = lines.peek().copied().unwrap_or(end);
            let line = &dst[i..j];
            Some((offset, line))
        }))
    }
}

impl Printer<'_, '_> {
    fn read_names<'a>(
        &mut self,
        mut bytes: &'a [u8],
        mut parser: Parser,
        state: &mut State,
    ) -> Result<()> { unreachable!() 
























































}

    fn ensure_module(states: &[State]) -> Result<()> { unreachable!() 





}

    #[cfg(feature = "component-model")]
    fn ensure_component(states: &[State]) -> Result<()> { unreachable!() 





}

    fn print_contents(&mut self, mut bytes: &[u8]) -> Result<()> { unreachable!() 













































































































































































































































































































































}

    fn update_custom_section_place(&self, states: &mut Vec<State>, place: &'static str) { unreachable!() 








}

    fn update_custom_section_line(&self, states: &mut Vec<State>) { unreachable!() 





}

    fn start_group(&mut self, name: &str) -> Result<()> { unreachable!() 







}

    fn end_group(&mut self) -> Result<()> { unreachable!() 








}

    fn register_names(&mut self, state: &mut State, names: NameSectionReader<'_>) -> Result<()> { unreachable!() 













































}

    fn print_rec(
        &mut self,
        state: &mut State,
        offset: Option<usize>,
        rec: RecGroup,
        is_component: bool,
    ) -> Result<()> { unreachable!() 




















}

    fn print_type(&mut self, state: &mut State, ty: SubType, is_component: bool) -> Result<()> { unreachable!() 












}

    fn print_sub(&mut self, state: &State, ty: &SubType, ty_idx: u32) -> Result<u32> { unreachable!() 










}

    fn print_composite(&mut self, state: &State, ty: &CompositeType, ty_idx: u32) -> Result<u32> { unreachable!() 


































}

    fn print_types(&mut self, state: &mut State, parser: TypeSectionReader<'_>) -> Result<()> { unreachable!() 






}

    fn print_core_functype_idx(
        &mut self,
        state: &State,
        idx: u32,
        names_for: Option<u32>,
    ) -> Result<Option<u32>> { unreachable!() 













}

    /// Returns the number of parameters, useful for local index calculations
    /// later.
    fn print_func_type(
        &mut self,
        state: &State,
        ty: &FuncType,
        names_for: Option<u32>,
    ) -> Result<u32> { unreachable!() 
























}

    fn print_field_type(
        &mut self,
        state: &State,
        ty: &FieldType,
        ty_field_idx: Option<(u32, u32)>,
    ) -> Result<u32> { unreachable!() 



















}

    fn print_array_type(&mut self, state: &State, ty: &ArrayType) -> Result<u32> { unreachable!() 

}

    fn print_struct_type(&mut self, state: &State, ty: &StructType, ty_idx: u32) -> Result<u32> { unreachable!() 






}

    fn print_cont_type(&mut self, state: &State, ct: &ContType) -> Result<u32> { unreachable!() 



}

    fn print_sub_type(&mut self, state: &State, ty: &SubType) -> Result<u32> { unreachable!() 









}

    fn print_storage_type(&mut self, state: &State, ty: StorageType) -> Result<()> { unreachable!() 






}

    fn print_valtype(&mut self, state: &State, ty: ValType) -> Result<()> { unreachable!() 









}

    fn print_valtypes(&mut self, state: &State, tys: Vec<ValType>) -> Result<()> { unreachable!() 





}

    fn print_reftype(&mut self, state: &State, ty: RefType) -> Result<()> { unreachable!() 



























}

    fn print_heaptype(&mut self, state: &State, ty: HeapType) -> Result<()> { unreachable!() 































}

    fn print_type_keyword(&mut self, keyword: &str) -> Result<()> { unreachable!() 




}

    fn print_imports(&mut self, state: &mut State, parser: ImportSectionReader<'_>) -> Result<()> { unreachable!() 
























}

    fn print_import(&mut self, state: &State, import: &Import<'_>, index: bool) -> Result<()> { unreachable!() 








}

    fn print_import_ty(&mut self, state: &State, ty: &TypeRef, index: bool) -> Result<()> { unreachable!() 
















}

    fn print_table_type(&mut self, state: &State, ty: &TableType, index: bool) -> Result<()> { unreachable!() 















}

    fn print_memory_type(&mut self, state: &State, ty: &MemoryType, index: bool) -> Result<()> { unreachable!() 























}

    fn print_tag_type(&mut self, state: &State, ty: &TagType, index: bool) -> Result<()> { unreachable!() 







}

    fn print_limits<T>(&mut self, initial: T, maximum: Option<T>) -> Result<()>
    where
        T: fmt::Display,
    { unreachable!() 







}

    fn print_global_type(&mut self, state: &State, ty: &GlobalType, index: bool) -> Result<()> { unreachable!() 



















}

    fn print_tables(&mut self, state: &mut State, parser: TableSectionReader<'_>) -> Result<()> { unreachable!() 















}

    fn print_memories(&mut self, state: &mut State, parser: MemorySectionReader<'_>) -> Result<()> { unreachable!() 








}

    fn print_tags(&mut self, state: &mut State, parser: TagSectionReader<'_>) -> Result<()> { unreachable!() 










}

    fn print_globals(&mut self, state: &mut State, parser: GlobalSectionReader<'_>) -> Result<()> { unreachable!() 










}

    fn print_code_section_entry(
        &mut self,
        state: &mut State,
        body: &FunctionBody<'_>,
        validator: Option<operand_stack::FuncValidator>,
    ) -> Result<()> { unreachable!() 
































}

    fn print_func_body(
        &mut self,
        state: &mut State,
        func_idx: u32,
        params: u32,
        body: &FunctionBody<'_>,
        branch_hints: &[(usize, BranchHint)],
        mut validator: Option<operand_stack::FuncValidator>,
    ) -> Result<()> { unreachable!() 










































































}

    fn print_operators<'a, O: OpPrinter>(
        body: &mut BinaryReader<'a>,
        mut branch_hints: &[(usize, BranchHint)],
        func_start: usize,
        op_printer: &mut O,
        mut validator: Option<operand_stack::FuncValidator>,
    ) -> Result<()> { unreachable!() 














































}

    fn newline(&mut self, offset: usize) -> Result<()> { unreachable!() 

}

    fn newline_unknown_pos(&mut self) -> Result<()> { unreachable!() 

}

    fn print_newline(&mut self, offset: Option<usize>) -> Result<()> { unreachable!() 






















}

    fn print_exports(&mut self, state: &State, data: ExportSectionReader) -> Result<()> { unreachable!() 






}

    fn print_export(&mut self, state: &State, export: &Export) -> Result<()> { unreachable!() 






}

    fn print_external_kind(&mut self, state: &State, kind: ExternalKind, index: u32) -> Result<()> { unreachable!() 
























}

    fn print_core_type_ref(&mut self, state: &State, idx: u32) -> Result<()> { unreachable!() 




}

    // Note: in the text format, modules can use identifiers that are defined anywhere, but
    // components can only use previously-defined identifiers. In the binary format,
    // invalid components can make forward references to an index that appears in the name section;
    // these can be printed but the output won't parse.
    fn print_idx<K>(&mut self, names: &NamingMap<u32, K>, idx: u32) -> Result<()>
    where
        K: NamingNamespace,
    { unreachable!() 

}

    fn _print_idx(&mut self, names: &HashMap<u32, Naming>, idx: u32, desc: &str) -> Result<()> { unreachable!() 








}

    fn print_local_idx(&mut self, state: &State, func: u32, idx: u32) -> Result<()> { unreachable!() 








}

    fn print_field_idx(&mut self, state: &State, ty: u32, idx: u32) -> Result<()> { unreachable!() 








}

    fn print_name<K>(&mut self, names: &NamingMap<u32, K>, cur_idx: u32) -> Result<()>
    where
        K: NamingNamespace,
    { unreachable!() 

}

    fn _print_name(
        &mut self,
        names: &HashMap<u32, Naming>,
        cur_idx: u32,
        desc: &str,
    ) -> Result<()> { unreachable!() 














}

    fn print_elems(&mut self, state: &mut State, data: ElementSectionReader) -> Result<()> { unreachable!() 















































}

    fn print_data(&mut self, state: &mut State, data: DataSectionReader) -> Result<()> { unreachable!() 






























}

    /// Prints the operators of `expr` space-separated, taking into account that
    /// if there's only one operator in `expr` then instead of `(explicit ...)`
    /// the printing can be `(...)`.
    fn print_const_expr_sugar(
        &mut self,
        state: &mut State,
        expr: &ConstExpr,
        explicit: &str,
    ) -> Result<()> { unreachable!() 












}

    /// Prints the operators of `expr` space-separated.
    fn print_const_expr(&mut self, state: &mut State, expr: &ConstExpr, fold: bool) -> Result<()> { unreachable!() 













}

    fn print_str(&mut self, name: &str) -> Result<()> { unreachable!() 






}

    fn print_str_contents(&mut self, name: &str) -> Result<()> { unreachable!() 









}

    fn print_bytes(&mut self, bytes: &[u8]) -> Result<()> { unreachable!() 












}

    fn hex_byte(&mut self, byte: u8) -> Result<()> { unreachable!() 


}

    fn print_known_custom_section(&mut self, section: CustomSectionReader<'_>) -> Result<bool> { unreachable!() 























}

    fn print_raw_custom_section(
        &mut self,
        state: &State,
        section: CustomSectionReader<'_>,
    ) -> Result<()> { unreachable!() 














}

    fn print_producers_section(&mut self, section: ProducersSectionReader<'_>) -> Result<()> { unreachable!() 
















}

    fn print_dylink0_section(&mut self, mut section: Dylink0SectionReader<'_>) -> Result<()> { unreachable!() 
































































}

    fn print_dylink0_flags(&mut self, mut flags: SymbolFlags) -> Result<()> { unreachable!() 
























}

    fn register_branch_hint_section(&mut self, section: BranchHintSectionReader<'_>) -> Result<()> { unreachable!() 

















}
}

struct NamedLocalPrinter {
    group_name: &'static str,
    in_group: bool,
    end_group_after_local: bool,
    first: bool,
}

impl NamedLocalPrinter {
    fn new(group_name: &'static str) -> NamedLocalPrinter { unreachable!() 






}

    fn start_local(
        &mut self,
        func: Option<u32>,
        local: u32,
        dst: &mut Printer,
        state: &State,
    ) -> Result<()> { unreachable!() 











































}

    fn end_local(&mut self, dst: &mut Printer) -> Result<()> { unreachable!() 






}
    fn finish(self, dst: &mut Printer) -> Result<()> { unreachable!() 




}
}

macro_rules! print_float {
    ($name:ident $float:ident $uint:ident $sint:ident $exp_bits:tt) => {
        fn $name(&mut self, mut bits: $uint) -> Result<()> {
            // Calculate a few constants
            let int_width = mem::size_of::<$uint>() * 8;
            let exp_width = $exp_bits;
            let mantissa_width = int_width - 1 - exp_width;
            let bias = (1 << (exp_width - 1)) - 1;
            let max_exp = (1 as $sint) << (exp_width - 1);
            let min_exp = -max_exp + 1;

            // Handle `NaN` and infinity specially
            let f = $float::from_bits(bits);
            if bits >> (int_width - 1) != 0 {
                bits ^= 1 << (int_width - 1);
                self.result.write_str("-")?;
            }
            if f.is_infinite() {
                self.result.start_literal()?;
                self.result.write_str("inf ")?;
                self.result.start_comment()?;
                write!(self.result, "(;={f};)")?;
                self.result.reset_color()?;
                return Ok(());
            }
            if f.is_nan() {
                let payload = bits & ((1 << mantissa_width) - 1);
                self.result.start_literal()?;
                if payload == 1 << (mantissa_width - 1) {
                    self.result.write_str("nan ")?;
                    self.result.start_comment()?;
                    write!(self.result, "(;={f};)")?;
                } else {
                    write!(self.result, "nan:{:#x} ", payload)?;
                    self.result.start_comment()?;
                    write!(self.result, "(;={f};)")?;
                }
                self.result.reset_color()?;
                return Ok(());
            }

            // Figure out our exponent, but keep in mine that it's in an
            // integer width that may not be supported. As a result we do a few
            // tricks here:
            //
            // * Make the MSB the top bit of the exponent, then shift the
            //   exponent to the bottom. This means we now have a signed
            //   integer in `$sint` width representing the whole exponent.
            // * Do the arithmetic for the exponent (subtract)
            // * Next we only care about the lowest `$exp_bits` bits of the
            //   result, but we do care about the sign. Use sign-carrying of
            //   the signed integer shifts to shift it left then shift it back.
            //
            // Overall this should do basic arithmetic for `$exp_bits` bit
            // numbers and get the result back as a signed integer with `$sint`
            // bits in `exponent` representing the same decimal value.
            let mut exponent = (((bits << 1) as $sint) >> (mantissa_width + 1)).wrapping_sub(bias);
            exponent = (exponent << (int_width - exp_width)) >> (int_width - exp_width);
            let mut fraction = bits & ((1 << mantissa_width) - 1);
            self.result.start_literal()?;
            self.result.write_str("0x")?;
            if bits == 0 {
                self.result.write_str("0p+0")?;
            } else {
                self.result.write_str("1")?;
                if fraction > 0 {
                    fraction <<= (int_width - mantissa_width);

                    // Apparently the subnormal is handled here. I don't know
                    // what a subnormal is. If someone else does, please let me
                    // know!
                    if exponent == min_exp {
                        let leading = fraction.leading_zeros();
                        if (leading as usize) < int_width - 1 {
                            fraction <<= leading + 1;
                        } else {
                            fraction = 0;
                        }
                        exponent -= leading as $sint;
                    }

                    self.result.write_str(".")?;
                    while fraction > 0 {
                        write!(self.result, "{:x}", fraction >> (int_width - 4))?;
                        fraction <<= 4;
                    }
                }
                write!(self.result, "p{:+}", exponent)?;
            }
            self.result.start_comment()?;
            write!(self.result, " (;={};)", f)?;
            self.result.reset_color()?;
            Ok(())
        }
    };
}

impl Printer<'_, '_> {
    print_float!(print_f32 f32 u32 i32 8);
    print_float!(print_f64 f64 u64 i64 11);
}

impl Naming {
    fn new<'a>(
        name: &'a str,
        index: u32,
        group: &str,
        used: Option<&mut HashSet<&'a str>>,
    ) -> Naming { unreachable!() 


































































}

    fn write_identifier(&self, printer: &mut Printer<'_, '_>) -> Result<()> { unreachable!() 



















}

    fn write(&self, dst: &mut Printer<'_, '_>) -> Result<()> { unreachable!() 













}
}

/// Helper trait for the `NamingMap` type's `K` type parameter.
trait NamingNamespace {
    fn desc() -> &'static str;
}

macro_rules! naming_namespaces {
    ($(struct $name:ident => $desc:tt)*) => ($(
        struct $name;

        impl NamingNamespace for $name {
            fn desc() -> &'static str { $desc }
        }
    )*)
}

naming_namespaces! {
    struct NameFunc => "func"
    struct NameGlobal => "global"
    struct NameMemory => "memory"
    struct NameLocal => "local"
    struct NameLabel => "label"
    struct NameTable => "table"
    struct NameType => "type"
    struct NameField => "field"
    struct NameData => "data"
    struct NameElem => "elem"
    struct NameTag => "tag"
}

#[cfg(feature = "component-model")]
naming_namespaces! {
    struct NameModule => "module"
    struct NameInstance => "instance"
    struct NameValue => "value"
    struct NameComponent => "component"
}

fn name_map<K>(into: &mut NamingMap<u32, K>, names: NameMap<'_>, name: &str) -> Result<()> { unreachable!() 









}
