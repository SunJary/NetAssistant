// 管道语言：词法 / 递归下降语法 / 保存期校验
//
// 语法（一行一步）：
//   let 名称 = 表达式        绑定变量，主值不变
//   set("/a/b", 表达式)      写回主值（主值必须是 JSON，否则先尝试解析）
//   表达式                   求值结果成为新的主值
//
// 表达式支持：整数/浮点/字符串/布尔/null 字面量、`self`、变量、函数调用
// （支持命名参数 `mode: "ecb"`）、下标 `[i]`、`|>` 管道、算术/比较/逻辑/三元。
//
// 位置信息一律按"字符下标"计（不是字节），错误提示为「第 N 步第 M 列」。

use super::registry::{RX_ACCESSORS, codec_param_names, function_spec, is_reserved};
use crate::i18n::tr;
use std::collections::HashSet;

pub const MAX_EXPR_DEPTH: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    /// 命名参数（`mode: "ecb"`）；位置参数为 None
    pub name: Option<String>,
    pub value: Expr,
    pub position: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Null,
    Ident(String),
    Call {
        name: String,
        args: Vec<Arg>,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Ternary {
        cond: Box<Expr>,
        then: Box<Expr>,
        otherwise: Box<Expr>,
    },
    /// `值 |> 函数(参数...)`：值作为第一个参数
    Pipe {
        left: Box<Expr>,
        name: String,
        args: Vec<Arg>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Let { name: String, value: Expr },
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    /// 第几步（从 1 计），用于错误定位
    pub step: usize,
}

/// 解析/校验错误（带步骤号与列号）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineError {
    /// 第几步（从 1 计）
    pub step: usize,
    /// 步骤内第几列（从 1 计）
    pub column: usize,
    pub message: String,
}

impl PipelineError {
    fn new(step: usize, position: usize, message: impl Into<String>) -> Self {
        Self {
            step,
            column: position + 1,
            message: message.into(),
        }
    }

    pub fn describe(&self) -> String {
        tr(
            "pipeline_error.step_column",
            &[
                ("step", (self.step).to_string()),
                ("column", (self.column).to_string()),
                ("message", (self.message).to_string()),
            ],
        )
    }
}

impl std::fmt::Display for PipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.describe())
    }
}

// ============================================================================
// 词法
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Int(i64),
    Float(f64),
    Str(String),
    Ident(String),
    Sym(&'static str),
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    step: usize,
}

impl Lexer {
    fn new(source: &str, step: usize) -> Self {
        Self {
            chars: source.chars().collect(),
            pos: 0,
            step,
        }
    }

    fn error(&self, position: usize, message: impl Into<String>) -> PipelineError {
        PipelineError::new(self.step, position, message)
    }

