// 编码与字符集（Base64 / Hex / 字符集 / URL / BCD / 压缩 / JWT）
//
// 这些都是"把线上字节变成人/JSON 能看懂的东西"的入口，也是管道里使用频率最高的
// 一组函数。容错是刻意设计的：抓包串里常见空格、`0x`、`:`、`-` 分隔符，
// 用户直接粘贴就必须能用。

use crate::i18n::tr;
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};
use std::io::Read as _;

/// Base64 变体
fn engine(variant: Option<&str>) -> Result<&'static base64::engine::GeneralPurpose, String> {
    match variant
        .unwrap_or("standard")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "standard" | "std" | "" => Ok(&STANDARD),
        "url" | "urlsafe" | "url_safe" => Ok(&URL_SAFE),
        "nopad" | "no_pad" => Ok(&STANDARD_NO_PAD),
        "url_nopad" | "urlsafe_nopad" => Ok(&URL_SAFE_NO_PAD),
        other => Err(tr(
            "pipeline_error.unknown_base64_variant",
            &[("variant", (other).to_string())],
        )),
    }
}

pub fn base64_encode(data: &[u8], variant: Option<&str>) -> Result<String, String> {
    Ok(engine(variant)?.encode(data))
}

pub fn base64_decode(text: &str, variant: Option<&str>) -> Result<Vec<u8>, String> {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\r' && *c != '\n')
        .collect();
    let engine = engine(variant)?;
    if let Ok(bytes) = engine.decode(cleaned.as_bytes()) {
        return Ok(bytes);
    }
    // 缺省填充容错：补到 4 的倍数后再试一次
    if cleaned.len() % 4 != 0 {
        let mut padded = cleaned.clone();
        while padded.len() % 4 != 0 {
            padded.push('=');
        }
        if let Ok(bytes) = engine.decode(padded.as_bytes()) {
            return Ok(bytes);
        }
    }
    // 变体猜错（standard 里混入 -_）时再试另一套
    let fallback = if matches!(variant, Some("url") | Some("urlsafe") | Some("url_safe")) {
        &STANDARD
    } else {
        &URL_SAFE
    };
    let mut padded = cleaned.clone();
    while padded.len() % 4 != 0 {
        padded.push('=');
    }
    fallback.decode(padded.as_bytes()).map_err(|e| {
        tr(
            "pipeline_error.base64_decode_failed",
            &[("error", (e).to_string())],
        )
    })
}

/// 十六进制编码（默认大写、无分隔符；`upper=false` 输出小写）
pub fn hex_encode(data: &[u8], upper: bool) -> String {
    if upper {
        data.iter().map(|b| format!("{:02X}", b)).collect()
    } else {
        hex::encode(data)
    }
}

/// 十六进制解码，容忍空格 / `0x` / `:` / `-` / `,` 分隔与大小写。
pub fn hex_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut digits = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_hexdigit() {
            digits.push(c);
        } else if c == 'x' || c == 'X' {
            // `0x` 前缀：前面的 0 属于前缀，不是十六进制数字
            if digits.ends_with('0') {
                digits.pop();
            } else {
                return Err(tr(
                    "pipeline_error.invalid_hex_char",
                    &[("ch", (c).to_string())],
                ));
            }
        } else if c.is_whitespace() || matches!(c, ':' | '-' | ',' | '_' | '|') {
            continue;
        } else {
            return Err(tr(
                "pipeline_error.invalid_hex_char",
                &[("ch", (c).to_string())],
            ));
        }
    }
    if digits.len() % 2 != 0 {
        return Err(tr(
            "pipeline_error.hex_odd_digits",
            &[("digits", (digits.len()).to_string())],
        ));
    }
    hex::decode(&digits).map_err(|e| {
        tr(
            "pipeline_error.hex_decode_failed",
            &[("error", (e).to_string())],
        )
    })
}

/// 字符集解码（GBK / GB18030 / Big5 / UTF-16 / latin1）
pub fn decode_charset(data: &[u8], label: &str) -> Result<String, String> {
    let encoding = encoding_rs::Encoding::for_label(label.trim().as_bytes()).ok_or_else(|| {
        tr(
            "pipeline_error.unknown_charset_options",
            &[("label", (label).to_string())],
        )
    })?;
    let (text, _, had_errors) = encoding.decode(data);
    if had_errors {
        return Err(tr(
            "pipeline_error.decode_charset_invalid_bytes",
            &[("label", (label).to_string())],
        ));
    }
    Ok(text.into_owned())
}

/// 字符集编码
pub fn encode_charset(text: &str, label: &str) -> Result<Vec<u8>, String> {
    let encoding = encoding_rs::Encoding::for_label(label.trim().as_bytes()).ok_or_else(|| {
        tr(
            "pipeline_error.unknown_charset",
            &[("label", (label).to_string())],
        )
    })?;
    let (bytes, _, had_errors) = encoding.encode(text);
    if had_errors {
        return Err(tr(
            "pipeline_error.encode_charset_unrepresentable",
            &[("label", (label).to_string())],
        ));
    }
    Ok(bytes.into_owned())
}

