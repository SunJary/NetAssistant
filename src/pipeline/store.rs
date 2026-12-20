// 管道编译与缓存（运行期只读）
//
// 编译 = 解析 + 保存期校验 + 密钥快照 + 指纹。
// 指纹（view_fp）是两件事的共同依据：
//   1. 消息的 `derived` 缓存是否仍然有效；
//   2. 图表序列里的旧点是否属于同一套管道。

use super::model::{ChartAxis, ChartView, DisplayPipeline};
use super::parse::{self, Expr, PipelineError, Stmt, StmtKind};
use super::secret::SecretStore;
use crate::i18n::tr;
use std::collections::HashMap;
use std::sync::Arc;

/// 编译错误（带步骤/列定位）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError {
    pub message: String,
    pub step: Option<usize>,
    pub column: Option<usize>,
}

impl CompileError {
    pub fn describe(&self) -> String {
        match (self.step, self.column) {
            (Some(step), Some(column)) => tr(
                "pipeline_error.step_column",
                &[
                    ("step", step.to_string()),
                    ("column", column.to_string()),
                    ("message", self.message.clone()),
                ],
            ),
            (Some(step), None) => tr(
                "pipeline_error.step_failure",
                &[
                    ("step", step.to_string()),
                    ("message", self.message.clone()),
                ],
            ),
            _ => self.message.clone(),
        }
    }

    /// 单表达式口径（图表 x/y）：没有"步骤"概念，只报轴 + 列
    pub fn describe_in(&self, axis: ChartAxis) -> String {
        match self.column {
            Some(column) => tr(
                "pipeline_error.axis_column",
                &[
                    ("axis", axis.label()),
                    ("column", column.to_string()),
                    ("message", self.message.clone()),
                ],
            ),
            None => tr(
                "pipeline_error.axis_only",
                &[("axis", axis.label()), ("message", self.message.clone())],
            ),
        }
    }
}

impl From<PipelineError> for CompileError {
    fn from(error: PipelineError) -> Self {
        Self {
            message: error.message,
            step: Some(error.step),
            column: Some(error.column),
        }
    }
}

/// 编译后的管道
#[derive(Debug)]
pub struct CompiledPipeline {
    pub name: String,
    pub program: Vec<Stmt>,
    /// 密钥原文快照（运行期不再访问钥匙串）
    pub keys: HashMap<String, Arc<str>>,
    /// 步骤里引用但当前没有值的密钥名（运行期报错，不阻止保存）
    pub missing_keys: Vec<String>,
    /// 指纹（步骤 + 密钥材料）
    pub fp: u64,
}

/// 编译一条管道；失败给出可定位的错误。
pub fn compile(
    pipeline: &DisplayPipeline,
    secrets: &SecretStore,
) -> Result<CompiledPipeline, CompileError> {
    let program = parse::parse_program(&pipeline.steps)?;
    parse::validate(&program)?;
    let names = collect_secret_refs(&program);
    let keys = secrets.snapshot(&names);
    let missing_keys: Vec<String> = names
        .iter()
        .filter(|name| !keys.contains_key(*name))
        .cloned()
        .collect();
    let fp = fingerprint(&pipeline.steps, &names, &keys);
    Ok(CompiledPipeline {
        name: pipeline.name.clone(),
        program,
        keys,
        missing_keys,
        fp,
    })
}

/// 收集表达式里出现的 `secret.名字`
fn collect_secret_refs(program: &[Stmt]) -> Vec<String> {
    let mut out = Vec::new();
    for stmt in program {
        match &stmt.kind {
            StmtKind::Let { value, .. } | StmtKind::Expr(value) => {
                walk_expr(value, &mut |expr| {
                    let Expr::Ident(name) = expr else {
                        return;
                    };
                    let Some(key) = name.strip_prefix("secret.") else {
                        return;
                    };
                    let key = key.trim();
                    if key.is_empty() {
                        return;
                    }
                    if !out.iter().any(|existing| existing == key) {
                        out.push(key.to_string());
                    }
                });
            }
        }
    }
    out
}

fn walk_expr(expr: &Expr, visit: &mut impl FnMut(&Expr)) {
    visit(expr);
    match expr {
        Expr::Unary { expr, .. } => walk_expr(expr, visit),
        Expr::Binary { left, right, .. } => {
            walk_expr(left, visit);
            walk_expr(right, visit);
        }
        Expr::Ternary {
            cond,
            then,
            otherwise,
        } => {
            walk_expr(cond, visit);
            walk_expr(then, visit);
            walk_expr(otherwise, visit);
        }
        Expr::Index { base, index } => {
            walk_expr(base, visit);
            walk_expr(index, visit);
        }
        Expr::Call { args, .. } | Expr::Pipe { args, .. } => {
            for arg in args {
                walk_expr(&arg.value, visit);
            }
        }
        _ => {}
    }
}

/// FNV-1a 64：稳定、无依赖，只用于缓存失效判断
fn fingerprint(steps: &[String], names: &[String], keys: &HashMap<String, Arc<str>>) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut push = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for step in steps {
        push(step.as_bytes());
        push(&[0x1f]);
    }
    for name in names {
        push(name.as_bytes());
        push(&[0x1e]);
        if let Some(text) = keys.get(name) {
            push(text.as_bytes());
        }
    }
    hash
}

/// 图表编译失败：带上是哪一轴，UI 才能指到具体的输入框
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartError {
    pub axis: ChartAxis,
    pub error: CompileError,
}

impl ChartError {
    pub fn describe(&self) -> String {
        self.error.describe_in(self.axis)
    }
}

