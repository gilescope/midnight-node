// Copyright (C) 2022-2023 Parity Technologies (UK) Ltd. (admin@parity.io)
// This file is a part of the scale-value crate.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//         http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use super::string_helpers;
use crate::prelude::*;
use crate::value_type::{BitSequence, Composite, Primitive, Value, ValueDef, Variant};
use core::fmt::{Display, Write};

/// A struct which will try to format a [`Value`] and write the output to a writer.
/// This can be configured with custom parsers to extend how to write out the value.
pub struct ToWriterBuilder<T, W> {
    style: FormatStyle,
    custom_formatters: Vec<CustomFormatter<T, W>>,
    indent_by: String,
    leading_indent: String,
    print_context: Option<ContextPrinter<T, W>>,
}

type CustomFormatter<T, W> = Box<dyn Fn(&Value<T>, &mut W) -> Option<core::fmt::Result> + 'static>;
type ContextPrinter<T, W> = Box<dyn Fn(&T, &mut W) -> core::fmt::Result + 'static>;

impl<T, W: core::fmt::Write> ToWriterBuilder<T, W> {
    pub(crate) fn new() -> Self { unreachable!() 







}

    /// Write the [`crate::Value`] to a compact string, omitting spaces.
    ///
    /// # Example
    ///
    /// ```rust
    /// use scale_value::{value,Value};
    /// use scale_value::stringify::to_writer_custom;
    ///
    /// let val = value!({
    ///     foo: (1,2,3,4,5),
    ///     bar: true
    /// });
    ///
    /// let mut s = String::new();
    ///
    /// to_writer_custom()
    ///     .compact()
    ///     .write(&val, &mut s)
    ///     .unwrap();
    ///
    /// assert_eq!(s, r#"{foo:(1,2,3,4,5),bar:true}"#);
    /// ```
    pub fn compact(mut self) -> Self { unreachable!() 


}

    /// Write the [`crate::Value`] to a pretty spaced/indented string.
    ///
    /// # Example
    ///
    /// ```rust
    /// use scale_value::{value, Value};
    /// use scale_value::stringify::to_writer_custom;
    ///
    /// let val = value!({
    ///     foo: (1,2,3,4,5),
    ///     bar: true
    /// });
    ///
    /// let mut s = String::new();
    ///
    /// to_writer_custom()
    ///     .pretty()
    ///     .write(&val, &mut s)
    ///     .unwrap();
    ///
    /// assert_eq!(s, r#"{
    ///   foo: (
    ///     1,
    ///     2,
    ///     3,
    ///     4,
    ///     5
    ///   ),
    ///   bar: true
    /// }"#);
    /// ```
    pub fn pretty(mut self) -> Self { unreachable!() 


}

    /// Write the [`crate::Value`] to a pretty spaced string, indenting
    /// each new line by applying [`Self::indent_by()`] the number of
    /// times given here. Defaults to nothing.
    ///
    /// # Example
    ///
    /// ```rust
    /// use scale_value::{value, Value};
    /// use scale_value::stringify::to_writer_custom;
    ///
    /// let val = value!({
    ///     foo: (1,2,3,4,5),
    ///     bar: true
    /// });
    ///
    /// let mut s = String::new();
    ///
    /// to_writer_custom()
    ///     .pretty()
    ///     .leading_indent("****")
    ///     .write(&val, &mut s)
    ///     .unwrap();
    ///
    /// assert_eq!(s, r#"{
    /// ****  foo: (
    /// ****    1,
    /// ****    2,
    /// ****    3,
    /// ****    4,
    /// ****    5
    /// ****  ),
    /// ****  bar: true
    /// ****}"#);
    /// ```
    pub fn leading_indent(mut self, s: impl Into<String>) -> Self { unreachable!() 


}

