use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Disableable as _;
use gpui_kit::component::Icon;
use gpui_kit::component::IconName;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::Theme;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::clipboard::Clipboard;
use gpui_kit::component::input::{Editor, EditorState, Input, InputState};
use gpui_kit::component::native_menu::NativeMenu;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gpui_kit::base::{ElementExt as _, SelectableText};
use rust_i18n::t;

use crate::app::{FileHashJob, JsonPane, JsonSplitDrag, NetAssistantApp};
use crate::core::random::{CharsetOptions, RandomError, RandomKind, RandomRow, RowLabel};
use crate::core::toolbox::{
    SelectionTool, ToolCategory, compute_tool, resolve_tools, selection_tools,
};
use crate::core::toolbox_extra::{
    FILE_HASH_ALGOS, RelativeTime, base64_decode, base64_encode, file_hash_algo, format_file_size,
    hash_md5, hash_sha1, hash_sha224, hash_sha256, hash_sha384, hash_sha512, json_minify,
    json_pretty, now_local_string, now_millis_string, parse_time_input, url_decode, url_encode,
};
use chrono::Weekday;

use crate::custom_icons::CustomIconName;

/// 工具箱多行编辑器右键菜单：剪切 / 复制 / 粘贴 / 全选（干净四项，复用组件标准编辑 action）。
///
/// 粘贴在剪贴板无文本时置灰；剪切/复制/全选恒亮（无选区/空内容时为安全 no-op），
/// 与 InputWithMode 自绘菜单的置灰策略一致。菜单在右键时才构建，读到的是当下剪贴板。
fn editor_context_menu_builder() -> impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu {
    |menu, _window, cx| {
        let clipboard_has_text = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .is_some_and(|text| !text.is_empty());
        menu.menu_with_disabled(
            t!("input_mode.cut").to_string(),
            false,
            Box::new(gpui_kit::base::input::Cut),
        )
        .menu_with_disabled(
            t!("input_mode.copy").to_string(),
            false,
            Box::new(gpui_kit::base::input::Copy),
        )
        .menu_with_disabled(
            t!("input_mode.paste").to_string(),
            !clipboard_has_text,
            Box::new(gpui_kit::base::input::Paste),
        )
        .menu(
            t!("input_mode.select_all").to_string(),
            Box::new(gpui_kit::base::input::SelectAll),
        )
    }
}

/// JSON 块两栏布局常量（分栏渲染与拖拽换算共用，保持同一口径）
/// 分隔条宽度（px）
const JSON_DIVIDER_W: f32 = 10.0;
/// 两栏之间的间距（px），与 `.gap_1p5()` 一致
const JSON_COL_GAP: f32 = 6.0;
/// 聚焦态折叠栏（缩略条）宽度（px）
const JSON_STRIP_W: f32 = 72.0;
/// 双栏时单栏最小宽度（px）：低于该宽度标题行（英文「Output/Pretty/Minify」+
/// 复制/聚焦按钮）会挤出栏外，拖拽被卡在此处
const JSON_PANE_MIN_PX: f32 = 240.0;
/// 拖拽越过最小宽度继续缩小到该阈值内并松手：吸附折叠为缩略条
const JSON_SNAP_PX: f32 = 100.0;
/// 双栏比例上限与下限
const JSON_SPLIT_MIN: f32 = 0.2;
const JSON_SPLIT_MAX: f32 = 0.8;
/// 双栏默认比例（双击分隔条复位到此值）
const JSON_SPLIT_DEFAULT: f32 = 0.5;

/// 把「左栏意图宽度（px）」夹到合法区间：比例 20%–80% 且每栏不窄于
/// `JSON_PANE_MIN_PX`（可用宽度不足 2×最小值时退化为对半分）。返回左栏占比。
fn clamp_json_split(usable_px: f32, desired_left_px: f32) -> f32 {
    if usable_px <= 1.0 {
        return JSON_SPLIT_DEFAULT;
    }
    let half = usable_px * 0.5;
    let min_pane = JSON_PANE_MIN_PX.min(half);
    let min_left = (usable_px * JSON_SPLIT_MIN).max(min_pane);
    let max_left = (usable_px * JSON_SPLIT_MAX).min(usable_px - min_pane).max(min_left);
    let left = desired_left_px.clamp(min_left, max_left);
    (left / usable_px).clamp(JSON_SPLIT_MIN, JSON_SPLIT_MAX)
}

/// 工具箱标签页：左侧分组导航（纯切换，无「全部」聚合页）+ 右侧工具块工作区。
///
/// 工具块统一模型：标题（含输入模式徽标）+ 输入框 + 输出行（名称 + 值 + 复制）。
/// 转换/校验组复用 `core/toolbox.rs` 注册表（`resolve_tools` / `compute_tool`）；
/// 时间/JSON/编码组直接调用 `core/toolbox_extra.rs` 的纯函数。
/// 输出不缓存，render 现算（输入订阅触发重绘）；各组输入框存放在 `app` 上
/// （`toolbox_*_input`），互相独立、随 Tab 常驻保留。
pub struct ToolboxPanel<'a> {
    app: &'a NetAssistantApp,
}

/// 一条输出行的渲染数据
struct OutputRow {
    /// 元素 id（页面内唯一）
    id: &'static str,
    /// 行名称（如算法名）；空串则不渲染名称列
    name: String,
    /// 展示值；`is_error` 时为禁用原因文案
    value: String,
    is_error: bool,
    /// 复制到剪贴板的内容；空串时隐藏复制按钮
    copy_value: String,
    /// 值区域的元素 id；提供时值区域限高并纵向滚动（大输出场景，如 JSON）
    value_id: Option<&'static str>,
    /// 对比哈希命中标记：true → 行高亮并显示「匹配」徽章（仅摘要行参与）
    matched: bool,
}

impl OutputRow {
    /// 空输入占位行（无名称、无复制）
    fn placeholder(id: &'static str) -> Self {
        Self {
            id,
            name: String::new(),
            value: String::new(),
            is_error: false,
            copy_value: String::new(),
            value_id: None,
            matched: false,
        }
    }

    /// 正常结果行（可复制）
    fn result(id: &'static str, name: String, value: String) -> Self {
        Self {
            id,
            name,
            copy_value: value.clone(),
            value,
            is_error: false,
            value_id: None,
            matched: false,
        }
    }

    /// 禁用行：值位置展示禁用原因，不可复制
    fn error(id: &'static str, name: String, reason_key: &'static str) -> Self {
        Self {
            id,
            name,
            value: t!(reason_key).to_string(),
            is_error: true,
            copy_value: String::new(),
            value_id: None,
            matched: false,
        }
    }

    /// 标记为对比命中（与下方摘要逐行比对时使用）
    fn with_matched(mut self) -> Self {
        self.matched = true;
        self
    }
}

/// 哈希比对归一化：trim + 转小写 + 去除空白与「:」分隔符（容错 `AB:CD:…`、大写等粘贴格式）
fn normalize_hash(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ':')
        .collect()
}

