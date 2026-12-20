// 管道求值器（纯函数，无 IO）
//
// 所有函数都在这里落地；注册表（registry.rs）负责"能不能用/参数几个"，
// 本文件负责"怎么算"。错误一律是中文可读文案，并带上步骤号（由 run 包装）。

use super::codec::algo::{self, Algo, Mode, Pad};
use super::codec::{digest, encoding, sym};
use super::parse::{Arg, BinaryOp, Expr, Stmt, StmtKind, UnaryOp};
use super::value::Value;
use crate::i18n::tr;
use chrono::{DateTime, Local, TimeZone, Utc};
use rust_i18n::t;
use serde_json::Value as Json;
use std::collections::HashMap;
use std::sync::Arc;

/// 单条消息的求值输入
pub struct EvalInput<'a> {
    /// 原始帧字节（`rx`）
    pub rx: &'a [u8],
    /// 接收时刻（`rx.received_at`）
    pub at: DateTime<Utc>,
    /// 起始主值；None 表示以原始字节为起点
    pub main: Option<Value>,
    /// 密钥快照（密钥名 -> 密钥原文文本）
    pub keys: &'a HashMap<String, Arc<str>>,
}

/// 单步中间结果（编辑器实时预览用）
#[derive(Debug, Clone)]
pub struct StepTrace {
    pub step: usize,
    pub label: String,
    pub type_name: &'static str,
    pub text: String,
}

/// 求值结果（最终主值 + 每步中间值）
#[derive(Debug, Clone)]
pub struct RunOutput {
    pub value: Value,
    pub trace: Vec<StepTrace>,
}

/// 运行期失败（带出错的步骤号）
#[derive(Debug, Clone)]
pub struct StepFailure {
    pub step: usize,
    pub message: String,
}

impl StepFailure {
    pub fn describe(&self) -> String {
        tr(
            "pipeline_error.step_failure",
            &[
                ("step", (self.step).to_string()),
                ("message", (self.message).to_string()),
            ],
        )
    }
}

struct Ctx<'a> {
    rx: &'a [u8],
    at: DateTime<Utc>,
    main: Value,
    vars: HashMap<String, Value>,
    keys: &'a HashMap<String, Arc<str>>,
}

/// 运行整条管道
pub fn run(program: &[Stmt], input: &EvalInput<'_>) -> Result<RunOutput, StepFailure> {
    let mut ctx = Ctx {
        rx: input.rx,
        at: input.at,
        main: input
            .main
            .clone()
            .unwrap_or_else(|| Value::Bytes(Arc::from(input.rx))),
        vars: HashMap::new(),
        keys: input.keys,
    };
    let mut trace = Vec::with_capacity(program.len());
    for stmt in program {
        let fail = |message: String| StepFailure {
            step: stmt.step,
            message,
        };
        match &stmt.kind {
            StmtKind::Let { name, value } => {
                let value = eval_expr(value, &mut ctx, 0).map_err(fail)?;
                trace.push(StepTrace {
                    step: stmt.step,
                    label: format!("let {}", name),
                    type_name: value.type_name(),
                    text: preview(&value),
                });
                ctx.vars.insert(name.clone(), value);
            }
            StmtKind::Expr(expr) => {
                let value = eval_expr(expr, &mut ctx, 0).map_err(fail)?;
                trace.push(StepTrace {
                    step: stmt.step,
                    label: t!("pipeline_editor.steps_main").to_string(),
                    type_name: value.type_name(),
                    text: preview(&value),
                });
                ctx.main = value;
            }
        }
    }
    // 密钥只能作为中间值参与计算，不能直接当管道结果显示出去
    if matches!(ctx.main, Value::Secret(_)) {
        return Err(StepFailure {
            step: program.last().map(|stmt| stmt.step).unwrap_or(0),
            message: tr("pipeline_error.secret_cannot_be_output", &[]),
        });
    }
    Ok(RunOutput {
        value: ctx.main,
        trace,
    })
}

/// 单独求值一个表达式（图表 x/y）。`main` 为管道主值（无管道时为 None）。
pub fn eval_standalone(expr: &Expr, input: &EvalInput<'_>) -> Result<Value, String> {
    let mut ctx = Ctx {
        rx: input.rx,
        at: input.at,
        main: input
            .main
            .clone()
            .unwrap_or_else(|| Value::Bytes(Arc::from(input.rx))),
        vars: HashMap::new(),
        keys: input.keys,
    };
    eval_expr(expr, &mut ctx, 0)
}

/// 中间值预览文本（超过 200 字符截断，避免编辑器被大报文拖慢；密钥只显示掩码）
fn preview(value: &Value) -> String {
    if matches!(value, Value::Secret(_)) {
        return "***".to_string();
    }
    let text = value.to_text();
    let mut out: String = text.chars().take(200).collect();
    if text.chars().count() > 200 {
        out.push('…');
    }
    out
}

// ============================================================================
// 表达式求值
// ============================================================================

fn eval_expr(expr: &Expr, ctx: &mut Ctx<'_>, depth: usize) -> Result<Value, String> {
    if depth > super::parse::MAX_EXPR_DEPTH {
        return Err(tr("pipeline_error.expr_too_deep", &[]));
    }
    match expr {
        Expr::Int(v) => Ok(Value::Num(*v as f64)),
        Expr::Float(v) => Ok(Value::Num(*v)),
        Expr::Str(v) => Ok(Value::Text(v.clone())),
        Expr::Bool(v) => Ok(Value::Num(if *v { 1.0 } else { 0.0 })),
        Expr::Null => Ok(Value::Json(Json::Null)),
        Expr::Ident(name) => eval_ident(name, ctx),
        Expr::Unary { op, expr } => {
            let value = eval_expr(expr, ctx, depth + 1)?;
            Ok(match op {
                UnaryOp::Neg => Value::Num(-value.to_number()?),
                UnaryOp::Not => Value::Num(if value.is_truthy() { 0.0 } else { 1.0 }),
            })
        }
        Expr::Binary { op, left, right } => eval_binary(*op, left, right, ctx, depth),
        Expr::Ternary {
            cond,
            then,
            otherwise,
        } => {
            let cond = eval_expr(cond, ctx, depth + 1)?;
            if cond.is_truthy() {
                eval_expr(then, ctx, depth + 1)
            } else {
                eval_expr(otherwise, ctx, depth + 1)
            }
        }
        Expr::Index { base, index } => {
            let base = eval_expr(base, ctx, depth + 1)?;
            let index = eval_expr(index, ctx, depth + 1)?;
            index_value(&base, &index)
        }
        Expr::Call { name, args } => eval_call(name, args, ctx, depth),
        Expr::Pipe { left, name, args } => {
            let left = eval_expr(left, ctx, depth + 1)?;
            eval_call_with_prefix(name, args, left, ctx, depth)
        }
    }
}

fn eval_ident(name: &str, ctx: &mut Ctx<'_>) -> Result<Value, String> {
    if name == "self" {
        return Ok(ctx.main.clone());
    }
    if let Some(value) = ctx.vars.get(name) {
        return Ok(value.clone());
    }
    // 密钥命名空间：`secret.名字`（密钥名在编译期已快照）
    if let Some(key_name) = name.strip_prefix("secret.") {
        let key_name = key_name.trim();
        if key_name.is_empty() {
            return Err(tr("pipeline_error.secret_name_empty", &[]));
        }
        return match ctx.keys.get(key_name) {
            Some(text) => Ok(Value::Secret(text.clone())),
            None => Err(tr(
                "pipeline_error.secret_not_set",
                &[("name", (key_name).to_string())],
            )),
        };
    }
    match name {
        "rx.received_at" => {
            return Ok(Value::Num(ctx.at.timestamp_millis() as f64 / 1000.0));
        }
        "rx.len" => return Ok(Value::Num(ctx.rx.len() as f64)),
        "rx.data" => return Ok(Value::Bytes(Arc::from(ctx.rx))),
        _ => {}
    }
    if let Some(accessor) = name.strip_prefix("rx.") {
        return read_rx_scalar(accessor, &[], ctx);
    }
    // 裸函数名 = 以主值为唯一参数（`base64_decode`、`trim` 这类零参数写法）
    if super::registry::function_spec(name).is_some() {
        return eval_call(name, &[], ctx, 0);
    }
    Err(tr(
        "pipeline_error.undefined_ident",
        &[("name", (name).to_string())],
    ))
}

fn eval_binary(
    op: BinaryOp,
    left: &Expr,
    right: &Expr,
    ctx: &mut Ctx<'_>,
    depth: usize,
) -> Result<Value, String> {
    // 短路
    match op {
        BinaryOp::And => {
            let l = eval_expr(left, ctx, depth + 1)?;
            if !l.is_truthy() {
                return Ok(Value::Num(0.0));
            }
            let r = eval_expr(right, ctx, depth + 1)?;
            return Ok(Value::Num(if r.is_truthy() { 1.0 } else { 0.0 }));
        }
        BinaryOp::Or => {
            let l = eval_expr(left, ctx, depth + 1)?;
            if l.is_truthy() {
                return Ok(Value::Num(1.0));
            }
            let r = eval_expr(right, ctx, depth + 1)?;
            return Ok(Value::Num(if r.is_truthy() { 1.0 } else { 0.0 }));
        }
        _ => {}
    }
    let l = eval_expr(left, ctx, depth + 1)?;
    let r = eval_expr(right, ctx, depth + 1)?;
    match op {
        BinaryOp::Eq => Ok(Value::Num(if l.value_eq(&r) { 1.0 } else { 0.0 })),
        BinaryOp::Ne => Ok(Value::Num(if l.value_eq(&r) { 0.0 } else { 1.0 })),
        _ => {
            // `+` 按类型分派：文本拼接、字节拼接，其余按数值运算
            if op == BinaryOp::Add && is_byte_like(&l) && is_byte_like(&r) {
                let mut out = l.to_bytes();
                out.extend_from_slice(&r.to_bytes());
                return Ok(Value::Bytes(out.into()));
            }
            if op == BinaryOp::Add && matches!(l, Value::Text(_)) && matches!(r, Value::Text(_)) {
                return Ok(Value::Text(format!("{}{}", l.to_text(), r.to_text())));
            }
            let (a, b) = (l.to_number()?, r.to_number()?);
            Ok(Value::Num(match op {
                BinaryOp::Add => a + b,
                BinaryOp::Sub => a - b,
                BinaryOp::Mul => a * b,
                BinaryOp::Div => {
                    if b == 0.0 {
                        return Err(tr("pipeline_error.div_zero", &[]));
                    }
                    a / b
                }
                BinaryOp::Rem => {
                    if b == 0.0 {
                        return Err(tr("pipeline_error.mod_zero", &[]));
                    }
                    a % b
                }
                BinaryOp::Lt => bool_num(a < b),
                BinaryOp::Le => bool_num(a <= b),
                BinaryOp::Gt => bool_num(a > b),
                BinaryOp::Ge => bool_num(a >= b),
                BinaryOp::Eq | BinaryOp::Ne | BinaryOp::And | BinaryOp::Or => unreachable!(),
            }))
        }
    }
}

