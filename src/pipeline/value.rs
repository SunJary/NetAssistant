// 管道的运行时值（主值类型随步骤变化）
//
// 与规划 D2 一致：一条管道输出的**就是一个值**，类型不强制为 JSON。
// 解密结果可能本身就是 JSON、也可能只是一段文本，还可能仍是原始字节；
// 因此这里保留五种形态，并在函数层提供双向转换。

use crate::i18n::tr;
use serde_json::Value as Json;
use std::sync::Arc;

/// 管道主值
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// 原始字节（管道起点、解密/解码的输入输出）
    Bytes(Arc<[u8]>),
    /// 密钥原文（`secret.名字` 取到的字符串）：只脱敏显示，不能直接作为管道输出；
    /// 想当字节用要显式 `hex_decode` / `bytes_of`
    Secret(Arc<str>),
    /// 文本（UTF-8）
    Text(String),
    /// 结构化 JSON
    Json(Json),
    /// 数值（统一用 f64；显示时整数不带小数点）
    Num(f64),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Bytes(_) => "bytes",
            Self::Secret(_) => "secret",
            Self::Text(_) => "text",
            Self::Json(_) => "json",
            Self::Num(_) => "number",
        }
    }

    /// 转成展示/文本运算用的字符串。
    ///
    /// 密钥返回原文（供 `hex_decode` 等显式处理）；脱敏只发生在输出环节
    /// （`to_json` 与最终主值校验）。
    pub fn to_text(&self) -> String {
        match self {
            Self::Bytes(data) => String::from_utf8_lossy(data).into_owned(),
            Self::Secret(text) => text.to_string(),
            Self::Text(text) => text.clone(),
            Self::Json(json) => match json {
                // JSON 字符串取内容本身：`get("/name")` 显示为 `name` 而不是 `"name"`；
                // 需要带引号的 JSON 文本用 `json_stringify`。
                Json::String(text) => text.clone(),
                other => serde_json::to_string(other).unwrap_or_else(|_| "null".to_string()),
            },
            Self::Num(n) => format_number(*n),
        }
    }

    /// 转成字节（加密、校验、hex 输出的入口）。
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Bytes(data) => data.to_vec(),
            Self::Secret(text) => text.as_bytes().to_vec(),
            Self::Text(text) => text.as_bytes().to_vec(),
            Self::Json(json) => serde_json::to_vec(json).unwrap_or_default(),
            Self::Num(n) => format_number(*n).into_bytes(),
        }
    }

    /// 转成 JSON。
    ///
    /// 文本/字节按 JSON 解析；解析失败时退化为 JSON 字符串——
    /// 这样 `json_wrap("data", self)` 能把一段解密后的纯文本塞进 JSON。
    /// 密钥只输出脱敏占位，不进 JSON。
    pub fn to_json(&self) -> Json {
        match self {
            Self::Bytes(_) | Self::Text(_) => {
                let text = self.to_text();
                serde_json::from_str(&text).unwrap_or(Json::String(text))
            }
            Self::Secret(_) => Json::String("***".to_string()),
            Self::Json(json) => json.clone(),
            Self::Num(n) => serde_json::Number::from_f64(*n)
                .map(Json::Number)
                .unwrap_or(Json::Null),
        }
    }

    /// 转成数值（取值、图表用）。失败给出中文原因。
    pub fn to_number(&self) -> Result<f64, String> {
        match self {
            Self::Num(n) => Ok(*n),
            Self::Secret(_) => Err(tr("pipeline_error.secret_in_operation", &[])),
            Self::Text(text) => parse_number(text),
            Self::Bytes(data) => {
                let text = String::from_utf8_lossy(data);
                parse_number(&text)
            }
            Self::Json(json) => match json {
                Json::Number(n) => n.as_f64().ok_or_else(|| {
                    tr(
                        "pipeline_error.json_number_to_float_failed",
                        &[("n", (n).to_string())],
                    )
                }),
                Json::String(s) => parse_number(s),
                Json::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
                other => Err(tr(
                    "pipeline_error.not_a_number",
                    &[("type", (json_type_name(other)).to_string())],
                )),
            },
        }
    }

    /// 布尔语义：空文本 / 0 / null / false / 空容器为假。
    pub fn is_truthy(&self) -> bool {
        match self {
            Self::Bytes(data) => !data.is_empty(),
            Self::Secret(text) => !text.is_empty(),
            Self::Text(text) => !text.is_empty(),
            Self::Num(n) => *n != 0.0 && !n.is_nan(),
            Self::Json(json) => match json {
                Json::Null => false,
                Json::Bool(b) => *b,
                Json::Number(n) => n.as_f64().map(|v| v != 0.0).unwrap_or(false),
                Json::String(s) => !s.is_empty(),
                Json::Array(a) => !a.is_empty(),
                Json::Object(o) => !o.is_empty(),
            },
        }
    }

    /// 值相等（数值按数值比较，其余按文本比较）。
    ///
    /// 密钥与普通值恒不相等；两个密钥之间按原文比较，避免 `secret.x == secret.y`
    /// 因脱敏文本相同而恒为真。
    pub fn value_eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Self::Num(a), Self::Num(b)) => (a - b).abs() < f64::EPSILON,
            (Self::Num(a), Self::Text(t)) | (Self::Text(t), Self::Num(a)) => parse_number(t)
                .map(|v| (v - a).abs() < f64::EPSILON)
                .unwrap_or(false),
            (Self::Secret(a), Self::Secret(b)) => a == b,
            (Self::Secret(_), _) | (_, Self::Secret(_)) => false,
            _ => self.to_text() == other.to_text(),
        }
    }
}