    /// When using [`Self::pretty()`], this defines the characters used
    /// to add each step of indentation to newlines. Defaults to
    /// two spaces.
    ///
    /// # Example
    ///
    /// ```rust
    /// use scale_value::{value, Value};
    /// use scale_value::stringify::to_writer_custom;
    ///
    /// let val = value!({
    ///     foo: (1,2,3,4,5),
    ///     bar: true
    /// });
    ///
    /// let mut s = String::new();
    ///
    /// to_writer_custom()
    ///     .pretty()
    ///     .indent_by("**")
    ///     .write(&val, &mut s)
    ///     .unwrap();
    ///
    /// assert_eq!(s, r#"{
    /// **foo: (
    /// ****1,
    /// ****2,
    /// ****3,
    /// ****4,
    /// ****5
    /// **),
    /// **bar: true
    /// }"#);
    /// ```
    pub fn indent_by(mut self, s: impl Into<String>) -> Self { unreachable!() 


}

    /// Write the context contained in each value out, too. This is prepended to
    /// each value within angle brackets (`<` and `>`).
    ///
    /// # Warning
    ///
    /// When this is used, the resulting outpuot cannot then be parsed back into [`Value`]
    /// (in part since the user can output arbitrary content for the context). Nevertheless,
    /// writing the context can be useful for debugging errors and providing more verbose output.
    ///
    /// # Example
    ///
    /// ```rust
    /// use scale_value::{value, Value, ValueDef, Primitive};
    /// use scale_value::stringify::to_writer_custom;
    /// use std::fmt::Write;
    ///
    /// let val = Value {
    ///     value: ValueDef::Primitive(Primitive::Bool(true)),
    ///     context: "hi"
    /// };
    ///
    /// let mut s = String::new();
    ///
    /// to_writer_custom()
    ///     .format_context(|ctx, w: &mut &mut String| write!(w, "context: {ctx}"))
    ///     .write(&val, &mut s)
    ///     .unwrap();
    ///
    /// assert_eq!(s, r#"<context: hi> true"#);
    /// ```
    pub fn format_context<F: Fn(&T, &mut W) -> core::fmt::Result + 'static>(
        mut self,
        f: F,
    ) -> Self { unreachable!() 


}

    /// Add a custom formatter (for example, [`crate::stringify::custom_formatters::format_hex`]).
    /// Custom formatters have the opportunity to read the value at each stage, and:
    ///
    /// - Should output `None` if they do not wish to override the standard formatting (in this case,
    ///   they should also avoid writing anything to the provided writer).
    /// - Should output `Some(core::fmt::Result)` if they decide to override the default formatting at
    ///   this point.
    ///
    /// Custom formatters are tried in the order that they are added here, and when one decides
    /// to write output (signalled by returning `Some(..)`), no others will be tried. Thus, the order
    /// in which they are added is important.
    pub fn add_custom_formatter<F: Fn(&Value<T>, &mut W) -> Option<core::fmt::Result> + 'static>(
        mut self,
        f: F,
    ) -> Self { unreachable!() 


}

    /// Write some value to the provided writer, using the currently configured options.
    pub fn write(&self, value: &Value<T>, writer: W) -> core::fmt::Result { unreachable!() 


}

    fn as_formatter(&self, writer: W) -> Formatter<'_, T, W> { unreachable!() 








}
}

struct Formatter<'a, T, W> {
    writer: W,
    style: FormatStyle,
    custom_formatters: &'a [CustomFormatter<T, W>],
    indent_by: &'a str,
    leading_indent: &'a str,
    print_context: &'a Option<ContextPrinter<T, W>>,
}

impl<'a, T, W: core::fmt::Write> Formatter<'a, T, W> {
    fn indent_step(&mut self) { unreachable!() 





}
    fn unindent_step(&mut self) { unreachable!() 





}
    fn space(&mut self) -> core::fmt::Result { unreachable!() 




}
    fn newline(&mut self) -> core::fmt::Result { unreachable!() 






}
    fn item_separator(&mut self) -> core::fmt::Result { unreachable!() 







}
    fn should_print_context(&self) -> bool { unreachable!() 

}
    fn print_context(&mut self, ctx: &T) -> core::fmt::Result { unreachable!() 





}
    fn print_custom_format(&mut self, value: &Value<T>) -> Option<core::fmt::Result> { unreachable!() 







}
}