fn bool_num(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

/// 字节类值（密钥不是字节：想拼进哈希要显式 `hex_decode(secret.x)`）
fn is_byte_like(value: &Value) -> bool {
    matches!(value, Value::Bytes(_))
}

fn index_value(base: &Value, index: &Value) -> Result<Value, String> {
    match base {
        Value::Json(Json::Array(items)) => {
            let i = index.to_number()? as i64;
            if i < 0 || i as usize >= items.len() {
                return Err(tr(
                    "pipeline_error.array_index_oob",
                    &[
                        ("index", (i).to_string()),
                        ("len", (items.len()).to_string()),
                    ],
                ));
            }
            Ok(Value::Json(items[i as usize].clone()))
        }
        Value::Json(Json::Object(map)) => {
            let key = index.to_text();
            map.get(&key)
                .map(|v| Value::Json(v.clone()))
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.json_no_field",
                        &[("key", (key).to_string())],
                    )
                })
        }
        Value::Text(text) => {
            let chars: Vec<char> = text.chars().collect();
            let i = index.to_number()? as i64;
            if i < 0 || i as usize >= chars.len() {
                return Err(tr(
                    "pipeline_error.index_oob",
                    &[
                        ("index", (i).to_string()),
                        ("len", (chars.len()).to_string()),
                    ],
                ));
            }
            Ok(Value::Text(chars[i as usize].to_string()))
        }
        Value::Secret(_) => Err(tr("pipeline_error.secret_no_index", &[])),
        Value::Bytes(data) => {
            let i = index.to_number()? as i64;
            if i < 0 || i as usize >= data.len() {
                return Err(tr(
                    "pipeline_error.bytes_index_oob",
                    &[
                        ("index", (i).to_string()),
                        ("len", (data.len()).to_string()),
                    ],
                ));
            }
            Ok(Value::Num(data[i as usize] as f64))
        }
        other => Err(tr(
            "pipeline_error.type_no_index",
            &[("type", (other.type_name()).to_string())],
        )),
    }
}

// ============================================================================
// 函数调用
// ============================================================================

struct EvaluatedArgs {
    positional: Vec<Value>,
    named: HashMap<String, Value>,
}

impl EvaluatedArgs {
    fn arg(&self, index: usize, names: &[&str]) -> Option<&Value> {
        self.positional
            .get(index)
            .or_else(|| names.iter().find_map(|name| self.named.get(*name)))
    }

    fn named_only(&self, names: &[&str]) -> Option<&Value> {
        names.iter().find_map(|name| self.named.get(*name))
    }
}

fn eval_call(name: &str, args: &[Arg], ctx: &mut Ctx<'_>, depth: usize) -> Result<Value, String> {
    eval_call_inner(name, args, None, ctx, depth)
}

fn eval_call_with_prefix(
    name: &str,
    args: &[Arg],
    prefix: Value,
    ctx: &mut Ctx<'_>,
    depth: usize,
) -> Result<Value, String> {
    eval_call_inner(name, args, Some(prefix), ctx, depth)
}