/// 编译后的图表表达式
#[derive(Debug)]
pub struct CompiledChart {
    pub x: Expr,
    pub y: Expr,
    /// 序列保留容量（环形缓冲上限）
    pub window: usize,
    /// 绘制时只取最近多少个点
    pub display: usize,
    /// 表达式指纹（用于判断序列是否属于同一套配置）
    pub fp: u64,
}

/// 编译图表配置；`x` 为空时默认用接收时间。
///
/// x/y 是**单表达式**，没有"第 N 步"这个概念：错误统一走 [`ChartError`]，
/// 只保留「哪一轴 + 第几列」，避免把管道的步骤编号显示给用户。
pub fn compile_chart(view: &ChartView) -> Result<CompiledChart, ChartError> {
    let x_source = if view.x.trim().is_empty() {
        "rx.received_at"
    } else {
        view.x.trim()
    };
    let y_source = if view.y.trim().is_empty() {
        "float(self)"
    } else {
        view.y.trim()
    };
    let x = compile_chart_expr(x_source).map_err(|error| ChartError {
        axis: ChartAxis::X,
        error,
    })?;
    let y = compile_chart_expr(y_source).map_err(|error| ChartError {
        axis: ChartAxis::Y,
        error,
    })?;
    let window = view.retain_cap();
    let display = view.display_points();
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in x_source.bytes().chain([0u8]).chain(y_source.bytes()) {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    Ok(CompiledChart {
        x,
        y,
        window,
        display,
        fp: hash,
    })
}

/// 编译图表单个轴的表达式。
///
/// 与管道共用同一套解析器与校验（同一张函数表、同样的 `self` / `rx.*` / 下标 / `|>`），
/// 差别只在错误定位：单表达式没有步骤号，所以把 `step` 清空、只留列号。
pub fn compile_chart_expr(source: &str) -> Result<Expr, CompileError> {
    let strip_step = |error: PipelineError| CompileError {
        message: error.message,
        step: None,
        column: Some(error.column),
    };
    let expr = parse::parse_expression(source, 1, 0).map_err(strip_step)?;
    parse::validate_step(&expr, &Default::default(), 1).map_err(strip_step)?;
    Ok(expr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::model::{CHART_RETAIN_MIN, ChartAxis, ChartView, DisplayPipeline};

    fn pipeline(steps: &[&str]) -> DisplayPipeline {
        DisplayPipeline {
            id: "p1".into(),
            name: "测试".into(),
            steps: steps.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn test_compile_ok_and_fingerprint_stable() {
        let store = SecretStore::in_memory();
        let p = pipeline(&["json_parse", "get(\"/a\")"]);
        let first = compile(&p, &store).unwrap();
        let second = compile(&p, &store).unwrap();
        assert_eq!(first.fp, second.fp);
        assert!(first.missing_keys.is_empty());
    }

    #[test]
    fn test_compile_reports_step_and_column() {
        crate::i18n::pin_zh();
        let store = SecretStore::in_memory();
        let error = compile(&pipeline(&["trim", "no_such_fn(1)"]), &store).unwrap_err();
        assert_eq!(error.step, Some(2));
        assert!(error.describe().contains("未知函数"));
    }

    #[test]
    fn test_missing_key_is_recorded_not_fatal() {
        let store = SecretStore::in_memory();
        let p = pipeline(&[
            "sm4_decrypt(key: hex_decode(secret.k), mode: \"ecb\", padding: \"pkcs7\")",
        ]);
        let compiled = compile(&p, &store).unwrap();
        assert_eq!(compiled.missing_keys, vec!["k".to_string()]);
    }

    #[test]
    fn test_fingerprint_changes_with_key_material() {
        let store = SecretStore::in_memory();
        let p = pipeline(&[
            "sm4_decrypt(key: hex_decode(secret.k), mode: \"ecb\", padding: \"pkcs7\")",
        ]);
        let before = compile(&p, &store).unwrap().fp;
        store.set("k", "00112233445566778899aabbccddeeff").unwrap();
        let after = compile(&p, &store).unwrap().fp;
        assert_ne!(before, after, "换密钥必须换指纹");
    }

    #[test]
    fn test_compile_chart_defaults() {
        let chart = compile_chart(&ChartView::default()).unwrap();
        assert_eq!(chart.window, CHART_RETAIN_MIN);
        assert_eq!(chart.display, 50);
        assert!(chart.fp != 0);
    }

    /// 单表达式口径：错误只报列号，不出现管道的「第 1 步」
    #[test]
    fn test_chart_error_reports_axis_and_column_only() {
        crate::i18n::pin_zh();
        let view = ChartView {
            y: "float(self.a)".into(),
            ..ChartView::default()
        };
        let error = compile_chart(&view).unwrap_err();
        assert_eq!(error.axis, ChartAxis::Y);
        let text = error.describe();
        assert!(text.starts_with("纵轴 第 "), "{}", text);
        assert!(!text.contains("步"), "{}", text);
        assert!(text.contains("不支持成员访问"), "{}", text);
    }

    /// 横轴写错时必须指到横轴
    #[test]
    fn test_chart_error_marks_x_axis() {
        crate::i18n::pin_zh();
        let view = ChartView {
            x: "rx.nope".into(),
            ..ChartView::default()
        };
        let error = compile_chart(&view).unwrap_err();
        assert_eq!(error.axis, ChartAxis::X);
        assert!(
            error.describe().starts_with("横轴 "),
            "{}",
            error.describe()
        );
    }

    /// 图表与管道同一套语言：取字段写法必须能编译
    #[test]
    fn test_chart_expr_accepts_json_index() {
        assert!(compile_chart_expr("float(json_parse[\"a\"])").is_ok());
        assert!(compile_chart_expr("float(json_parse[\"data\"][\"temp\"])").is_ok());
    }
}
