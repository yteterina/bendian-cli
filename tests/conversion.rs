use bendian::{convert, format_hex, parse_hex, parse_hex_with_width, run_cli, swap_endian, ConvertError};

#[test]
fn parses_prefixed_and_plain_hex() {
    assert_eq!(parse_hex("0x12345678").unwrap(), 0x12345678);
    assert_eq!(parse_hex("1234").unwrap(), 0x1234);
}

#[test]
fn infers_width_from_digits() {
    assert_eq!(parse_hex_with_width("0x1234").unwrap(), (0x1234, 2));
    assert_eq!(parse_hex_with_width("0x123").unwrap(), (0x123, 2));
}

#[test]
fn swaps_four_bytes() {
    assert_eq!(swap_endian(0x12345678, 4).unwrap(), 0x78563412);
}

#[test]
fn pads_explicit_width() {
    assert_eq!(convert("0x1234", Some(4)).unwrap(), "0x34120000");
}

#[test]
fn formats_uppercase_hex() {
    assert_eq!(format_hex(0x1234, 4), "0x00001234");
}

#[test]
fn rejects_overflow_for_width() {
    assert_eq!(swap_endian(0x1_0000, 2), Err(ConvertError::WidthMismatch));
}

#[test]
fn cli_requires_target() {
    assert_eq!(run_cli(&["0x10".to_string()]), Err("missing --to".to_string()));
}

#[test]
fn cli_converts_le() {
    let args = vec!["0x12345678".to_string(), "--to".to_string(), "le".to_string()];
    assert_eq!(run_cli(&args).unwrap(), "0x78563412");
}