/// 按 id 从注册表取静态工具描述（预置 id 均为编译期常量）
fn find_tool(id: &'static str) -> &'static SelectionTool {
    selection_tools()
        .iter()
        .find(|tool| tool.id == id)
        .expect("core/toolbox 注册表缺少预置工具")
}

impl<'a> ToolboxPanel<'a> {
    pub fn new(app: &'a NetAssistantApp) -> Self {
        Self { app }
    }

    pub fn render(self, cx: &mut Context<NetAssistantApp>) -> impl IntoElement {
        let theme = cx.theme().clone();

        div()
            .flex()
            .flex_1()
            .min_h_0()
            .bg(theme.background)
            .child(self.render_nav(cx))
            .child(self.render_workspace(cx))
    }

    /// 左侧分组导航：点击纯切换（无「全部」聚合页），选中组高亮
    fn render_nav(&self, cx: &mut Context<NetAssistantApp>) -> impl IntoElement {
        let theme = cx.theme().clone();

        let mut nav = div()
            .id("toolbox-nav")
            .w_40()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .overflow_y_scrollbar()
            .bg(theme.secondary)
            .border_r_1()
            .border_color(theme.border);

        for (category, title_key, nav_id) in [
            (
                ToolCategory::Convert,
                "toolbox.category_convert",
                "toolbox-nav-convert",
            ),
            (
                ToolCategory::Checksum,
                "toolbox.category_checksum",
                "toolbox-nav-checksum",
            ),
            (
                ToolCategory::Hash,
                "toolbox.category_hash",
                "toolbox-nav-hash",
            ),
            (
                ToolCategory::Time,
                "toolbox.category_time",
                "toolbox-nav-time",
            ),
            (
                ToolCategory::Json,
                "toolbox.category_json",
                "toolbox-nav-json",
            ),
            (
                ToolCategory::Encoding,
                "toolbox.category_encoding",
                "toolbox-nav-encoding",
            ),
            (
                ToolCategory::Random,
                "toolbox.category_random",
                "toolbox-nav-random",
            ),
        ] {
            let is_active = self.app.toolbox_active_group == category;
            nav = nav.child(
                div()
                    .id(nav_id)
                    .px_2()
                    .py_1p5()
                    .rounded_md()
                    .cursor_pointer()
                    .text_sm()
                    .when(is_active, |item| {
                        item.bg(theme.primary)
                            .text_color(theme.primary_foreground)
                            .font_medium()
                    })
                    .when(!is_active, |item| {
                        item.text_color(theme.foreground)
                            .hover(|style| style.bg(theme.border))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            move |app: &mut NetAssistantApp,
                                  _event: &MouseDownEvent,
                                  _window: &mut Window,
                                  cx: &mut Context<NetAssistantApp>| {
                                // 纯切换分组；各组输入互相独立，切换后内容保留
                                app.toolbox_active_group = category;
                                cx.notify();
                            },
                        ),
                    )
                    .child(t!(title_key).to_string()),
            );
        }
        nav
    }

    /// 右侧工作区：当前组的工具块集合。
    ///
    /// JSON / 随机组独占视口高度（结果区撑满剩余空间并在块内滚动），
    /// 其余组保持整页纵向滚动。
    fn render_workspace(&self, cx: &mut Context<NetAssistantApp>) -> AnyElement {
        if matches!(
            self.app.toolbox_active_group,
            ToolCategory::Json | ToolCategory::Random
        ) {
            let workspace = div()
                .id("toolbox-workspace")
                .flex_1()
                .min_h_0()
                .min_w_0()
                .flex()
                .flex_col()
                .p_4()
                .overflow_hidden();
            return match self.app.toolbox_active_group {
                ToolCategory::Json => workspace
                    .child(self.render_json_block(cx))
                    .into_any_element(),
                _ => workspace
                    .child(self.render_random_block(cx))
                    .into_any_element(),
            };
        }

        let mut workspace = div()
            .id("toolbox-workspace")
            .flex_1()
            .min_h_0()
            .min_w_0() // 防止块内长内容把工作区撑出可视区（复制按钮被顶出屏幕）
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .overflow_y_scrollbar();

        match self.app.toolbox_active_group {
            ToolCategory::Convert => {
                // 两个独立输入的块：文本→Hex、Hex→文本（无方向歧义）
                workspace = workspace
                    .child(Self::render_convert_block(
                        find_tool("to_hex"),
                        &self.app.toolbox_convert_text_input,
                        cx,
                    ))
                    .child(Self::render_convert_block(
                        find_tool("to_text"),
                        &self.app.toolbox_convert_hex_input,
                        cx,
                    ));
            }
            ToolCategory::Checksum => {
                workspace = workspace.child(self.render_checksum_block(cx));
            }
            ToolCategory::Hash => {
                // 单输入块：摘要六行 + 分组小标题下的密码哈希三行（KDF 走缓存）
                workspace = workspace.child(self.render_hash_block(cx));
            }
            ToolCategory::Time => {
                // 双块布局（参考 tool.lu）：①时间戳→日期 ②日期→时间戳，两块输入
                // 默认预填当前时刻，块头「填入当前」随时刷新
                workspace = workspace
                    .child(self.render_ts_to_date_block(cx))
                    .child(self.render_date_to_ts_block(cx));
            }
            ToolCategory::Json => {}
            ToolCategory::Encoding => {
                // 两个独立输入的块：Base64 编解码、URL 编解码（各一块）
                workspace = workspace
                    .child(self.render_base64_block(cx))
                    .child(self.render_url_block(cx));
            }
            ToolCategory::Random => {}
        }
        workspace.into_any_element()
    }

    /// 转换组工具块：单输入单输出（文本↔Hex 各一块，方向由注册表决定）
    fn render_convert_block(
        tool: &'static SelectionTool,
        input_state: &Entity<EditorState>,
        cx: &Context<NetAssistantApp>,
    ) -> Div {
        let source = input_state.read(cx).value().to_string();
        let mode = tool.modes.first().copied().unwrap_or("text");

        let rows = if source.trim().is_empty() {
            vec![OutputRow::placeholder(tool.id)]
        } else {
            match resolve_tools(mode, &source, tool.category)
                .into_iter()
                .find(|state| state.tool.id == tool.id)
            {
                Some(state) if state.enabled => vec![OutputRow::result(
                    tool.id,
                    t!("toolbox.result").to_string(),
                    compute_tool(state.tool, &source),
                )],
                Some(state) => vec![OutputRow::error(
                    tool.id,
                    t!("toolbox.result").to_string(),
                    state.disabled_reason.unwrap_or("input_mode.hex_invalid"),
                )],
                None => vec![OutputRow::placeholder(tool.id)],
            }
        };

        Self::render_block(
            t!(tool.label_key).to_string(),
            mode,
            Self::editor_area(input_state, cx),
            rows,
            None,
            None,
            None,
            cx,
        )
    }

    /// 校验组工具块：hex 输入 → 六种算法即时输出（一输入多结果行）
    fn render_checksum_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        let input_state = &self.app.toolbox_checksum_input;
        let source = input_state.read(cx).value().to_string();
        let states = resolve_tools("hex", &source, ToolCategory::Checksum);

        // 可用性只取决于输入本身（与算法无关）：空输入给占位，整体非法给单条
        // 错误行（六行重复原因无意义），合法则六个算法各一行结果
        let rows = if source.trim().is_empty() {
            vec![OutputRow::placeholder("checksum")]
        } else if let Some(bad) = states.iter().find(|state| !state.enabled) {
            vec![OutputRow::error(
                "checksum",
                String::new(),
                bad.disabled_reason.unwrap_or("input_mode.hex_invalid"),
            )]
        } else {
            states
                .iter()
                .map(|state| {
                    OutputRow::result(
                        state.tool.id,
                        t!(state.tool.label_key).to_string(),
                        compute_tool(state.tool, &source),
                    )
                })
                .collect()
        };

        Self::render_block(
            t!("toolbox.checksum_title").to_string(),
            "hex",
            Self::editor_area(input_state, cx),
            rows,
            None,
            None,
            None,
            cx,
        )
    }

    /// 哈希组工具块：按源分流（active=文件模式「文件条 + 算法 chips + 已选算法摘要行」；
    /// 其余=文本模式「单输入 → 摘要六行 + 密码哈希三行」）
    fn render_hash_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        match &self.app.toolbox_file_hash {
            Some(job) if job.active => self.render_hash_file_block(job, cx),
            _ => self.render_hash_text_block(cx),
        }
    }

    /// Hash 块头模式分段切换 [文本|文件]（互斥高亮；JSON 块 美化|压缩 同款交互）
    fn hash_mode_switch(&self, file_active: bool, cx: &Context<NetAssistantApp>) -> AnyElement {
        let theme = cx.theme().clone();

        let segment = |id: &'static str, on: bool| {
            div()
                .id(id)
                .cursor_pointer()
                .px_2()
                .py_0p5()
                .text_xs()
                .font_medium()
                .text_color(if on {
                    theme.primary
                } else {
                    theme.muted_foreground
                })
                .when(on, |seg| seg.bg(theme.primary.opacity(0.1)))
                .hover(|style| style.text_color(theme.primary))
        };

        div()
            .flex()
            .items_center()
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .overflow_hidden()
            .child(
                segment("hash-mode-text", !file_active)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            |app: &mut NetAssistantApp,
                             _event: &MouseDownEvent,
                             window: &mut Window,
                             cx: &mut Context<NetAssistantApp>| {
                                app.hide_hash_file(window, cx);
                            },
                        ),
                    )
                    .child(t!("toolbox.mode_text").to_string()),
            )
            .child(div().w(px(1.0)).h(px(16.0)).bg(theme.border))
            .child(
                segment("hash-mode-file", file_active)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            |app: &mut NetAssistantApp,
                             _event: &MouseDownEvent,
                             window: &mut Window,
                             cx: &mut Context<NetAssistantApp>| {
                                app.on_hash_file_button(window, cx);
                            },
                        ),
                    )
                    .child(t!("toolbox.hash_file_button").to_string()),
            )
            .into_any_element()
    }

    /// Hash 块文本模式：单输入 → 摘要 6 行 + 密码哈希 3 行（原行为）
    fn render_hash_text_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        let input_state = &self.app.toolbox_hash_input;
        let source = input_state.read(cx).value().to_string();

        // 对比哈希值：归一化后与摘要行逐行比对（密码哈希行因随机盐不参与）
        let compare_target = normalize_hash(
            &self
                .app
                .toolbox_hash_compare_input
                .read(cx)
                .value()
                .to_string(),
        );

        // 哈希对任意输入都有合法结果，无禁用态；KDF 三行读缓存（随机盐只在输入
        // 变化时由后台重新生成，见 app.rs 订阅），后台计算完成前（缓存与当前输入
        // 不一致的窗口期）不渲染该组
        let mut rows = Vec::new();
        let mut mid_header = None;
        if source.trim().is_empty() {
            rows.push(OutputRow::placeholder("hash"));
        } else {
            rows.extend([
                OutputRow::result("hash-md5", "MD5".to_string(), hash_md5(&source)),
                OutputRow::result("hash-sha1", "SHA-1".to_string(), hash_sha1(&source)),
                OutputRow::result("hash-sha224", "SHA-224".to_string(), hash_sha224(&source)),
                OutputRow::result("hash-sha256", "SHA-256".to_string(), hash_sha256(&source)),
                OutputRow::result("hash-sha384", "SHA-384".to_string(), hash_sha384(&source)),
                OutputRow::result("hash-sha512", "SHA-512".to_string(), hash_sha512(&source)),
            ]);
            if !compare_target.is_empty() {
                rows = rows
                    .into_iter()
                    .map(|row| {
                        if normalize_hash(&row.value) == compare_target {
                            row.with_matched()
                        } else {
                            row
                        }
                    })
                    .collect();
            }
            // id/名称与 app.rs 订阅中的生成顺序一一对应
            let metas = [
                ("passhash-bcrypt", "bcrypt"),
                ("passhash-argon2id", "Argon2id"),
                ("passhash-pbkdf2", "PBKDF2-SHA256"),
            ];
            if let Some((cached_source, results)) = &self.app.toolbox_kdf_cache {
                if cached_source == &source {
                    mid_header = Some((rows.len(), t!("toolbox.passhash_group").to_string()));
                    rows.extend(
                        metas
                            .iter()
                            .zip(results.iter())
                            .map(|((id, name), result)| match result {
                                Ok(value) => OutputRow::result(id, name.to_string(), value.clone()),
                                Err(()) => OutputRow::error(
                                    id,
                                    name.to_string(),
                                    "toolbox.passhash_failed",
                                ),
                            }),
                    );
                }
            }
        }

        // 对比输入框：源文本下方、摘要行上方（放大镜图标 + 单行输入）
        let theme = cx.theme().clone();
        let compare_extra = Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .h(px(36.0))
                .w_full()
                .px_2()
                .bg(theme.background)
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .child(
                    Icon::new(IconName::Search)
                        .size_3()
                        .text_color(theme.muted_foreground),
                )
                .child(
                    Input::new(&self.app.toolbox_hash_compare_input)
                        .cleanable(true)
                        .w_full()
                        .h_full()
                        .font_family("JetBrains Mono")
                        .bg(theme.background)
                        .border_0(),
                )
                .into_any_element(),
        );

        Self::render_block(
            t!("toolbox.hash_title").to_string(),
            "text",
            Self::editor_area(input_state, cx),
            rows,
            mid_header,
            Some(self.hash_mode_switch(false, cx)),
            compare_extra,
            cx,
        )
    }

    /// Hash 块文件模式：文件条（名称+大小+✕ 移除）+ 算法 chips +
    /// 已选算法摘要行（对比联动、复制复用统一行骨架；KDF 组不适用隐藏）
    fn render_hash_file_block(&self, job: &FileHashJob, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();

        // 对比哈希值：归一化后与文件摘要行逐行比对
        let compare_target = normalize_hash(
            &self
                .app
                .toolbox_hash_compare_input
                .read(cx)
                .value()
                .to_string(),
        );

        // 行区：已选算法按 FILE_HASH_ALGOS 序；完成 → 值行（含对比命中），
        // 补算中 → 「计算中…」行；读取失败 → 单条 error 行展示 OS 原因
        let mut rows = Vec::new();
        if let Some(err) = &job.error {
            rows.push(OutputRow {
                id: "hash-file-error",
                name: String::new(),
                value: format!("{}（{}）", t!("toolbox.hash_file_failed"), err),
                is_error: true,
                copy_value: String::new(),
                value_id: None,
                matched: false,
            });
        } else {
            for id in &job.selected {
                let Some(algo) = file_hash_algo(id) else {
                    continue;
                };
                let row_id: &'static str = match *id {
                    "md5" => "hash-file-md5",
                    "sha1" => "hash-file-sha1",
                    "sha224" => "hash-file-sha224",
                    "sha256" => "hash-file-sha256",
                    "sha384" => "hash-file-sha384",
                    _ => "hash-file-sha512",
                };
                if let Some(hex) = job.done.get(id) {
                    let mut row = OutputRow::result(row_id, algo.label.to_string(), hex.clone());
                    if !compare_target.is_empty() && normalize_hash(hex) == compare_target {
                        row = row.with_matched();
                    }
                    rows.push(row);
                } else if job.computing.contains(id) {
                    rows.push(OutputRow {
                        id: row_id,
                        name: algo.label.to_string(),
                        value: t!("toolbox.hash_file_pending").to_string(),
                        is_error: false,
                        copy_value: String::new(),
                        value_id: None,
                        matched: false,
                    });
                }
            }
        }

        // 文件条：文件图标 + 名称（超长截断）+ 大小 + ✕ 移除（回文本模式）
        let filebar = div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(36.0))
            .w_full()
            .px_2()
            .bg(theme.background)
            .rounded_md()
            .border_1()
            .border_color(if job.error.is_some() {
                theme.danger
            } else {
                theme.primary
            })
            .child(
                Icon::new(CustomIconName::File)
                    .size_3()
                    .text_color(if job.error.is_some() {
                        theme.danger
                    } else {
                        theme.primary
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_sm()
                    .text_color(theme.foreground)
                    .child(job.file_name.clone()),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format_file_size(job.size_bytes)),
            )
            .child(
                div()
                    .id("hash-file-clear")
                    .cursor_pointer()
                    .flex_shrink_0()
                    .px_1p5()
                    .py_0p5()
                    .rounded_sm()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .hover(|style| style.text_color(theme.danger))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            |app: &mut NetAssistantApp,
                             _event: &MouseDownEvent,
                             window: &mut Window,
                             cx: &mut Context<NetAssistantApp>| {
                                app.clear_hash_file(window, cx);
                            },
                        ),
                    )
                    .child("✕"),
            );

        // 算法 chips：勾选 = 计算并展示；取消勾选仅隐藏（缓存保留，重勾零成本）
        let chips =
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .flex_wrap()
                .w_full()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(t!("toolbox.hash_file_algos").to_string()),
                )
                .children(FILE_HASH_ALGOS.iter().map(|algo| {
                    let on = job.selected.contains(&algo.id);
                    let algo_id = algo.id;
                    div()
                    .id(SharedString::from(format!("hash-algo-{}", algo.id)))
                    .cursor_pointer()
                    .px_2()
                    .py_0p5()
                    .rounded_full()
                    .text_xs()
                    .font_medium()
                    .text_color(if on { theme.primary } else { theme.muted_foreground })
                    .border_1()
                    .border_color(if on { theme.primary } else { theme.border })
                    .when(on, |chip| chip.bg(theme.primary.opacity(0.1)))
                    .hover(|style| style.border_color(theme.primary).text_color(theme.primary))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app: &mut NetAssistantApp,
                                         _event: &MouseDownEvent,
                                         _window: &mut Window,
                                         cx: &mut Context<NetAssistantApp>| {
                            app.toggle_hash_algo(algo_id, cx);
                        }),
                    )
                    .child(algo.label.to_string())
                }));

        // 对比输入框（与文本模式共用；文件模式支持按长度自动勾选算法）
        let compare_extra = Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .h(px(36.0))
                .w_full()
                .px_2()
                .bg(theme.background)
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .child(
                    Icon::new(IconName::Search)
                        .size_3()
                        .text_color(theme.muted_foreground),
                )
                .child(
                    Input::new(&self.app.toolbox_hash_compare_input)
                        .cleanable(true)
                        .w_full()
                        .h_full()
                        .font_family("JetBrains Mono")
                        .bg(theme.background)
                        .border_0(),
                )
                .into_any_element(),
        );

        // 输入区 = 文件条 + 算法 chips 纵向堆叠（替代文本编辑器）
        let input_area = div()
            .flex()
            .flex_col()
            .gap_1p5()
            .w_full()
            .child(filebar)
            .child(chips)
            .into_any_element();

        Self::render_block(
            t!("toolbox.hash_title").to_string(),
            "file",
            input_area,
            rows,
            None,
            Some(self.hash_mode_switch(true, cx)),
            compare_extra,
            cx,
        )
    }

    /// 时间组块①「时间戳 → 日期」：单行输入（10 位秒 / 13 位毫秒自动识别）→
    /// 本地时间 / UTC 时间两行；块头「填入当前」写入当前毫秒值
    fn render_ts_to_date_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        let input_state = &self.app.toolbox_ts_input;
        let source = input_state.read(cx).value().trim().to_string();

        let rows = if source.is_empty() {
            vec![OutputRow::placeholder("time-ts")]
        } else {
            match parse_time_input(&source) {
                Some(view) => vec![
                    OutputRow::result(
                        "time-local",
                        t!("toolbox.time_local").to_string(),
                        view.local,
                    ),
                    OutputRow::result("time-utc", t!("toolbox.time_utc").to_string(), view.utc),
                ],
                None => vec![OutputRow::error(
                    "time-ts",
                    String::new(),
                    "toolbox.time_invalid",
                )],
            }
        };

        let fill_button = |listener_id: &'static str| {
            let theme = cx.theme().clone();
            div()
                .id(listener_id)
                .px_2()
                .py_1()
                .rounded_md()
                .text_xs()
                .font_medium()
                .cursor_pointer()
                .text_color(theme.primary)
                .border_1()
                .border_color(theme.border)
                .hover(|style| style.bg(theme.border))
        };

        Self::render_single_line_block(
            t!("toolbox.time_ts_to_date").to_string(),
            input_state,
            rows,
            Some(
                fill_button("toolbox-time-fill-ts")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            |app: &mut NetAssistantApp,
                             _event: &MouseDownEvent,
                             window: &mut Window,
                             cx: &mut Context<NetAssistantApp>| {
                                let now = now_millis_string();
                                app.toolbox_ts_input.update(cx, |input, cx| {
                                    input.set_value(now, window, cx);
                                });
                            },
                        ),
                    )
                    .child(t!("toolbox.time_fill_now").to_string())
                    .into_any_element(),
            ),
            cx,
        )
    }

    /// 时间组块②「日期 → 时间戳」：单行输入（多格式日期文本）→ 秒级 / 毫秒级
    /// 两行 + 底部「星期 · 相对时间」小字；块头「填入当前」写入当前本地时间
    fn render_date_to_ts_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let input_state = &self.app.toolbox_date_input;
        let source = input_state.read(cx).value().trim().to_string();

        let rows = if source.is_empty() {
            vec![OutputRow::placeholder("time-date")]
        } else {
            match parse_time_input(&source) {
                Some(view) => vec![
                    OutputRow::result(
                        "time-sec",
                        t!("toolbox.time_ts_sec").to_string(),
                        view.ts_sec,
                    ),
                    OutputRow::result("time-ms", t!("toolbox.time_ts_ms").to_string(), view.ts_ms),
                ],
                None => {
                    vec![OutputRow::error(
                        "time-date",
                        String::new(),
                        "toolbox.time_invalid",
                    )]
                }
            }
        };

        let fill_button = |listener_id: &'static str| {
            let theme = cx.theme().clone();
            div()
                .id(listener_id)
                .px_2()
                .py_1()
                .rounded_md()
                .text_xs()
                .font_medium()
                .cursor_pointer()
                .text_color(theme.primary)
                .border_1()
                .border_color(theme.border)
                .hover(|style| style.bg(theme.border))
        };

        let mut block = Self::render_single_line_block(
            t!("toolbox.time_date_to_ts").to_string(),
            input_state,
            rows,
            Some(
                fill_button("toolbox-time-fill-date")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            |app: &mut NetAssistantApp,
                             _event: &MouseDownEvent,
                             window: &mut Window,
                             cx: &mut Context<NetAssistantApp>| {
                                let now = now_local_string();
                                app.toolbox_date_input.update(cx, |input, cx| {
                                    input.set_value(now, window, cx);
                                });
                            },
                        ),
                    )
                    .child(t!("toolbox.time_fill_now").to_string())
                    .into_any_element(),
            ),
            cx,
        );
        if let Some(view) = parse_time_input(&source) {
            block = block.child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!(
                        "{} · {}",
                        weekday_text(view.weekday),
                        relative_text(view.relative)
                    )),
            );
        }
        block
    }

    /// 时间组单行输入块骨架：与 render_block 同构（标题 + 输入 + 输出行），输入区
    /// 为 36px 高单行 InputState（无模式徽标）；header_extra 渲染在标题行右侧
    /// （「填入当前」按钮）
    fn render_single_line_block(
        title: String,
        input_state: &Entity<InputState>,
        rows: Vec<OutputRow>,
        header_extra: Option<AnyElement>,
        cx: &Context<NetAssistantApp>,
    ) -> Div {
        let theme = cx.theme().clone();

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .font_semibold()
                            .text_color(theme.foreground)
                            .child(title),
                    )
                    .when_some(header_extra, |header, extra| header.child(extra)),
            )
            .child(
                div()
                    .h(px(36.0))
                    .w_full()
                    .bg(theme.background)
                    .rounded_md()
                    .border_1()
                    .border_color(theme.border)
                    .child(
                        Input::new(input_state)
                            .cleanable(true)
                            .w_full()
                            .h_full()
                            .px_2()
                            .font_family("JetBrains Mono")
                            .bg(theme.background)
                            .rounded_md()
                            .border_0(),
                    ),
            )
            .children(
                rows.into_iter()
                    .map(|row| Self::render_output_row(row, &theme).into_any_element()),
            )
    }

    /// JSON 组工具块：全高两栏——左输入、右输出（美化/压缩 chip 切换 + 复制）。
    ///
    /// 分栏交互：
    /// - 双栏：拖动中间分隔条调整左右宽度（比例 20%–80%，每栏不窄于最小栏宽），
    ///   双击分隔条恢复 50/50；拖到最小宽度后继续缩小并松手吸附折叠该栏。
    /// - 聚焦：点任一栏右上角 ⤢ 占满块宽，另一栏折叠为 72px 缩略条，点击缩略条
    ///   或再点按钮 / 按 Esc 恢复双栏。
    /// - 输出正文用 SelectableText：可拖选 / 双击选词，Ctrl/Cmd+C 复制选中文本。
    ///
    /// 解析两级回退：标准 JSON → JSON5 宽松语法（无引号 key / 单引号 / 尾逗号）。
    fn render_json_block(&self, cx: &Context<NetAssistantApp>) -> Stateful<Div> {
        let theme = cx.theme().clone();
        let input_state = &self.app.toolbox_json_input;
        let source = input_state.read(cx).value().to_string();
        let pretty_mode = self.app.toolbox_json_pretty;
        let focus = self.app.toolbox_json_focus;
        let split = self
            .app
            .toolbox_json_split
            .clamp(JSON_SPLIT_MIN, JSON_SPLIT_MAX);

        // 输出即时计算：空 → 占位；非法（含 JSON5 也无法转换）→ 红字报错
        let (output, is_error) = if source.trim().is_empty() {
            (String::new(), false)
        } else {
            match if pretty_mode {
                json_pretty(&source)
            } else {
                json_minify(&source)
            } {
                Some(text) => (text, false),
                None => (t!("toolbox.json_invalid").to_string(), true),
            }
        };
        let copy_value = output.clone();

        // 两栏容器宽度实测（拖拽换算用）：on_prepaint 需挂在 .id() 之前
        let width_entity = cx.entity().clone();
        let prepaint_handler =
            move |bounds: Bounds<Pixels>, _window: &mut Window, cx: &mut App| {
                let width = f32::from(bounds.size.width);
                width_entity.update(cx, |app, _| {
                    app.toolbox_json_cols_width = width;
                });
            };

        let cols = div()
            .on_prepaint(prepaint_handler)
            .id("json-cols")
            .flex()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap_1p5();

        let cols = match focus {
            Some(JsonPane::Input) => cols
                .child(self.json_input_pane(true, cx).flex_1())
                .child(self.json_rail(
                    "json-rail-output",
                    JsonPane::Output,
                    IconName::ChevronLeft,
                    "toolbox.json_expand_output",
                    cx,
                )),
            Some(JsonPane::Output) => cols
                .child(self.json_rail(
                    "json-rail-input",
                    JsonPane::Input,
                    IconName::ChevronRight,
                    "toolbox.json_expand_input",
                    cx,
                ))
                .child(
                    self.json_output_pane(output, is_error, copy_value, pretty_mode, cx)
                        .flex_1(),
                ),
            None => cols
                .child(
                    self.json_input_pane(false, cx)
                        .flex_grow(split)
                        .flex_basis(px(0.0)),
                )
                .child(self.json_divider(cx))
                .child(
                    self.json_output_pane(output, is_error, copy_value, pretty_mode, cx)
                        .flex_grow(1.0 - split)
                        .flex_basis(px(0.0)),
                ),
        };

        div()
            .id("json-block")
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .flex_1()
            .min_h_0()
            // 拖拽分隔条：事件挂在整块上，鼠标移出分隔条后仍能跟随
            .on_mouse_move(cx.listener(
                |app: &mut NetAssistantApp,
                 event: &MouseMoveEvent,
                 _window: &mut Window,
                 cx: &mut Context<NetAssistantApp>| {
                    let Some(drag) = app.toolbox_json_drag else {
                        return;
                    };
                    if event.pressed_button.is_none() {
                        // 鼠标移出窗口后松开收不到 mouse_up，这里兜底结束拖拽（不触发折叠吸附）
                        app.toolbox_json_drag = None;
                        cx.notify();
                        return;
                    }
                    if drag.usable_px <= 1.0 {
                        return;
                    }
                    let dx = f32::from(event.position.x) - drag.start_x;
                    let desired = drag.start_ratio * drag.usable_px + dx;
                    let target = clamp_json_split(drag.usable_px, desired);
                    if let Some(state) = app.toolbox_json_drag.as_mut() {
                        state.desired_left_px = desired;
                    }
                    if (app.toolbox_json_split - target).abs() > 0.0005 {
                        app.toolbox_json_split = target;
                    }
                    cx.notify();
                },
            ))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(
                    |app: &mut NetAssistantApp,
                     _event: &MouseUpEvent,
                     _window: &mut Window,
                     cx: &mut Context<NetAssistantApp>| {
                        let Some(drag) = app.toolbox_json_drag.take() else {
                            return;
                        };
                        if drag.usable_px > 1.0 {
                            if drag.desired_left_px < JSON_SNAP_PX {
                                app.toolbox_json_focus = Some(JsonPane::Output);
                            } else if drag.usable_px - drag.desired_left_px < JSON_SNAP_PX {
                                app.toolbox_json_focus = Some(JsonPane::Input);
                            }
                        }
                        cx.notify();
                    },
                ),
            )
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex_shrink_0()
                    .text_sm()
                    .font_semibold()
                    .text_color(theme.foreground)
                    .child(t!("toolbox.json_title").to_string()),
            )
            .child(cols)
    }

    /// JSON 栏聚焦/恢复按钮：双栏时点它聚焦本栏，聚焦态点它恢复双栏
    fn json_focus_button(
        &self,
        id: &'static str,
        pane: JsonPane,
        cx: &Context<NetAssistantApp>,
    ) -> Stateful<Div> {
        let theme = cx.theme().clone();
        let active = self.app.toolbox_json_focus == Some(pane);
        let (icon, tip_key) = if active {
            (CustomIconName::Minimize2, "toolbox.json_restore_split")
        } else if pane == JsonPane::Input {
            (CustomIconName::Maximize2, "toolbox.json_focus_input")
        } else {
            (CustomIconName::Maximize2, "toolbox.json_focus_output")
        };
        div()
            .id(id)
            .w(px(24.0))
            .h(px(24.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(if active {
                theme.primary
            } else {
                theme.border.opacity(0.0)
            })
            .when(active, |b| b.bg(theme.primary.opacity(0.12)))
            .when(!active, |b| b.hover(|s| s.bg(theme.secondary)))
            .cursor_pointer()
            .text_color(if active {
                theme.primary
            } else {
                theme.muted_foreground
            })
            .tooltip(move |window, cx| {
                Tooltip::new(t!(tip_key).to_string()).build(window, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(
                    move |app: &mut NetAssistantApp,
                          _event: &MouseDownEvent,
                          _window: &mut Window,
                          cx: &mut Context<NetAssistantApp>| {
                        app.toolbox_json_drag = None;
                        app.toolbox_json_focus = if app.toolbox_json_focus == Some(pane) {
                            None
                        } else {
                            Some(pane)
                        };
                        cx.notify();
                    },
                ),
            )
            .child(Icon::new(icon).size(px(14.0)))
    }

    /// 聚焦态折叠栏（缩略条）：只留展开图标 + 栏名 + 提示，不渲染正文与工具，
    /// 点击任意处恢复双栏
    fn json_rail(
        &self,
        id: &'static str,
        pane: JsonPane,
        chevron: IconName,
        expand_key: &'static str,
        cx: &Context<NetAssistantApp>,
    ) -> Stateful<Div> {
        let theme = cx.theme().clone();
        let label_key = if pane == JsonPane::Input {
            "toolbox.json_input"
        } else {
            "toolbox.json_output"
        };
        div()
            .id(id)
            .w(px(JSON_STRIP_W))
            .flex_shrink_0()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary)
            .cursor_pointer()
            .hover(|s| s.bg(theme.border))
            .tooltip(move |window, cx| {
                Tooltip::new(t!(expand_key).to_string()).build(window, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(
                    |app: &mut NetAssistantApp,
                     _event: &MouseDownEvent,
                     _window: &mut Window,
                     cx: &mut Context<NetAssistantApp>| {
                        app.toolbox_json_drag = None;
                        app.toolbox_json_focus = None;
                        cx.notify();
                    },
                ),
            )
            .child(
                Icon::new(chevron)
                    .size(px(14.0))
                    .text_color(theme.muted_foreground),
            )
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(theme.foreground)
                    .child(t!(label_key).to_string()),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(t!("toolbox.json_rail_expand").to_string()),
            )
    }

    /// JSON 左栏（输入）：标题 + 聚焦按钮 + 多行编辑器（全高，带清空按钮）
    fn json_input_pane(&self, focused: bool, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let input_state = &self.app.toolbox_json_input;
        let has_content = !input_state.read(cx).value().is_empty();
        div()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .font_medium()
                            .text_color(theme.muted_foreground)
                            .child(t!("toolbox.json_input").to_string()),
                    )
                    .child(self.json_focus_button("json-focus-input", JsonPane::Input, cx)),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .bg(theme.background)
                    .rounded_md()
                    .border_1()
                    .border_color(if focused { theme.primary } else { theme.border })
                    .child(
                        Editor::new(input_state)
                            .context_menu(editor_context_menu_builder())
                            .w_full()
                            .h_full()
                            .p_2()
                            .font_family("JetBrains Mono")
                            .bg(theme.background)
                            .rounded_md()
                            .border_0(),
                    )
                    .child(
                        Self::editor_clear_button(input_state)
                            .absolute()
                            .top_1()
                            .right_1()
                            .opacity(if has_content { 0.6 } else { 0.25 }),
                    ),
            )
    }

    /// JSON 右栏（输出）：标题 + 美化/压缩 chip + 复制 + 聚焦按钮 + 可选中正文
    fn json_output_pane(
        &self,
        output: String,
        is_error: bool,
        copy_value: String,
        pretty_mode: bool,
        cx: &Context<NetAssistantApp>,
    ) -> Div {
        let theme = cx.theme().clone();

        let chip = |id: &'static str, label: String, active: bool, set_pretty: bool| {
            div()
                .id(id)
                .px_2()
                .py_0p5()
                .rounded_full()
                .text_xs()
                .font_medium()
                .cursor_pointer()
                .border_1()
                .border_color(if active { theme.primary } else { theme.border })
                .when(active, |c| c.bg(theme.primary))
                .text_color(if active {
                    theme.primary_foreground
                } else {
                    theme.muted_foreground
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(
                        move |app: &mut NetAssistantApp,
                              _event: &MouseDownEvent,
                              _window: &mut Window,
                              cx: &mut Context<NetAssistantApp>| {
                            app.toolbox_json_pretty = set_pretty;
                            cx.notify();
                        },
                    ),
                )
                .child(label)
        };

        let body: AnyElement = if output.is_empty() {
            // 空输入占位
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .bg(theme.secondary)
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .p_2()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(t!("toolbox.output_empty").to_string())
                .into_any_element()
        } else if is_error {
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .bg(theme.secondary)
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .p_2()
                .overflow_y_scrollbar()
                .text_sm()
                .font_family("JetBrains Mono")
                .font_medium()
                .text_color(theme.danger)
                .child(output)
                .into_any_element()
        } else {
            // 点击输出区即聚焦（见 NetAssistantApp::toolbox_json_output_focus）：
            // Ctrl/Cmd+C 的 Copy 动作沿 输出区 → Root 派发，复制选中文本
            let focus_handle = self.app.toolbox_json_output_focus.clone();
            div()
                .id("json-output")
                .track_focus(&self.app.toolbox_json_output_focus)
                .on_mouse_down(
                    MouseButton::Left,
                    move |_: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                        window.focus(&focus_handle, cx);
                    },
                )
                .flex_1()
                .min_h_0()
                .w_full()
                .bg(theme.secondary)
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .p_2()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .text_sm()
                        .font_family("JetBrains Mono")
                        .whitespace_normal()
                        .text_color(theme.foreground)
                        .child(
                            SelectableText::new(
                                ElementId::Name("json-output-text".into()),
                                output,
                            )
                            .selection_color(theme.primary.opacity(0.22)),
                        ),
                )
                .into_any_element()
        };

        div()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1p5()
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .font_medium()
                            .text_color(theme.muted_foreground)
                            .child(t!("toolbox.json_output").to_string()),
                    )
                    .child(chip(
                        "json-chip-pretty",
                        t!("input_mode.json_pretty").to_string(),
                        pretty_mode,
                        true,
                    ))
                    .child(chip(
                        "json-chip-minify",
                        t!("input_mode.json_minify").to_string(),
                        !pretty_mode,
                        false,
                    ))
                    .child(div().flex_1())
                    .child(
                        Clipboard::new("json-copy")
                            .value(copy_value)
                            .tooltip(t!("input_mode.copy").to_string()),
                    )
                    .child(self.json_focus_button("json-focus-output", JsonPane::Output, cx)),
            )
            .child(body)
    }

    /// JSON 双栏分隔条：拖动调宽、双击复位；拖到吸附阈值内显示松手折叠提示
    fn json_divider(&self, cx: &Context<NetAssistantApp>) -> Stateful<Div> {
        let theme = cx.theme().clone();
        let dragging = self.app.toolbox_json_drag.is_some();
        let snap_hint: Option<&'static str> =
            self.app.toolbox_json_drag.and_then(|drag| {
                if drag.usable_px <= 1.0 {
                    None
                } else if drag.desired_left_px < JSON_SNAP_PX {
                    Some("toolbox.json_snap_collapse_input")
                } else if drag.usable_px - drag.desired_left_px < JSON_SNAP_PX {
                    Some("toolbox.json_snap_collapse_output")
                } else {
                    None
                }
            });
        div()
            .id("json-divider")
            .relative()
            .w(px(JSON_DIVIDER_W))
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor_col_resize()
            .hover(|s| s.bg(theme.primary.opacity(0.08)))
            .tooltip(|window, cx| {
                Tooltip::new(t!("toolbox.json_divider_tooltip").to_string()).build(window, cx)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(
                    |app: &mut NetAssistantApp,
                     event: &MouseDownEvent,
                     _window: &mut Window,
                     cx: &mut Context<NetAssistantApp>| {
                        if event.click_count == 2 {
                            app.toolbox_json_split = JSON_SPLIT_DEFAULT;
                            app.toolbox_json_drag = None;
                            cx.notify();
                            return;
                        }
                        if app.toolbox_json_focus.is_some() {
                            return;
                        }
                        let usable = (app.toolbox_json_cols_width
                            - JSON_DIVIDER_W
                            - 2.0 * JSON_COL_GAP)
                            .max(1.0);
                        let start_ratio = app
                            .toolbox_json_split
                            .clamp(JSON_SPLIT_MIN, JSON_SPLIT_MAX);
                        app.toolbox_json_drag = Some(JsonSplitDrag {
                            start_x: f32::from(event.position.x),
                            start_ratio,
                            usable_px: usable,
                            desired_left_px: start_ratio * usable,
                        });
                        cx.notify();
                    },
                ),
            )
            .child(
                div()
                    .w(px(4.0))
                    .h(px(if dragging { 44.0 } else { 32.0 }))
                    .rounded_full()
                    .bg(if dragging { theme.primary } else { theme.border }),
            )
            .when_some(snap_hint, |root, key| {
                root.child(
                    div()
                        .absolute()
                        .top(px(14.0))
                        .left(px(-70.0))
                        .w(px(150.0))
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_full()
                                .bg(theme.primary)
                                .text_color(theme.primary_foreground)
                                .text_xs()
                                .font_medium()
                                .child(t!(key).to_string()),
                        ),
                )
            })
    }

    /// 编码组「Base64」块：文本/Base64 同时给出编码与解码结果（各一行，方向自取）
    fn render_base64_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        let input_state = &self.app.toolbox_base64_input;
        let source = input_state.read(cx).value().to_string();

        let rows = if source.trim().is_empty() {
            vec![OutputRow::placeholder("base64")]
        } else {
            let mut rows = vec![OutputRow::result(
                "base64-encode",
                t!("toolbox.enc_encode").to_string(),
                base64_encode(&source),
            )];
            match base64_decode(&source) {
                Ok(text) => rows.push(OutputRow::result(
                    "base64-decode",
                    t!("toolbox.enc_decode").to_string(),
                    text,
                )),
                Err(()) => rows.push(OutputRow::error(
                    "base64-decode",
                    t!("toolbox.enc_decode").to_string(),
                    "toolbox.b64_invalid",
                )),
            }
            rows
        };

        Self::render_block(
            t!("toolbox.b64_title").to_string(),
            "text",
            Self::editor_area(input_state, cx),
            rows,
            None,
            None,
            None,
            cx,
        )
    }

    /// 编码组「URL」块：文本/URL 编码同时给出编码与解码结果（各一行，方向自取）
    fn render_url_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        let input_state = &self.app.toolbox_url_input;
        let source = input_state.read(cx).value().to_string();

        let rows = if source.trim().is_empty() {
            vec![OutputRow::placeholder("url")]
        } else {
            let mut rows = vec![OutputRow::result(
                "url-encode",
                t!("toolbox.enc_encode").to_string(),
                url_encode(&source),
            )];
            match url_decode(&source) {
                Ok(text) => rows.push(OutputRow::result(
                    "url-decode",
                    t!("toolbox.enc_decode").to_string(),
                    text,
                )),
                Err(()) => rows.push(OutputRow::error(
                    "url-decode",
                    t!("toolbox.enc_decode").to_string(),
                    "toolbox.url_invalid",
                )),
            }
            rows
        };

        Self::render_block(
            t!("toolbox.url_title").to_string(),
            "text",
            Self::editor_area(input_state, cx),
            rows,
            None,
            None,
            None,
            cx,
        )
    }

    /// 随机组工具块：类型 chips + 参数行 + 字符集 + 生成动作 + 结果快照。
    ///
    /// 结果只在点击「生成」时产生（快照），渲染读缓存；参数变化清空旧结果。
    fn render_random_block(&self, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let kind = self.app.toolbox_random_kind;

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .flex_1()
            .min_h_0()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(theme.foreground)
                            .child(t!("toolbox.random_title").to_string()),
                    )
                    .child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded_sm()
                            .text_xs()
                            .font_medium()
                            .text_color(theme.primary)
                            .border_1()
                            .border_color(theme.border)
                            .child(t!("toolbox.random_mode").to_string()),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("toolbox.random_secure").to_string()),
                    ),
            )
            .child(self.render_random_kind_chips(cx))
            .child(self.render_random_params(cx))
            .when(kind.uses_charset(), |block| {
                block.child(self.render_random_charset(cx))
            })
            .child(self.render_random_actions(cx))
            .child(self.render_random_result(cx))
    }

    /// 类型 chips（互斥高亮，点击切换并重置长度）
    fn render_random_kind_chips(&self, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let mut row = div().flex().flex_shrink_0().flex_wrap().gap_2();

        for kind in [
            RandomKind::Uuid,
            RandomKind::UuidSimple,
            RandomKind::Hex,
            RandomKind::Decimal,
            RandomKind::Custom,
            RandomKind::Sm2,
            RandomKind::Sm4,
        ] {
            let active = self.app.toolbox_random_kind == kind;
            row = row.child(
                div()
                    .id(Self::random_kind_id(kind))
                    .px_2()
                    .py_1()
                    .rounded_full()
                    .cursor_pointer()
                    .text_xs()
                    .font_medium()
                    .border_1()
                    .when(active, |chip| {
                        chip.bg(theme.primary.opacity(0.1))
                            .border_color(theme.primary)
                            .text_color(theme.primary)
                    })
                    .when(!active, |chip| {
                        chip.border_color(theme.border)
                            .text_color(theme.foreground)
                            .hover(|style| style.bg(theme.border))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _event: &MouseDownEvent, window, cx| {
                            app.set_random_kind(kind, window, cx);
                        }),
                    )
                    .child(Self::random_kind_label(kind)),
            );
        }
        row
    }

    /// 参数行：长度（定长禁用）/ 数量 / 大写（仅 Hex）/ 范围提示
    fn render_random_params(&self, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let kind = self.app.toolbox_random_kind;
        let fixed = kind.is_fixed_length();

        let mut row = div()
            .flex()
            .flex_shrink_0()
            .flex_wrap()
            .items_center()
            .gap_3()
            .px_2()
            .py_2()
            .rounded_md()
            .bg(theme.secondary)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("toolbox.random_length").to_string()),
                    )
                    .child(
                        div()
                            .w(px(84.0))
                            .h(px(30.0))
                            .bg(theme.background)
                            .rounded_md()
                            .border_1()
                            .border_color(theme.border)
                            .child(
                                Input::new(&self.app.toolbox_random_length_input)
                                    .disabled(fixed)
                                    .w_full()
                                    .h_full()
                                    .px_2()
                                    .font_family("JetBrains Mono")
                                    .bg(theme.background)
                                    .rounded_md()
                                    .border_0(),
                            ),
                    )
                    .when(fixed, |field| {
                        field.child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_full()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .border_1()
                                .border_color(theme.border)
                                .child(t!("toolbox.random_fixed_length").to_string()),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("toolbox.random_count").to_string()),
                    )
                    .child(
                        div()
                            .w(px(84.0))
                            .h(px(30.0))
                            .bg(theme.background)
                            .rounded_md()
                            .border_1()
                            .border_color(theme.border)
                            .child(
                                Input::new(&self.app.toolbox_random_count_input)
                                    .w_full()
                                    .h_full()
                                    .px_2()
                                    .font_family("JetBrains Mono")
                                    .bg(theme.background)
                                    .rounded_md()
                                    .border_0(),
                            ),
                    ),
            );

        if kind == RandomKind::Hex {
            let on = self.app.toolbox_random_uppercase;
            row = row.child(
                div()
                    .id("random-upper-toggle")
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .cursor_pointer()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|app, _event: &MouseDownEvent, _window, cx| {
                            app.toggle_random_uppercase(cx);
                        }),
                    )
                    .child(t!("toolbox.random_uppercase").to_string())
                    .child(
                        div()
                            .relative()
                            .w(px(28.0))
                            .h(px(16.0))
                            .rounded_full()
                            .bg(if on { theme.primary } else { theme.border })
                            .child(
                                div()
                                    .absolute()
                                    .top(px(2.0))
                                    .left(px(if on { 14.0 } else { 2.0 }))
                                    .w(px(12.0))
                                    .h(px(12.0))
                                    .rounded_full()
                                    .bg(theme.primary_foreground),
                            ),
                    ),
            );
        }

        if !fixed {
            row = row.child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(t!("toolbox.random_range_hint").to_string()),
            );
        }
        row
    }

    /// 自定义字符集面板：类别点选 + 预设 + 排除易混淆
    fn render_random_charset(&self, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let charset = self.app.toolbox_random_charset;

        let mut panel = div()
            .flex()
            .flex_shrink_0()
            .flex_col()
            .gap_1p5()
            .px_2()
            .py_2()
            .rounded_md()
            .bg(theme.secondary)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_medium()
                            .text_color(theme.muted_foreground)
                            .child(t!("toolbox.random_charset").to_string()),
                    )
                    .child(Self::random_preset_chip(
                        "random-preset-password",
                        t!("toolbox.random_preset_password").to_string(),
                        CharsetOptions::password(),
                        &theme,
                        cx,
                    ))
                    .child(Self::random_preset_chip(
                        "random-preset-alnum",
                        t!("toolbox.random_preset_alnum").to_string(),
                        CharsetOptions::alnum(),
                        &theme,
                        cx,
                    )),
            );

        let mut chips = div().flex().flex_wrap().gap_1p5();
        for (class, label_key, active) in [
            ("digits", "toolbox.charset_digits", charset.digits),
            ("lower", "toolbox.charset_lower", charset.lower),
            ("upper", "toolbox.charset_upper", charset.upper),
            ("symbols", "toolbox.charset_symbols", charset.symbols),
        ] {
            chips = chips.child(
                div()
                    .id(Self::random_class_id(class))
                    .px_1p5()
                    .py_0p5()
                    .rounded_full()
                    .border_1()
                    .cursor_pointer()
                    .text_xs()
                    .when(active, |chip| {
                        chip.bg(theme.primary.opacity(0.1))
                            .border_color(theme.primary)
                            .text_color(theme.primary)
                    })
                    .when(!active, |chip| {
                        chip.border_color(theme.border)
                            .text_color(theme.muted_foreground)
                            .hover(|style| style.border_color(theme.primary))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _event: &MouseDownEvent, _window, cx| {
                            app.toggle_random_charset_class(class, cx);
                        }),
                    )
                    .child(t!(label_key).to_string()),
            );
        }
        panel = panel.child(chips);

        panel = panel.child(
            div()
                .id("random-exclude-ambiguous")
                .flex()
                .items_center()
                .gap_1p5()
                .cursor_pointer()
                .text_xs()
                .text_color(theme.muted_foreground)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|app, _event: &MouseDownEvent, _window, cx| {
                        let next = !app.toolbox_random_charset.exclude_ambiguous;
                        app.set_random_exclude_ambiguous(next, cx);
                    }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(14.0))
                        .h(px(14.0))
                        .rounded_sm()
                        .border_1()
                        .border_color(if charset.exclude_ambiguous {
                            theme.primary
                        } else {
                            theme.border
                        })
                        .bg(if charset.exclude_ambiguous {
                            theme.primary
                        } else {
                            theme.background
                        })
                        .when(charset.exclude_ambiguous, |box_| {
                            box_.child(Icon::new(IconName::Check).size_3())
                        }),
                )
                .child(t!("toolbox.charset_exclude_ambiguous").to_string()),
        );

        panel.child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(t!("toolbox.random_password_note").to_string()),
        )
    }

    /// 生成 / 清空 + 状态提示
    fn render_random_actions(&self, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let charset_empty = self.app.toolbox_random_kind.uses_charset()
            && !self.app.toolbox_random_charset.any_selected();

        let entity = cx.entity().clone();
        let generate = Button::new("random-generate")
            .primary()
            .label(t!("toolbox.random_generate").to_string());
        let generate = if charset_empty {
            generate.disabled(true)
        } else {
            generate.on_click(move |_, _window, cx| {
                entity.update(cx, |app, cx| app.generate_random(cx));
            })
        };

        let clear_entity = cx.entity().clone();
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_2()
            .child(generate)
            .child(
                Button::new("random-clear")
                    .ghost()
                    .label(t!("toolbox.random_clear").to_string())
                    .on_click(move |_, _window, cx| {
                        clear_entity.update(cx, |app, cx| {
                            app.toolbox_random_result = None;
                            app.toolbox_random_error = None;
                            cx.notify();
                        });
                    }),
            )
            .child(div().flex_1())
            .child(
                div()
                    .text_xs()
                    .text_color(if charset_empty {
                        theme.danger
                    } else {
                        theme.muted_foreground
                    })
                    .child(if charset_empty {
                        t!("toolbox.random_empty_charset").to_string()
                    } else {
                        t!("toolbox.random_hint").to_string()
                    }),
            )
    }

    /// 结果区：标题 + 全部复制 + 输出行（滚动）+ 类型脚注
    fn render_random_result(&self, cx: &Context<NetAssistantApp>) -> Div {
        let theme = cx.theme().clone();
        let kind = self.app.toolbox_random_kind;
        let result = self.app.toolbox_random_result.as_ref();
        let error = self.app.toolbox_random_error;

        let mut header = div().flex().flex_shrink_0().items_center().gap_2().child(
            div()
                .text_xs()
                .font_semibold()
                .text_color(theme.muted_foreground)
                .child(t!("toolbox.random_result").to_string()),
        );
        if let Some(result) = result {
            header = header.child(div().text_xs().text_color(theme.muted_foreground).child(
                format!("{} {}", result.rows.len(), t!("toolbox.random_count_unit")),
            ));
        }
        header = header.child(div().flex_1());
        if let Some(result) = result {
            let flat = result.flat.clone();
            header = header.child(
                Button::new("random-copy-all")
                    .xsmall()
                    .label(t!("toolbox.random_copy_all").to_string())
                    .on_click(move |_, _window, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(flat.clone()));
                    }),
            );
        }

        // 结果区撑满块内剩余高度：空态 / 报错 / 结果列表各自填满，列表在内部滚动
        let mut area = div()
            .flex()
            .flex_col()
            .gap_2()
            .flex_1()
            .min_h_0()
            .child(header);

        if let Some(error) = error {
            return area.child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px_2()
                    .py_3()
                    .rounded_md()
                    .bg(theme.secondary)
                    .text_sm()
                    .text_color(theme.danger)
                    .child(Self::random_error_text(error)),
            );
        }

        let Some(result) = result else {
            return area.child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px_2()
                    .py_4()
                    .rounded_md()
                    .bg(theme.secondary)
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(t!("toolbox.random_empty").to_string()),
            );
        };

        let show_index = result.count > 1;
        let mut list = div()
            .id("random-output-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary);
        for (idx, row) in result.rows.iter().enumerate() {
            list = list.child(Self::render_random_row(idx, show_index, row, &theme));
        }
        area = area.child(list);

        if let Some(note_key) = Self::random_note_key(kind) {
            area = area.child(
                div()
                    .flex_shrink_0()
                    .px_1()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(t!(note_key).to_string()),
            );
        }
        area
    }

    /// 单条随机结果行：可选序号 + 可选标签 + 等宽值 + 复制
    fn render_random_row(
        idx: usize,
        show_index: bool,
        row: &RandomRow,
        theme: &Theme,
    ) -> impl IntoElement {
        let label = match row.label {
            RowLabel::None => None,
            RowLabel::PrivateKey => Some(t!("toolbox.random_sm2_private").to_string()),
            RowLabel::PublicKey => Some(t!("toolbox.random_sm2_public").to_string()),
            RowLabel::Key => Some(t!("toolbox.random_sm4_key").to_string()),
            RowLabel::Iv => Some(t!("toolbox.random_sm4_iv").to_string()),
        };

        div()
            .id(ElementId::named_usize("random-row", idx))
            .flex()
            .items_center()
            .gap_2()
            // 滚动条是覆盖层，贴着滚动区右缘（轨道宽 16px）绘制；右侧留 24px
            // 让复制按钮避开滚动条，与消息列表的 pr_6 处理一致。
            .pl_2()
            .pr_6()
            .py_1()
            .min_w_0()
            .max_w_full()
            .overflow_hidden()
            .when(idx > 0, |line| line.border_t_1().border_color(theme.border))
            .hover(|style| style.bg(theme.border))
            .when(show_index, |line| {
                line.child(
                    div()
                        .w(px(36.0))
                        .flex_shrink_0()
                        .text_xs()
                        .font_family("JetBrains Mono")
                        .text_color(theme.muted_foreground)
                        .child(format!("#{}", row.group + 1)),
                )
            })
            .when_some(label, |line, label| {
                line.child(
                    div()
                        .w(px(72.0))
                        .flex_shrink_0()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.muted_foreground)
                        .child(label),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .text_sm()
                    .font_family("JetBrains Mono")
                    .text_color(theme.foreground)
                    .child(row.value.clone()),
            )
            .child(
                div().flex_shrink_0().child(
                    Clipboard::new(ElementId::named_usize("random-copy", idx))
                        .value(row.value.clone())
                        .tooltip(t!("input_mode.copy").to_string()),
                ),
            )
    }

    /// 字符集预设 chip
    fn random_preset_chip(
        id: &'static str,
        label: String,
        charset: CharsetOptions,
        theme: &Theme,
        cx: &Context<NetAssistantApp>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px_1p5()
            .py_0p5()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .text_xs()
            .text_color(theme.muted_foreground)
            .cursor_pointer()
            .hover(|style| style.border_color(theme.primary).text_color(theme.primary))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _event: &MouseDownEvent, _window, cx| {
                    app.set_random_charset(charset, cx);
                }),
            )
            .child(label)
    }

    /// 类型 → 静态元素 id
    fn random_kind_id(kind: RandomKind) -> &'static str {
        match kind {
            RandomKind::Uuid => "random-kind-uuid",
            RandomKind::UuidSimple => "random-kind-uuid-simple",
            RandomKind::Hex => "random-kind-hex",
            RandomKind::Decimal => "random-kind-decimal",
            RandomKind::Custom => "random-kind-custom",
            RandomKind::Sm2 => "random-kind-sm2",
            RandomKind::Sm4 => "random-kind-sm4",
        }
    }

    /// 类型 → 本地化标签
    fn random_kind_label(kind: RandomKind) -> String {
        let key = match kind {
            RandomKind::Uuid => "toolbox.random_kind_uuid",
            RandomKind::UuidSimple => "toolbox.random_kind_uuid_simple",
            RandomKind::Hex => "toolbox.random_kind_hex",
            RandomKind::Decimal => "toolbox.random_kind_decimal",
            RandomKind::Custom => "toolbox.random_kind_custom",
            RandomKind::Sm2 => "toolbox.random_kind_sm2",
            RandomKind::Sm4 => "toolbox.random_kind_sm4",
        };
        t!(key).to_string()
    }

    /// 字符类别 → 静态元素 id
    fn random_class_id(class: &'static str) -> &'static str {
        match class {
            "digits" => "random-class-digits",
            "lower" => "random-class-lower",
            "upper" => "random-class-upper",
            _ => "random-class-symbols",
        }
    }

    /// 类型 → 结果区脚注 i18n key
    fn random_note_key(kind: RandomKind) -> Option<&'static str> {
        match kind {
            RandomKind::Custom => Some("toolbox.random_password_note"),
            RandomKind::Sm2 => Some("toolbox.random_sm2_note"),
            RandomKind::Sm4 => Some("toolbox.random_sm4_note"),
            _ => None,
        }
    }

    /// 生成错误 → 本地化文案
    fn random_error_text(error: RandomError) -> String {
        let key = match error {
            RandomError::EmptyCharset => "toolbox.random_empty_charset",
            RandomError::InvalidLength => "toolbox.random_invalid_length",
            RandomError::InvalidCount => "toolbox.random_invalid_count",
            RandomError::CryptoFailure => "toolbox.random_crypto_failed",
        };
        t!(key).to_string()
    }

    /// 编辑器容器右上角的清空叉号（有内容时由调用方渲染）。
    ///
    /// 点击用 `replace_all("")` 清空：保留撤销历史（Ctrl+Z 可恢复）、清选区、
    /// 重置滚动，规避 `set_value` 导致的光标重置问题。
    fn editor_clear_button(input_state: &Entity<EditorState>) -> Button {
        let input = input_state.clone();
        Button::new(("editor-clear", input_state.entity_id()))
            .icon(Icon::new(IconName::Close))
            .xsmall()
            .text()
            .tab_stop(false)
            .on_click(move |_, window, cx| {
                input.update(cx, |state, cx| state.replace_all("", window, cx));
            })
    }

    /// 块输入区通用外观：80px 等宽编辑器容器（文本类工具块共用）
    ///
    /// 右键挂自定义剪贴板菜单；有内容时右上角叠清空叉号。
    fn editor_area(input_state: &Entity<EditorState>, cx: &Context<NetAssistantApp>) -> AnyElement {
        let theme = cx.theme().clone();
        let has_content = !input_state.read(cx).value().is_empty();
        div()
            .relative()
            .h(px(80.0))
            .w_full()
            .bg(theme.background)
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .child(
                Editor::new(input_state)
                    .context_menu(editor_context_menu_builder())
                    .w_full()
                    .h_full()
                    .p_2()
                    .font_family("JetBrains Mono")
                    .bg(theme.background)
                    .rounded_md()
                    .border_0(),
            )
            // 叉号常驻：有内容较明显，空时弱显（点击空内容为无害 no-op），保证功能可发现
            .child(
                Self::editor_clear_button(input_state)
                    .absolute()
                    .top_1()
                    .right_1()
                    .opacity(if has_content { 0.6 } else { 0.25 }),
            )
            .into_any_element()
    }

    /// 工具块统一骨架：标题行（含模式徽标与可选附加动作）+ 输入区 + 输出行列表
    ///
    /// - `mode`：输入模式徽标（"hex"/"file"/"text"），空串则不渲染（时间组无单一模式）
    /// - `mid_header`：在输出行下标处插入分组小标题（哈希块「摘要 / 密码哈希」分组）
    /// - `header_extra`：标题行右侧附加元素
    fn render_block(
        title: String,
        mode: &'static str,
        // 输入区：文本块为编辑器容器（editor_area），文件摘要块为文件条 + 算法 chips
        input_area: AnyElement,
        rows: Vec<OutputRow>,
        mid_header: Option<(usize, String)>,
        header_extra: Option<AnyElement>,
        // 输入区与行区之间的插槽（哈希块放「对比哈希值」输入框，其余组为 None）
        body_extra: Option<AnyElement>,
        cx: &Context<NetAssistantApp>,
    ) -> Div {
        let theme = cx.theme().clone();
        let (mode_text_key, mode_color) = if mode == "hex" {
            ("toolbox.mode_hex", theme.primary)
        } else if mode == "file" {
            ("toolbox.mode_file", theme.primary)
        } else {
            ("toolbox.mode_text", theme.muted_foreground)
        };

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            // 标题行：块名 + 输入模式徽标 + 附加动作（右对齐）
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .flex_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .text_color(theme.foreground)
                                    .child(title),
                            )
                            .when(!mode.is_empty(), |header| {
                                header.child(
                                    div()
                                        .px_1p5()
                                        .py_0p5()
                                        .rounded_sm()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(mode_color)
                                        .border_1()
                                        .border_color(theme.border)
                                        .child(t!(mode_text_key).to_string()),
                                )
                            }),
                    )
                    .when_some(header_extra, |header, extra| header.child(extra)),
            )
            // 输入区（文本块：编辑器容器；哈希文件块：文件条 + 算法 chips）
            .child(input_area)
            // 输入区下方的附加内容（哈希块：对比哈希值输入框）
            .when_some(body_extra, |block, extra| block.child(extra))
            // 输出行：名称 + 值（或禁用原因/占位）+ 复制；mid_header 在指定下标处
            // 插入分组小标题（哈希块区分「摘要」与「密码哈希」两组）
            .children({
                let mut children = Vec::new();
                for (idx, row) in rows.into_iter().enumerate() {
                    if let Some((at, label)) = &mid_header {
                        if idx == *at {
                            children.push(
                                div()
                                    .pt_1()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(theme.muted_foreground)
                                    .child(label.clone())
                                    .into_any_element(),
                            );
                        }
                    }
                    children.push(Self::render_output_row(row, &theme).into_any_element());
                }
                children
            })
    }

    /// 输出行：名称 + 值（或禁用原因/占位）+ 复制（统一骨架与密码块共用）
    fn render_output_row(row: OutputRow, theme: &Theme) -> impl IntoElement {
        div()
            .id(row.id)
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py_1()
            // 行宽以容器为准：不允许超长值把行撑出块外（复制按钮永远保留在行尾）
            .min_w_0()
            .max_w_full()
            .overflow_hidden()
            .rounded_md()
            .bg(theme.secondary)
            // 对比命中：绿边框 + 绿色淡底（hover 加深同系绿，不用灰色）
            .when(row.matched, |line| {
                line.border_1().border_color(theme.success)
            })
            .hover(|style| {
                if row.matched {
                    style.bg(theme.success.opacity(0.16))
                } else {
                    style.bg(theme.border)
                }
            })
            .when(!row.name.is_empty(), |line| {
                line.child(
                    div()
                        .w_24()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .font_medium()
                        .text_color(if row.matched {
                            theme.success
                        } else {
                            theme.muted_foreground
                        })
                        .when(row.matched, |name| {
                            name.child(Icon::new(IconName::Check).size_3())
                        })
                        .child(row.name.clone()),
                )
            })
            .child(if row.is_error {
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .font_medium()
                    .text_color(theme.danger)
                    .child(row.value)
                    .into_any_element()
            } else if row.value.is_empty() {
                div()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(t!("toolbox.output_empty").to_string())
                    .into_any_element()
            } else {
                // 携带 value_id 的行（大输出）限高并纵向滚动
                match row.value_id {
                    Some(value_id) => div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_sm()
                        .font_family("JetBrains Mono")
                        .text_color(theme.foreground)
                        .id(value_id)
                        .max_h(px(240.0))
                        .overflow_y_scrollbar()
                        .child(row.value)
                        .into_any_element(),
                    None => div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_sm()
                        .font_family("JetBrains Mono")
                        .text_color(theme.foreground)
                        .child(row.value)
                        .into_any_element(),
                }
            })
            // 对比命中徽章：行尾、复制图标之前
            .when(row.matched, |line| {
                line.child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap_0p5()
                        .px_1p5()
                        .py_0p5()
                        .rounded_full()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.success)
                        .bg(theme.success.opacity(0.12))
                        .child(Icon::new(IconName::Check).size_3())
                        .child(t!("toolbox.hash_match_badge").to_string()),
                )
            })
            .when(!row.copy_value.is_empty(), |line| {
                let copy_value = row.copy_value.clone();
                // flex_shrink_0 外壳：无论值多长，图标按钮的 20px 永远预留
                line.child(
                    div().flex_shrink_0().child(
                        Clipboard::new(row.id)
                            .value(copy_value)
                            .tooltip(t!("input_mode.copy").to_string()),
                    ),
                )
            })
    }
}