/// 数值展示：整数不带小数点（`12` 而非 `12.0`）。
pub fn format_number(n: f64) -> String {
    if n.is_finite() && n.fract() == 0.0 && n.abs() < 9.007_199_254_740_992e15 {
        format!("{}", n as i64)
    } else {
        format!("{}", n)
    }
}

/// 解析十进制文本数值，兼容首尾空白与 `0x` 前缀。
pub fn parse_number(text: &str) -> Result<f64, String> {
    let trimmed = text.trim();
    if let Some(hex) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        return i64::from_str_radix(hex, 16).map(|v| v as f64).map_err(|_| {
            tr(
                "pipeline_error.invalid_number_text",
                &[("text", (text).to_string())],
            )
        });
    }
    trimmed.parse::<f64>().map_err(|_| {
        tr(
            "pipeline_error.invalid_number_text",
            &[("text", (text).to_string())],
        )
    })
}

pub fn json_type_name(value: &Json) -> &'static str {
    match value {
        Json::Null => "null",
        Json::Bool(_) => "boolean",
        Json::Number(_) => "number",
        Json::String(_) => "string",
        Json::Array(_) => "array",
        Json::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_and_json_conversion() {
        let json = Value::Text("{\"a\":1}".to_string());
        assert_eq!(json.to_json()["a"], Json::from(1));

        // 非 JSON 文本退化为 JSON 字符串（用于把解密结果塞进 JSON）
        let plain = Value::Text("hello".to_string());
        assert_eq!(plain.to_json(), Json::String("hello".to_string()));
        assert_eq!(plain.type_name(), "text");
    }

    #[test]
    fn test_number_format_and_parse() {
        assert_eq!(format_number(12.0), "12");
        assert_eq!(format_number(1.5), "1.5");
        assert_eq!(parse_number(" 0x10 "), Ok(16.0));
        assert!(parse_number("abc").is_err());
    }

    #[test]
    fn test_truthiness() {
        assert!(!Value::Text(String::new()).is_truthy());
        assert!(!Value::Num(0.0).is_truthy());
        assert!(Value::Num(0.5).is_truthy());
        assert!(!Value::Json(Json::Null).is_truthy());
        assert!(Value::Json(Json::Array(vec![Json::Null])).is_truthy());
    }

    #[test]
    fn test_value_eq_numeric() {
        assert!(Value::Num(1.0).value_eq(&Value::Text("1".to_string())));
        assert!(!Value::Num(1.0).value_eq(&Value::Num(2.0)));
    }
}