fn eval_call_inner(
    name: &str,
    args: &[Arg],
    prefix: Option<Value>,
    ctx: &mut Ctx<'_>,
    depth: usize,
) -> Result<Value, String> {
    // `rx.*` 命名空间
    if let Some(accessor) = name.strip_prefix("rx.") {
        let values = eval_args(args, ctx, depth)?;
        return read_rx_scalar(accessor, &values.positional, ctx);
    }

    // 惰性求值：if / coalesce
    if name == "if" {
        if args.len() != 3 {
            return Err(tr("pipeline_error.if_needs_three", &[]));
        }
        let cond = eval_expr(&args[0].value, ctx, depth + 1)?;
        return if cond.is_truthy() {
            eval_expr(&args[1].value, ctx, depth + 1)
        } else {
            eval_expr(&args[2].value, ctx, depth + 1)
        };
    }
    if name == "coalesce" {
        for arg in args {
            match eval_expr(&arg.value, ctx, depth + 1) {
                Ok(value) if value.is_truthy() => return Ok(value),
                Ok(_) | Err(_) => continue,
            }
        }
        return Err(tr("pipeline_error.coalesce_no_value", &[]));
    }

    let mut values = eval_args(args, ctx, depth)?;
    // 管道左侧值会占位置参数 0；首参是路径的函数（get/set/del/has）要把用户写的
    // 参数整体后移一位，左侧值当数据用
    let piped = prefix.is_some();
    if let Some(prefix) = prefix {
        values.positional.insert(0, prefix);
    }

    // 显式默认主值：零参数时用主值
    let main = || ctx.main.clone();
    let value_arg = |values: &EvaluatedArgs, names: &[&str]| -> Value {
        values.arg(0, names).cloned().unwrap_or_else(main)
    };

    match name {
        // ===== 类型转换 =====
        "json_parse" => Ok(Value::Json(value_arg(&values, &["value"]).to_json())),
        "json_stringify" => {
            let value = value_arg(&values, &["value"]);
            let pretty = values
                .arg(1, &["pretty"])
                .map(|v| v.is_truthy())
                .unwrap_or(false);
            let json = value.to_json();
            let text = if pretty {
                serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?
            } else {
                serde_json::to_string(&json).map_err(|e| e.to_string())?
            };
            Ok(Value::Text(text))
        }
        "text_of" => {
            // 单参数形式 `text_of("/a")`：按主值的 JSON 路径取值（文档承诺的写法）
            if values.positional.len() == 1
                && values.named.is_empty()
                && values.positional[0].to_text().starts_with('/')
            {
                let path = values.positional[0].to_text();
                return ctx
                    .main
                    .to_json()
                    .pointer(&path)
                    .map(|v| Value::Text(json_to_text(v)))
                    .ok_or_else(|| {
                        tr(
                            "pipeline_error.json_path_missing",
                            &[("path", (path).to_string())],
                        )
                    });
            }
            if let Some(path) = values.arg(1, &["path"]) {
                let base = value_arg(&values, &["value"]);
                let path = path.to_text();
                let json = base.to_json();
                return json
                    .pointer(&path)
                    .map(|v| Value::Text(json_to_text(v)))
                    .ok_or_else(|| {
                        tr(
                            "pipeline_error.json_path_missing",
                            &[("path", (path).to_string())],
                        )
                    });
            }
            Ok(Value::Text(value_arg(&values, &["value"]).to_text()))
        }
        "bytes_of" => Ok(Value::Bytes(
            value_arg(&values, &["value"]).to_bytes().into(),
        )),
        "json_wrap" => {
            let field = values
                .arg(0, &["field"])
                .ok_or_else(|| tr("pipeline_error.json_wrap_needs_key", &[]))?
                .to_text();
            let value = values
                .arg(1, &["value"])
                .ok_or_else(|| tr("pipeline_error.json_wrap_needs_value", &[]))?
                .clone();
            let mut map = serde_json::Map::new();
            map.insert(field, value.to_json());
            Ok(Value::Json(Json::Object(map)))
        }
        "typeof" => Ok(Value::Text(
            value_arg(&values, &["value"]).type_name().to_string(),
        )),

        // ===== 编解码 =====
        "base64_encode" => {
            let data = value_arg(&values, &["data"]).to_bytes();
            let variant = values.arg(1, &["variant"]).map(|v| v.to_text());
            Ok(Value::Text(encoding::base64_encode(
                &data,
                variant.as_deref(),
            )?))
        }
        "base64_decode" => {
            let text = value_arg(&values, &["text"]).to_text();
            let variant = values.arg(1, &["variant"]).map(|v| v.to_text());
            Ok(Value::Bytes(
                encoding::base64_decode(&text, variant.as_deref())?.into(),
            ))
        }
        "hex_encode" => {
            let data = value_arg(&values, &["data"]).to_bytes();
            let upper = values
                .arg(1, &["upper"])
                .map(|v| v.is_truthy())
                .unwrap_or(true);
            Ok(Value::Text(encoding::hex_encode(&data, upper)))
        }
        "hex_decode" => {
            let text = value_arg(&values, &["text"]).to_text();
            Ok(Value::Bytes(encoding::hex_decode(&text)?.into()))
        }
        "decode_charset" => {
            let (data, label) = charset_args(&values, ctx)?;
            Ok(Value::Text(encoding::decode_charset(&data, &label)?))
        }
        "encode_charset" => {
            let (data, label) = charset_args(&values, ctx)?;
            let text = String::from_utf8(data)
                .map_err(|_| tr("pipeline_error.encode_charset_needs_utf8", &[]))?;
            Ok(Value::Bytes(
                encoding::encode_charset(&text, &label)?.into(),
            ))
        }
        "url_encode" => Ok(Value::Text(encoding::url_encode(
            &value_arg(&values, &["text"]).to_text(),
        ))),
        "url_decode" => Ok(Value::Text(encoding::url_decode(
            &value_arg(&values, &["text"]).to_text(),
        ))),
        "bcd_decode" => {
            let data = value_arg(&values, &["data"]).to_bytes();
            let order = values.arg(1, &["order"]).map(|v| v.to_text());
            Ok(Value::Text(encoding::bcd_decode(&data, order.as_deref())?))
        }
        "bcd_encode" => {
            let text = value_arg(&values, &["text"]).to_text();
            let high_first = values
                .arg(1, &["order", "high_first"])
                .map(|v| {
                    let text = v.to_text();
                    matches!(text.as_str(), "high" | "high_first" | "ab" | "true")
                })
                .unwrap_or(false);
            Ok(Value::Bytes(
                encoding::bcd_encode(&text, !high_first)?.into(),
            ))
        }
        "gzip_decode" => Ok(Value::Bytes(
            encoding::gzip_decode(&value_arg(&values, &["data"]).to_bytes())?.into(),
        )),
        "zlib_decode" => Ok(Value::Bytes(
            encoding::zlib_decode(&value_arg(&values, &["data"]).to_bytes())?.into(),
        )),
        "deflate_decode" => Ok(Value::Bytes(
            encoding::deflate_decode(&value_arg(&values, &["data"]).to_bytes())?.into(),
        )),
        "gzip_encode" => Ok(Value::Bytes(
            encoding::gzip_encode(&value_arg(&values, &["data"]).to_bytes())?.into(),
        )),
        "unescape_c" => {
            // `\xNN` 是原始字节，不是 Unicode 码点：能按 UTF-8 还原就是文本，
            // 否则（如 GBK 双字节）保持字节，交给 decode_charset 继续处理
            let bytes = encoding::unescape_c(&value_arg(&values, &["text"]).to_text())?;
            Ok(match String::from_utf8(bytes) {
                Ok(text) => Value::Text(text),
                Err(error) => Value::Bytes(Arc::from(error.into_bytes())),
            })
        }
        "jwt_decode" => Ok(Value::Json(encoding::jwt_decode(
            &value_arg(&values, &["token"]).to_text(),
        )?)),

        // ===== 加解密 =====
        "sm4_encrypt"
        | "sm4_decrypt"
        | "aes_encrypt"
        | "aes_decrypt"
        | "des3_encrypt"
        | "des3_decrypt"
        | "chacha20_encrypt"
        | "chacha20_decrypt"
        | "chacha20_poly1305_encrypt"
        | "chacha20_poly1305_decrypt" => crypto(name, &values, ctx),
        "derive_key" => {
            let algo_name = values
                .arg(0, &["algo"])
                .ok_or_else(|| tr("pipeline_error.derive_key_needs_algo", &[]))?
                .to_text();
            let secret = values
                .arg(1, &["secret", "text"])
                .ok_or_else(|| tr("pipeline_error.derive_key_needs_passphrase", &[]))?
                .to_bytes();
            let len = values
                .arg(2, &["len"])
                .map(|v| v.to_number())
                .transpose()?
                .unwrap_or(16.0) as usize;
            Ok(Value::Bytes(
                digest::derive_key(&algo_name, &secret, len)?.into(),
            ))
        }

        // ===== 摘要与校验 =====
        "md5" | "sha1" | "sha256" | "sha512" | "sm3" => {
            let data = value_arg(&values, &["data"]).to_bytes();
            Ok(Value::Text(hex::encode(digest::digest(name, &data)?)))
        }
        "hmac_sha256" | "hmac_sha1" | "hmac_sm3" => {
            let key = values
                .arg(0, &["key"])
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.fn_needs_key",
                        &[("name", (name).to_string())],
                    )
                })?
                .to_bytes();
            let data = values
                .arg(1, &["data"])
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.fn_needs_data",
                        &[("name", (name).to_string())],
                    )
                })?
                .to_bytes();
            Ok(Value::Text(hex::encode(digest::hmac(name, &key, &data)?)))
        }
        "crc32" | "crc16_modbus" | "crc16_ccitt" | "xor_sum" | "sum8" | "lrc" => {
            let data = value_arg(&values, &["data"]).to_bytes();
            Ok(Value::Text(hex::encode(digest::checksum(name, &data)?)))
        }

        // ===== 字符串 =====
        "trim" => Ok(Value::Text(
            value_arg(&values, &["text"]).to_text().trim().to_string(),
        )),
        "ltrim" => Ok(Value::Text(
            value_arg(&values, &["text"])
                .to_text()
                .trim_start()
                .to_string(),
        )),
        "rtrim" => Ok(Value::Text(
            value_arg(&values, &["text"])
                .to_text()
                .trim_end()
                .to_string(),
        )),
        "upper" => Ok(Value::Text(
            value_arg(&values, &["text"]).to_text().to_uppercase(),
        )),
        "lower" => Ok(Value::Text(
            value_arg(&values, &["text"]).to_text().to_lowercase(),
        )),
        "split" => {
            // 支持 split(self, ",") 与 self |> split(",")
            let (text, sep) = if values.positional.len() >= 2 {
                (
                    values.positional[0].to_text(),
                    values.positional[1].to_text(),
                )
            } else {
                let sep = values
                    .arg(0, &["sep"])
                    .map(|v| v.to_text())
                    .ok_or_else(|| tr("pipeline_error.split_needs_separator", &[]))?;
                (ctx.main.to_text(), sep)
            };
            let parts: Vec<Json> = if sep.is_empty() {
                text.chars().map(|c| Json::String(c.to_string())).collect()
            } else {
                text.split(&sep)
                    .map(|s| Json::String(s.to_string()))
                    .collect()
            };
            Ok(Value::Json(Json::Array(parts)))
        }
        "join" => {
            let array = values
                .arg(0, &["array"])
                .ok_or_else(|| tr("pipeline_error.join_needs_array", &[]))?
                .clone();
            let sep = values
                .arg(1, &["sep"])
                .map(|v| v.to_text())
                .unwrap_or_default();
            let items: Vec<String> = match array.to_json() {
                Json::Array(items) => items.iter().map(json_to_text).collect(),
                other => vec![json_to_text(&other)],
            };
            Ok(Value::Text(items.join(&sep)))
        }
        "substr" => {
            let text = value_arg(&values, &["text"]).to_text();
            let start = values
                .arg(1, &["start"])
                .ok_or_else(|| tr("pipeline_error.substr_needs_start", &[]))?
                .to_number()? as i64;
            let len = values
                .arg(2, &["len"])
                .map(|v| v.to_number())
                .transpose()?
                .map(|v| v as i64);
            let chars: Vec<char> = text.chars().collect();
            let start = start.max(0) as usize;
            if start > chars.len() {
                return Ok(Value::Text(String::new()));
            }
            let end = match len {
                Some(len) => (start + len.max(0) as usize).min(chars.len()),
                None => chars.len(),
            };
            Ok(Value::Text(chars[start..end].iter().collect()))
        }
        "replace" => {
            let text = value_arg(&values, &["text"]).to_text();
            let from = values
                .arg(1, &["from"])
                .ok_or_else(|| tr("pipeline_error.replace_needs_old", &[]))?
                .to_text();
            let to = values
                .arg(2, &["to"])
                .ok_or_else(|| tr("pipeline_error.replace_needs_new", &[]))?
                .to_text();
            Ok(Value::Text(text.replace(&from, &to)))
        }
        "contains" | "starts_with" | "ends_with" => {
            let text = value_arg(&values, &["text"]).to_text();
            let part = values
                .arg(1, &["part"])
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.fn_needs_second_arg",
                        &[("name", (name).to_string())],
                    )
                })?
                .to_text();
            let hit = match name {
                "contains" => text.contains(&part),
                "starts_with" => text.starts_with(&part),
                _ => text.ends_with(&part),
            };
            Ok(Value::Num(bool_num(hit)))
        }
        "regex_match" => {
            let text = value_arg(&values, &["text"]).to_text();
            let pattern = values
                .arg(1, &["pattern"])
                .ok_or_else(|| tr("pipeline_error.regex_match_needs_regex", &[]))?
                .to_text();
            let re = compile_regex(&pattern)?;
            Ok(Value::Num(bool_num(re.is_match(&text))))
        }
        "regex_capture" => {
            let text = value_arg(&values, &["text"]).to_text();
            let pattern = values
                .arg(1, &["pattern"])
                .ok_or_else(|| tr("pipeline_error.regex_capture_needs_regex", &[]))?
                .to_text();
            let group = values
                .arg(2, &["group"])
                .map(|v| v.to_number())
                .transpose()?
                .unwrap_or(1.0) as usize;
            let re = compile_regex(&pattern)?;
            let caps = re.captures(&text).ok_or_else(|| {
                tr(
                    "pipeline_error.regex_no_match",
                    &[("pattern", (pattern).to_string())],
                )
            })?;
            caps.get(group)
                .map(|m| Value::Text(m.as_str().to_string()))
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.regex_no_group",
                        &[("group", (group).to_string())],
                    )
                })
        }
        "regex_replace" => {
            let text = value_arg(&values, &["text"]).to_text();
            let pattern = values
                .arg(1, &["pattern"])
                .ok_or_else(|| tr("pipeline_error.regex_replace_needs_regex", &[]))?
                .to_text();
            let replacement = values
                .arg(2, &["replacement"])
                .ok_or_else(|| tr("pipeline_error.regex_replace_needs_text", &[]))?
                .to_text();
            let re = compile_regex(&pattern)?;
            Ok(Value::Text(
                re.replace_all(&text, replacement.as_str()).into_owned(),
            ))
        }
        "format" => {
            let template = values
                .arg(0, &["template"])
                .ok_or_else(|| tr("pipeline_error.format_needs_template", &[]))?
                .to_text();
            let mut out = String::new();
            let mut rest = template.as_str();
            let mut next = 1usize;
            while let Some(pos) = rest.find("{}") {
                out.push_str(&rest[..pos]);
                if let Some(value) = values.positional.get(next) {
                    out.push_str(&value.to_text());
                    next += 1;
                } else {
                    out.push_str("{}");
                }
                rest = &rest[pos + 2..];
            }
            out.push_str(rest);
            Ok(Value::Text(out))
        }
        "pad" => {
            let text = value_arg(&values, &["text"]).to_text();
            let width = values
                .arg(1, &["width"])
                .ok_or_else(|| tr("pipeline_error.pad_needs_width", &[]))?
                .to_number()? as usize;
            let ch = values
                .arg(2, &["char"])
                .map(|v| v.to_text().chars().next().unwrap_or(' '))
                .unwrap_or(' ');
            let count = text.chars().count();
            if count >= width {
                return Ok(Value::Text(text));
            }
            Ok(Value::Text(format!(
                "{}{}",
                text,
                ch.to_string().repeat(width - count)
            )))
        }

        // ===== 数值 =====
        "int" => {
            let value = value_arg(&values, &["value"]);
            let radix = values
                .arg(1, &["radix"])
                .map(|v| v.to_number())
                .transpose()?
                .map(|v| v as u32);
            let text = value.to_text();
            let text = text.trim();
            let parsed = match radix {
                Some(radix) => i64::from_str_radix(
                    text.trim_start_matches("0x").trim_start_matches("0X"),
                    radix,
                )
                .or_else(|_| text.parse::<i64>())
                .map_err(|_| {
                    tr(
                        "pipeline_error.radix_parse_failed",
                        &[("radix", (radix).to_string()), ("text", (text).to_string())],
                    )
                })?,
                None => i64::from_str_radix(text.trim_start_matches("0x"), 16)
                    .ok()
                    .filter(|_| text.starts_with("0x"))
                    .unwrap_or_else(|| value.to_number().unwrap_or(0.0) as i64),
            };
            Ok(Value::Num(parsed as f64))
        }
        "float" => Ok(Value::Num(value_arg(&values, &["value"]).to_number()?)),
        "to_hex" => Ok(Value::Text(format!(
            "{:X}",
            values
                .arg(0, &["value"])
                .ok_or_else(|| tr("pipeline_error.to_hex_needs_arg", &[]))?
                .to_number()? as i64
        ))),
        "round" | "floor" | "ceil" | "abs" => {
            let n = values
                .arg(0, &["value"])
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.fn_needs_number",
                        &[("name", (name).to_string())],
                    )
                })?
                .to_number()?;
            Ok(Value::Num(match name {
                "round" => n.round(),
                "floor" => n.floor(),
                "ceil" => n.ceil(),
                _ => n.abs(),
            }))
        }
        "min" | "max" => {
            let a = values
                .arg(0, &["a"])
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.fn_needs_two_numbers",
                        &[("name", (name).to_string())],
                    )
                })?
                .to_number()?;
            let b = values
                .arg(1, &["b"])
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.fn_needs_two_numbers",
                        &[("name", (name).to_string())],
                    )
                })?
                .to_number()?;
            Ok(Value::Num(if name == "min" { a.min(b) } else { a.max(b) }))
        }
        "clamp" => {
            let n = values
                .arg(0, &["value"])
                .ok_or_else(|| tr("pipeline_error.clamp_needs_three_nums", &[]))?
                .to_number()?;
            let lo = values
                .arg(1, &["min"])
                .ok_or_else(|| tr("pipeline_error.clamp_needs_min", &[]))?
                .to_number()?;
            let hi = values
                .arg(2, &["max"])
                .ok_or_else(|| tr("pipeline_error.clamp_needs_max", &[]))?
                .to_number()?;
            Ok(Value::Num(n.clamp(lo, hi)))
        }
        "scale" => {
            let x = values
                .arg(0, &["x"])
                .ok_or_else(|| tr("pipeline_error.scale_needs_x", &[]))?
                .to_number()?;
            let k = values
                .arg(1, &["k"])
                .ok_or_else(|| tr("pipeline_error.scale_needs_k", &[]))?
                .to_number()?;
            let b = values
                .arg(2, &["b"])
                .ok_or_else(|| tr("pipeline_error.scale_needs_b", &[]))?
                .to_number()?;
            Ok(Value::Num(x * k + b))
        }

        // ===== 二进制 =====
        "len" => {
            let value = value_arg(&values, &["value"]);
            let len = match &value {
                Value::Bytes(data) => data.len(),
                Value::Secret(text) => text.chars().count(),
                Value::Text(text) => text.chars().count(),
                Value::Json(Json::Array(items)) => items.len(),
                Value::Json(Json::Object(map)) => map.len(),
                Value::Json(Json::String(text)) => text.chars().count(),
                other => other.to_text().chars().count(),
            };
            Ok(Value::Num(len as f64))
        }
        "at" => {
            let (data, index) = binary_index_args(&values, ctx)?;
            data.get(index)
                .map(|b| Value::Num(*b as f64))
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.index_oob",
                        &[
                            ("index", (index).to_string()),
                            ("len", (data.len()).to_string()),
                        ],
                    )
                })
        }
        "slice" => {
            // slice(data, start, end) / slice(start, end)（数据取主值）
            let (data, start, end) = if values.positional.len() >= 3 {
                (
                    values.positional[0].to_bytes(),
                    values.positional[1].to_number()? as usize,
                    values.positional[2].to_number()? as usize,
                )
            } else {
                (
                    ctx.main.to_bytes(),
                    values
                        .arg(0, &["start"])
                        .ok_or_else(|| tr("pipeline_error.slice_needs_start", &[]))?
                        .to_number()? as usize,
                    values
                        .arg(1, &["end"])
                        .ok_or_else(|| tr("pipeline_error.slice_needs_end", &[]))?
                        .to_number()? as usize,
                )
            };
            if start > data.len() || end > data.len() || start > end {
                return Err(tr(
                    "pipeline_error.slice_range_invalid",
                    &[
                        ("start", (start).to_string()),
                        ("end", (end).to_string()),
                        ("len", (data.len()).to_string()),
                    ],
                ));
            }
            Ok(Value::Bytes(data[start..end].to_vec().into()))
        }
        "u8" | "i8" | "u16be" | "u16le" | "i16be" | "i16le" | "u32be" | "u32le" | "i32be"
        | "i32le" | "u64be" | "u64le" | "i64be" | "i64le" | "f32be" | "f32le" | "f64be"
        | "f64le" => {
            let (data, offset) = binary_read_args(&values, ctx)?;
            read_scalar(name, &data, offset)
        }
        "bit" => {
            let (data, index) = binary_index_args(&values, ctx)?;
            read_bit(&data, index)
        }
        "bits" => {
            let value = values
                .arg(0, &["value"])
                .ok_or_else(|| tr("pipeline_error.bits_needs_value", &[]))?
                .to_number()?;
            let start = values
                .arg(1, &["start"])
                .ok_or_else(|| tr("pipeline_error.bits_needs_start", &[]))?
                .to_number()? as u32;
            let width = values
                .arg(2, &["width"])
                .ok_or_else(|| tr("pipeline_error.bits_needs_width", &[]))?
                .to_number()? as u32;
            if width == 0 || width > 64 || start + width > 64 {
                return Err(tr(
                    "pipeline_error.bitfield_invalid",
                    &[
                        ("start", (start).to_string()),
                        ("width", (width).to_string()),
                    ],
                ));
            }
            let mask = if width >= 64 {
                u64::MAX
            } else {
                (1u64 << width) - 1
            };
            Ok(Value::Num((((value as u64) >> start) & mask) as f64))
        }

        // ===== JSON =====
        // 首参是路径：管道写法 `json |> get("/a")` 时左值是被查询对象
        "get" => {
            let path_index = usize::from(piped);
            let path = values
                .arg(path_index, &["path"])
                .ok_or_else(|| tr("pipeline_error.get_needs_path", &[]))?
                .to_text();
            let base = if piped {
                values.positional[0].clone()
            } else {
                values.arg(1, &["value"]).cloned().unwrap_or_else(main)
            };
            let json = base.to_json();
            json.pointer(&path)
                .map(|v| Value::Json(v.clone()))
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.json_path_missing",
                        &[("path", (path).to_string())],
                    )
                })
        }
        "set" => {
            let path_index = usize::from(piped);
            let path = values
                .arg(path_index, &["path"])
                .ok_or_else(|| tr("pipeline_error.set_needs_path", &[]))?
                .to_text();
            let new_value = values
                .arg(path_index + 1, &["value"])
                .ok_or_else(|| tr("pipeline_error.set_needs_value", &[]))?
                .to_json();
            let base = if piped {
                values.positional[0].clone()
            } else {
                ctx.main.clone()
            };
            let mut json = base.to_json();
            if !set_pointer(&mut json, &path, new_value) {
                return Err(tr(
                    "pipeline_error.set_path_missing_parent",
                    &[("path", (path).to_string())],
                ));
            }
            ctx.main = Value::Json(json.clone());
            Ok(Value::Json(json))
        }
        "del" => {
            let path_index = usize::from(piped);
            let path = values
                .arg(path_index, &["path"])
                .ok_or_else(|| tr("pipeline_error.del_needs_path", &[]))?
                .to_text();
            let base = if piped {
                values.positional[0].clone()
            } else {
                ctx.main.clone()
            };
            let mut json = base.to_json();
            if json.pointer(&path).is_none() {
                return Err(tr(
                    "pipeline_error.del_path_missing",
                    &[("path", (path).to_string())],
                ));
            }
            delete_pointer(&mut json, &path);
            ctx.main = Value::Json(json.clone());
            Ok(Value::Json(json))
        }
        "has" => {
            let path_index = usize::from(piped);
            let path = values
                .arg(path_index, &["path"])
                .ok_or_else(|| tr("pipeline_error.has_needs_path", &[]))?
                .to_text();
            let base = if piped {
                values.positional[0].clone()
            } else {
                ctx.main.clone()
            };
            from_json(base.to_json().pointer(&path).is_some())
        }
        "keys" => {
            let base = value_arg(&values, &["value"]);
            match base.to_json() {
                Json::Object(map) => Ok(Value::Json(Json::Array(
                    map.keys().map(|k| Json::String(k.clone())).collect(),
                ))),
                Json::Array(items) => Ok(Value::Json(Json::Array(
                    (0..items.len()).map(|i| Json::from(i)).collect(),
                ))),
                other => Err(tr(
                    "pipeline_error.type_no_keys",
                    &[("type", (super::value::json_type_name(&other)).to_string())],
                )),
            }
        }
        "merge" => {
            let a = values
                .arg(0, &["a"])
                .ok_or_else(|| tr("pipeline_error.merge_needs_two_objects", &[]))?
                .to_json();
            let b = values
                .arg(1, &["b"])
                .ok_or_else(|| tr("pipeline_error.merge_needs_two_objects", &[]))?
                .to_json();
            match (a, b) {
                (Json::Object(mut left), Json::Object(right)) => {
                    for (k, v) in right {
                        left.insert(k, v);
                    }
                    Ok(Value::Json(Json::Object(left)))
                }
                _ => Err(tr("pipeline_error.merge_only_objects", &[])),
            }
        }

        // ===== 时间 =====
        "now" => Ok(Value::Num(Utc::now().timestamp_millis() as f64 / 1000.0)),
        "parse_time" => {
            let text = values
                .arg(0, &["text"])
                .ok_or_else(|| tr("pipeline_error.parse_time_needs_text", &[]))?
                .to_text();
            let fmt = values
                .arg(1, &["format"])
                .ok_or_else(|| tr("pipeline_error.parse_time_needs_format", &[]))?
                .to_text();
            let at = parse_time_with_format(&text, &fmt)?;
            Ok(Value::Num(at.timestamp_millis() as f64 / 1000.0))
        }
        "time_format" => {
            let at = as_datetime(
                values
                    .arg(0, &["time"])
                    .ok_or_else(|| tr("pipeline_error.time_format_needs_value", &[]))?,
            )?;
            let fmt = values
                .arg(1, &["format"])
                .ok_or_else(|| tr("pipeline_error.time_format_needs_format", &[]))?
                .to_text();
            validate_strftime(&fmt)?;
            Ok(Value::Text(
                at.with_timezone(&Local).format(&fmt).to_string(),
            ))
        }
        "minutes_between" | "seconds_between" => {
            let a = as_datetime(values.arg(0, &["a"]).ok_or_else(|| {
                tr(
                    "pipeline_error.fn_needs_two_times",
                    &[("name", (name).to_string())],
                )
            })?)?;
            let b = as_datetime(values.arg(1, &["b"]).ok_or_else(|| {
                tr(
                    "pipeline_error.fn_needs_two_times",
                    &[("name", (name).to_string())],
                )
            })?)?;
            let seconds = (a - b).num_milliseconds() as f64 / 1000.0;
            Ok(Value::Num(if name == "minutes_between" {
                seconds / 60.0
            } else {
                seconds
            }))
        }
        "epoch_ms" => {
            let at = as_datetime(
                values
                    .arg(0, &["time"])
                    .ok_or_else(|| tr("pipeline_error.epoch_ms_needs_value", &[]))?,
            )?;
            Ok(Value::Num(at.timestamp_millis() as f64))
        }
        "fmt_delta" => {
            let a = as_datetime(
                values
                    .arg(0, &["a"])
                    .ok_or_else(|| tr("pipeline_error.fmt_delta_needs_two", &[]))?,
            )?;
            let b = as_datetime(
                values
                    .arg(1, &["b"])
                    .ok_or_else(|| tr("pipeline_error.fmt_delta_needs_two", &[]))?,
            )?;
            Ok(Value::Text(format_delta((a - b).num_seconds())))
        }
        "today_at" => {
            let h = values
                .arg(0, &["hour"])
                .ok_or_else(|| tr("pipeline_error.today_at_needs_hour", &[]))?
                .to_number()?;
            let m = values
                .arg(1, &["minute"])
                .ok_or_else(|| tr("pipeline_error.today_at_needs_minute", &[]))?
                .to_number()?;
            // 不做静默截断：24:00 / 61 分是写错了，应该让用户看到错误，而不是悄悄改成 23:59
            if !(0.0..=23.0).contains(&h) || !(0.0..=59.0).contains(&m) {
                return Err(tr(
                    "pipeline_error.today_at_invalid",
                    &[("hour", (h).to_string()), ("minute", (m).to_string())],
                ));
            }
            let naive = Local::now()
                .date_naive()
                .and_hms_opt(h as u32, m as u32, 0)
                .ok_or_else(|| tr("pipeline_error.today_at_invalid_time", &[]))?;
            let local = local_to_utc(naive)?;
            Ok(Value::Num(local.timestamp_millis() as f64 / 1000.0))
        }
        "if" | "coalesce" => unreachable!("已在前面惰性处理"),

        other => Err(tr(
            "pipeline_error.fn_not_implemented",
            &[("name", (other).to_string())],
        )),
    }
}

