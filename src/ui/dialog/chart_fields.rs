// 图表字段选择器：把「不用手写表达式」落成可点选的插入项
//
// 字段列表只来自一条真实报文（该 tab 最近一条接收消息的主值）：
// 主值就是图表求值时的 `self`，所以这里生成的写法对「有管道 / 无管道」都成立。
//
// 与管道共用同一套语言（同一张函数表），本文件只负责"把表达式拼出来 + 画浮层"。

use std::borrow::Cow;
use std::sync::Arc;

use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{StyledExt as _, Theme};
use gpui_kit::*;
use rust_i18n::t;
use serde_json::Value as Json;

/// 字段分组最多列多少个 JSON 叶子（再多就靠手写）
const MAX_LEAVES: usize = 20;
/// JSON 嵌套深度上限（超过后不再往下钻，避免大盘报文把列表撑爆）
const MAX_DEPTH: usize = 3;
/// 预览值截断长度
const PREVIEW_LIMIT: usize = 24;

/// 浮层里的一行：展示名 + 说明 + 点击后插入的表达式
#[derive(Clone)]
pub struct ChartFieldItem {
    pub name: String,
    pub description: String,
    pub insert: String,
    /// 插入后光标相对末尾回退几个字符（把光标停进括号里的偏移参数）
    pub cursor_back: usize,
}

impl ChartFieldItem {
    fn new(name: &str, description: String, insert: String) -> Self {
        Self {
            name: name.to_string(),
            description,
            insert,
            cursor_back: 0,
        }
    }

    /// 带偏移参数的访问器：插入完整的 `rx.u16be(0)`，光标落在 `0` 上
    fn with_offset(name: &str, description: String, insert: String) -> Self {
        Self {
            name: name.to_string(),
            description,
            cursor_back: 2,
            insert,
        }
    }
}

/// 一组字段（标题 + 行）；`note` 用于空态说明（没有消息 / 不是 JSON）
pub struct ChartFieldGroup {
    pub title: Cow<'static, str>,
    pub items: Vec<ChartFieldItem>,
    pub note: Option<Cow<'static, str>>,
}

/// JSON 叶子字段：路径段 + 预览值
pub struct JsonLeaf {
    pub path: Vec<String>,
    pub preview: String,
}

/// 收集 JSON 的对象叶子路径（只认对象字段；数组留给文档里的手写写法）
pub fn json_leaves(value: &Json) -> Vec<JsonLeaf> {
    let mut out = Vec::new();
    collect_leaves(value, &mut Vec::new(), &mut out);
    out
}

fn collect_leaves(value: &Json, path: &mut Vec<String>, out: &mut Vec<JsonLeaf>) {
    if out.len() >= MAX_LEAVES {
        return;
    }
    match value {
        Json::Object(map) => {
            if path.len() >= MAX_DEPTH {
                return;
            }
            for (key, child) in map {
                path.push(key.clone());
                collect_leaves(child, path, out);
                path.pop();
                if out.len() >= MAX_LEAVES {
                    return;
                }
            }
        }
        Json::Array(_) => {
            // 数组需要下标取值，期一不生成；写 `json_parse["a"][0]` 即可
        }
        other => {
            // 顶层就是标量（如整条报文只有一个数字）：没有字段可点，用 float(self)
            if !path.is_empty() {
                out.push(JsonLeaf {
                    path: path.clone(),
                    preview: preview_text(other),
                });
            }
        }
    }
}

fn preview_text(value: &Json) -> String {
    let text = match value {
        Json::String(text) => text.clone(),
        other => other.to_string(),
    };
    let mut out: String = text.chars().take(PREVIEW_LIMIT).collect();
    if text.chars().count() > PREVIEW_LIMIT {
        out.push('…');
    }
    out
}

/// 路径 → 表达式：`["data","temp"]` → `float(json_parse["data"]["temp"])`
///
/// 统一用 `json_parse[...]`：主值是原始字节时先解析，是管道输出的 JSON 时原样通过，
/// 两种口径下同一个写法都成立。
pub fn field_expression(path: &[String]) -> String {
    let mut expr = String::from("float(json_parse");
    for segment in path {
        expr.push('[');
        // 借用 serde_json 做字面量转义，key 里有引号也不会拼坏
        expr.push_str(&Json::String(segment.clone()).to_string());
        expr.push(']');
    }
    expr.push(')');
    expr
}