impl<'a, T, W: core::fmt::Write> core::fmt::Write for Formatter<'a, T, W> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result { unreachable!() 



}
}

fn write_newline(
    writer: &mut impl core::fmt::Write,
    leading_indent: &str,
    indent_str: &str,
    indent: usize,
) -> core::fmt::Result { unreachable!() 






}

/// this defines whether the above [`ToWriterBuilder`] will write output in a
/// compact style (no spaces), normal (some spaces) or indented (ie spaced; newlines
/// between items)
#[derive(Clone, Copy)]
enum FormatStyle {
    /// Pretty (indented/spaced formatting), where amount of current indent is tracked.
    Pretty(usize),
    /// Normal (single line but with spacing).
    Normal,
    /// Compact (no spaces anywhere).
    Compact,
}

// Make a default formatter to use in the Display impls.
fn default_builder<T, W: core::fmt::Write>(alternate: bool) -> ToWriterBuilder<T, W> { unreachable!() 





}

impl<T> Display for Value<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 

}
}

impl<T> Display for ValueDef<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 


}
}

impl<T> Display for Composite<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 


}
}

impl<T> Display for Variant<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 


}
}

impl Display for Primitive {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 


}
}

fn fmt_value<T, W: core::fmt::Write>(v: &Value<T>, f: &mut Formatter<T, W>) -> core::fmt::Result { unreachable!() 








}

fn fmt_valuedef<T, W: core::fmt::Write>(
    v: &ValueDef<T>,
    f: &mut Formatter<T, W>,
) -> core::fmt::Result { unreachable!() 






}

fn fmt_variant<T, W: core::fmt::Write>(
    v: &Variant<T>,
    f: &mut Formatter<T, W>,
) -> core::fmt::Result { unreachable!() 












}

fn fmt_composite<T, W: core::fmt::Write>(
    v: &Composite<T>,
    f: &mut Formatter<T, W>,
) -> core::fmt::Result { unreachable!() 
















































}

fn fmt_primitive<T, W: core::fmt::Write>(
    p: &Primitive,
    f: &mut Formatter<T, W>,
) -> core::fmt::Result { unreachable!() 











}

fn fmt_string<T, W: core::fmt::Write>(s: &str, f: &mut Formatter<T, W>) -> core::fmt::Result { unreachable!() 











}

fn fmt_char<T, W: core::fmt::Write>(c: char, f: &mut Formatter<T, W>) -> core::fmt::Result { unreachable!() 









}

fn fmt_bitsequence<T, W: core::fmt::Write>(
    b: &BitSequence,
    f: &mut Formatter<T, W>,
) -> core::fmt::Result { unreachable!() 








}

/// Is the string provided a valid ident (as per from_string::parse_ident).
fn is_ident(s: &str) -> bool { unreachable!() 















}

#[cfg(test)]
mod test {
    use crate::value;

    use super::*;

    #[test]
    fn outputs_expected_string() {
        let expected = [
            (Value::bool(true), "true"),
            (Value::bool(false), "false"),
            (Value::char('a'), "'a'"),
            (Value::u128(123), "123"),
            (value!((true, "hi")), r#"(true, "hi")"#),
            (
                Value::named_composite([
                    ("hi there", Value::bool(true)),
                    ("other", Value::string("hi")),
                ]),
                r#"{ "hi there": true, other: "hi" }"#,
            ),
            (value!(Foo { ns: (1u8, 2u8, 3u8), other: 'a' }), "Foo { ns: (1, 2, 3), other: 'a' }"),
        ];

        for (value, expected_str) in expected {
            assert_eq!(&value.to_string(), expected_str);
        }
    }

    #[test]
    fn expanded_output_works() {
        let v = value!({
            hello: true,
            empty: (),
            sequence: (1,2,3),
            variant: MyVariant (1,2,3),
            inner: {
                foo: "hello"
            }
        });

        assert_eq!(
            format!("{v:#}"),
            "{
  hello: true,
  empty: (),
  sequence: (
    1,
    2,
    3
  ),
  variant: MyVariant (
    1,
    2,
    3
  ),
  inner: {
    foo: \"hello\"
  }
}"
        );
    }

