use super::{Filter, NormalizeRedactions, Redactions};
use crate::Data;
use crate::data::DataValue;

/// Adjust `actual` based on `expected`
pub struct NormalizeToExpected<'a> {
    substitutions: Option<&'a Redactions>,
    unordered: bool,
}

impl<'a> NormalizeToExpected<'a> {
    pub fn new() -> Self {
        Self {
            substitutions: None,
            unordered: false,
        }
    }

    /// Make unordered content comparable
    ///
    /// This is done by re-ordering `actual` according to `expected`.
    pub fn unordered(mut self) -> Self { unreachable!() 


}

    /// Apply built-in redactions.
    ///
    /// Built-in redactions:
    /// - `...` on a line of its own: match multiple complete lines
    /// - `[..]`: match multiple characters within a line
    ///
    /// Built-ins cannot automatically be applied to `actual` but are inferred from `expected`
    pub fn redact(mut self) -> Self { unreachable!() 



}

    /// Apply built-in and user [`Redactions`]
    ///
    /// Built-in redactions:
    /// - `...` on a line of its own: match multiple complete lines
    /// - `[..]`: match multiple characters within a line
    ///
    /// Built-ins cannot automatically be applied to `actual` but are inferred from `expected`
    pub fn redact_with(mut self, redactions: &'a Redactions) -> Self {
        self.substitutions = Some(redactions);
        self
    }

    pub fn normalize(&self, actual: Data, expected: &Data) -> Data {
        let actual = if let Some(substitutions) = self.substitutions {
            NormalizeRedactions {
                redactions: substitutions,
            }
            .filter(actual)
        } else {
            actual
        };
        match (self.substitutions, self.unordered) {
            (None, false) => actual,
            (Some(substitutions), false) => {
                normalize_data_to_redactions(actual, expected, substitutions)
            }
            (None, true) => normalize_data_to_unordered(actual, expected),
            (Some(substitutions), true) => {
                normalize_data_to_unordered_redactions(actual, expected, substitutions)
            }
        }
    }
}

impl Default for NormalizeToExpected<'_> {
    fn default() -> Self { unreachable!() 

}
}

fn normalize_data_to_unordered(actual: Data, expected: &Data) -> Data {
    let source = actual.inner.source;
    let filters = actual.inner.filters;
    let inner = match (actual.inner.value, &expected.inner.value) {
        (DataValue::Error(err), _) => DataValue::Error(err),
        (DataValue::Binary(bin), _) => DataValue::Binary(bin),
        (DataValue::Text(text), _) => {
            if let Some(pattern) = expected.render() {
                let lines = normalize_str_to_unordered(&text, &pattern);
                DataValue::Text(lines)
            } else {
                DataValue::Text(text)
            }
        }
        #[cfg(feature = "json")]
        (DataValue::Json(value), DataValue::Json(exp)) => {
            let mut value = value;
            normalize_value_to_unordered(&mut value, exp);
            DataValue::Json(value)
        }
        #[cfg(feature = "json")]
        (DataValue::JsonLines(value), DataValue::JsonLines(exp)) => {
            let mut value = value;
            normalize_value_to_unordered(&mut value, exp);
            DataValue::JsonLines(value)
        }
        #[cfg(feature = "term-svg")]
        (DataValue::TermSvg(text), DataValue::TermSvg(exp)) => {
            if let (Some((header, body, footer)), Some((_, exp, _))) = (
                crate::data::split_term_svg(&text),
                crate::data::split_term_svg(exp),
            ) {
                let lines = normalize_str_to_unordered(body, exp);
                DataValue::TermSvg(format!("{header}{lines}{footer}"))
            } else {
                DataValue::TermSvg(text)
            }
        }
        // reachable if more than one structured data format is enabled
        #[allow(unreachable_patterns)]
        (inner, _) => inner,
    };
    Data {
        inner: Box::new(crate::data::DataInner {
            value: inner,
            source,
            filters,
        }),
    }
}

#[cfg(feature = "structured-data")]
fn normalize_value_to_unordered(actual: &mut serde_json::Value, expected: &serde_json::Value) { unreachable!() 






































}

fn normalize_str_to_unordered(actual: &str, expected: &str) -> String {
    if actual == expected {
        return actual.to_owned();
    }

    let mut normalized: Vec<&str> = Vec::new();
    let mut actual_lines: Vec<_> = crate::utils::LinesWithTerminator::new(actual).collect();
    let mut expected_lines: Vec<_> = crate::utils::LinesWithTerminator::new(expected).collect();
    expected_lines.retain(|expected_line| {
        let mut matched = false;
        actual_lines.retain(|actual_line| {
            if !matched && actual_line == expected_line {
                matched = true;
                false
            } else {
                true
            }
        });
        if matched {
            normalized.push(expected_line);
        }
        !matched
    });
    for actual_line in &actual_lines {
        normalized.push(actual_line);
    }

    normalized.join("")
}

