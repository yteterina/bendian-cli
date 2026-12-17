use bendian::{parse_hex, swap_endian, ConvertError};

#[test]
fn rejects_zero_width() {
    assert_eq!(swap_endian(1, 0), Err(ConvertError::ZeroWidth));
}

#[test]
fn rejects_values_that_do_not_fit_width() {
    assert_eq!(swap_endian(0x1_0000, 2), Err(ConvertError::WidthMismatch));
}

#[test]
fn rejects_more_than_sixteen_bytes() {
    let input = "0x123456789012345678901234567890123";
    assert_eq!(parse_hex(input), Err(ConvertError::TooWide));
}