    #[test]
    fn compact_output_works() {
        let v = value!({
            hello: true,
            empty: (),
            sequence: (1u8,2u8,3u8),
            variant: MyVariant (1u8,2u8,3u8),
            inner: {
                foo: "hello"
            }
        });

        let mut s = String::new();
        ToWriterBuilder::new().compact().write(&v, &mut s).unwrap();

        assert_eq!(
            s,
            "{hello:true,empty:(),sequence:(1,2,3),variant:MyVariant(1,2,3),inner:{foo:\"hello\"}}"
        );
    }

    #[test]
    fn pretty_variant_ident_used_when_possible() {
        let expected = [
            ("simpleIdent", true),
            ("S", true),
            ("S123", true),
            ("S123_", true),
            ("", false),
            ("complex ident", false),
            ("0Something", false),
            ("_Something", false),
        ];

        for (ident, should_be_simple) in expected {
            let v = Value::variant(ident, Composite::Named(vec![]));
            let s = v.to_string();
            assert_eq!(
                !s.trim().starts_with('v'),
                should_be_simple,
                "{s} should be simple: {should_be_simple}"
            );
        }
    }

    // These tests stringify and then parse from string, so need "from-string" feature.
    #[cfg(feature = "from-string")]
    mod from_to {
        use super::*;

        fn assert_from_to<T: core::fmt::Debug + PartialEq>(val: Value<T>) {
            let s = val.to_string();
            match crate::stringify::from_str(&s) {
                (Err(e), _) => {
                    panic!("'{s}' cannot be parsed back into the value {val:?}: {e}");
                }
                (Ok(new_val), rest) => {
                    assert_eq!(
                        val.remove_context(),
                        new_val,
                        "value should be the same after parsing to/from a string"
                    );
                    assert_eq!(
                        rest.len(),
                        0,
                        "there should be no unparsed string but got '{rest}'"
                    );
                }
            }
        }

        #[test]
        fn primitives() {
            assert_from_to(Value::bool(true));
            assert_from_to(Value::bool(false));

            assert_from_to(Value::char('\n'));
            assert_from_to(Value::char('😀'));
            assert_from_to(Value::char('a'));
            assert_from_to(Value::char('\0'));
            assert_from_to(Value::char('\t'));

            assert_from_to(Value::i128(-123_456));
            assert_from_to(Value::u128(0));
            assert_from_to(Value::u128(123456));

            assert_from_to(Value::string("hello \"you\",\n\n\t How are you??"));
            assert_from_to(Value::string(""));
        }

        #[test]
        fn composites() {
            assert_from_to(Value::named_composite([
                ("foo", Value::u128(12345)),
                ("bar", Value::bool(true)),
                ("a \"weird\" name", Value::string("Woop!")),
            ]));
            assert_from_to(Value::unnamed_composite([
                Value::u128(12345),
                Value::bool(true),
                Value::string("Woop!"),
            ]));
        }

        #[test]
        fn variants() {
            assert_from_to(Value::named_variant(
                "A weird variant name",
                [
                    ("foo", Value::u128(12345)),
                    ("bar", Value::bool(true)),
                    ("a \"weird\" name", Value::string("Woop!")),
                ],
            ));
            assert_from_to(value!(MyVariant(12345u32, true, "Woop!")));
        }

        #[test]
        fn bit_sequences() {
            use scale_bits::bits;
            assert_from_to(Value::bit_sequence(bits![0, 1, 1, 0, 1, 1, 0]));
            assert_from_to(Value::bit_sequence(bits![]));
        }
    }
}