fn eval_args(args: &[Arg], ctx: &mut Ctx<'_>, depth: usize) -> Result<EvaluatedArgs, String> {
    let mut positional = Vec::new();
    let mut named = HashMap::new();
    for arg in args {
        let value = eval_expr(&arg.value, ctx, depth + 1)?;
        match &arg.name {
            Some(name) => {
                named.insert(name.clone(), value);
            }
            None => positional.push(value),
        }
    }
    Ok(EvaluatedArgs { positional, named })
}

/// 二进制取值参数：`u16be(off)`（数据取主值）或 `u16be(data, off)`
fn binary_read_args(values: &EvaluatedArgs, ctx: &Ctx<'_>) -> Result<(Vec<u8>, usize), String> {
    if let Some(offset) = values.arg(1, &["offset"]) {
        let data = values
            .arg(0, &["data"])
            .map(|v| v.to_bytes())
            .unwrap_or_else(|| ctx.main.to_bytes());
        return Ok((data, offset.to_number()? as usize));
    }
    let offset = values
        .arg(0, &["offset"])
        .ok_or_else(|| tr("pipeline_error.needs_offset_arg", &[]))?
        .to_number()? as usize;
    Ok((ctx.main.to_bytes(), offset))
}

/// 下标类取值参数：`at(i)` / `bit(i)` 或 `at(data, i)` / `bit(data, i)`
fn binary_index_args(values: &EvaluatedArgs, ctx: &Ctx<'_>) -> Result<(Vec<u8>, usize), String> {
    if let Some(index) = values.arg(1, &["index"]) {
        let data = values
            .arg(0, &["data"])
            .map(|v| v.to_bytes())
            .unwrap_or_else(|| ctx.main.to_bytes());
        return Ok((data, index.to_number()? as usize));
    }
    let index = values
        .arg(0, &["index"])
        .ok_or_else(|| tr("pipeline_error.needs_index_arg", &[]))?
        .to_number()? as usize;
    Ok((ctx.main.to_bytes(), index))
}