    fn tokenize(mut self) -> Result<Vec<(Token, usize)>, PipelineError> {
        let mut out = Vec::new();
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c.is_whitespace() {
                self.pos += 1;
                continue;
            }
            // 注释：# 到行尾、// 到行尾
            if c == '#' || (c == '/' && self.peek_at(1) == Some('/')) {
                while self.pos < self.chars.len() && self.chars[self.pos] != '\n' {
                    self.pos += 1;
                }
                continue;
            }
            let start = self.pos;
            // 字符串字面量
            if c == '"' || c == '\'' {
                out.push((Token::Str(self.string_literal(c)?), start));
                continue;
            }
            // 数字
            if c.is_ascii_digit() {
                out.push((self.number()?, start));
                continue;
            }
            // 标识符（允许 `.` 以便 `rx.u16be` 这类命名空间写法）
            if c.is_alphabetic() || c == '_' {
                let mut name = String::new();
                while self.pos < self.chars.len() {
                    let ch = self.chars[self.pos];
                    if ch.is_alphanumeric() || ch == '_' || ch == '.' {
                        name.push(ch);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                out.push((Token::Ident(name), start));
                continue;
            }
            // 双字符运算符
            let two: String = self.chars[self.pos..(self.pos + 2).min(self.chars.len())]
                .iter()
                .collect();
            let two_sym = match two.as_str() {
                "==" => Some("=="),
                "!=" => Some("!="),
                "<=" => Some("<="),
                ">=" => Some(">="),
                "&&" => Some("&&"),
                "||" => Some("||"),
                "|>" => Some("|>"),
                _ => None,
            };
            if let Some(sym) = two_sym {
                out.push((Token::Sym(sym), start));
                self.pos += 2;
                continue;
            }
            let one_sym = match c {
                '+' => Some("+"),
                '-' => Some("-"),
                '*' => Some("*"),
                '/' => Some("/"),
                '%' => Some("%"),
                '<' => Some("<"),
                '>' => Some(">"),
                '!' => Some("!"),
                '=' => Some("="),
                '?' => Some("?"),
                ':' => Some(":"),
                ',' => Some(","),
                '(' => Some("("),
                ')' => Some(")"),
                '[' => Some("["),
                ']' => Some("]"),
                _ => None,
            };
            match one_sym {
                Some(sym) => {
                    out.push((Token::Sym(sym), start));
                    self.pos += 1;
                }
                None => {
                    return Err(self.error(
                        start,
                        tr("pipeline_error.unexpected_char", &[("ch", (c).to_string())]),
                    ));
                }
            }
        }
        Ok(out)
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn string_literal(&mut self, quote: char) -> Result<String, PipelineError> {
        let start = self.pos;
        self.pos += 1;
        let mut text = String::new();
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            self.pos += 1;
            if c == quote {
                return Ok(text);
            }
            if c != '\\' {
                text.push(c);
                continue;
            }
            let escape = self.chars.get(self.pos).copied().ok_or_else(|| {
                self.error(start, tr("pipeline_error.string_ends_with_backslash", &[]))
            })?;
            self.pos += 1;
            match escape {
                'n' => text.push('\n'),
                'r' => text.push('\r'),
                't' => text.push('\t'),
                '0' => text.push('\0'),
                '\\' => text.push('\\'),
                '"' => text.push('"'),
                '\'' => text.push('\''),
                'x' | 'X' => {
                    let hi = self.chars.get(self.pos).copied();
                    let lo = self.chars.get(self.pos + 1).copied();
                    match (hi, lo) {
                        (Some(hi), Some(lo)) => {
                            let digits = format!("{}{}", hi, lo);
                            let byte = u8::from_str_radix(&digits, 16).map_err(|_| {
                                self.error(
                                    start,
                                    tr(
                                        "pipeline_error.invalid_x_escape",
                                        &[("digits", (digits).to_string())],
                                    ),
                                )
                            })?;
                            text.push(char::from(byte));
                            self.pos += 2;
                        }
                        _ => {
                            return Err(self.error(
                                start,
                                tr("pipeline_error.x_escape_needs_two_digits", &[]),
                            ));
                        }
                    }
                }
                other => text.push(other),
            }
        }
        Err(self.error(start, tr("pipeline_error.unterminated_string", &[])))
    }

    fn number(&mut self) -> Result<Token, PipelineError> {
        let start = self.pos;
        // 0x / 0b
        if self.chars[self.pos] == '0' && matches!(self.peek_at(1), Some('x') | Some('X')) {
            self.pos += 2;
            let mut digits = String::new();
            while self.pos < self.chars.len() && self.chars[self.pos].is_ascii_hexdigit() {
                digits.push(self.chars[self.pos]);
                self.pos += 1;
            }
            return i64::from_str_radix(&digits, 16)
                .map(Token::Int)
                .map_err(|_| {
                    self.error(
                        start,
                        tr(
                            "pipeline_error.invalid_hex_const",
                            &[("digits", (digits).to_string())],
                        ),
                    )
                });
        }
        if self.chars[self.pos] == '0' && matches!(self.peek_at(1), Some('b') | Some('B')) {
            self.pos += 2;
            let mut digits = String::new();
            while self.pos < self.chars.len() && matches!(self.chars[self.pos], '0' | '1') {
                digits.push(self.chars[self.pos]);
                self.pos += 1;
            }
            return i64::from_str_radix(&digits, 2)
                .map(Token::Int)
                .map_err(|_| {
                    self.error(
                        start,
                        tr(
                            "pipeline_error.invalid_bin_const",
                            &[("digits", (digits).to_string())],
                        ),
                    )
                });
        }
        let mut text = String::new();
        let mut is_float = false;
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if c.is_ascii_digit() {
                text.push(c);
                self.pos += 1;
            } else if c == '.'
                && !is_float
                && matches!(self.peek_at(1), Some(d) if d.is_ascii_digit())
            {
                is_float = true;
                text.push(c);
                self.pos += 1;
            } else {
                break;
            }
        }
        if is_float {
            text.parse::<f64>().map(Token::Float).map_err(|_| {
                self.error(
                    start,
                    tr(
                        "pipeline_error.invalid_float_const",
                        &[("text", (text).to_string())],
                    ),
                )
            })
        } else {
            text.parse::<i64>().map(Token::Int).map_err(|_| {
                self.error(
                    start,
                    tr(
                        "pipeline_error.int_overflow",
                        &[("text", (text).to_string())],
                    ),
                )
            })
        }
    }
}