pub fn url_encode(text: &str) -> String {
    percent_encoding::utf8_percent_encode(text, percent_encoding::NON_ALPHANUMERIC).to_string()
}

pub fn url_decode(text: &str) -> String {
    percent_encoding::percent_decode_str(text)
        .decode_utf8_lossy()
        .into_owned()
}

/// BCD 解码：`packed`（8421，两个数字一字节，低半字节优先）或 `8421` 同义。
pub fn bcd_decode(data: &[u8], order: Option<&str>) -> Result<String, String> {
    let low_first = !matches!(
        order
            .unwrap_or("packed")
            .trim()
            .to_ascii_lowercase()
            .as_str(),
        "high" | "high_first" | "ab"
    );
    let mut out = String::with_capacity(data.len() * 2);
    for byte in data {
        let (high, low) = (byte >> 4, byte & 0x0F);
        let (first, second) = if low_first { (low, high) } else { (high, low) };
        for nibble in [first, second] {
            if nibble <= 9 {
                out.push((b'0' + nibble) as char);
            } else if nibble == 0x0F {
                // 0xF 是常见的"空位"填充
                continue;
            } else {
                return Err(tr(
                    "pipeline_error.bcd_invalid_nibble",
                    &[("nibble", format!("{:X}", nibble))],
                ));
            }
        }
    }
    Ok(out)
}

/// BCD 编码（数字串 → 压缩 BCD，奇数位用 0xF 补齐）
pub fn bcd_encode(text: &str, low_first: bool) -> Result<Vec<u8>, String> {
    let digits: Vec<u8> = text
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| {
            if c.is_ascii_digit() {
                Ok(c as u8 - b'0')
            } else {
                Err(tr(
                    "pipeline_error.bcd_encode_non_digit",
                    &[("ch", (c).to_string())],
                ))
            }
        })
        .collect::<Result<_, _>>()?;
    let mut out = Vec::with_capacity(digits.len().div_ceil(2));
    for pair in digits.chunks(2) {
        let (first, second) = (pair[0], *pair.get(1).unwrap_or(&0x0F));
        out.push(if low_first {
            (second << 4) | first
        } else {
            (first << 4) | second
        });
    }
    Ok(out)
}

fn decompress(data: &[u8], kind: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let result = match kind {
        "gzip" => flate2::read::GzDecoder::new(data)
            .read_to_end(&mut out)
            .map(|_| ()),
        "zlib" => flate2::read::ZlibDecoder::new(data)
            .read_to_end(&mut out)
            .map(|_| ()),
        "deflate" => flate2::read::DeflateDecoder::new(data)
            .read_to_end(&mut out)
            .map(|_| ()),
        other => {
            return Err(tr(
                "pipeline_error.unknown_compression",
                &[("kind", (other).to_string())],
            ));
        }
    };
    result.map_err(|e| {
        tr(
            "pipeline_error.decompress_failed",
            &[("kind", (kind).to_string()), ("error", (e).to_string())],
        )
    })?;
    Ok(out)
}

pub fn gzip_decode(data: &[u8]) -> Result<Vec<u8>, String> {
    decompress(data, "gzip")
}

pub fn zlib_decode(data: &[u8]) -> Result<Vec<u8>, String> {
    decompress(data, "zlib")
}

pub fn deflate_decode(data: &[u8]) -> Result<Vec<u8>, String> {
    decompress(data, "deflate")
}

pub fn gzip_encode(data: &[u8]) -> Result<Vec<u8>, String> {
    use std::io::Write as _;
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).map_err(|e| {
        tr(
            "pipeline_error.gzip_compress_failed",
            &[("error", (e).to_string())],
        )
    })?;
    encoder.finish().map_err(|e| {
        tr(
            "pipeline_error.gzip_compress_failed",
            &[("error", (e).to_string())],
        )
    })
}

/// C 风格转义还原：`\x41`、`\r`、`\n`、`\t`、`\\`、`\"`
///
/// 返回字节而不是字符串：`\xNN` 是**原始字节**（GBK 等双字节编码会用到），
/// 若当成 Unicode 码点再编码成 UTF-8，字节会整体变形。
pub fn unescape_c(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            let mut buf = [0u8; 4];
            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            continue;
        }
        match chars.next() {
            Some('n') => out.push(b'\n'),
            Some('r') => out.push(b'\r'),
            Some('t') => out.push(b'\t'),
            Some('0') => out.push(0),
            Some('\\') => out.push(b'\\'),
            Some('"') => out.push(b'"'),
            Some('\'') => out.push(b'\''),
            Some('x') | Some('X') => {
                let hi = chars.next();
                let lo = chars.next();
                match (hi, lo) {
                    (Some(hi), Some(lo)) => {
                        let byte =
                            u8::from_str_radix(&format!("{}{}", hi, lo), 16).map_err(|_| {
                                tr(
                                    "pipeline_error.invalid_x_escape_pair",
                                    &[("hi", (hi).to_string()), ("lo", (lo).to_string())],
                                )
                            })?;
                        out.push(byte);
                    }
                    _ => return Err(tr("pipeline_error.x_escape_needs_two_digits", &[])),
                }
            }
            Some(other) => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(other.encode_utf8(&mut buf).as_bytes());
            }
            None => return Err(tr("pipeline_error.trailing_backslash", &[])),
        }
    }
    Ok(out)
}