/// 星期 → 本地化文案
fn weekday_text(weekday: Weekday) -> String {
    let key = match weekday {
        Weekday::Mon => "toolbox.weekday_mon",
        Weekday::Tue => "toolbox.weekday_tue",
        Weekday::Wed => "toolbox.weekday_wed",
        Weekday::Thu => "toolbox.weekday_thu",
        Weekday::Fri => "toolbox.weekday_fri",
        Weekday::Sat => "toolbox.weekday_sat",
        Weekday::Sun => "toolbox.weekday_sun",
    };
    t!(key).to_string()
}

/// 相对当前时刻 → 本地化文案（如「刚刚 / 5 分钟前 / 3 小时后」）
fn relative_text(relative: RelativeTime) -> String {
    match relative {
        RelativeTime::Now => t!("toolbox.time_rel_now").to_string(),
        RelativeTime::Minute(n, false) => t!("toolbox.time_rel_min_ago", n = n).to_string(),
        RelativeTime::Minute(n, true) => t!("toolbox.time_rel_min_later", n = n).to_string(),
        RelativeTime::Hour(n, false) => t!("toolbox.time_rel_hour_ago", n = n).to_string(),
        RelativeTime::Hour(n, true) => t!("toolbox.time_rel_hour_later", n = n).to_string(),
        RelativeTime::Day(n, false) => t!("toolbox.time_rel_day_ago", n = n).to_string(),
        RelativeTime::Day(n, true) => t!("toolbox.time_rel_day_later", n = n).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::ToolboxPanel;
    use super::clamp_json_split;
    use super::normalize_hash;
    use gpui_kit::component::Root;
    use gpui_kit::component::input::EditorState;
    use gpui_kit::{
        AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, Window, div, px,
    };

    /// 回归：编辑器右上角清空叉号有内容时渲染，点击可清空
    /// （规划 [plan-toolbox-input-menu-and-clear.md]）。
    ///
    /// 右键菜单为系统原生菜单（NativeMenu），headless 下不可断言，仅覆盖叉号链路；
    /// 按钮位置受主题尺寸影响，按「右上角区域步进试探命中」手法点击，
    /// 与 input_with_mode 右键菜单用例同一模式。
    #[gpui_kit::test]
    fn editor_clear_button_clears_value(cx: &mut TestAppContext) {
        use gpui_kit::VisualTestContext;

        struct ClearHost(Entity<EditorState>);
        impl Render for ClearHost {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                // 容器固定在 (50,50)，200x80：叉号按 top_1 right_1 落在右上角附近
                div()
                    .relative()
                    .mt(px(50.0))
                    .ml(px(50.0))
                    .w(px(200.0))
                    .h(px(80.0))
                    .child(
                        ToolboxPanel::editor_clear_button(&self.0)
                            .absolute()
                            .top_1()
                            .right_1(),
                    )
            }
        }

        cx.update(gpui_kit::component::init);
        let mut input_entity: Option<Entity<EditorState>> = None;
        let (_, mut cx) = cx.add_window_view(|window, cx| {
            let input = cx.new(|cx| EditorState::new(window, cx));
            input.update(cx, |state, cx| state.replace_all("abc", window, cx));
            let host = cx.new(|_| ClearHost(input.clone()));
            input_entity = Some(input.clone());
            Root::new(host, window, cx)
        });
        let draw = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, cx| {
                _ = window.draw(cx);
            });
        };
        draw(&mut cx);
        draw(&mut cx);

        let value = |cx: &mut VisualTestContext| {
            cx.update(|_window, cx| {
                input_entity
                    .as_ref()
                    .expect("编辑器实体应在窗口构建时创建")
                    .read(cx)
                    .value()
                    .to_string()
            })
        };
        assert_eq!(value(&mut cx), "abc", "前置：编辑器应有初始内容");

        // 叉号在容器 (250,50) 的右上角内侧，xsmall 按钮尺寸受主题影响，步进 4px 扫描
        let mut cleared = false;
        'outer: for dy in 0..28 {
            for dx in 0..28 {
                if (dx % 4 != 0) || (dy % 4 != 0) {
                    continue;
                }
                let at = gpui_kit::point(px(250.0 - dx as f32), px(50.0 + dy as f32));
                cx.simulate_click(at, Default::default());
                draw(&mut cx);
                if value(&mut cx).is_empty() {
                    cleared = true;
                    break 'outer;
                }
            }
        }
        assert!(
            cleared,
            "点击编辑器右上角叉号应清空内容（按钮未渲染或未命中）"
        );
    }

    #[test]
    fn normalize_hash_trims_and_lowercases() {
        assert_eq!(
            normalize_hash("  9A09257515C0B32FC6D8AA6F0FBAE605EFC6C0AF0D9F9996EA39AC3310ADDB2C  "),
            "9a09257515c0b32fc6d8aa6f0fbae605efc6c0af0d9f9996ea39ac3310addb2c"
        );
    }

    #[test]
    fn normalize_hash_strips_colon_separators() {
        assert_eq!(
            normalize_hash("36:5D:16:7F:44:E1:D0:93:7D:DC:F4:D3:D3:72:4F:D0"),
            normalize_hash("365d167f44e1d0937ddcf4d3d3724fd0")
        );
    }

    #[test]
    fn normalize_hash_empty_stays_empty() {
        assert_eq!(normalize_hash("   "), "");
        assert_eq!(normalize_hash(""), "");
    }

    #[test]
    fn normalize_hash_different_values_dont_match() {
        assert_ne!(
            normalize_hash("d41d8cd98f00b204e9800998ecf8427e"),
            normalize_hash("365d167f44e1d0937ddcf4d3d3724fd0")
        );
    }

    #[test]
    fn clamp_json_split_respects_ratio_and_min_pane_width() {
        // 可用宽 1250：比例 20%–80%，且每栏不窄于 240px
        assert!((clamp_json_split(1250.0, 625.0) - 0.5).abs() < 1e-6);
        assert!((clamp_json_split(1250.0, 100.0) - 0.2).abs() < 1e-6);
        assert!((clamp_json_split(1250.0, 1200.0) - 0.8).abs() < 1e-6);
        // 可用宽 600：最小栏宽 240 优先于 20%，左栏夹在 [240, 360]
        assert!((clamp_json_split(600.0, 10.0) * 600.0 - 240.0).abs() < 1e-3);
        assert!((clamp_json_split(600.0, 600.0) * 600.0 - 360.0).abs() < 1e-3);
        // 可用宽不足 2×最小栏宽时退化为对半分；非法宽度回落默认值
        assert!((clamp_json_split(400.0, 0.0) - 0.5).abs() < 1e-6);
        assert!((clamp_json_split(0.0, 100.0) - 0.5).abs() < 1e-6);
    }
}