/// 组装字段分组；`main` 为最近一条接收消息的主值（None = 没有消息）
pub fn chart_field_groups(main: Option<&Json>) -> Vec<ChartFieldGroup> {
    let mut groups = Vec::new();

    let mut time_items = vec![ChartFieldItem::new(
        "rx.received_at",
        t!("chart_view.desc_received_at").to_string(),
        "rx.received_at".to_string(),
    )];
    time_items.push(ChartFieldItem::new(
        "rx.len",
        t!("chart_view.desc_rx_len").to_string(),
        "rx.len".to_string(),
    ));
    groups.push(ChartFieldGroup {
        title: t!("chart_view.group_time"),
        items: time_items,
        note: None,
    });

    groups.push(ChartFieldGroup {
        title: t!("chart_view.group_value"),
        items: vec![
            ChartFieldItem::new(
                "float(self)",
                t!("chart_view.desc_float_self").to_string(),
                "float(self)".to_string(),
            ),
            ChartFieldItem::new(
                "json_parse",
                t!("chart_view.desc_json_parse").to_string(),
                "json_parse".to_string(),
            ),
        ],
        note: None,
    });

    // 原始字节：偏移全部预填 0，插入后光标停在 0 上，改数字即可
    groups.push(ChartFieldGroup {
        title: t!("chart_view.group_bytes"),
        items: vec![
            ChartFieldItem::with_offset(
                "rx.u8(0)",
                t!("chart_view.desc_u8").to_string(),
                "rx.u8(0)".to_string(),
            ),
            ChartFieldItem::with_offset(
                "rx.u16be(0)",
                t!("chart_view.desc_u16be").to_string(),
                "rx.u16be(0)".to_string(),
            ),
            ChartFieldItem::with_offset(
                "rx.u16le(0)",
                t!("chart_view.desc_u16le").to_string(),
                "rx.u16le(0)".to_string(),
            ),
            ChartFieldItem::with_offset(
                "rx.u32be(0)",
                t!("chart_view.desc_u32be").to_string(),
                "rx.u32be(0)".to_string(),
            ),
            ChartFieldItem::with_offset(
                "rx.i32be(0)",
                t!("chart_view.desc_i32be").to_string(),
                "rx.i32be(0)".to_string(),
            ),
            ChartFieldItem::with_offset(
                "rx.f32be(0)",
                t!("chart_view.desc_f32be").to_string(),
                "rx.f32be(0)".to_string(),
            ),
            ChartFieldItem::with_offset(
                "rx.bit(0)",
                t!("chart_view.desc_bit").to_string(),
                "rx.bit(0)".to_string(),
            ),
            ChartFieldItem::with_offset(
                "rx.bits(0, 4)",
                t!("chart_view.desc_bits").to_string(),
                "rx.bits(0, 4)".to_string(),
            ),
        ],
        note: None,
    });

    let (items, note) = match main {
        None => (Vec::new(), Some(t!("chart_view.picker_no_message"))),
        Some(json) => {
            let leaves = json_leaves(json);
            if leaves.is_empty() {
                (Vec::new(), Some(t!("chart_view.picker_no_json")))
            } else {
                let items = leaves
                    .iter()
                    .map(|leaf| ChartFieldItem {
                        name: leaf.path.join("."),
                        description: leaf.preview.clone(),
                        insert: field_expression(&leaf.path),
                        cursor_back: 0,
                    })
                    .collect();
                (items, None)
            }
        }
    };
    groups.push(ChartFieldGroup {
        title: t!("chart_view.group_json"),
        items,
        note,
    });

    groups
}

/// 常用模板：一键把两栏都填好（x 固定给接收时间，避开"横轴空着是什么"的疑问）
pub struct ChartTemplate {
    pub label_key: &'static str,
    pub x: &'static str,
    pub y: &'static str,
}

pub const CHART_TEMPLATES: &[ChartTemplate] = &[
    ChartTemplate {
        label_key: "chart_view.template_value",
        x: "rx.received_at",
        y: "float(self)",
    },
    ChartTemplate {
        label_key: "chart_view.template_json",
        x: "rx.received_at",
        y: "float(json_parse[\"a\"])",
    },
    ChartTemplate {
        label_key: "chart_view.template_u16",
        x: "rx.received_at",
        y: "rx.u16be(0)",
    },
    ChartTemplate {
        label_key: "chart_view.template_len",
        x: "rx.received_at",
        y: "rx.len",
    },
];

/// 浮层的两个回调类型（避免多处写超长签名）
type DismissHandler = dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static;
type PickHandler = dyn Fn(&ChartFieldItem, &mut Window, &mut App) + 'static;