/// JWT 解码（只解码不验签；UI 与文档都必须明确这一点）
pub fn jwt_decode(token: &str) -> Result<serde_json::Value, String> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    if parts.len() < 2 {
        return Err(tr("pipeline_error.jwt_needs_two_parts", &[]));
    }
    let decode_part = |part: &str| -> Result<serde_json::Value, String> {
        let bytes = URL_SAFE_NO_PAD
            .decode(part)
            .or_else(|_| URL_SAFE.decode(part))
            .map_err(|e| {
                tr(
                    "pipeline_error.jwt_base64url_failed",
                    &[("error", (e).to_string())],
                )
            })?;
        serde_json::from_slice(&bytes).map_err(|e| {
            tr(
                "pipeline_error.jwt_segment_not_json",
                &[("error", (e).to_string())],
            )
        })
    };
    let mut out = serde_json::Map::new();
    out.insert("header".to_string(), decode_part(parts[0])?);
    out.insert("payload".to_string(), decode_part(parts[1])?);
    if let Some(signature) = parts.get(2) {
        out.insert(
            "signature".to_string(),
            serde_json::Value::String((*signature).to_string()),
        );
    }
    Ok(serde_json::Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_variants() {
        let data = b"\xfb\xff hello?";
        for variant in ["standard", "url", "nopad", "url_nopad"] {
            let encoded = base64_encode(data, Some(variant)).unwrap();
            let decoded = base64_decode(&encoded, Some(variant)).unwrap();
            assert_eq!(decoded, data, "variant={}", variant);
        }
        // 换行与缺省填充容错
        assert_eq!(base64_decode("aGVs\nbG8=", None).unwrap(), b"hello");
        assert_eq!(base64_decode("aGVsbG8", None).unwrap(), b"hello");
    }

    #[test]
    fn test_hex_tolerant_decode() {
        assert_eq!(hex_decode("48 65 6C 6C 6F").unwrap(), b"Hello");
        assert_eq!(hex_decode("0x48,0x65:6C-6C_6F").unwrap(), b"Hello");
        assert!(hex_decode("abc").is_err());
        assert!(hex_decode("zz").is_err());
    }

    #[test]
    fn test_charset_gbk() {
        // "中文" 的 GBK 编码是 D6 D0 CE C4
        let bytes = hex::decode("D6D0CEC4").unwrap();
        assert_eq!(decode_charset(&bytes, "gbk").unwrap(), "中文");
        assert_eq!(encode_charset("中文", "gbk").unwrap(), bytes);
        assert!(decode_charset(b"x", "no-such-charset").is_err());
    }

    #[test]
    fn test_bcd_roundtrip() {
        let encoded = bcd_encode("123456", true).unwrap();
        assert_eq!(encoded, vec![0x21, 0x43, 0x65]);
        assert_eq!(bcd_decode(&encoded, Some("packed")).unwrap(), "123456");
        // 奇数位补 0xF
        assert_eq!(bcd_encode("123", true).unwrap(), vec![0x21, 0xF3]);
        assert_eq!(bcd_decode(&[0x21, 0xF3], None).unwrap(), "123");
    }

    #[test]
    fn test_gzip_roundtrip() {
        let data = b"hello gzip hello gzip hello gzip";
        let packed = gzip_encode(data).unwrap();
        assert_eq!(gzip_decode(&packed).unwrap(), data);
    }

    #[test]
    fn test_unescape_c() {
        assert_eq!(unescape_c(r"A\x42\nC").unwrap(), b"AB\nC");
        // `\xNN` 是原始字节：GBK 双字节不能被展开成 Unicode 码点再编码
        assert_eq!(unescape_c(r"\xD6\xD0").unwrap(), vec![0xD6, 0xD0]);
    }

    #[test]
    fn test_jwt_decode() {
        // {"alg":"HS256"}.{"sub":"1"}
        let token = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.signature";
        let decoded = jwt_decode(token).unwrap();
        assert_eq!(decoded["header"]["alg"], "HS256");
        assert_eq!(decoded["payload"]["sub"], "1");
        assert!(jwt_decode("nope").is_err());
    }

    #[test]
    fn test_url_roundtrip() {
        let text = "a b/c?d=e&f";
        assert_eq!(url_decode(&url_encode(text)), text);
    }
}
