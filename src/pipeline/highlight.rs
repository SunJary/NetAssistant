// 管道语法高亮（轻量词法，不引依赖）
//
// 只做**展示**：函数名、字符串、数字、命名参数、`rx.*`、注释。
// 语义校验（未知函数 / 参数个数 / 算法能力）仍由 `store::compile` 负责，
// 错误定位走编辑器的 diagnostics（波浪下划线），这里不重复判断。

use std::ops::Range;
use std::rc::Rc;

use gpui_kit::base::input::{
    EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter,
    InputHighlighterFactory, Rope,
};
use gpui_kit::{Context, HighlightStyle, SharedString, Window};

/// 注册到编辑器的高亮语言名（`EditorState::language`）
pub const LANGUAGE: &str = "pipeline";

/// 单次高亮的最大文本长度：超过就不再着色，避免大文档拖慢输入
const MAX_HIGHLIGHT_BYTES: usize = 64 * 1024;

/// 构造高亮器工厂（只认 `pipeline`，其它语言交给默认实现）
pub fn factory() -> InputHighlighterFactory {
    Rc::new(|language: &str| {
        if language == LANGUAGE {
            Some(Box::new(PipelineHighlighter::default()) as Box<dyn InputHighlighter>)
        } else {
            None
        }
    })
}

/// 管道高亮器：整篇重新词法分析（文档很小，增量收益不明显）
#[derive(Default)]
pub struct PipelineHighlighter {
    highlights: Vec<(Range<usize>, &'static str)>,
}

impl InputHighlighter for PipelineHighlighter {
    fn language(&self) -> SharedString {
        LANGUAGE.into()
    }

    fn update(
        &mut self,
        _edit: Option<InputEdit>,
        text: &Rope,
        _folding: bool,
        _window: &mut Window,
        _cx: &mut Context<EditorState>,
    ) {
        if text.len() <= MAX_HIGHLIGHT_BYTES {
            self.highlights = tokenize(&text.to_string());
        } else {
            self.highlights.clear();
        }
    }

    fn styles(
        &self,
        range: &Range<usize>,
        resolver: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        resolve(&self.highlights, range, resolver)
    }

    fn fold_ranges(&self, _text: &Rope) -> Vec<FoldRange> {
        // 管道一行一步，没有可折叠结构（编辑器也关掉了折叠）
        Vec::new()
    }
}

/// 把词法结果转成覆盖 `range` 的样式片段（空档补默认样式）
fn resolve(
    highlights: &[(Range<usize>, &'static str)],
    range: &Range<usize>,
    resolver: &dyn HighlightStyleResolver,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let first = highlights.partition_point(|(highlight, _)| highlight.end <= range.start);
    let mut runs = Vec::new();
    let mut cursor = range.start;
    for (highlight, name) in &highlights[first..] {
        if highlight.start >= range.end {
            break;
        }
        let start = highlight.start.max(range.start);
        let end = highlight.end.min(range.end);
        if start >= end || end <= cursor {
            continue;
        }
        if cursor < start {
            runs.push((cursor..start, HighlightStyle::default()));
        }
        runs.push((start..end, resolver.style(name).unwrap_or_default()));
        cursor = end;
    }
    if cursor < range.end {
        runs.push((cursor..range.end, HighlightStyle::default()));
    }
    runs
}

/// 词法分析整篇文本，返回按字节排序、互不重叠的高亮区间
pub fn tokenize(text: &str) -> Vec<(Range<usize>, &'static str)> {
    let mut out = Vec::new();
    let mut line_start = 0usize;
    for line in text.split('\n') {
        lex_line(line, line_start, &mut out);
        line_start += line.len() + 1;
    }
    out
}

fn lex_line(line: &str, base: usize, out: &mut Vec<(Range<usize>, &'static str)>) {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let byte = bytes[i];
        if byte.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // 注释：`#` 或 `//` 到行尾
        if byte == b'#' || (byte == b'/' && bytes.get(i + 1) == Some(&b'/')) {
            out.push((base + i..base + line.len(), "comment"));
            break;
        }
        // 字符串：双引号，支持反斜杠转义；未闭合时到行尾
        if byte == b'"' {
            let start = i;
            i += 1;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' => i = (i + 2).min(bytes.len()),
                    b'"' => {
                        i += 1;
                        break;
                    }
                    _ => i += 1,
                }
            }
            out.push((base + start..base + i, "string"));
            continue;
        }
        // 数字：整数或小数
        if byte.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            out.push((base + start..base + i, "number"));
            continue;
        }
        // 标识符：关键字 / 函数 / 命名参数 / rx.* / secret.*
        if byte.is_ascii_alphabetic() || byte == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            // `rx.data` / `secret.mk` 连成一个整体
            if (word == "rx" || word == "secret") && bytes.get(i) == Some(&b'.') {
                let mut end = i + 1;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
                {
                    end += 1;
                }
                if end > i + 1 {
                    out.push((base + start..base + end, "variable.special"));
                    i = end;
                    continue;
                }
            }
            if let Some(kind) = classify(line, start, i, word) {
                out.push((base + start..base + i, kind));
            }
            continue;
        }
        i += 1;
    }
}

