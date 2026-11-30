#[cfg_attr(assert_no_panic, no_panic::no_panic)]
pub fn remquo(mut x: f64, mut y: f64) -> (f64, i32) { unreachable!() 




























































































}

#[cfg(test)]
mod tests {
    use super::remquo;

    #[test]
    fn test_q_overflow() {
        // 0xc000000000000001, 0x04c0000000000004
        let _ = remquo(-2.0000000000000004, 8.406091369059082e-286);
    }
}