/// 渲染字段浮层（与「插入变量」同一套 anchored + deferred 模式）
pub fn render_chart_field_picker(
    groups: Vec<ChartFieldGroup>,
    button_bounds: Bounds<Pixels>,
    theme: &Theme,
    on_dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_pick: impl Fn(&ChartFieldItem, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let on_dismiss: Arc<DismissHandler> = Arc::new(on_dismiss);
    let on_pick: Arc<PickHandler> = Arc::new(on_pick);
    let dismiss_handler: Box<DismissHandler> =
        Box::new(move |event, window, cx| on_dismiss(event, window, cx));

    let mut rows: Vec<Div> = Vec::new();
    for group in groups {
        rows.push(
            div()
                .px_3()
                .pt_2()
                .pb_1()
                .text_xs()
                .font_semibold()
                .text_color(theme.muted_foreground)
                .child(group.title.to_string()),
        );
        if let Some(note) = group.note {
            rows.push(
                div()
                    .px_3()
                    .py_1()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(note.to_string()),
            );
        }
        for item in group.items {
            rows.push(render_field_row(item, theme, on_pick.clone()));
        }
    }

    let popup = anchored()
        .anchor(Anchor::TopRight)
        .position(button_bounds.bottom_right())
        .offset(point(px(0.0), px(4.0)))
        .snap_to_window_with_margin(px(8.0))
        .child(
            div()
                .occlude()
                .w(px(320.0))
                .h(px(340.0))
                .flex()
                .flex_col()
                .bg(theme.background)
                .border_1()
                .border_color(theme.border)
                .rounded_md()
                .shadow_lg()
                .overflow_hidden()
                .on_mouse_down_out(dismiss_handler)
                .child(
                    div()
                        .px_3()
                        .py_2()
                        .border_b_1()
                        .border_color(theme.border)
                        .text_xs()
                        .font_semibold()
                        .text_color(theme.foreground)
                        .child(t!("chart_view.picker_title").to_string()),
                )
                .child(
                    div()
                        .flex_1()
                        .overflow_hidden()
                        .child(div().size_full().overflow_y_scrollbar().children(rows)),
                )
                .child(
                    div()
                        .px_3()
                        .py_2()
                        .border_t_1()
                        .border_color(theme.border)
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(t!("chart_view.picker_hint").to_string()),
                ),
        );

    deferred(popup).with_priority(gpui_kit::base::POPUP_PRIORITY)
}

fn render_field_row(item: ChartFieldItem, theme: &Theme, on_pick: Arc<PickHandler>) -> Div {
    let pick_item = item.clone();
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .px_3()
        .py_1p5()
        .cursor_pointer()
        .hover(|d| d.bg(theme.border))
        .child(
            div()
                .text_xs()
                .font_medium()
                .font_family("JetBrains Mono")
                .text_color(theme.primary)
                .child(item.name.clone()),
        )
        .child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(item.description.clone()),
        )
        .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
            on_pick(&pick_item, window, cx);
        })
}

#[cfg(test)]
mod tests {
    // 只导入被测函数：父模块把 gpui_kit 全量 glob 进来了，其中也含名为
    // `test` 的属性宏，`use super::*` 会让内建 `#[test]` 解析成它而无限展开。
    use super::{MAX_LEAVES, field_expression, json_leaves};
    use serde_json::{Value as Json, json};

    fn paths(value: &Json) -> Vec<String> {
        json_leaves(value)
            .iter()
            .map(|leaf| leaf.path.join("."))
            .collect()
    }

    #[test]
    fn test_leaves_flat_object() {
        assert_eq!(paths(&json!({"a": 67})), vec!["a"]);
        assert_eq!(paths(&json!({"a": 1, "b": "x"})), vec!["a", "b"]);
    }

    #[test]
    fn test_leaves_nested_object() {
        assert_eq!(
            paths(&json!({"data": {"temp": 25.5, "unit": "C"}})),
            vec!["data.temp", "data.unit"]
        );
    }

    /// 数组不生成字段（下标取值留在文档里手写），但同级其它字段照常列出
    #[test]
    fn test_leaves_skip_arrays() {
        assert_eq!(paths(&json!({"a": [1, 2], "b": 3})), vec!["b"]);
    }

    /// 顶层就是标量：没有字段可点，交给 float(self)
    #[test]
    fn test_leaves_root_scalar_is_empty() {
        assert!(paths(&json!(67)).is_empty());
        assert!(paths(&json!("abc")).is_empty());
    }

    #[test]
    fn test_leaves_cap() {
        let mut map = serde_json::Map::new();
        for i in 0..(MAX_LEAVES + 10) {
            map.insert(format!("k{}", i), json!(i));
        }
        assert_eq!(json_leaves(&Json::Object(map)).len(), MAX_LEAVES);
    }

    #[test]
    fn test_field_expression_nested() {
        let path = vec!["data".to_string(), "temp".to_string()];
        assert_eq!(
            field_expression(&path),
            r#"float(json_parse["data"]["temp"])"#
        );
    }

    /// key 里有引号也必须转义成合法字面量
    #[test]
    fn test_field_expression_escapes_quotes() {
        let path = vec![r#"a"b"#.to_string()];
        assert_eq!(field_expression(&path), r#"float(json_parse["a\"b"])"#);
    }
}