/// 标识符分类：关键字优先，其次函数（含裸函数名），最后命名参数
fn classify(line: &str, start: usize, end: usize, word: &str) -> Option<&'static str> {
    let _ = start;
    match word {
        "let" | "true" | "false" | "null" => return Some("keyword"),
        "self" => return Some("variable.special"),
        _ => {}
    }
    let rest = &line[end..];
    // 命名参数：`name:` 且不是 `::`
    if rest.starts_with(':') && !rest.starts_with("::") {
        return Some("property");
    }
    if rest.starts_with('(') {
        return Some("function");
    }
    if super::registry::FUNCTIONS
        .iter()
        .any(|spec| spec.name == word)
    {
        return Some("function");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::tokenize;

    fn kinds(text: &str) -> Vec<(&str, &'static str)> {
        tokenize(text)
            .into_iter()
            .map(|(range, kind)| (&text[range], kind))
            .collect()
    }

    #[test]
    fn 函数与命名参数与字符串分别着色() {
        let text = r#"aes_decrypt(key: secret.k1, mode: "ecb")"#;
        assert_eq!(
            kinds(text),
            vec![
                ("aes_decrypt", "function"),
                ("key", "property"),
                ("secret.k1", "variable.special"),
                ("mode", "property"),
                ("\"ecb\"", "string"),
            ]
        );
    }

    #[test]
    fn 裸函数名也按函数着色() {
        assert_eq!(kinds("json_parse"), vec![("json_parse", "function")]);
        assert_eq!(kinds("unknown_fn"), Vec::new());
    }

    #[test]
    fn 关键字与数字与变量() {
        assert_eq!(
            kinds("let n = 12"),
            vec![("let", "keyword"), ("12", "number")]
        );
        assert_eq!(kinds("true"), vec![("true", "keyword")]);
    }

    #[test]
    fn rx_成员连成一个整体() {
        assert_eq!(
            kinds("rx.received_at"),
            vec![("rx.received_at", "variable.special")]
        );
        assert_eq!(kinds("self"), vec![("self", "variable.special")]);
    }

    #[test]
    fn 注释与字符串转义() {
        assert_eq!(kinds("# 说明"), vec![("# 说明", "comment")]);
        assert_eq!(kinds("// 说明"), vec![("// 说明", "comment")]);
        assert_eq!(kinds(r#""a\"b""#), vec![(r#""a\"b""#, "string")]);
    }

    #[test]
    fn 多行偏移保持正确() {
        let text = "json_parse\nbase64_encode()";
        let ranges = tokenize(text);
        assert_eq!(ranges.len(), 2);
        assert_eq!(&text[ranges[0].0.clone()], "json_parse");
        assert_eq!(&text[ranges[1].0.clone()], "base64_encode");
    }
}
