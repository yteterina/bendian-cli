use std::collections::HashMap;
use std::fmt;

pub const MAX_WIDTH_BYTES: u8 = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum ConvertError {
    EmptyInput,
    InvalidDigit(char),
    TooWide,
    ZeroWidth,
    WidthMismatch,
}

impl fmt::Display for ConvertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConvertError::EmptyInput => write!(f, "empty hex input"),
            ConvertError::InvalidDigit(ch) => write!(f, "invalid hex digit: {ch}"),
            ConvertError::TooWide => write!(f, "value exceeds 16 bytes"),
            ConvertError::ZeroWidth => write!(f, "width must be at least 1 byte"),
            ConvertError::WidthMismatch => write!(f, "value does not fit the requested width"),
        }
    }
}

impl std::error::Error for ConvertError {}

#[derive(Debug, Clone)]
pub struct WidthIndex {
    masks: HashMap<u8, u128>,
}

impl WidthIndex {
    pub fn new() -> Self {
        let mut masks = HashMap::new();
        for width in 1..=MAX_WIDTH_BYTES {
            let bits = u32::from(width) * 8;
            let mask = if bits == 128 {
                u128::MAX
            } else {
                (1u128 << bits) - 1
            };
            masks.insert(width, mask);
        }
        Self { masks }
    }

    pub fn mask(&self, width: u8) -> Option<u128> {
        self.masks.get(&width).copied()
    }
}

impl Default for WidthIndex {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_hex(input: &str) -> Result<u128, ConvertError> {
    parse_hex_with_width(input).map(|(value, _)| value)
}

pub fn parse_hex_with_width(input: &str) -> Result<(u128, u8), ConvertError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ConvertError::EmptyInput);
    }
    let digits = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    if digits.is_empty() {
        return Err(ConvertError::EmptyInput);
    }
    if digits.len() > 32 {
        return Err(ConvertError::TooWide);
    }
    let mut value = 0u128;
    for ch in digits.chars() {
        let digit = ch.to_digit(16).ok_or(ConvertError::InvalidDigit(ch))?;
        value = (value << 4) | u128::from(digit);
    }
    let width = ((digits.len() + 1) / 2) as u8;
    Ok((value, width))
}

pub fn format_hex(value: u128, width: u8) -> String {
    let width = width.clamp(1, MAX_WIDTH_BYTES);
    let digits = usize::from(width) * 2;
    format!("0x{value:0digits$X}")
}

pub fn swap_endian(value: u128, width: u8) -> Result<u128, ConvertError> {
    if width == 0 {
        return Err(ConvertError::ZeroWidth);
    }
    if width > MAX_WIDTH_BYTES {
        return Err(ConvertError::TooWide);
    }
    let index = WidthIndex::new();
    let mask = index.mask(width).ok_or(ConvertError::TooWide)?;
    if value & !mask != 0 {
        return Err(ConvertError::WidthMismatch);
    }
    let bytes = usize::from(width);
    let mut out = 0u128;
    for i in 0..bytes {
        let byte = (value >> (i * 8)) & 0xff;
        out |= byte << ((bytes - 1 - i) * 8);
    }
    Ok(out)
}

pub fn convert(input: &str, width: Option<u8>) -> Result<String, ConvertError> {
    let (value, inferred) = parse_hex_with_width(input)?;
    let width = width.unwrap_or(inferred);
    let swapped = swap_endian(value, width)?;
    Ok(format_hex(swapped, width))
}

pub fn help_text() -> &'static str {
    r#"Usage: bendian <hex> --to <le|be> [--width N]

Convert an integer hex value to the opposite byte order.

Arguments:
  <hex>        Hex value, with or without a 0x prefix
  --to le|be   Name the output byte order
  --width N    Optional width in bytes (1..16)
  -h, --help   Show this message"#
}

pub fn run_cli(args: &[String]) -> Result<String, String> {
    let mut input: Option<&str> = None;
    let mut target: Option<&str> = None;
    let mut width: Option<u8> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => {
                i += 1;
                if i >= args.len() {
                    return Err("missing value for --to".to_string());
                }
                target = Some(args[i].as_str());
            }
            "--width" => {
                i += 1;
                if i >= args.len() {
                    return Err("missing value for --width".to_string());
                }
                let parsed = args[i]
                    .parse::<u8>()
                    .map_err(|_| "width must be a number from 1 to 16".to_string())?;
                width = Some(parsed);
            }
            "-h" | "--help" => return Ok(help_text().to_string()),
            flag if flag.starts_with("--") => {
                return Err(format!("unknown flag: {flag}"));
            }
            value => {
                if input.is_some() {
                    return Err("provide exactly one hex value".to_string());
                }
                input = Some(value);
            }
        }
        i += 1;
    }
    let input = input.ok_or_else(|| "missing hex value".to_string())?;
    let target = target.ok_or_else(|| "missing --to".to_string())?;
    match target {
        "le" | "be" => {}
        other => return Err(format!("invalid target: {other}")),
    }
    convert(input, width).map_err(|error| error.to_string())
}