// ============================================================================
// 语法（递归下降）
// ============================================================================

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
    depth: usize,
    step: usize,
}

impl Parser {
    fn error(&self, position: usize, message: impl Into<String>) -> PipelineError {
        PipelineError::new(self.step, position, message)
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|(t, _)| t)
    }

    fn peek_at(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.pos + offset).map(|(t, _)| t)
    }

    fn position(&self) -> usize {
        self.tokens
            .get(self.pos)
            .map(|(_, p)| *p)
            .unwrap_or_else(|| self.tokens.last().map(|(_, p)| *p + 1).unwrap_or(0))
    }

    fn eat_sym(&mut self, sym: &str) -> bool {
        if matches!(self.peek(), Some(Token::Sym(s)) if *s == sym) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn eat_keyword(&mut self, keyword: &str) -> bool {
        let matched = matches!(self.peek(), Some(Token::Ident(s)) if s == keyword);
        if matched {
            self.pos += 1;
        }
        matched
    }

    fn expect_sym(&mut self, sym: &str) -> Result<(), PipelineError> {
        if self.eat_sym(sym) {
            Ok(())
        } else {
            Err(self.error(
                self.position(),
                tr(
                    "pipeline_error.expected_symbol",
                    &[("sym", (sym).to_string())],
                ),
            ))
        }
    }

    fn enter(&mut self) -> Result<(), PipelineError> {
        self.depth += 1;
        if self.depth > MAX_EXPR_DEPTH {
            return Err(self.error(self.position(), tr("pipeline_error.expr_too_deep", &[])));
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    fn parse_expr(&mut self) -> Result<Expr, PipelineError> {
        self.enter()?;
        let result = self.parse_pipe();
        self.leave();
        result
    }

    fn parse_pipe(&mut self) -> Result<Expr, PipelineError> {
        let mut left = self.parse_ternary()?;
        while self.eat_sym("|>") {
            let position = self.position();
            let name = match self.peek().cloned() {
                Some(Token::Ident(name)) => {
                    self.pos += 1;
                    name
                }
                other => {
                    return Err(self.error(
                        position,
                        tr(
                            "pipeline_error.pipe_needs_function",
                            &[("token", format!("{:?}", other))],
                        ),
                    ));
                }
            };
            let args = if self.peek() == Some(&Token::Sym("(")) {
                self.pos += 1;
                self.parse_args()?
            } else {
                Vec::new()
            };
            left = Expr::Pipe {
                left: Box::new(left),
                name,
                args,
            };
        }
        Ok(left)
    }

    fn parse_ternary(&mut self) -> Result<Expr, PipelineError> {
        let cond = self.parse_or()?;
        if self.eat_sym("?") {
            let then = self.parse_expr()?;
            self.expect_sym(":")?;
            let otherwise = self.parse_expr()?;
            return Ok(Expr::Ternary {
                cond: Box::new(cond),
                then: Box::new(then),
                otherwise: Box::new(otherwise),
            });
        }
        Ok(cond)
    }

    fn parse_or(&mut self) -> Result<Expr, PipelineError> {
        let mut left = self.parse_and()?;
        loop {
            if !(self.eat_sym("||") || self.eat_keyword("or")) {
                break;
            }
            let right = self.parse_and()?;
            left = Expr::Binary {
                op: BinaryOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, PipelineError> {
        let mut left = self.parse_equality()?;
        loop {
            if !(self.eat_sym("&&") || self.eat_keyword("and")) {
                break;
            }
            let right = self.parse_equality()?;
            left = Expr::Binary {
                op: BinaryOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, PipelineError> {
        let mut left = self.parse_relational()?;
        loop {
            let op = if self.eat_sym("==") {
                BinaryOp::Eq
            } else if self.eat_sym("!=") {
                BinaryOp::Ne
            } else {
                break;
            };
            let right = self.parse_relational()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_relational(&mut self) -> Result<Expr, PipelineError> {
        let mut left = self.parse_additive()?;
        loop {
            let op = if self.eat_sym("<=") {
                BinaryOp::Le
            } else if self.eat_sym(">=") {
                BinaryOp::Ge
            } else if self.eat_sym("<") {
                BinaryOp::Lt
            } else if self.eat_sym(">") {
                BinaryOp::Gt
            } else {
                break;
            };
            let right = self.parse_additive()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, PipelineError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = if self.eat_sym("+") {
                BinaryOp::Add
            } else if self.eat_sym("-") {
                BinaryOp::Sub
            } else {
                break;
            };
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, PipelineError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = if self.eat_sym("*") {
                BinaryOp::Mul
            } else if self.eat_sym("/") {
                BinaryOp::Div
            } else if self.eat_sym("%") {
                BinaryOp::Rem
            } else {
                break;
            };
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, PipelineError> {
        self.enter()?;
        let result = (|| {
            if self.eat_sym("-") {
                return Ok(Expr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(self.parse_unary()?),
                });
            }
            if self.eat_sym("!") {
                return Ok(Expr::Unary {
                    op: UnaryOp::Not,
                    expr: Box::new(self.parse_unary()?),
                });
            }
            self.parse_postfix()
        })();
        self.leave();
        result
    }

    fn parse_postfix(&mut self) -> Result<Expr, PipelineError> {
        let mut expr = self.parse_primary()?;
        loop {
            if self.eat_sym("[") {
                let index = self.parse_expr()?;
                self.expect_sym("]")?;
                expr = Expr::Index {
                    base: Box::new(expr),
                    index: Box::new(index),
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, PipelineError> {
        let position = self.position();
        match self.peek().cloned() {
            Some(Token::Int(v)) => {
                self.pos += 1;
                Ok(Expr::Int(v))
            }
            Some(Token::Float(v)) => {
                self.pos += 1;
                Ok(Expr::Float(v))
            }
            Some(Token::Str(v)) => {
                self.pos += 1;
                Ok(Expr::Str(v))
            }
            Some(Token::Sym("(")) => {
                self.pos += 1;
                let inner = self.parse_expr()?;
                self.expect_sym(")")?;
                Ok(inner)
            }
            Some(Token::Ident(name)) => {
                self.pos += 1;
                if self.eat_sym("(") {
                    let args = self.parse_args()?;
                    return Ok(Expr::Call { name, args });
                }
                Ok(match name.as_str() {
                    "true" => Expr::Bool(true),
                    "false" => Expr::Bool(false),
                    "null" => Expr::Null,
                    _ => Expr::Ident(name),
                })
            }
            other => Err(self.error(
                position,
                tr(
                    "pipeline_error.unexpected_token",
                    &[("token", format!("{:?}", other))],
                ),
            )),
        }
    }

    /// 解析参数列表（`(` 已吃掉，这里吃到 `)`），支持 `名称: 值`
    fn parse_args(&mut self) -> Result<Vec<Arg>, PipelineError> {
        let mut args = Vec::new();
        if self.eat_sym(")") {
            return Ok(args);
        }
        loop {
            let position = self.position();
            let name = match (self.peek().cloned(), self.peek_at(1).cloned()) {
                (Some(Token::Ident(name)), Some(Token::Sym(":"))) => {
                    self.pos += 2;
                    Some(name)
                }
                _ => None,
            };
            let value = self.parse_expr()?;
            args.push(Arg {
                name,
                value,
                position,
            });
            if self.eat_sym(",") {
                continue;
            }
            self.expect_sym(")")?;
            return Ok(args);
        }
    }
}

/// 解析整条管道的步骤
pub fn parse_program(steps: &[String]) -> Result<Vec<Stmt>, PipelineError> {
    let mut program = Vec::new();
    for (index, raw) in steps.iter().enumerate() {
        let step = index + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        program.push(parse_statement(trimmed, step)?);
    }
    if program.is_empty() {
        return Err(PipelineError {
            step: 1,
            column: 1,
            message: tr("pipeline_error.pipeline_empty", &[]),
        });
    }
    Ok(program)
}

fn parse_statement(source: &str, step: usize) -> Result<Stmt, PipelineError> {
    // `let 名称 = 表达式`
    if let Some(rest) = source.strip_prefix("let")
        && rest.starts_with(char::is_whitespace)
    {
        let offset_bytes = 3 + (rest.len() - rest.trim_start().len());
        let offset = source[..offset_bytes].chars().count();
        let rest = rest.trim_start();
        let name_end = rest
            .char_indices()
            .find(|(_, c)| !(c.is_alphanumeric() || *c == '_'))
            .map(|(i, _)| i)
            .unwrap_or(rest.len());
        let name = &rest[..name_end];
        if name.is_empty() || name.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            return Err(PipelineError::new(
                step,
                offset,
                tr("pipeline_error.let_missing_name", &[]),
            ));
        }
        if name == "secret" {
            return Err(PipelineError::new(
                step,
                offset,
                tr("pipeline_error.secret_not_variable", &[]),
            ));
        }
        let after_name = &rest[name_end..];
        let after_name_trimmed = after_name.trim_start();
        let eq_offset = offset + after_name.len() - after_name_trimmed.len() + name.chars().count();
        if !after_name_trimmed.starts_with('=') {
            return Err(PipelineError::new(
                step,
                eq_offset,
                tr("pipeline_error.let_missing_equals", &[]),
            ));
        }
        let value_source = &after_name_trimmed[1..];
        let value_offset = eq_offset + 1 + value_source.len() - value_source.trim_start().len();
        let expr = parse_expression(value_source.trim_start(), step, value_offset)?;
        return Ok(Stmt {
            kind: StmtKind::Let {
                name: name.to_string(),
                value: expr,
            },
            step,
        });
    }
    Ok(Stmt {
        kind: StmtKind::Expr(parse_expression(source, step, 0)?),
        step,
    })
}

/// 解析单个表达式（供图表 x/y 使用）；`base_offset` 让列号对得上整行
pub fn parse_expression(
    source: &str,
    step: usize,
    base_offset: usize,
) -> Result<Expr, PipelineError> {
    if source.trim().is_empty() {
        return Err(PipelineError::new(
            step,
            base_offset,
            tr("pipeline_error.empty_expression", &[]),
        ));
    }
    let parsed = (|| {
        let tokens = Lexer::new(source, step).tokenize()?;
        let mut parser = Parser {
            tokens,
            pos: 0,
            depth: 0,
            step,
        };
        let expr = parser.parse_expr()?;
        if parser.pos != parser.tokens.len() {
            return Err(PipelineError::new(
                step,
                parser.position(),
                tr("pipeline_error.trailing_content", &[]),
            ));
        }
        Ok(expr)
    })();
    parsed.map_err(|mut err| {
        err.column += base_offset;
        err
    })
}

// ============================================================================
// 保存期校验
// ============================================================================

/// 校验整条管道：未知函数、参数个数、命名参数、变量是否先定义、rx 访问器拼写。
pub fn validate(program: &[Stmt]) -> Result<(), PipelineError> {
    let mut defined: HashSet<String> = HashSet::new();
    for stmt in program {
        match &stmt.kind {
            StmtKind::Let { name, value } => {
                validate_expr(value, &defined, stmt.step)?;
                defined.insert(name.clone());
            }
            StmtKind::Expr(expr) => validate_expr(expr, &defined, stmt.step)?,
        }
    }
    Ok(())
}

/// 校验单步（step 用于错误定位）
pub fn validate_step(
    expr: &Expr,
    defined: &HashSet<String>,
    step: usize,
) -> Result<(), PipelineError> {
    validate_expr(expr, defined, step)
}

fn validate_expr(expr: &Expr, defined: &HashSet<String>, step: usize) -> Result<(), PipelineError> {
    match expr {
        Expr::Int(_) | Expr::Float(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Null => Ok(()),
        Expr::Ident(name) => validate_ident(name, defined, step, 0),
        Expr::Unary { expr, .. } => validate_expr(expr, defined, step),
        Expr::Binary { left, right, .. } => {
            validate_expr(left, defined, step)?;
            validate_expr(right, defined, step)
        }
        Expr::Ternary {
            cond,
            then,
            otherwise,
        } => {
            validate_expr(cond, defined, step)?;
            validate_expr(then, defined, step)?;
            validate_expr(otherwise, defined, step)
        }
        Expr::Index { base, index } => {
            validate_expr(base, defined, step)?;
            validate_expr(index, defined, step)
        }
        Expr::Pipe { left, name, args } => {
            validate_expr(left, defined, step)?;
            // 管道把左侧值塞进位置参数 0；首参是路径（get/set/del/has）时不占位
            let extra = usize::from(super::registry::pipe_prefix_is_data(name));
            validate_call(name, args, defined, step, extra)?;
            for arg in args {
                validate_expr(&arg.value, defined, step)?;
            }
            Ok(())
        }
        Expr::Call { name, args } => {
            for arg in args {
                validate_expr(&arg.value, defined, step)?;
            }
            validate_call(name, args, defined, step, 0)
        }
    }
}

fn validate_call(
    name: &str,
    args: &[Arg],
    defined: &HashSet<String>,
    step: usize,
    extra: usize,
) -> Result<(), PipelineError> {
    // rx.* 命名空间
    if let Some(accessor) = name.strip_prefix("rx.") {
        if !RX_ACCESSORS.contains(&name) {
            return Err(PipelineError::new(
                step,
                0,
                tr(
                    "pipeline_error.unknown_rx_accessor",
                    &[
                        ("name", (name).to_string()),
                        ("allowed", (RX_ACCESSORS.join(", ")).to_string()),
                    ],
                ),
            ));
        }
        // rx.len 无参数；rx.bits(start, width) 是两个参数；其余访问器都是 offset 一个
        let expected = match accessor {
            "len" => 0,
            "bits" => 2,
            _ => 1,
        };
        if args.len() + extra != expected {
            return Err(PipelineError::new(
                step,
                0,
                tr(
                    "pipeline_error.rx_needs_args",
                    &[
                        ("name", (name).to_string()),
                        ("expected", (expected).to_string()),
                        ("actual", (args.len() + extra).to_string()),
                    ],
                ),
            ));
        }
        if args.iter().any(|a| a.name.is_some()) {
            return Err(PipelineError::new(
                step,
                0,
                tr(
                    "pipeline_error.rx_no_named_args",
                    &[("name", (name).to_string())],
                ),
            ));
        }
        return Ok(());
    }

    if name == "secret" || name.starts_with("secret.") {
        return Err(PipelineError::new(
            step,
            0,
            tr("pipeline_error.secret_call_not_allowed", &[]),
        ));
    }

    let Some(spec) = function_spec(name) else {
        if is_reserved(name) {
            return Err(PipelineError::new(
                step,
                0,
                tr(
                    "pipeline_error.reserved_not_available",
                    &[("name", (name).to_string())],
                ),
            ));
        }
        return Err(PipelineError::new(
            step,
            0,
            tr(
                "pipeline_error.unknown_function",
                &[("name", (name).to_string())],
            ),
        ));
    };
    let provided = args.len() + extra;
    if provided < spec.min_args || provided > spec.max_args {
        return Err(PipelineError::new(
            step,
            0,
            tr(
                "pipeline_error.arg_count_mismatch",
                &[
                    ("name", (name).to_string()),
                    ("min", (spec.min_args).to_string()),
                    ("max", (spec.max_args).to_string()),
                    ("actual", (provided).to_string()),
                ],
            ),
        ));
    }
    let allowed = codec_param_names(name);
    for arg in args {
        if let Some(param) = &arg.name {
            match allowed {
                Some(names) if names.contains(&param.as_str()) => {}
                _ => {
                    let message = match allowed {
                        Some(names) => tr(
                            "pipeline_error.named_arg_unsupported",
                            &[
                                ("name", name.to_string()),
                                ("arg", param.clone()),
                                ("allowed", names.join(", ")),
                            ],
                        ),
                        None => tr(
                            "pipeline_error.named_arg_only_positional",
                            &[("name", name.to_string()), ("arg", param.clone())],
                        ),
                    };
                    return Err(PipelineError::new(step, 0, message));
                }
            }
        }
    }
    let _ = (defined, allowed);
    Ok(())
}

fn validate_ident(
    name: &str,
    defined: &HashSet<String>,
    step: usize,
    position: usize,
) -> Result<(), PipelineError> {
    if name == "self" || defined.contains(name) {
        return Ok(());
    }
    // 密钥命名空间：`secret.名字`（密钥是否存在由编译期快照与运行期报错处理）
    if let Some(key_name) = name.strip_prefix("secret.") {
        if key_name.trim().is_empty() {
            return Err(PipelineError::new(
                step,
                position,
                tr("pipeline_error.secret_name_empty", &[]),
            ));
        }
        return Ok(());
    }
    if name == "secret" {
        return Err(PipelineError::new(
            step,
            position,
            tr("pipeline_error.secret_reference_format", &[]),
        ));
    }
    if name == "rx.received_at" || name == "rx.len" || name == "rx.data" {
        return Ok(());
    }
    if RX_ACCESSORS.contains(&name) {
        return Ok(());
    }
    // 裸函数名 = 以主值为唯一参数调用（管道里常见 `base64_decode`）
    if function_spec(name).is_some() || is_reserved(name) {
        return Ok(());
    }
    // 含点号但不是 rx./secret. 命名空间：多半是把它当成了成员访问（`self.a`）。
    // 语言没有成员访问，直接点明正确写法，避免"未定义标识符"把人带到 let 上去找。
    if name.contains('.') && !name.starts_with("rx.") && !name.starts_with("secret.") {
        return Err(PipelineError::new(
            step,
            position,
            tr(
                "pipeline_error.undefined_ident_member_access",
                &[("name", (name).to_string())],
            ),
        ));
    }
    Err(PipelineError::new(
        step,
        position,
        tr(
            "pipeline_error.undefined_ident_let",
            &[("name", (name).to_string())],
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn test_parse_let_and_call() {
        let program = parse_program(&steps(&[
            "json_parse",
            "let gap = minutes_between(get(\"/data/time\"), rx.received_at)",
            "set(\"/data/gap_min\", gap)",
        ]))
        .unwrap();
        assert_eq!(program.len(), 3);
        assert!(matches!(program[1].kind, StmtKind::Let { .. }));
    }

    #[test]
    fn test_named_args_parse() {
        let program = parse_program(&steps(&[
            "sm4_decrypt(key: secret.sm4_a, mode: \"ecb\", padding: \"pkcs7\")",
        ]))
        .unwrap();
        match &program[0].kind {
            StmtKind::Expr(Expr::Call { name, args }) => {
                assert_eq!(name, "sm4_decrypt");
                assert_eq!(args.len(), 3);
                assert_eq!(args[0].name.as_deref(), Some("key"));
            }
            other => panic!("解析结果不对: {:?}", other),
        }
    }

    #[test]
    fn test_pipe_and_index() {
        let expr = parse_expression("split(self, \",\")[1] |> float", 1, 0).unwrap();
        match expr {
            Expr::Pipe { name, .. } => assert_eq!(name, "float"),
            other => panic!("应为管道: {:?}", other),
        }
    }

    #[test]
    fn test_validation_rejects_unknown_and_reserved() {
        let program = parse_program(&steps(&["no_such_fn(1)"])).unwrap();
        assert!(validate(&program).is_err());
        assert!(validate(&parse_program(&steps(&["sm2_decrypt(1)"])).unwrap()).is_err());
        // 命名参数未知
        let program = parse_program(&steps(&["sm4_decrypt(key: \"x\", bogus: 1)"])).unwrap();
        assert!(validate(&program).is_err());
    }

    #[test]
    fn test_validation_undefined_variable() {
        let program = parse_program(&steps(&["set(\"/a\", nope)"])).unwrap();
        assert!(validate(&program).is_err());
    }

    /// 成员访问不存在：报错必须直接给出取字段的正确写法，而不是让人去查 let
    #[test]
    fn test_member_access_hint_points_to_json_index() {
        crate::i18n::pin_zh();
        let program = parse_program(&steps(&["set(\"/a\", self.a)"])).unwrap();
        let err = validate(&program).unwrap_err();
        assert!(err.message.contains("不支持成员访问"), "{}", err.message);
        assert!(err.message.contains("json_parse"), "{}", err.message);
        // 普通未定义变量仍走 let 提示，不误报成成员访问
        let program = parse_program(&steps(&["set(\"/a\", nope)"])).unwrap();
        let err = validate(&program).unwrap_err();
        assert!(err.message.contains("let"), "{}", err.message);
    }

    #[test]
    fn test_syntax_error_has_step_and_column() {
        let err = parse_program(&steps(&["get(", "1 +"])).unwrap_err();
        assert!(err.step >= 1);
        assert!(err.column >= 1);
        assert!(!err.describe().is_empty());
    }

    #[test]
    fn test_comments_and_blank_lines_skipped() {
        let program = parse_program(&steps(&["# 注释", "", "  // 另一条注释", "trim"])).unwrap();
        assert_eq!(program.len(), 1);
    }

    #[test]
    fn test_depth_limit() {
        let deep = format!(
            "{}1{}",
            "(".repeat(MAX_EXPR_DEPTH + 5),
            ")".repeat(MAX_EXPR_DEPTH + 5)
        );
        assert!(parse_expression(&deep, 1, 0).is_err());
    }
}