fn from_json(value: bool) -> Result<Value, String> {
    Ok(Value::Num(bool_num(value)))
}

fn json_to_text(value: &Json) -> String {
    match value {
        Json::String(text) => text.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn compile_regex(pattern: &str) -> Result<regex::Regex, String> {
    regex::Regex::new(pattern).map_err(|e| {
        tr(
            "pipeline_error.regex_invalid",
            &[("error", (e).to_string())],
        )
    })
}

/// 字符集函数参数：`decode_charset(data, "gbk")` 或 `decode_charset("gbk")`（data = 主值）
fn charset_args(values: &EvaluatedArgs, ctx: &Ctx<'_>) -> Result<(Vec<u8>, String), String> {
    if values.positional.len() >= 2 {
        return Ok((
            values.positional[0].to_bytes(),
            values.positional[1].to_text(),
        ));
    }
    let only = values
        .arg(0, &["charset", "label"])
        .ok_or_else(|| tr("pipeline_error.needs_charset_name", &[]))?;
    let label = only.to_text();
    let data = if values.arg(1, &["data"]).is_some() {
        values.arg(1, &["data"]).unwrap().to_bytes()
    } else {
        ctx.main.to_bytes()
    };
    Ok((data, label))
}

fn crypto(name: &str, values: &EvaluatedArgs, ctx: &Ctx<'_>) -> Result<Value, String> {
    let (algo, encrypt) = match name {
        "sm4_encrypt" => (Algo::Sm4, true),
        "sm4_decrypt" => (Algo::Sm4, false),
        "aes_encrypt" => (Algo::Aes, true),
        "aes_decrypt" => (Algo::Aes, false),
        "des3_encrypt" => (Algo::Des3, true),
        "des3_decrypt" => (Algo::Des3, false),
        "chacha20_encrypt" => (Algo::ChaCha20, true),
        "chacha20_decrypt" => (Algo::ChaCha20, false),
        "chacha20_poly1305_encrypt" => (Algo::ChaCha20Poly1305, true),
        "chacha20_poly1305_decrypt" => (Algo::ChaCha20Poly1305, false),
        _ => {
            return Err(tr(
                "pipeline_error.unknown_crypto_fn",
                &[("name", (name).to_string())],
            ));
        }
    };

    // 数据：位置参数优先，其次命名参数 data，最后主值
    let data = values
        .arg(0, &["data"])
        .map(|v| v.to_bytes())
        .unwrap_or_else(|| ctx.main.to_bytes());

    // 密钥：字节或文本（文本按 UTF-8 字节）；十六进制请显式 hex_decode(...)
    let key = if let Some(key) = values.named_only(&["key"]) {
        key.to_bytes()
    } else if let Some(key) = values.arg(1, &["key"]) {
        key.to_bytes()
    } else {
        return Err(tr(
            "pipeline_error.crypto_needs_key_hint",
            &[("name", (name).to_string())],
        ));
    };

    let mode = if algo::capabilities(algo).modes.is_empty() {
        None
    } else {
        let text = values
            .named_only(&["mode"])
            .map(|v| v.to_text())
            .unwrap_or_else(|| algo::mode_name(algo::default_mode()).to_string());
        Some(algo::parse_mode(&text).ok_or_else(|| {
            tr(
                "pipeline_error.unknown_mode",
                &[("mode", (text).to_string())],
            )
        })?)
    };
    let mode_value = mode.unwrap_or(Mode::Ecb);

    let pad = if algo::capabilities(algo).modes.is_empty() {
        None
    } else {
        let text = values
            .named_only(&["padding", "pad"])
            .map(|v| v.to_text())
            .unwrap_or_else(|| match mode_value {
                Mode::Ecb | Mode::Cbc => "pkcs7".to_string(),
                _ => "none".to_string(),
            });
        Some(algo::parse_pad(&text).ok_or_else(|| {
            tr(
                "pipeline_error.unknown_padding",
                &[("padding", (text).to_string())],
            )
        })?)
    };

    algo::validate(algo, mode, pad)?;

    let iv = if let Some(iv_hex) = values.named_only(&["iv_hex", "nonce_hex"]) {
        encoding::hex_decode(&iv_hex.to_text())?
    } else if let Some(iv) = values.named_only(&["iv", "nonce"]) {
        iv.to_bytes()
    } else {
        Vec::new()
    };
    let aad = if let Some(aad_hex) = values.named_only(&["aad_hex"]) {
        encoding::hex_decode(&aad_hex.to_text())?
    } else if let Some(aad) = values.named_only(&["aad"]) {
        aad.to_bytes()
    } else {
        Vec::new()
    };
    let tag = if let Some(tag) = values.named_only(&["tag"]) {
        // 标签一律按十六进制解释（tag_len 决定校验的字节数）
        Some(encoding::hex_decode(tag.to_text().trim())?)
    } else {
        None
    };
    let tag_len = values
        .named_only(&["tag_len"])
        .map(|v| v.to_number())
        .transpose()?
        .unwrap_or(16.0) as usize;

    let request = sym::SymRequest {
        algo,
        encrypt,
        mode: mode_value,
        pad: pad.unwrap_or(Pad::None),
        key: &key,
        iv: &iv,
        aad: &aad,
        tag: tag.as_deref(),
        tag_len,
    };
    let out = sym::crypt(&request, &data)?;
    Ok(Value::Bytes(out.into()))
}

fn read_rx_scalar(accessor: &str, args: &[Value], ctx: &Ctx<'_>) -> Result<Value, String> {
    match accessor {
        "len" => Ok(Value::Num(ctx.rx.len() as f64)),
        "bit" => {
            let index = args
                .first()
                .ok_or_else(|| tr("pipeline_error.rx_bit_needs_bit_index", &[]))?
                .to_number()? as usize;
            read_bit(ctx.rx, index)
        }
        "bits" => {
            let start = args
                .first()
                .ok_or_else(|| tr("pipeline_error.rx_bits_needs_start", &[]))?
                .to_number()? as u32;
            let width = args
                .get(1)
                .ok_or_else(|| tr("pipeline_error.rx_bits_needs_width", &[]))?
                .to_number()? as u32;
            if width == 0 || width > 64 || start as usize + width as usize > ctx.rx.len() * 8 {
                return Err(tr(
                    "pipeline_error.rx_bits_bitfield_invalid",
                    &[
                        ("start", (start).to_string()),
                        ("width", (width).to_string()),
                    ],
                ));
            }
            let mut value: u128 = 0;
            for i in 0..width as usize {
                let bit_index = start as usize + i;
                let byte = ctx.rx[bit_index / 8];
                let bit = (byte >> (bit_index % 8)) & 1;
                value |= (bit as u128) << i;
            }
            Ok(Value::Num(value as f64))
        }
        _ => {
            let offset = args
                .first()
                .ok_or_else(|| {
                    tr(
                        "pipeline_error.rx_needs_offset",
                        &[("accessor", (accessor).to_string())],
                    )
                })?
                .to_number()? as usize;
            read_scalar(accessor, ctx.rx, offset)
        }
    }
}

fn read_bit(data: &[u8], index: usize) -> Result<Value, String> {
    if index / 8 >= data.len() {
        return Err(tr(
            "pipeline_error.bit_index_oob",
            &[
                ("index", (index).to_string()),
                ("len", (data.len()).to_string()),
            ],
        ));
    }
    Ok(Value::Num(((data[index / 8] >> (index % 8)) & 1) as f64))
}

fn read_scalar(name: &str, data: &[u8], offset: usize) -> Result<Value, String> {
    let need = match name {
        "u8" | "i8" => 1,
        "u16be" | "u16le" | "i16be" | "i16le" => 2,
        "u32be" | "u32le" | "i32be" | "i32le" | "f32be" | "f32le" => 4,
        "u64be" | "u64le" | "i64be" | "i64le" | "f64be" | "f64le" => 8,
        other => {
            return Err(tr(
                "pipeline_error.unknown_getter_fn",
                &[("name", (other).to_string())],
            ));
        }
    };
    if offset + need > data.len() {
        return Err(tr(
            "pipeline_error.read_out_of_bounds",
            &[
                ("accessor", (name).to_string()),
                ("offset", (offset).to_string()),
                ("need", (need).to_string()),
                ("len", (data.len()).to_string()),
            ],
        ));
    }
    let slice = &data[offset..offset + need];
    let big_endian = name.ends_with("be") || name.len() == 2;
    let value = match name {
        "u8" => Json::from(slice[0]),
        "i8" => Json::from(slice[0] as i8),
        "u16be" => Json::from(u16::from_be_bytes([slice[0], slice[1]])),
        "u16le" => Json::from(u16::from_le_bytes([slice[0], slice[1]])),
        "i16be" => Json::from(i16::from_be_bytes([slice[0], slice[1]])),
        "i16le" => Json::from(i16::from_le_bytes([slice[0], slice[1]])),
        "u32be" | "u32le" => {
            let bytes: [u8; 4] = slice.try_into().unwrap();
            Json::from(if big_endian {
                u32::from_be_bytes(bytes)
            } else {
                u32::from_le_bytes(bytes)
            })
        }
        "i32be" | "i32le" => {
            let bytes: [u8; 4] = slice.try_into().unwrap();
            Json::from(if big_endian {
                i32::from_be_bytes(bytes)
            } else {
                i32::from_le_bytes(bytes)
            })
        }
        "u64be" | "u64le" => {
            let bytes: [u8; 8] = slice.try_into().unwrap();
            Json::from(if big_endian {
                u64::from_be_bytes(bytes)
            } else {
                u64::from_le_bytes(bytes)
            })
        }
        "i64be" | "i64le" => {
            let bytes: [u8; 8] = slice.try_into().unwrap();
            Json::from(if big_endian {
                i64::from_be_bytes(bytes)
            } else {
                i64::from_le_bytes(bytes)
            })
        }
        "f32be" | "f32le" => {
            let bytes: [u8; 4] = slice.try_into().unwrap();
            Json::from(f32::from_bits(if big_endian {
                u32::from_be_bytes(bytes)
            } else {
                u32::from_le_bytes(bytes)
            }) as f64)
        }
        "f64be" | "f64le" => {
            let bytes: [u8; 8] = slice.try_into().unwrap();
            Json::from(f64::from_bits(if big_endian {
                u64::from_be_bytes(bytes)
            } else {
                u64::from_le_bytes(bytes)
            }))
        }
        _ => {
            return Err(tr(
                "pipeline_error.unknown_getter_fn",
                &[("name", (name).to_string())],
            ));
        }
    };
    Ok(Value::Num(value.as_f64().ok_or_else(|| {
        tr("pipeline_error.number_conversion_failed", &[])
    })?))
}

// ============================================================================
// JSON Pointer 写入 / 删除（serde_json 的 pointer_mut 不支持创建中间节点）
// ============================================================================

fn pointer_parts(path: &str) -> Result<Vec<String>, String> {
    if path.is_empty() {
        return Ok(Vec::new());
    }
    if !path.starts_with('/') {
        return Err(tr(
            "pipeline_error.json_path_must_start_slash",
            &[("path", (path).to_string())],
        ));
    }
    Ok(path[1..]
        .split('/')
        .map(|part| part.replace("~1", "/").replace("~0", "~"))
        .collect())
}

fn escape_part(part: &str) -> String {
    part.replace('~', "~0").replace('/', "~1")
}

fn set_pointer(root: &mut Json, path: &str, value: Json) -> bool {
    let parts = match pointer_parts(path) {
        Ok(parts) => parts,
        Err(_) => return false,
    };
    if parts.is_empty() {
        *root = value;
        return true;
    }
    let mut current = root;
    for part in &parts[..parts.len() - 1] {
        match current {
            Json::Object(map) => {
                let Some(next) = map.get_mut(part) else {
                    return false;
                };
                current = next;
            }
            Json::Array(items) => {
                let Ok(index) = part.parse::<usize>() else {
                    return false;
                };
                let Some(next) = items.get_mut(index) else {
                    return false;
                };
                current = next;
            }
            _ => return false,
        }
    }
    let last = &parts[parts.len() - 1];
    match current {
        Json::Object(map) => {
            map.insert(last.clone(), value);
            true
        }
        Json::Array(items) => {
            if last == "-" {
                items.push(value);
                return true;
            }
            let Ok(index) = last.parse::<usize>() else {
                return false;
            };
            if index >= items.len() {
                return false;
            }
            items[index] = value;
            true
        }
        _ => false,
    }
}

fn delete_pointer(root: &mut Json, path: &str) {
    let Ok(parts) = pointer_parts(path) else {
        return;
    };
    if parts.is_empty() {
        *root = Json::Null;
        return;
    }
    let parent_path = format!(
        "/{}",
        parts[..parts.len() - 1]
            .iter()
            .map(|p| escape_part(p))
            .collect::<Vec<_>>()
            .join("/")
    );
    let parent = if parts.len() == 1 {
        Some(root)
    } else {
        root.pointer_mut(&parent_path)
    };
    let Some(parent) = parent else {
        return;
    };
    let last = &parts[parts.len() - 1];
    match parent {
        Json::Object(map) => {
            map.remove(last);
        }
        Json::Array(items) => {
            if let Ok(index) = last.parse::<usize>()
                && index < items.len()
            {
                items.remove(index);
            }
        }
        _ => {}
    }
}

// ============================================================================
// 时间辅助
// ============================================================================

/// 秒/毫秒判据：秒级时间戳要到公元 5138 年才会达到 1e11，因此不小于它的
/// 数值一定是毫秒（`epoch_ms` 的输出就是毫秒，直接回调时间函数时不能差 1000 倍）。
const EPOCH_MILLIS_THRESHOLD: f64 = 100_000_000_000.0;

fn as_datetime(value: &Value) -> Result<DateTime<Utc>, String> {
    match value {
        Value::Num(number) => {
            if !number.is_finite() {
                return Err(tr(
                    "pipeline_error.time_not_finite",
                    &[("value", (number).to_string())],
                ));
            }
            // 数值默认按 epoch 秒解释（`rx.received_at`、`now`、`parse_time` 都是这个口径）
            let millis = if number.abs() >= EPOCH_MILLIS_THRESHOLD {
                number.round() as i64
            } else {
                (number * 1000.0).round() as i64
            };
            epoch_millis_to_utc(millis)
        }
        other => {
            let text = other.to_text();
            parse_time_auto(text.trim())
        }
    }
}

/// 本地时间 → UTC。
///
/// 夏令时重复时刻取较早的一次；跳变缺口直接报错，**不能**静默当成 UTC
/// （那会造成整整一个时区偏移的错误时间）。
fn local_to_utc(naive: chrono::NaiveDateTime) -> Result<DateTime<Utc>, String> {
    match Local.from_local_datetime(&naive) {
        chrono::LocalResult::Single(dt) => Ok(dt.with_timezone(&Utc)),
        chrono::LocalResult::Ambiguous(earliest, _) => Ok(earliest.with_timezone(&Utc)),
        chrono::LocalResult::None => Err(tr(
            "pipeline_error.local_time_dst_gap",
            &[("timestamp", (naive).to_string())],
        )),
    }
}

fn epoch_millis_to_utc(millis: i64) -> Result<DateTime<Utc>, String> {
    Utc.timestamp_millis_opt(millis).single().ok_or_else(|| {
        tr(
            "pipeline_error.timestamp_out_of_range",
            &[("millis", (millis).to_string())],
        )
    })
}

fn parse_time_auto(text: &str) -> Result<DateTime<Utc>, String> {
    if let Ok(at) = DateTime::parse_from_rfc3339(text) {
        return Ok(at.with_timezone(&Utc));
    }
    for fmt in [
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y/%m/%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%d",
    ] {
        if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(text, fmt) {
            return local_to_utc(naive);
        }
        if let Ok(date) = chrono::NaiveDate::parse_from_str(text, fmt) {
            let naive = date.and_hms_opt(0, 0, 0).ok_or_else(|| {
                tr(
                    "pipeline_error.invalid_date",
                    &[("text", (text).to_string())],
                )
            })?;
            return local_to_utc(naive);
        }
    }
    if let Ok(epoch) = text.parse::<i64>() {
        // 13 位（以及更长的）按毫秒，10 位按秒；用数量级判断，避免负数长度误判
        let millis = if epoch.unsigned_abs() as f64 >= EPOCH_MILLIS_THRESHOLD {
            epoch
        } else {
            epoch * 1000
        };
        return epoch_millis_to_utc(millis);
    }
    Err(tr(
        "pipeline_error.unrecognized_time_text",
        &[("text", (text).to_string())],
    ))
}

fn parse_time_with_format(text: &str, fmt: &str) -> Result<DateTime<Utc>, String> {
    validate_strftime(fmt)?;
    match chrono::NaiveDateTime::parse_from_str(text, fmt) {
        Ok(naive) => local_to_utc(naive),
        Err(_) => match chrono::NaiveDate::parse_from_str(text, fmt) {
            Ok(date) => local_to_utc(date.and_hms_opt(0, 0, 0).ok_or_else(|| {
                tr(
                    "pipeline_error.invalid_date",
                    &[("text", (text).to_string())],
                )
            })?),
            Err(e) => Err(tr(
                "pipeline_error.parse_time_by_format_failed",
                &[("format", (fmt).to_string()), ("error", (e).to_string())],
            )),
        },
    }
}

fn validate_strftime(fmt: &str) -> Result<(), String> {
    let has_error = chrono::format::StrftimeItems::new(fmt)
        .any(|item| matches!(item, chrono::format::Item::Error));
    if has_error {
        return Err(tr(
            "pipeline_error.time_format_invalid",
            &[("format", (fmt).to_string())],
        ));
    }
    Ok(())
}

fn format_delta(seconds: i64) -> String {
    let mut rest = seconds.abs();
    let days = rest / 86_400;
    rest %= 86_400;
    let hours = rest / 3_600;
    rest %= 3_600;
    let minutes = rest / 60;
    let secs = rest % 60;
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{}d", days));
    }
    if hours > 0 {
        parts.push(format!("{}h", hours));
    }
    if minutes > 0 {
        parts.push(format!("{}m", minutes));
    }
    if secs > 0 || parts.is_empty() {
        parts.push(format!("{}s", secs));
    }
    let sign = if seconds < 0 { "-" } else { "" };
    format!("{}{}", sign, parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn keys(pairs: &[(&str, &str)]) -> HashMap<String, Arc<str>> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), Arc::from(*v)))
            .collect()
    }

    fn input<'a>(rx: &'a [u8], keys: &'a HashMap<String, Arc<str>>) -> EvalInput<'a> {
        EvalInput {
            rx,
            at: Utc::now(),
            main: None,
            keys,
        }
    }

    fn run_src(lines: &[&str], rx: &[u8]) -> Result<Value, StepFailure> {
        let steps: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
        let program = super::super::parse::parse_program(&steps).map_err(|e| StepFailure {
            step: e.step,
            message: e.message,
        })?;
        super::super::parse::validate(&program).map_err(|e| StepFailure {
            step: e.step,
            message: e.message,
        })?;
        let keys = HashMap::new();
        run(&program, &input(rx, &keys)).map(|out| out.value)
    }

    #[test]
    fn test_json_get_set_and_let() {
        let value = run_src(
            &[
                "json_parse",
                "let gap = minutes_between(parse_time(get(\"/time\"), \"%Y-%m-%d %H:%M:%S\"), rx.received_at)",
                "set(\"/gap\", gap)",
            ],
            br#"{"time":"2020-01-01 00:00:00"}"#,
        )
        .unwrap();
        // 2020 年的时间与"现在"的差一定是很大的数，能取到就说明链路通了
        let gap = value.to_json()["gap"].as_f64().unwrap();
        assert!(gap.abs() > 1000.0, "时间差计算异常: {}", gap);
    }

    #[test]
    fn test_json_pointer_escape() {
        let value = run_src(
            &["json_parse", "get(\"/a~1b/~0c\")"],
            br#"{"a/b":{"~c":"hit"}}"#,
        )
        .unwrap();
        assert_eq!(value.to_text(), "hit");
    }

    #[test]
    fn test_binary_accessors() {
        let bytes = [0x01u8, 0x03, 0x00, 0x02, 0xFF];
        assert_eq!(
            run_src(&["u16be(2)"], &bytes).unwrap().to_number().unwrap(),
            2.0
        );
        assert_eq!(
            run_src(&["rx.u16be(2)"], &bytes)
                .unwrap()
                .to_number()
                .unwrap(),
            2.0
        );
        assert_eq!(
            run_src(&["rx.len"], &bytes).unwrap().to_number().unwrap(),
            5.0
        );
        assert!(run_src(&["u32be(3)"], &bytes).is_err());
    }

    #[test]
    fn test_text_number_pipe() {
        assert_eq!(
            run_src(&["float(self)"], b"12.5")
                .unwrap()
                .to_number()
                .unwrap(),
            12.5
        );
        assert_eq!(
            run_src(
                &["regex_capture(self, \"temp=(\\\\d+)\") |> float"],
                b"temp=42"
            )
            .unwrap()
            .to_number()
            .unwrap(),
            42.0
        );
        assert_eq!(
            run_src(&["split(self, \",\")[1] |> float"], b"a,7")
                .unwrap()
                .to_number()
                .unwrap(),
            7.0
        );
    }

    #[test]
    fn test_base64_and_hex_roundtrip() {
        let text = run_src(&["base64_encode"], b"hello").unwrap();
        assert_eq!(text.to_text(), "aGVsbG8=");
        let back = run_src(&["base64_decode"], b"aGVsbG8=").unwrap();
        assert_eq!(back.to_bytes(), b"hello");
        assert_eq!(run_src(&["hex_encode"], b"AB").unwrap().to_text(), "4142");
        assert_eq!(
            run_src(&["hex_decode"], b"41 42").unwrap().to_bytes(),
            b"AB"
        );
    }

    #[test]
    fn test_sm4_decrypt_with_secret() {
        // 用实现本身加密，再用管道解密，验证 `secret.名字` 链路
        let key_hex = "0123456789abcdeffedcba9876543210";
        let key = encoding::hex_decode(key_hex).unwrap();
        let request = sym::SymRequest {
            algo: Algo::Sm4,
            encrypt: true,
            mode: Mode::Ecb,
            pad: Pad::Pkcs7,
            key: &key,
            iv: &[],
            aad: &[],
            tag: None,
            tag_len: 16,
        };
        let cipher = sym::crypt(&request, b"hello pipeline").unwrap();
        let steps: Vec<String> = vec![
            "sm4_decrypt(key: hex_decode(secret.k1), mode: \"ecb\", padding: \"pkcs7\")"
                .to_string(),
        ];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let keys = keys(&[("k1", key_hex)]);
        let out = run(&program, &input(&cipher, &keys)).unwrap();
        assert_eq!(out.value.to_text(), "hello pipeline");
    }

    #[test]
    fn test_secret_is_masked_and_not_output() {
        crate::i18n::pin_zh();
        let steps: Vec<String> = vec!["secret.k1".to_string()];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let keys = keys(&[("k1", "00112233445566778899aabbccddeeff")]);
        let failure = run(&program, &input(b"", &keys)).unwrap_err();
        assert!(failure.message.contains("不能直接作为管道输出"));

        // 中间步骤预览只显示 ***，不显示密钥内容
        let steps: Vec<String> = vec![
            "let mk = secret.k1".to_string(),
            "hex_encode(mk)".to_string(),
        ];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let out = run(&program, &input(b"", &keys)).unwrap();
        assert_eq!(out.trace[0].text, "***");
    }

    #[test]
    fn test_bytes_concat_with_plus() {
        let steps: Vec<String> = vec![
            "hex_decode(secret.k1) + hex_decode(\"00ff\")".to_string(),
            "hex_encode(self, false)".to_string(),
        ];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let keys = keys(&[("k1", "00112233445566778899aabbccddeeff")]);
        let out = run(&program, &input(b"", &keys)).unwrap();
        assert_eq!(out.value.to_text(), "00112233445566778899aabbccddeeff00ff");
    }

    #[test]
    fn test_missing_key_reports_step() {
        crate::i18n::pin_zh();
        let steps: Vec<String> = vec![
            "sm4_decrypt(key: hex_decode(secret.missing), mode: \"ecb\", padding: \"pkcs7\")"
                .to_string(),
        ];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let keys = HashMap::new();
        let failure = run(&program, &input(b"abc", &keys)).unwrap_err();
        assert_eq!(failure.step, 1);
        assert!(failure.message.contains("未设置"), "{}", failure.message);
    }

    #[test]
    fn test_json_wrap_puts_text_into_json() {
        let value = run_src(&["json_wrap(\"data\", self)"], b"plain").unwrap();
        assert_eq!(value.to_json()["data"], Json::String("plain".to_string()));
    }

    #[test]
    fn test_set_requires_existing_parent() {
        crate::i18n::pin_zh();
        let err = run_src(&["json_parse", "set(\"/nope/child\", 1)"], b"{}").unwrap_err();
        assert!(err.message.contains("父节点"), "{}", err.message);
    }

    #[test]
    fn test_checksums_are_hex_text() {
        let value = run_src(&["crc16_modbus"], &[0x01, 0x03, 0x00, 0x00, 0x00, 0x02]).unwrap();
        assert_eq!(value.to_text(), "0bc4");
    }

    /// 本地时间解析与格式化必须互逆（不受运行机器时区影响）
    #[test]
    fn test_time_parse_format_roundtrip() {
        let value = run_src(
            &[r#"time_format(parse_time("2024-03-05 08:07:06", "%Y-%m-%d %H:%M:%S"), "%Y-%m-%d %H:%M:%S")"#],
            b"",
        )
        .unwrap();
        assert_eq!(value.to_text(), "2024-03-05 08:07:06");
    }

    /// `rx.received_at` 与消息列表展示的时间必须是同一时刻（同一时区口径）
    #[test]
    fn test_received_at_matches_message_timestamp_text() {
        use chrono::TimeZone as _;
        let at = Utc.with_ymd_and_hms(2024, 3, 5, 8, 7, 6).unwrap()
            + chrono::Duration::milliseconds(789);
        let steps = vec!["time_format(rx.received_at, \"%Y-%m-%d %H:%M:%S\")".to_string()];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let keys = HashMap::new();
        let input = EvalInput {
            rx: b"",
            at,
            main: None,
            keys: &keys,
        };
        let out = run(&program, &input).unwrap();
        // 消息列表文本是 "YYYY-MM-DD HH:MM:SS.mmm"，前 19 位应与管道格式化一致
        let message_text = crate::message::format_timestamp(at);
        assert_eq!(out.value.to_text(), message_text[..19]);
    }

    #[test]
    fn test_time_diff_sign_and_unit() {
        let steps = vec![
            r#"seconds_between(parse_time("2024-01-01 00:01:00", "%Y-%m-%d %H:%M:%S"), parse_time("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S"))"#.to_string(),
        ];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let keys = HashMap::new();
        let out = run(&program, &input(b"", &keys)).unwrap();
        assert_eq!(out.value.to_number().unwrap(), 60.0);

        let steps = vec![
            r#"minutes_between(parse_time("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S"), parse_time("2024-01-01 00:02:00", "%Y-%m-%d %H:%M:%S"))"#.to_string(),
        ];
        let program = super::super::parse::parse_program(&steps).unwrap();
        let out = run(&program, &input(b"", &keys)).unwrap();
        assert_eq!(out.value.to_number().unwrap(), -2.0);
    }

    /// 非法时间参数必须报错，不能被静默改成"现在"或 23:59
    #[test]
    fn test_invalid_times_are_rejected() {
        assert!(run_src(&["time_format(float(\"1e30\"), \"%Y\")"], b"").is_err());
        assert!(run_src(&["today_at(24, 0)"], b"").is_err());
        assert!(run_src(&["today_at(12, 61)"], b"").is_err());
        assert!(run_src(&["parse_time(\"not-a-time\", \"%Y-%m-%d\")"], b"").is_err());
    }

    #[test]
    fn test_epoch_millis_text_auto_detect() {
        let keys = HashMap::new();
        // epoch_ms：秒 → 毫秒
        let program =
            super::super::parse::parse_program(&["epoch_ms(1700000000)".to_string()]).unwrap();
        let out = run(&program, &input(b"", &keys)).unwrap();
        assert_eq!(out.value.to_number().unwrap(), 1_700_000_000_000.0);

        // 文本数值：13 位按毫秒、10 位按秒，应得到同一时刻
        let program = super::super::parse::parse_program(&[
            "seconds_between(\"1700000000000\", \"1700000000\")".to_string(),
        ])
        .unwrap();
        let out = run(&program, &input(b"", &keys)).unwrap();
        assert_eq!(out.value.to_number().unwrap(), 0.0);
    }

    /// `epoch_ms` 的输出是毫秒，再喂回时间函数时必须得到同一时刻（不能差 1000 倍）
    #[test]
    fn test_epoch_millis_value_feeds_back_into_time_functions() {
        let at = Utc.timestamp_opt(1_700_000_000, 0).unwrap();
        let expected = at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string();
        let out = run_src(
            &[r#"time_format(epoch_ms(1700000000), "%Y-%m-%d %H:%M:%S")"#],
            b"",
        )
        .unwrap();
        assert_eq!(out.to_text(), expected);

        // 毫秒数值参与时间差时与秒数值等价
        let out = run_src(&["seconds_between(1700000000000, 1700000000)"], b"").unwrap();
        assert_eq!(out.to_number().unwrap(), 0.0);
    }

    /// `rx.bits(start, width)` 曾经被保存期校验按"1 个参数"拒掉，导致该访问器不可用
    #[test]
    fn test_rx_bits_takes_two_arguments() {
        // 0xAC = 1010_1100，取第 2..6 位（低位在前）= 1011 = 11
        let value = run_src(&["rx.bits(2, 4)"], &[0xAC]).unwrap();
        assert_eq!(value.to_number().unwrap(), 11.0);
        assert_eq!(
            run_src(&["rx.bit(3)"], &[0xAC])
                .unwrap()
                .to_number()
                .unwrap(),
            1.0
        );
    }

    /// 管道写法：`json_parse |> get("/a")` 的左侧值是"被查询对象"，不是路径
    #[test]
    fn test_json_pipe_form_binds_left_value_as_data() {
        let json = br#"{"a":7}"#;
        assert_eq!(
            run_src(&["json_parse |> get(\"/a\")"], json)
                .unwrap()
                .to_number()
                .unwrap(),
            7.0
        );
        assert_eq!(
            run_src(&["json_parse |> set(\"/a\", 9)"], json)
                .unwrap()
                .to_json()["a"]
                .as_f64(),
            Some(9.0)
        );
        assert_eq!(
            run_src(&["json_parse |> has(\"/a\")"], json)
                .unwrap()
                .to_number()
                .unwrap(),
            1.0
        );
        let after_del = run_src(&["json_parse |> del(\"/a\")"], json).unwrap();
        assert!(after_del.to_json().pointer("/a").is_none());
    }

    /// 文档承诺的单参数写法 `text_of("/a")` 必须按主值路径取值
    #[test]
    fn test_text_of_single_path_argument() {
        let value = run_src(&["json_parse", "text_of(\"/a\")"], br#"{"a":"hit"}"#).unwrap();
        assert_eq!(value.to_text(), "hit");
        // 单参数不是路径时仍按"取文本"处理
        assert_eq!(
            run_src(&["text_of(\"abc\")"], b"x").unwrap().to_text(),
            "abc"
        );
    }

    /// `\xNN` 是原始字节：GBK 双字节不能被展开成 Unicode 码点
    #[test]
    fn test_unescape_c_keeps_raw_bytes() {
        // 步骤里的 `\\x` 先被字符串字面量还原成 `\x`，再由 unescape_c 变成字节
        let value = run_src(&[r#"unescape_c("\\xD6\\xD0") |> hex_encode"#], b"").unwrap();
        assert_eq!(value.to_text(), "D6D0");
        assert_eq!(
            run_src(&[r#"unescape_c("A\\x42")"#], b"")
                .unwrap()
                .to_text(),
            "AB"
        );
    }
}
