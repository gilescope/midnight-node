//! Parsers for trusted `authority` string.

use crate::components::AuthorityComponents;
use crate::parser::str::{find_split_hole, rfind_split2};





























/// Returns `true` if the given valid host matches [`reg-name`] (or [`ireg-name`]) production rule.
///
/// # Precondition
///
/// This function expects that the parameter `host` is a valid `host` (or
/// `ihost`). When this is not satisfied, the function may panic or return a
/// meaningless value. However, it won't cause any undefined behavior, so this
/// function is safe.
///
/// [`reg-name`]: https://www.rfc-editor.org/rfc/rfc3986.html#page-21
/// [`ireg-name`]: https://www.rfc-editor.org/rfc/rfc3987.html#page-8
#[must_use]
pub(crate) fn is_host_reg_name(host: &str) -> bool { unreachable!() 




































}














#[cfg(test)]
mod tests {
    #[test]
    fn is_host_reg_name() {
        const REG_NAMES: &[&str] = &[
            "www.example.com",
            "example.com",
            "localhost",
            "a",
            "",
            "255.255.255.256",
            "127.0.00.1",
            "127.0.0.01",
        ];
        const NON_REG_NAMES: &[&str] = &[
            "0.0.0.0",
            "127.0.0.1",
            "255.255.255.255",
            "[::1]",
            "[v999.zzz:zzz:zzz:zzz]",
        ];

        for reg_name in REG_NAMES {
            debug_assert!(super::is_host_reg_name(reg_name), "reg_name={reg_name:?}");
        }
        for non_reg_name in NON_REG_NAMES {
            debug_assert!(
                !super::is_host_reg_name(non_reg_name),
                "non_reg_name={non_reg_name:?}"
            );
        }
    }
}