#[cfg(feature = "structured-data")]
const KEY_WILDCARD: &str = "...";
#[cfg(feature = "structured-data")]
const VALUE_WILDCARD: &str = "{...}";

fn normalize_data_to_unordered_redactions(
    actual: Data,
    expected: &Data,
    substitutions: &Redactions,
) -> Data {
    let source = actual.inner.source;
    let filters = actual.inner.filters;
    let inner = match (actual.inner.value, &expected.inner.value) {
        (DataValue::Error(err), _) => DataValue::Error(err),
        (DataValue::Binary(bin), _) => DataValue::Binary(bin),
        (DataValue::Text(text), _) => {
            if let Some(pattern) = expected.render() {
                let lines = normalize_str_to_unordered_redactions(&text, &pattern, substitutions);
                DataValue::Text(lines)
            } else {
                DataValue::Text(text)
            }
        }
        #[cfg(feature = "json")]
        (DataValue::Json(value), DataValue::Json(exp)) => {
            let mut value = value;
            normalize_value_to_unordered_redactions(&mut value, exp, substitutions);
            DataValue::Json(value)
        }
        #[cfg(feature = "json")]
        (DataValue::JsonLines(value), DataValue::JsonLines(exp)) => {
            let mut value = value;
            normalize_value_to_unordered_redactions(&mut value, exp, substitutions);
            DataValue::JsonLines(value)
        }
        #[cfg(feature = "term-svg")]
        (DataValue::TermSvg(text), DataValue::TermSvg(exp)) => {
            if let (Some((header, body, footer)), Some((_, exp, _))) = (
                crate::data::split_term_svg(&text),
                crate::data::split_term_svg(exp),
            ) {
                let lines = normalize_str_to_unordered_redactions(body, exp, substitutions);
                DataValue::TermSvg(format!("{header}{lines}{footer}"))
            } else {
                DataValue::TermSvg(text)
            }
        }
        // reachable if more than one structured data format is enabled
        #[allow(unreachable_patterns)]
        (inner, _) => inner,
    };
    Data {
        inner: Box::new(crate::data::DataInner {
            value: inner,
            source,
            filters,
        }),
    }
}

#[cfg(feature = "structured-data")]
fn normalize_value_to_unordered_redactions(
    actual: &mut serde_json::Value,
    expected: &serde_json::Value,
    substitutions: &Redactions,
) { unreachable!() 

































}

#[cfg(feature = "structured-data")]
fn normalize_array_to_unordered_redactions(
    actual: &[serde_json::Value],
    expected: &[serde_json::Value],
    substitutions: &Redactions,
) -> Vec<serde_json::Value> { unreachable!() 









































}

fn normalize_str_to_unordered_redactions(
    actual: &str,
    expected: &str,
    substitutions: &Redactions,
) -> String {
    if actual == expected {
        return actual.to_owned();
    }

    let mut normalized: Vec<&str> = Vec::new();
    let mut actual_lines: Vec<_> = crate::utils::LinesWithTerminator::new(actual).collect();
    let mut expected_lines: Vec<_> = crate::utils::LinesWithTerminator::new(expected).collect();
    let mut elided = false;
    expected_lines.retain(|expected_line| {
        let mut matched = false;
        if is_line_elide(expected_line) {
            matched = true;
            elided = true;
        } else {
            actual_lines.retain(|actual_line| {
                if !matched && line_matches(actual_line, expected_line, substitutions) {
                    matched = true;
                    false
                } else {
                    true
                }
            });
        }
        if matched {
            normalized.push(expected_line);
        }
        !matched
    });
    if !elided {
        for actual_line in &actual_lines {
            normalized.push(actual_line);
        }
    }

    normalized.join("")
}

fn normalize_data_to_redactions(actual: Data, expected: &Data, substitutions: &Redactions) -> Data {
    let source = actual.inner.source;
    let filters = actual.inner.filters;
    let inner = match (actual.inner.value, &expected.inner.value) {
        (DataValue::Error(err), _) => DataValue::Error(err),
        (DataValue::Binary(bin), _) => DataValue::Binary(bin),
        (DataValue::Text(text), _) => {
            if let Some(pattern) = expected.render() {
                let lines = normalize_str_to_redactions(&text, &pattern, substitutions);
                DataValue::Text(lines)
            } else {
                DataValue::Text(text)
            }
        }
        #[cfg(feature = "json")]
        (DataValue::Json(value), DataValue::Json(exp)) => {
            let mut value = value;
            normalize_value_to_redactions(&mut value, exp, substitutions);
            DataValue::Json(value)
        }
        #[cfg(feature = "json")]
        (DataValue::JsonLines(value), DataValue::JsonLines(exp)) => {
            let mut value = value;
            normalize_value_to_redactions(&mut value, exp, substitutions);
            DataValue::JsonLines(value)
        }
        #[cfg(feature = "term-svg")]
        (DataValue::TermSvg(text), DataValue::TermSvg(exp)) => {
            if let (Some((header, body, footer)), Some((_, exp, _))) = (
                crate::data::split_term_svg(&text),
                crate::data::split_term_svg(exp),
            ) {
                let lines = normalize_str_to_redactions(body, exp, substitutions);
                DataValue::TermSvg(format!("{header}{lines}{footer}"))
            } else {
                DataValue::TermSvg(text)
            }
        }
        // reachable if more than one structured data format is enabled
        #[allow(unreachable_patterns)]
        (inner, _) => inner,
    };
    Data {
        inner: Box::new(crate::data::DataInner {
            value: inner,
            source,
            filters,
        }),
    }
}

#[cfg(feature = "structured-data")]
fn normalize_value_to_redactions(
    actual: &mut serde_json::Value,
    expected: &serde_json::Value,
    substitutions: &Redactions,
) { unreachable!() 





























}

#[cfg(feature = "structured-data")]
fn normalize_array_to_redactions(
    actual: &[serde_json::Value],
    expected: &[serde_json::Value],
    redactions: &Redactions,
) -> Vec<serde_json::Value> { unreachable!() 












































}

fn normalize_str_to_redactions(actual: &str, expected: &str, redactions: &Redactions) -> String {
    if actual == expected {
        return actual.to_owned();
    }

    let mut normalized: Vec<&str> = Vec::new();
    let mut actual_index = 0;
    let actual_lines: Vec<_> = crate::utils::LinesWithTerminator::new(actual).collect();
    let mut expected_lines = crate::utils::LinesWithTerminator::new(expected).peekable();
    while let Some(expected_line) = expected_lines.next() {
        if is_line_elide(expected_line) {
            let Some(next_expected_line) = expected_lines.peek() else {
                // Stop as elide consumes to end
                normalized.push(expected_line);
                actual_index = actual_lines.len();
                break;
            };
            let Some(index_offset) =
                actual_lines[actual_index..]
                    .iter()
                    .position(|next_actual_line| {
                        line_matches(next_actual_line, next_expected_line, redactions)
                    })
            else {
                // Give up as we can't find where the elide ends
                break;
            };
            normalized.push(expected_line);
            actual_index += index_offset;
        } else {
            let Some(actual_line) = actual_lines.get(actual_index) else {
                // Give up as we have no more content to check
                break;
            };

            if line_matches(actual_line, expected_line, redactions) {
                actual_index += 1;
                normalized.push(expected_line);
            } else {
                // Skip this line and keep processing
                actual_index += 1;
                normalized.push(actual_line);
            }
        }
    }

    normalized.extend(actual_lines[actual_index..].iter().copied());
    normalized.join("")
}

fn is_line_elide(line: &str) -> bool {
    line == "...\n" || line == "..."
}

fn line_matches(mut actual: &str, expected: &str, redactions: &Redactions) -> bool {
    if actual == expected {
        return true;
    }

    let expected = redactions.clear_unused(expected);
    let mut sections = expected.split("[..]").peekable();
    while let Some(section) = sections.next() {
        if let Some(remainder) = actual.strip_prefix(section) {
            if let Some(next_section) = sections.peek() {
                if next_section.is_empty() {
                    actual = "";
                } else if let Some(restart_index) = remainder.find(next_section) {
                    actual = &remainder[restart_index..];
                }
            } else {
                return remainder.is_empty();
            }
        } else {
            return false;
        }
    }

    false
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn str_normalize_redactions_line_matches_cases() {
        let cases = [
            ("", "", true),
            ("", "[..]", true),
            ("hello", "hello", true),
            ("hello", "goodbye", false),
            ("hello", "[..]", true),
            ("hello", "he[..]", true),
            ("hello", "go[..]", false),
            ("hello", "[..]o", true),
            ("hello", "[..]e", false),
            ("hello", "he[..]o", true),
            ("hello", "he[..]e", false),
            ("hello", "go[..]o", false),
            ("hello", "go[..]e", false),
            (
                "hello world, goodbye moon",
                "hello [..], goodbye [..]",
                true,
            ),
            (
                "hello world, goodbye moon",
                "goodbye [..], goodbye [..]",
                false,
            ),
            (
                "hello world, goodbye moon",
                "goodbye [..], hello [..]",
                false,
            ),
            ("hello world, goodbye moon", "hello [..], [..] moon", true),
            (
                "hello world, goodbye moon",
                "goodbye [..], [..] moon",
                false,
            ),
            ("hello world, goodbye moon", "hello [..], [..] world", false),
        ];
        for (line, pattern, expected) in cases {
            let actual = line_matches(line, pattern, &Redactions::new());
            assert_eq!(expected, actual, "line={line:?}  pattern={pattern:?}");
        }
    }
}
