use crate::ui::components::hex_editor::{HexEditorState, adapter as hex_adapter};
use crate::ui::components::highlight_selectable_text::HighlightSelectableText;
use crate::ui::components::input_with_mode::{InputWithMode, open_tool_result_dialog};
use crate::ui::dialog::variable_picker::{
    VariableItem, VariablePickerTarget, message_variable_items, render_variable_picker,
};
use crate::ui::dialog::{
    DecoderSelectionDialogState, MqttSubscriptionDialogState, ReplyRulesDialogState,
    open_add_client_dialog, open_decoder_selection_dialog, open_favorite_remark_dialog,
    open_mqtt_subscriptions_dialog, open_reply_rules_dialog,
};
use crate::ui::uptime_label::UptimeLabel;
use gpui_kit::base::{SelectableText, TextSelection};
use gpui_kit::component::ElementExt as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable, StyledExt, ThemeMode};
use gpui_kit::component::{
    Icon, IconName, Size, Theme, WindowExt as _,
    checkbox::Checkbox,
    clipboard::Clipboard,
    hover_card::HoverCard,
    input::{EditorState, Input, InputState},
    menu::{ContextMenuExt, PopupMenu, PopupMenuItem},
    notification::Notification,
    scroll::{Scrollbar, ScrollbarHandle, ScrollbarMode},
    spinner::Spinner,
    switch::Switch,
    tooltip::Tooltip,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use log::{debug, info};
use rust_i18n::t;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::net::SocketAddr;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tokio::task::JoinHandle;

use crate::app::{ManualSendBlock, NetAssistantApp};
use crate::config::connection::{
    ConnectionConfig, ConnectionStatus, ConnectionType, Qos, TrailerKind, TrailerSetting,
};
use crate::config::storage::MqttTopicHistoryEntry;
use crate::core::toolbox::{ToolCategory, compute_tool, resolve_tools};
use crate::custom_icons::CustomIconName;
use crate::log_writer::LogWriter;
use crate::message::{
    DEFAULT_KEEP_LAST, Message, MessageDirection, MessageDisplayMode, MessageListState, PipeStatus,
};
use crate::network::events::MqttPublishMeta;
use crate::pipeline::eval::{self, EvalInput};
use crate::pipeline::model::CHART_DISPLAY_CHOICES;
use crate::pipeline::store::CompiledPipeline;
use crate::send_task::{IntervalHandle, PeriodicSource, SendTaskEntry};
use crate::stress::engine::StressTestEngine;
use crate::stress::{StressReport, StressStats, StressTestConfig, TabViewMode};
use crate::ui::chart_panel::{chart_body, chart_stats, format_stat, sparkline, visible_points};
use crate::ui::connection_panel::protocol_badge;
use crate::ui::send_task_panel::SendTaskPanel;
use crate::ui::stress_panel::StressPanel;
use indexmap::IndexMap;

/// 消息搜索匹配重算的最小间隔。
///
/// 重算挂在事件泵 16ms 节拍上，再叠加这一层限流：压测洪泛下最多 4 次/秒，
/// 避免每拍都做一次 O(N) 全量扫描。
pub const SEARCH_RECALC_MIN_INTERVAL: Duration = Duration::from_millis(250);

/// 单条消息最多高亮的命中片段数。单字符查询在长文本上会生成上万个 run，
/// 必须设上限，否则文本布局会明显变慢。
pub const TOPIC_HIGHLIGHT_CAP: usize = 200;

/// 返回显示文本中 `needle` 的全部命中区间（大小写不敏感，最多 `cap` 个）。
///
/// 只在小写化不改变字节长度时用偏移映射；否则退化为大小写敏感匹配（同时过滤掉
/// 非 UTF-8 边界），保证返回区间一定合法，避免 `StyledText::with_highlights`
/// 的调试断言失败。
fn find_match_ranges(text: &str, needle: &str, cap: usize) -> Vec<std::ops::Range<usize>> {
    if needle.is_empty() || cap == 0 {
        return Vec::new();
    }
    let lower_text = text.to_lowercase();
    let lower_needle = needle.to_lowercase();
    let (haystack, needle) = if lower_text.len() == text.len() && lower_needle.len() == needle.len()
    {
        (lower_text.as_str(), lower_needle.as_str())
    } else {
        (text, needle)
    };
    haystack
        .match_indices(needle)
        .take(cap)
        .map(|(start, m)| start..start + m.len())
        .filter(|range| text.is_char_boundary(range.start) && text.is_char_boundary(range.end))
        .collect()
}

/// 新消息「入场动画」时长（上滑 + 淡入）。
pub const ROW_ANIM_DURATION: Duration = Duration::from_millis(200);
/// 「新到达」判定时间窗。需大于动画时长，保证动画能完整跑完。
pub const ROW_RECENT_WINDOW: Duration = Duration::from_millis(400);
/// `recent_message_ids` 条数上限（高频到达时兜底，防止队列膨胀）。
pub const ROW_RECENT_CAP: usize = 64;
/// 单拍批量到达条数超过此值时，该拍整体不播入场动画（压测降级：
/// 洪泛下「跟手看到最新」优先于「顺滑」）。
pub const ROW_ANIM_FLOOD_THRESHOLD: usize = 20;

/// 非错误提示（如重连后「已重新发起 N 个订阅」）的展示时长。
///
/// 这类提示描述的是正常状态变化而非错误：用成功色短暂展示后自动消失，
/// 不能像 `error_message` 那样常驻红色，否则会一直留在面板底部被误认为故障。
pub const STATUS_HINT_TTL: Duration = Duration::from_secs(5);

/// 折叠竖条图标点击后气泡的停留时长。
///
/// 比 [`STATUS_HINT_TTL`] 短：气泡只确认"刚刚那一下做了什么"，不需要读长文；
/// 停留过久会挡住消息区。
pub const RAIL_HINT_TTL: Duration = Duration::from_millis(1600);

/// 折叠竖条图标点击后的即时反馈气泡。
///
/// 竖条只有 28px，图标变亮不足以说明"发生了什么"（用户可能只是滑过），
/// 这里在图标右侧弹一小段文字，说明动作方向与结果。
#[derive(Clone)]
pub struct RailHint {
    /// 被点击图标的窗口坐标（`on_prepaint` 捕获），气泡贴其右侧
    pub anchor: Bounds<Pixels>,
    /// 主文案（已开启日志记录）
    pub text: String,
    /// 副行说明；空串表示不渲染副行
    pub detail: String,
    /// true = 开启动作（成功色勾），false = 关闭动作（中性色）
    pub positive: bool,
    /// 出现时刻，用于"连点只保留最新一条"的到期校验
    pub shown_at: Instant,
}

/// 一条 MQTT 订阅的运行期状态（乐观维护 + 逐 topic 确认）。
#[derive(Debug, Clone, PartialEq)]
pub struct MqttSubscriptionState {
    pub topic: String,
    pub qos: Qos,
    /// 期望的启用状态（成功/未连接时为 true；SUBACK 失败或手动关闭后为 false）
    pub enabled: bool,
    /// 已下发 SUBSCRIBE、等待 SUBACK（视觉上开关保持关闭并禁用）
    pub pending: bool,
    /// 最近一次失败原因（行内红色感叹号 tooltip 内容）
    pub error: Option<String>,
}

impl MqttSubscriptionState {
    /// 新建一条默认开启的订阅。
    pub fn new(topic: String, qos: Qos, enabled: bool) -> Self {
        Self {
            topic,
            qos,
            enabled,
            pending: false,
            error: None,
        }
    }
}

/// 主题树首次构建时的默认展开阈值：主题数不超过该值时全部展开，否则只显示根节点。
pub const TOPIC_TREE_DEFAULT_EXPAND_LIMIT: usize = 20;
/// 主题树行的最大缩进层级（避免深层 topic 把名称挤出可视区）。
pub const TOPIC_TREE_INDENT_CAP: usize = 5;

/// MQTT 侧栏的当前视图（同一时刻只显示一个列表，避免两块区域抢高度）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MqttSideView {
    /// 订阅列表（默认）
    #[default]
    Subscriptions,
    /// 主题树
    Topics,
}

/// 主题过滤条件。
///
/// 用枚举而非 `Option<String> + bool`，避免出现「精确/前缀」的非法组合。
/// 叶子节点用 `Exact`，内部节点用 `Prefix`（等价于 `path/#`）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TopicFilter {
    /// 不过滤
    #[default]
    None,
    /// 精确匹配某个 topic
    Exact(String),
    /// 按 `/` 段边界前缀匹配
    Prefix(String),
}

impl TopicFilter {
    pub fn is_active(&self) -> bool {
        !matches!(self, Self::None)
    }

    /// topic 是否命中当前过滤。
    pub fn matches(&self, topic: &str) -> bool {
        match self {
            Self::None => true,
            Self::Exact(expected) => topic == expected,
            Self::Prefix(prefix) => topic_matches_prefix(topic, prefix),
        }
    }

    /// 显示用路径：精确原样，前缀追加 `/#`。
    pub fn display_path(&self) -> Option<String> {
        match self {
            Self::None => None,
            Self::Exact(topic) => Some(topic.clone()),
            Self::Prefix(prefix) => Some(format!("{}/#", prefix)),
        }
    }

    /// 选中路径（树的 `full_path`），用于自动展开祖先。
    pub fn selected_path(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Exact(path) | Self::Prefix(path) => Some(path),
        }
    }

    /// 当前统计集合下是否仍有匹配（用于消息淘汰后自动取消过滤）。
    pub fn has_match(&self, stats: &[(String, usize)]) -> bool {
        match self {
            Self::None => true,
            _ => stats.iter().any(|(topic, _)| self.matches(topic)),
        }
    }
}

/// 前缀匹配必须按 `/` 段边界：`a` 命中 `a` 与 `a/b`，但不命中 `ab`。
fn topic_matches_prefix(topic: &str, prefix: &str) -> bool {
    topic == prefix
        || topic
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// 主题树节点（构建期结构；render 只读 `TopicTreeRow`）。
#[derive(Debug, Clone, Default)]
pub struct TopicTreeNode {
    /// 当前层级段名
    pub segment: String,
    /// 到该节点的完整路径
    pub full_path: String,
    /// 该路径本身作为 topic 的消息数（路径可同时是 topic 与父节点）
    #[allow(dead_code)]
    pub own_count: usize,
    /// `own_count` + 所有子孙合计
    pub total_count: usize,
    pub children: Vec<TopicTreeNode>,
}

/// flatten 后的一行（render 直接按下标读取）。
#[derive(Debug, Clone)]
pub struct TopicTreeRow {
    pub full_path: String,
    pub segment: String,
    pub depth: usize,
    pub total_count: usize,
    pub has_children: bool,
    pub expanded: bool,
}

/// 树构建用的临时节点（`BTreeMap` 保证同级段名有序，之后按条数重排）。
#[derive(Default)]
struct TopicTreeBuilder {
    segment: String,
    full_path: String,
    children: BTreeMap<String, TopicTreeBuilder>,
}

/// 由「topic + 条数」统计构建树。
pub fn build_topic_tree(stats: &[(String, usize)]) -> Vec<TopicTreeNode> {
    let direct: HashMap<&str, usize> = stats
        .iter()
        .map(|(topic, count)| (topic.as_str(), *count))
        .collect();

    let mut root: BTreeMap<String, TopicTreeBuilder> = BTreeMap::new();
    for (topic, _) in stats {
        let mut children = &mut root;
        let mut parent_path = String::new();
        // 用下标判断「是否第一段」而非 parent_path 是否为空：topic 可能以 `/` 开头
        // （如 `/dev/2/status`），此时首段为空串、parent_path 也为空串，
        // 若按空串判断会把第二段误当成根，拼出错误的 full_path（计数与过滤全部失配）。
        for (i, segment) in topic.split('/').enumerate() {
            let full_path = if i == 0 {
                segment.to_string()
            } else {
                format!("{}/{}", parent_path, segment)
            };
            let builder = children
                .entry(segment.to_string())
                .or_insert_with(|| TopicTreeBuilder {
                    segment: segment.to_string(),
                    full_path,
                    children: BTreeMap::new(),
                });
            parent_path = builder.full_path.clone();
            children = &mut builder.children;
        }
    }

    fn finalize(builder: TopicTreeBuilder, direct: &HashMap<&str, usize>) -> TopicTreeNode {
        let own_count = direct.get(builder.full_path.as_str()).copied().unwrap_or(0);
        let mut children: Vec<TopicTreeNode> = builder
            .children
            .into_values()
            .map(|child| finalize(child, direct))
            .collect();
        let mut total_count = own_count;
        for child in &children {
            total_count += child.total_count;
        }
        // 同级：条数降序，条数相同按段名升序
        children.sort_by(|a, b| {
            b.total_count
                .cmp(&a.total_count)
                .then_with(|| a.segment.cmp(&b.segment))
        });
        TopicTreeNode {
            segment: builder.segment,
            full_path: builder.full_path,
            own_count,
            total_count,
            children,
        }
    }

    let mut roots: Vec<TopicTreeNode> = root
        .into_values()
        .map(|builder| finalize(builder, &direct))
        .collect();
    roots.sort_by(|a, b| {
        b.total_count
            .cmp(&a.total_count)
            .then_with(|| a.segment.cmp(&b.segment))
    });
    roots
}

/// 收集树中全部节点的完整路径。
fn collect_topic_paths(nodes: &[TopicTreeNode], out: &mut HashSet<String>) {
    for node in nodes {
        out.insert(node.full_path.clone());
        collect_topic_paths(&node.children, out);
    }
}

/// 某路径的全部祖先路径（不含自身），由近到远。
fn topic_path_ancestors(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = path;
    while let Some((parent, _)) = current.rsplit_once('/') {
        out.push(parent.to_string());
        current = parent;
    }
    out
}

/// 按展开状态把树摊平成可见行。
pub fn flatten_topic_tree(tree: &[TopicTreeNode], expanded: &HashSet<String>) -> Vec<TopicTreeRow> {
    fn push_row(
        node: &TopicTreeNode,
        depth: usize,
        expanded: &HashSet<String>,
        rows: &mut Vec<TopicTreeRow>,
    ) {
        let is_expanded = !node.children.is_empty() && expanded.contains(&node.full_path);
        rows.push(TopicTreeRow {
            full_path: node.full_path.clone(),
            segment: node.segment.clone(),
            depth,
            total_count: node.total_count,
            has_children: !node.children.is_empty(),
            expanded: is_expanded,
        });
        if is_expanded {
            for child in &node.children {
                push_row(child, depth + 1, expanded, rows);
            }
        }
    }

    let mut rows = Vec::new();
    for node in tree {
        push_row(node, 0, expanded, &mut rows);
    }
    rows
}

/// 统一行高提示的估算值（单行消息约 88–96px：页眉行 + 气泡 + 按钮行 + gap_1×2）。
/// 供 `refresh_row_hint` 施加给 ListState，使滚动条拇指从首帧起长度稳定。
/// 校准：拇指偏长则调小，偏短则调大。
pub const MESSAGE_ROW_HINT_HEIGHT: Pixels = px(96.0);
/// 统一行高提示的最小重施间隔。`apply_uniform_item_height` 为 O(N) 重建，
/// 压测下不可每拍执行，故叠加这层限流（与 `SEARCH_RECALC_MIN_INTERVAL` 同量级）。
pub const ROW_HINT_MIN_INTERVAL: Duration = Duration::from_millis(250);

/// 消息列表的滚动条句柄。
///
/// 虚拟列表只测量可见行，`ListState` 上报的总内容高度是「已测量行 + 未测量行×行高提示」
/// 的估算值；拖拽滚动条期间该值还会被冻结。当消息实际行高大于
/// [`MESSAGE_ROW_HINT_HEIGHT`]（多行 JSON 等）时，拖到轨道最底部映射出的滚动位
/// 仍落在历史中部，表现为「拉到最下边后还有大量消息」。
///
/// 这里把「轨道到底」重定向为 `scroll_to_end()`：无论估算总高偏差多大，拇指一到底
/// 就锚定最后一条消息。不修改跟随模式，因此关闭自动滚动时仍保持 Normal（不会被吸附）。
#[derive(Clone)]
struct MessageListScrollbarHandle(ListState);

impl ScrollbarHandle for MessageListScrollbarHandle {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.viewport_bounds()
    }

    fn offset(&self) -> Point<Pixels> {
        self.0.scroll_px_offset_for_scrollbar()
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        let max = self.0.max_offset_for_scrollbar().y;
        // 1px 容差：Scrollbar 用（内容高 - 视口高）映射，与 max_offset 存在取整误差。
        if max > px(0.) && -offset.y >= max - px(1.0) {
            self.0.scroll_to_end();
        } else {
            self.0.set_offset_from_scrollbar(offset);
        }
    }

    fn content_size(&self) -> gpui_kit::Size<Pixels> {
        self.0.viewport_bounds().size + self.0.max_offset_for_scrollbar().into()
    }

    fn start_drag(&self) {
        self.0.scrollbar_drag_started();
    }

    fn end_drag(&self) {
        self.0.scrollbar_drag_ended();
    }
}

/// 一条连接错误记录。
///
/// 合并键是「文案 + 目标地址」：同一原因的重连失败不会叠成几十条，
/// 而是把 `count` 累加，用户看到的是"连接被拒 · 第 5 次"而非一墙重复项。
#[derive(Clone, Debug)]
pub struct ErrorEntry {
    pub message: String,
    pub address: String,
    pub count: u32,
    pub last_at: Instant,
}

/// 错误队列上限：超出后丢弃最旧的一条
pub const ERROR_QUEUE_LIMIT: usize = 3;

impl ConnectionTabState {
    /// 记录一条连接错误：合并同类项、累加次数、维持上限
    pub fn record_error(&mut self, message: String) {
        let was_empty = self.error_queue.is_empty();
        let address = self.address();
        if let Some(entry) = self
            .error_queue
            .iter_mut()
            .find(|e| e.message == message && e.address == address)
        {
            entry.count = entry.count.saturating_add(1);
            entry.last_at = Instant::now();
        } else {
            self.error_queue.push(ErrorEntry {
                message: message.clone(),
                address,
                count: 1,
                last_at: Instant::now(),
            });
            if self.error_queue.len() > ERROR_QUEUE_LIMIT {
                self.error_queue.remove(0);
            }
        }
        self.error_message = Some(message);
        // 错误从"无"变为"有"时自动展开详情：错过一次就永远不知道错在哪，
        // 后续同类错误只累加计数，不再重复打断。
        if was_empty {
            self.error_popover_open = true;
        }
    }
}

/// 连接标签页状态
#[derive(Clone)]
pub struct ConnectionTabState {
    pub connection_config: ConnectionConfig,
    pub connection_status: ConnectionStatus,
    pub message_list: MessageListState,
    pub is_connected: bool,
    pub error_message: Option<String>,
    /// 连接错误队列（最多 3 条，同文案 + 同地址合并计数）。
    ///
    /// 折叠态下信息栏不显示错误正文，靠这个队列在消息区顶部常驻横条提醒，
    /// 避免"面板收起来了，用户就不知道连不上是为什么"。
    pub error_queue: Vec<ErrorEntry>,
    /// 错误详情是否展开（横条点击切换；不自动收起，因为错误是阻塞性问题）
    pub error_popover_open: bool,
    /// 本次连接建立的时刻（界面显示"已连接 Ns"）
    pub connected_at: Option<Instant>,
    /// 「已连接 Ns」独立实体：每秒只重绘自身，不触发整棵界面树重建
    pub uptime_label: Entity<UptimeLabel>,
    /// 断线后重新连上的次数（首次成功不计）
    pub reconnect_count: u32,
    /// 是否曾经成功连接过（用于区分首连与重连）
    pub has_connected_once: bool,
    /// 非错误提示（文案 + 出现时刻）：成功色展示，超过 [`STATUS_HINT_TTL`] 自动清除。
    ///
    /// 与 `error_message` 分离：正常状态变化（如重连后已重新发起订阅）不应按错误
    /// 红色常驻渲染，避免面板底部一直挂着一条看似故障的红字。
    pub status_hint: Option<(String, Instant)>,
    /// 折叠竖条「日志」图标的窗口坐标（on_prepaint 更新，供点击反馈气泡锚定）
    pub rail_log_bounds: Option<Bounds<Pixels>>,
    /// 折叠竖条「自动回复」图标的窗口坐标
    pub rail_reply_bounds: Option<Bounds<Pixels>>,
    /// 竖条图标点击后的反馈气泡；超过 [`RAIL_HINT_TTL`] 由异步任务清除
    pub rail_hint: Option<RailHint>,
    /// 实际生效的本地端点(IP:端口, 连接成功后由 Connected 事件上报; UDP 自动分配端口也可见)
    pub local_endpoint: Option<String>,
    pub auto_scroll_enabled: bool,
    /// 最近到达、仍需播放入场动画的消息 id（含到达时刻，供事件泵按时间窗过期）。
    ///
    /// 仅记录**追加的新消息**（淘汰/清空不入队）；洪泛拍整体不入队（见
    /// `ROW_ANIM_FLOOD_THRESHOLD`）。渲染时按 id 命中即播一次入场动画。
    pub recent_message_ids: VecDeque<(u64, Instant)>,
    /// 统一行高提示的节流记账：上次施加时的消息条目数与时刻。
    /// `None` 表示尚未施加过（首条消息到达时立即施加一次）。
    pub row_hint_applied: Option<(usize, Instant)>,
    pub client_connections: Vec<SocketAddr>,
    pub selected_client: Option<SocketAddr>,

    // GPUI List 状态
    pub message_list_state: ListState,
    // GPUI List 状态 - 客户端列表（虚拟化渲染，避免大量客户端时卡顿）
    pub client_list_state: ListState,

    // 消息显示模式（原始/美化/压缩）
    pub message_display_mode: MessageDisplayMode,

    // 每个标签页独立的功能
    pub message_input: Option<Entity<EditorState>>,
    /// 发送输入框（hex 模式）的十六进制编辑器状态，与 message_input 同步创建
    pub message_hex_editor: Option<Entity<HexEditorState>>,
    pub message_input_mode: String,
    pub auto_clear_input: bool,
    pub periodic_send_enabled: bool,
    pub periodic_interval_input: Option<Entity<InputState>>,
    /// 周期发送的实时载荷(主线程写, 引擎每轮读; 无需重建任务)
    pub periodic_source: Arc<PeriodicSource>,
    /// 周期发送间隔句柄(输入变化即写入并唤醒引擎, 立刻生效)
    pub periodic_interval_handle: IntervalHandle,

    /// 「保留最后 N 条」输入框（0 = 不限制）。关闭自动滚动时禁用并强制为 0。
    pub keep_last_input: Entity<InputState>,
    /// 关闭自动滚动前的保留条数，用于重新开启时恢复（含 0）。
    pub keep_last_backup: usize,

    // ===== 消息变量（${...}）插入 =====
    /// 变量浮层当前目标（同一时刻只允许一个浮层）
    pub variable_picker_target: Option<VariablePickerTarget>,
    /// 普通消息区「插入变量」按钮的窗口坐标（on_prepaint 更新，供浮层锚定）
    pub message_var_button_bounds: Option<Bounds<Pixels>>,
    /// 手动发送与周期发送共享的递增序号（${seq}）
    pub message_seq: Arc<AtomicU64>,

    // ===== 消息搜索（每个标签页独立） =====
    /// 搜索浮层是否展开
    pub search_open: bool,
    /// 搜索浮层输入框（每标签一个）
    pub search_input: Entity<InputState>,
    /// 当前生效的查询词（快照自 InputEvent::Change，避免渲染时读 Entity）
    pub search_query: String,
    /// 命中的 Message.id 列表（有序，与消息在列表中的先后一致）。
    ///
    /// 缓存 id 而非下标：淘汰走 drain(0..dropped) 从头部删，下标必然前移失效，
    /// 而 id 单调递增，跨淘汰稳定。
    pub search_match_ids: Vec<u64>,
    /// 当前命中序号（0-based；展示为 cursor + 1）
    pub search_cursor: usize,
    /// 匹配集合需要重算（消息新增/淘汰/清空/过滤变化时置位，由事件泵节流消费）
    pub search_dirty: bool,
    /// 上次重算时刻，用于事件泵限流
    pub search_last_recalc: Instant,

    // ===== MQTT 主题过滤（仅 MQTT 客户端；会话内状态，无持久化） =====
    /// MQTT 侧栏当前视图（订阅 / 主题）
    pub mqtt_side_view: MqttSideView,
    /// 当前生效的主题过滤（`None` = 不过滤）
    pub topic_filter: TopicFilter,
    /// 聚合结果：topic + 消息条数，已按条数降序、topic 升序排序
    pub topic_stats: Vec<(String, usize)>,
    /// 统计需要重算（消息新增/淘汰/清空时置位，由事件泵节流消费）
    pub topics_dirty: bool,
    /// 上次统计重算时刻，用于事件泵限流
    pub topics_last_recalc: Instant,
    /// GPUI List 状态 - 主题树（虚拟化渲染）
    pub topic_list_state: ListState,
    /// 主题树根节点集合
    pub topic_tree: Vec<TopicTreeNode>,
    /// flatten 后的可见行；render 只读它，不扫描消息
    pub topic_tree_rows: Vec<TopicTreeRow>,
    /// 展开状态（按完整路径）
    pub expanded_topic_paths: HashSet<String>,
    /// 首次构建是否已应用默认展开策略；清空消息时复位
    pub topic_tree_init_done: bool,

    /// 消息气泡的焦点句柄（每个 tab 一个）。
    ///
    /// 气泡正文用 `SelectableText` 后，Ctrl/Cmd+C 的 `Copy` 动作绑定在 gpui-base Root 上，
    /// 必须先有元素在焦点路径上才会派发：点气泡即聚焦它，动作沿 气泡 → … → Root
    /// 冒泡，由 Root 复制窗口级文本选区。焦点若留在发送框，编辑器会先消费 Copy。
    pub bubble_focus: FocusHandle,

    // 服务端和客户端的控制句柄
    pub server_handle: Option<Arc<Mutex<Option<JoinHandle<()>>>>>,
    pub client_handle: Option<Arc<Mutex<Option<JoinHandle<()>>>>>,

    /// 收藏内容集合。Arc 包装使渲染路径 clone 为 O(1) 引用计数,
    /// 避免每次重渲染深拷贝整个集合;修改走 Arc::make_mut。
    pub favorited_contents: Arc<HashSet<String>>,

    // 日志记录相关
    pub log_enabled: bool,
    pub log_file_path: Option<String>,
    pub custom_log_path: Option<String>,
    pub log_writer: Option<Arc<tokio::sync::Mutex<LogWriter>>>,

    // 压测相关状态
    /// Tab 视图模式: 调试 / 压测
    pub view_mode: TabViewMode,
    /// 压测引擎句柄(因 ConnectionTabState: Clone, 用 Arc<Mutex<Option<...>>>)
    pub stress_engine: Option<Arc<Mutex<Option<StressTestEngine>>>>,
    /// 最新统计快照(由事件泵写入, render 同步读)
    pub stress_stats: StressStats,
    /// 最终报告(压测结束后存档)
    pub stress_report: Option<StressReport>,
    /// 当前运行的压测配置快照
    pub stress_config_snapshot: Option<StressTestConfig>,

    // ===== 发送任务(逐行发送) =====
    /// 该 tab 的发送任务列表(引擎句柄 + 运行期状态); 事件泵写入进度
    pub send_tasks: IndexMap<String, SendTaskEntry>,
    /// 发送任务面板(Popover)是否展开
    pub send_task_panel_open: bool,
    /// 展开行清单的任务 id(同一时刻最多一个)
    pub send_task_expanded: Option<String>,
    /// 发送任务图标按钮的窗口坐标(on_prepaint 更新, 供面板锚定)
    pub send_task_button_bounds: Option<Bounds<Pixels>>,

    /// 运行期「结尾追加字符」设置: 下拉改动即时生效(持久化真源为 connection_config.send_trailer)
    pub send_trailer_setting: TrailerSetting,

    // ===== MQTT 订阅/发布（仅 MQTT 客户端；规划 §8.3）=====
    /// 已订阅列表（含启用/等待确认/失败原因，逐 topic 与 SUBACK 对齐）
    pub mqtt_subscriptions: Vec<MqttSubscriptionState>,
    /// 发送区：发布 topic 输入（publish 不允许通配符）
    pub mqtt_publish_topic_input: Entity<InputState>,
    /// 每 tab 共享的 MQTT 发布元数据 cell（规划 D-C/D-D）：与 `periodic_source.mqtt_meta`
    /// 为同一 Arc，是该 tab 全部发送入口（手动/周期/定时/逐行）topic/QoS/retain 的唯一真源；
    /// 非 MQTT tab 恒 None（引擎 `dispatch` 以「cell 是否为 Some」区分是否需要 meta）
    pub mqtt_publish_meta_cell: Arc<RwLock<Option<MqttPublishMeta>>>,
    /// 发送区：发布 QoS
    pub mqtt_publish_qos: Qos,
    /// 发送区：发布 retain 标记
    pub mqtt_publish_retain: bool,
    /// 发送块内错误红字（topic 为空/含通配符等）
    pub mqtt_publish_error: Option<String>,
    /// 发布 topic 历史下拉浮层是否展开（仅 MQTT 发布行）
    pub mqtt_history_open: bool,
    /// 发布 topic 历史下拉按钮的窗口坐标（on_prepaint 更新，供浮层锚定）
    pub mqtt_history_button_bounds: Option<Bounds<Pixels>>,
    /// 订阅块局部错误红字（空 topic / 订阅失败 / 取消失败 / topic 冲突），对齐 `mqtt_publish_error`
    pub mqtt_sub_error: Option<String>,
    /// 视图菜单（数据视图 × 输出格式）是否展开
    pub view_menu_open: bool,
    /// 视图按钮的窗口坐标（on_prepaint 更新，供浮层锚定）
    pub view_button_bounds: Option<Bounds<Pixels>>,
    /// 只看管道解析失败的消息（图表停靠条失败徽标切换）
    pub only_failed: bool,
}

impl ConnectionTabState {
    pub fn new(
        connection_config: ConnectionConfig,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> Self {
        // 从连接配置中恢复发送消息输入模式
        let message_input_mode = connection_config.message_input_mode().to_string();
        // 运行期结尾追加设置的初始值取自持久化配置(下拉改动即时生效, 无需重连)
        let send_trailer = connection_config.send_trailer();
        // 手动发送与周期发送共享的递增序号
        let message_seq = Arc::new(AtomicU64::new(0));
        // 每 tab 共享的 MQTT 发布元数据 cell(规划 D-C): 创建一次 Arc, 同时交给
        // PeriodicSource 与本 tab 自身字段(同一实例), 成为全部发送入口的唯一真源
        let mqtt_publish_meta_cell: Arc<RwLock<Option<MqttPublishMeta>>> =
            Arc::new(RwLock::new(None));
        // 周期发送的实时载荷: 初始为空, 内容/模式由发送框订阅实时写入
        let periodic_source = Arc::new(PeriodicSource::new(
            message_seq.clone(),
            String::new(),
            message_input_mode == "hex",
            mqtt_publish_meta_cell.clone(),
        ));
        Self {
            connection_config,
            connection_status: ConnectionStatus::NotConnected,
            message_list: MessageListState::new(),
            is_connected: false,
            error_message: None,
            error_queue: Vec::new(),
            error_popover_open: false,
            connected_at: None,
            uptime_label: cx.new(|cx| UptimeLabel::new(cx)),
            reconnect_count: 0,
            has_connected_once: false,
            status_hint: None,
            rail_log_bounds: None,
            rail_reply_bounds: None,
            rail_hint: None,
            local_endpoint: None,
            auto_scroll_enabled: true,
            recent_message_ids: VecDeque::new(),
            row_hint_applied: None,
            client_connections: Vec::new(),
            selected_client: None,

            // GPUI List 状态
            // 说明: 不使用 measure_all()。该模式会在首次挂载或宽度变化时渲染并测量
            // 全部条目, 压测场景下消息列表满 1 万条时会导致切 tab 卡顿数秒。
            // 使用默认虚拟化按需测量, 仅渲染可见项。
            message_list_state: {
                let state = ListState::new(0, ListAlignment::Top, px(100.));
                // 跟随语义交给引擎：Tail 模式在 layout 阶段自动把滚动位吸附到末尾，
                // 用户上滚时引擎自行 stop_following，滚回底部再自动 start_following。
                // 项目侧只通过 is_following_tail() 观察并同步勾选框/淘汰策略，
                // 因此 add_* 里不再需要显式 scroll_to。
                state.set_follow_mode(FollowMode::Tail);
                state
            },
            client_list_state: ListState::new(0, ListAlignment::Top, px(32.)),

            bubble_focus: cx.focus_handle(),

            // 消息显示模式默认为原始
            message_display_mode: MessageDisplayMode::Normal,

            // 初始化每个标签页独立的功能
            message_input: Some(cx.new(|cx| {
                EditorState::new(window, cx)
                    .language("json")
                    .line_number(false)
                    .folding(false)
                    // 关闭 Input 内置的原生右键菜单: 由 InputWithMode 统一挂「转换为 Hex/文本」绘制菜单
                    .context_menu(false)
                    .placeholder(t!("connection_tab.message_input_placeholder"))
            })),
            // 消息发送框: 每行 16 字节
            message_hex_editor: Some(cx.new(|cx| {
                HexEditorState::with_inline_bytes_per_row(
                    cx,
                    hex_adapter::INLINE_BYTES_PER_ROW_WIDE,
                )
            })),
            message_input_mode,
            auto_clear_input: true,
            periodic_send_enabled: false,
            periodic_interval_input: {
                let input = cx.new(|cx| InputState::new(window, cx));
                // 设置周期发送的默认值为1000
                input.update(cx, |input, cx| {
                    input.set_value("1000".to_string(), window, cx);
                });
                Some(input)
            },
            periodic_source,
            periodic_interval_handle: IntervalHandle::new(1000),

            keep_last_input: {
                let input = cx.new(|cx| InputState::new(window, cx));
                input.update(cx, |input, cx| {
                    input.set_value(DEFAULT_KEEP_LAST.to_string(), window, cx);
                });
                input
            },
            keep_last_backup: DEFAULT_KEEP_LAST,

            // 消息变量插入（默认收起）
            variable_picker_target: None,
            message_var_button_bounds: None,
            message_seq,

            // 消息搜索（默认收起，无查询词 → 零扫描）
            search_open: false,
            search_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(t!("connection_tab.search_placeholder").to_string())
            }),
            search_query: String::new(),
            search_match_ids: Vec::new(),
            search_cursor: 0,
            search_dirty: false,
            search_last_recalc: Instant::now(),

            // MQTT 主题过滤（默认无过滤、无统计）
            mqtt_side_view: MqttSideView::Subscriptions,
            topic_filter: TopicFilter::None,
            topic_stats: Vec::new(),
            topics_dirty: false,
            topics_last_recalc: Instant::now(),
            topic_list_state: ListState::new(0, ListAlignment::Top, px(32.)),
            topic_tree: Vec::new(),
            topic_tree_rows: Vec::new(),
            expanded_topic_paths: HashSet::new(),
            topic_tree_init_done: false,

            // 初始化服务端和客户端的控制句柄
            server_handle: None,
            client_handle: None,

            favorited_contents: Arc::new(HashSet::new()),

            // 初始化日志记录
            log_enabled: false,
            log_file_path: None,
            custom_log_path: None,
            log_writer: None,

            // 初始化压测状态
            view_mode: TabViewMode::Debug,
            stress_engine: None,
            stress_stats: StressStats::default(),
            stress_report: None,
            stress_config_snapshot: None,

            // 发送任务(初始为空)
            send_tasks: IndexMap::new(),
            send_task_panel_open: false,
            send_task_expanded: None,
            send_task_button_bounds: None,
            send_trailer_setting: TrailerSetting::new(send_trailer),

            // MQTT 订阅/发布（仅 MQTT 客户端；列表乐观维护）
            mqtt_subscriptions: Vec::new(),
            mqtt_publish_topic_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(t!("connection_tab.mqtt_publish_topic_placeholder").to_string())
            }),
            mqtt_publish_meta_cell,
            mqtt_publish_qos: Qos::AtMostOnce,
            mqtt_publish_retain: false,
            mqtt_publish_error: None,
            mqtt_history_open: false,
            mqtt_history_button_bounds: None,
            mqtt_sub_error: None,
            view_menu_open: false,
            view_button_bounds: None,
            only_failed: false,
        }
    }

    pub fn protocol(&self) -> &str {
        match self.connection_config.protocol() {
            ConnectionType::Tcp => "TCP",
            ConnectionType::Udp => "UDP",
            ConnectionType::Mqtt => "MQTT",
        }
    }

    pub fn address(&self) -> String {
        match &self.connection_config {
            ConnectionConfig::Client(config) => {
                format!("{}:{}", config.server_address, config.server_port)
            }
            ConnectionConfig::Server(config) => {
                format!("{}:{}", config.listen_address, config.listen_port)
            }
        }
    }

    pub fn decoder(&self) -> String {
        match &self.connection_config {
            ConnectionConfig::Client(config) => {
                format!("{}", config.decoder_config)
            }
            ConnectionConfig::Server(config) => {
                format!("{}", config.decoder_config)
            }
        }
    }

    /// 客户端过滤是否放行该消息（不含 topic 过滤）。
    ///
    /// 主题统计必须基于这一层：否则选中某 topic 后统计会坍缩成单项，
    /// 用户无法再切换到其它 topic。
    pub fn client_visible(&self, message: &Message) -> bool {
        if let (Some(selected), Some(source)) = (&self.selected_client, &message.source) {
            if source != &selected.to_string() {
                return false;
            }
        }
        true
    }

    /// 消息是否可见（render / 搜索重算统一口径）。
    pub fn message_visible(&self, message: &Message) -> bool {
        if !self.client_visible(message) {
            return false;
        }
        if self.only_failed && !matches!(message.pipe_status(), PipeStatus::Failed { .. }) {
            return false;
        }
        self.topic_filter
            .matches(message.topic.as_deref().unwrap_or(""))
    }

    /// 设置主题过滤，并立即刷新树的可见行（展开选中路径祖先，保证选中项可见）。
    pub fn set_topic_filter(&mut self, filter: TopicFilter) {
        self.topic_filter = filter;
        // 可见集合变了，命中集合需要重算
        self.search_dirty = true;
        self.refresh_topic_tree_rows();
    }

    /// 切换某个树节点的展开状态。
    pub fn toggle_topic_node_expanded(&mut self, full_path: &str) {
        if !self.expanded_topic_paths.remove(full_path) {
            self.expanded_topic_paths.insert(full_path.to_string());
        }
        self.refresh_topic_tree_rows();
    }

    /// 由当前 `topic_stats` 重建树并刷新可见行。
    ///
    /// 只在事件泵 250ms 节流内调用；render 不触发任何构建。
    pub fn rebuild_topic_tree(&mut self) {
        self.topic_tree = build_topic_tree(&self.topic_stats);

        let mut existing_paths = HashSet::new();
        collect_topic_paths(&self.topic_tree, &mut existing_paths);

        // 首次构建（且已有主题）时应用默认展开策略
        if !self.topic_tree_init_done && !self.topic_stats.is_empty() {
            self.topic_tree_init_done = true;
            if self.topic_stats.len() <= TOPIC_TREE_DEFAULT_EXPAND_LIMIT {
                self.expanded_topic_paths = existing_paths.clone();
            } else {
                self.expanded_topic_paths.clear();
            }
        } else {
            // 修剪已不存在的路径，避免展开状态长期累积
            self.expanded_topic_paths
                .retain(|path| existing_paths.contains(path));
        }

        self.refresh_topic_tree_rows();
    }

    /// 重新摊平树并同步虚拟列表行数（不重建树本身）。
    fn refresh_topic_tree_rows(&mut self) {
        // 选中路径的祖先自动展开，保证选中项在树中可见
        if let Some(selected) = self.topic_filter.selected_path() {
            for ancestor in topic_path_ancestors(selected) {
                self.expanded_topic_paths.insert(ancestor);
            }
        }
        let rows = flatten_topic_tree(&self.topic_tree, &self.expanded_topic_paths);
        let old_len = self.topic_tree_rows.len();
        let new_len = rows.len();
        if new_len > old_len {
            self.topic_list_state
                .splice(old_len..old_len, new_len - old_len);
        } else if old_len > new_len {
            self.topic_list_state.splice(new_len..old_len, 0);
        }
        self.topic_tree_rows = rows;
    }

    pub fn add_message(&mut self, message: Message) {
        // 日志记录：异步写入文件
        if self.log_enabled {
            if let Some(log_writer) = &self.log_writer {
                let writer = log_writer.clone();
                let msg = message.clone();
                tokio::spawn(async move {
                    let writer = writer.lock().await;
                    writer.write_message(&msg).await;
                });
            }
        }

        let msg_id = message.id;
        let old_count = self.message_list.messages.len();
        let dropped = self.message_list.add_message(message);
        // 命中集合可能变化：只置脏标记，重算交给事件泵限流消费（此处不做 O(N) 扫描）
        self.search_dirty = true;
        // 主题统计同样只置脏，重算交给事件泵限流消费
        self.topics_dirty = true;

        // 先补尾部、再删头部：每一步都作用在当时的索引空间上
        self.message_list_state.splice(old_count..old_count, 1);
        if dropped > 0 {
            self.message_list_state.splice(0..dropped, 0);
        }

        // 统一行高提示（内部节流）：让滚动条拇指从首帧起长度稳定
        self.refresh_row_hint();

        // 记录为「新到达」，渲染时播放入场动画（过期/上限由事件泵节拍清理）
        self.recent_message_ids.push_back((msg_id, Instant::now()));

        // 无需显式 scroll_to：跟随时由引擎 Tail 模式在 layout 阶段吸附末尾，
        // 未跟随时（用户上滚）更不能把视图拉回底部。
    }

    /// 批量添加消息：仅触发一次列表状态更新 + 一次滚动，用于高并发消息洪泛场景。
    /// 日志记录同样批量触发，避免逐条 spawn。
    pub fn add_messages_batch(&mut self, messages: Vec<Message>) {
        if messages.is_empty() {
            return;
        }

        // 日志记录：批量异步写入
        if self.log_enabled {
            if let Some(log_writer) = &self.log_writer {
                let writer = log_writer.clone();
                let msgs = messages.clone();
                tokio::spawn(async move {
                    let writer = writer.lock().await;
                    for msg in &msgs {
                        writer.write_message(msg).await;
                    }
                });
            }
        }

        // 洪泛降级：单拍到达条数超阈值时整拍不记录，即整拍不播入场动画
        let recent_ids: Vec<u64> = if messages.len() <= ROW_ANIM_FLOOD_THRESHOLD {
            messages.iter().map(|m| m.id).collect()
        } else {
            Vec::new()
        };

        let old_count = self.message_list.messages.len();
        let added = messages.len();
        let dropped = self.message_list.add_messages_batch(messages);
        // 命中集合可能变化：只置脏标记，重算交给事件泵限流消费（此处不做 O(N) 扫描）
        self.search_dirty = true;
        // 主题统计同样只置脏，重算交给事件泵限流消费
        self.topics_dirty = true;

        // 先补尾部、再删头部：尾部 splice 必须无条件执行，
        // 否则 GPUI 的 item_count 会与 Vec 长度错位
        if added > 0 {
            self.message_list_state.splice(old_count..old_count, added);
        }
        if dropped > 0 {
            self.message_list_state.splice(0..dropped, 0);
        }

        // 统一行高提示（内部节流）：让滚动条拇指从首帧起长度稳定
        self.refresh_row_hint();

        // 记录为「新到达」（同一拍共用一个时间戳，便于按窗口整体过期）
        let now = Instant::now();
        for id in recent_ids {
            self.recent_message_ids.push_back((id, now));
        }

        // 批末不再显式滚动：跟随时由引擎 Tail 模式吸附末尾。
    }

    /// 给消息列表施加统一行高提示，让滚动条拇指从首帧起长度稳定。
    ///
    /// 未测量条目若无 `size_hint`，在 `items.summary().height` 中按 `px(0.)` 计入，
    /// 于是内容总高被严重低估：拇指初始接近满轨，随滚动被逐渐测量而收缩。
    /// 施加 hint 后总高≈`count × H`，拇指首帧即稳定；真实高度在渲染时逐项替换
    /// hint，故不影响布局与命中。
    ///
    /// 该操作会把全部条目重建为「带 hint 的未测量项」，代价 O(N)（SumTree 重建），
    /// 压测下不可每拍执行，故节流：仅在**条目数变化**且距上次施加达到
    /// [`ROW_HINT_MIN_INTERVAL`] 时才重新施加。
    fn refresh_row_hint(&mut self) {
        let count = self.message_list.messages.len();
        if count == 0 {
            return;
        }
        let due = match self.row_hint_applied {
            // 尚未施加过：首条消息到达立即施加一次，保证首帧拇指即稳定
            None => true,
            Some((last_count, at)) => last_count != count && at.elapsed() >= ROW_HINT_MIN_INTERVAL,
        };
        if !due {
            return;
        }
        // ListState 内部为共享 Rc<RefCell<..>>，clone 后施加对原实例同样生效
        let _ = self
            .message_list_state
            .clone()
            .with_uniform_item_height(MESSAGE_ROW_HINT_HEIGHT);
        self.row_hint_applied = Some((count, Instant::now()));
    }

    pub fn disconnect(&mut self) {
        self.is_connected = false;
        self.connection_status = ConnectionStatus::Disconnected;
        self.client_connections.clear();
        self.client_list_state.reset(0);
        self.selected_client = None;

        // 关闭日志文件（同步等待 close/flush，确保日志数据不丢失）
        // 使用 block_in_place + block_on 同步执行，避免 fire-and-forget spawn 在进程退出时没机会执行
        if let Some(log_writer) = self.log_writer.take() {
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async move {
                    // 1 秒超时，避免文件系统异常时卡住退出流程
                    let _ = tokio::time::timeout(std::time::Duration::from_secs(1), async {
                        let mut writer = log_writer.lock().await;
                        writer.close().await;
                    })
                    .await;
                });
            });
        }
        self.log_enabled = false;

        // 停止服务端任务
        if let Some(handle) = &self.server_handle {
            if let Ok(mut guard) = handle.lock() {
                if let Some(join_handle) = guard.take() {
                    // 尝试取消服务端任务
                    join_handle.abort();
                    info!("[ConnectionTabState] 服务端任务已取消");
                }
            }
        }

        // 停止客户端任务
        if let Some(handle) = &self.client_handle {
            if let Ok(mut guard) = handle.lock() {
                if let Some(join_handle) = guard.take() {
                    // 尝试取消客户端任务
                    join_handle.abort();
                    info!("[ConnectionTabState] 客户端任务已取消");
                }
            }
        }

        // 停止压测引擎(协作取消 + abort 兜底)
        if let Some(engine_arc) = &self.stress_engine {
            if let Ok(mut engine_guard) = engine_arc.lock() {
                if let Some(mut engine) = engine_guard.take() {
                    engine.stop();
                    info!("[ConnectionTabState] 压测引擎已停止");
                }
            }
        }
        self.stress_engine = None;

        // 断开连接时暂停发送任务(保留, 可重连后继续), 不删除。
        // 引擎对外部断开无感(它只感知写通道失败), 这里主动暂停并附原因。
        for entry in self.send_tasks.values() {
            if let Ok(guard) = entry.engine.lock() {
                if let Some(engine) = guard.as_ref() {
                    engine.pause(Some(t!("send_task.reason_disconnected").to_string()));
                }
            }
        }
    }
}

/// 连接标签页组件
pub struct ConnectionTab<'a> {
    app: &'a NetAssistantApp,
    tab_id: String,
    tab_state: &'a ConnectionTabState,
}

impl<'a> ConnectionTab<'a> {
    pub fn new(
        app: &'a NetAssistantApp,
        tab_id: String,
        tab_state: &'a ConnectionTabState,
    ) -> Self {
        Self {
            app,
            tab_id,
            tab_state,
        }
    }

    /// 渲染通用输入框组件（支持文本/十六进制模式）
    fn render_input_with_mode(
        &self,
        input_state: &Entity<EditorState>,
        hex_editor: Option<&Entity<HexEditorState>>,
        mode: &str,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        // hex 编辑器状态同步(值变化时才重解析; 渲染层只读不更新)
        if let Some(editor) = hex_editor {
            hex_adapter::sync(editor, input_state, cx);
        }
        InputWithMode::render(input_state, hex_editor, mode, theme, window, cx)
    }

    pub fn render(
        self,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        // 浮层先于根节点构建: 消费 self 前取好 target 与按钮坐标
        let variable_picker = self.render_variable_picker_overlay(&theme, cx);
        let send_task_overlay = self.render_send_task_overlay(&theme, cx);
        let mqtt_history_overlay = self.render_mqtt_history_overlay(&theme, cx);
        let view_menu_overlay = self.render_view_menu_overlay(&theme, cx);
        let rail_hint_overlay = self.render_rail_hint_overlay(&theme, window, cx);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .bg(theme.background)
            // 连接错误横条：横跨信息栏与消息区，折叠信息栏后仍然可见
            .children(self.render_error_bar(cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    // min_h_0: 解除 min-content 钉死, 保证压测面板滚动容器拿到受限高度
                    .min_h_0()
                    .bg(theme.background)
                    // 拖拽信息栏宽度：事件挂在整行上，鼠标移出手柄后仍能继续跟随
                    .on_mouse_move(cx.listener(|app, event: &MouseMoveEvent, _window, cx| {
                        if app.info_panel_resizing {
                            app.resize_info_panel(event.position.x, cx);
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|app, _event, _window, cx| {
                            if app.info_panel_resizing {
                                app.end_info_panel_resize(cx);
                            }
                        }),
                    )
                    .child(self.render_connection_info(window, cx))
                    // 折叠态不支持拖宽，手柄一并隐藏，少一条多余的竖线
                    .when(!self.app.info_panel_collapsed, |this| {
                        this.child(self.render_info_resize_handle(cx))
                    })
                    .child(self.render_right_panel(window, cx))
                    // 变量浮层: deferred 独立合成层, 挂在根节点避免被滚动区裁剪
                    .children(variable_picker)
                    // 发送任务面板: 同样挂在根节点, 锚定任务图标按钮
                    .children(send_task_overlay)
                    // MQTT 发布 topic 历史下拉: 挂在根节点, 锚定发布行下拉按钮
                    .children(mqtt_history_overlay)
                    // 视图菜单（数据视图 × 输出格式）: 挂在根节点, 锚定视图 chip
                    .children(view_menu_overlay)
                    // 折叠竖条开关的点击反馈气泡: 挂在根节点, 锚定竖条图标
                    .children(rail_hint_overlay),
            )
    }

    /// 连接错误横条 + 可展开的详情区
    ///
    /// 错误不是通知，是阻塞性问题：不自动消失，只在「连接成功」或「用户关闭」时清除。
    /// 首次出现展示摘要，点击展开可查看全部条目与重新连接入口。
    fn render_error_bar(&self, cx: &mut Context<NetAssistantApp>) -> Option<Div> {
        let theme = cx.theme().clone();
        let tab = self.app.connection_tabs.get(&self.app.active_tab)?;
        if tab.error_queue.is_empty() {
            return None;
        }
        let latest = tab.error_queue.last()?;
        let total: u32 = tab.error_queue.iter().map(|e| e.count).sum();
        let open = tab.error_popover_open;
        let entries: Vec<(String, String, u32)> = tab
            .error_queue
            .iter()
            .rev()
            .map(|e| (e.address.clone(), e.message.clone(), e.count))
            .collect();

        Some(
            div()
                .w_full()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .id("connection-error-bar")
                        .h(px(30.0))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .bg(theme.danger.alpha(0.08))
                        .cursor_pointer()
                        .child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(theme.danger)
                                .flex_shrink_0(),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(11.0))
                                .text_color(theme.danger)
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(latest.message.clone()),
                        )
                        .when(total > 1, |bar| {
                            bar.child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(10.0))
                                    .text_color(theme.danger)
                                    .child(format!("×{}", total)),
                            )
                        })
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(10.0))
                                .text_color(theme.muted_foreground)
                                .child(if open { "▲" } else { "▼" }),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|app, _event, _window, cx| {
                                app.toggle_error_popover(cx);
                            }),
                        ),
                )
                .when(open, |bar| {
                    bar.child(
                        div()
                            .px_3()
                            .py_2()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .bg(theme.background)
                            .children(entries.into_iter().map(|(address, message, count)| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .font_family(theme.mono_font_family.clone())
                                                    .text_color(theme.muted_foreground)
                                                    .child(address),
                                            )
                                            .when(count > 1, |row| {
                                                row.child(
                                                    div()
                                                        .text_size(px(10.0))
                                                        .text_color(theme.danger)
                                                        .child(format!("×{}", count)),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(theme.muted_foreground)
                                            .child(message),
                                    )
                            }))
                            .child(
                                div()
                                    .id("error-bar-reconnect")
                                    .h(px(24.0))
                                    .px_3()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(4.0))
                                    .bg(theme.danger)
                                    .cursor_pointer()
                                    .text_size(px(11.0))
                                    .text_color(theme.danger_foreground)
                                    .child(t!("connection_tab.reconnect").to_string())
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|app, _event, _window, cx| {
                                            let tab_id = app.active_tab.clone();
                                            app.toggle_connection(tab_id, cx);
                                        }),
                                    ),
                            ),
                    )
                }),
        )
    }

    /// 信息栏右侧的拖拽手柄：与左侧连接列表共用同一条分隔条样式
    fn render_info_resize_handle(&self, cx: &mut Context<NetAssistantApp>) -> impl IntoElement {
        let theme = cx.theme().clone();
        crate::ui::resize_handle(&theme, self.app.info_panel_resizing).on_mouse_down(
            MouseButton::Left,
            cx.listener(|app, event: &MouseDownEvent, _window, cx| {
                app.start_info_panel_resize(event.position.x, cx);
            }),
        )
    }

    /// 渲染发送任务面板浮层(展开时才返回 Some)
    fn render_send_task_overlay(
        &self,
        theme: &Theme,
        cx: &mut Context<NetAssistantApp>,
    ) -> Option<AnyElement> {
        // 与变量浮层同理: 切到压测视图时发送区不可见, 不渲染锚在旧坐标的浮层
        if self.tab_state.view_mode != TabViewMode::Debug {
            return None;
        }
        SendTaskPanel::new(self.tab_id.clone(), self.tab_state).render_overlay(theme, cx)
    }

    /// 渲染 MQTT 发布 topic 历史下拉浮层(展开时才返回 Some)。
    ///
    /// 列表 = 当前连接最近成功手动发送过的 topic+QoS+retain(按 connection_id 隔离);
    /// 选中回填输入框/QoS/retain 与共享 cell(不自动发送); 底部「清空历史」仅清当前连接。
    fn render_mqtt_history_overlay(
        &self,
        theme: &Theme,
        cx: &mut Context<NetAssistantApp>,
    ) -> Option<AnyElement> {
        // 仅调试视图的 MQTT 连接有发布行; 切走或非 MQTT 时不渲染锚在旧坐标的浮层
        if self.tab_state.view_mode != TabViewMode::Debug
            || self.tab_state.connection_config.protocol() != ConnectionType::Mqtt
        {
            return None;
        }
        // 折叠态下发布行不再渲染，on_prepaint 的锚点坐标必然过期：
        // 宁可不显示，也不能把浮层画在按钮原来的位置。
        if self.app.info_panel_collapsed {
            return None;
        }
        if !self.tab_state.mqtt_history_open {
            return None;
        }
        let bounds = self.tab_state.mqtt_history_button_bounds?;

        let tab_id = self.tab_id.clone();
        let history: Vec<MqttTopicHistoryEntry> =
            self.app.storage.mqtt_topic_history(&tab_id).to_vec();

        // 点击面板外: 收起
        let dismiss_entity = cx.entity().clone();
        let dismiss_tab_id = tab_id.clone();
        let dismiss_handler: Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static> =
            Box::new(move |_event, _window, cx| {
                dismiss_entity.update(cx, |app, cx| {
                    if let Some(tab) = app.connection_tabs.get_mut(&dismiss_tab_id) {
                        tab.mqtt_history_open = false;
                    }
                    cx.notify();
                });
            });

        // 底部「清空历史」: 仅清当前连接
        let clear_entity = cx.entity().clone();
        let clear_tab_id = tab_id.clone();
        let clear_button = div()
            .flex_shrink_0()
            .px_3()
            .py_2()
            .border_t_1()
            .border_color(theme.border)
            .cursor_pointer()
            .hover(|s| s.bg(theme.border))
            .text_xs()
            .text_color(theme.danger)
            .child(t!("mqtt_history.clear").to_string())
            .on_mouse_down(MouseButton::Left, move |_event, _window, cx: &mut App| {
                clear_entity.update(cx, |app, cx| {
                    app.clear_mqtt_topic_history_for_tab(&clear_tab_id, cx);
                });
            });

        // 列表项: topic(等宽省略) + QoS 徽标 + retain 标记
        let rows: Vec<AnyElement> = history
            .iter()
            .map(|entry| {
                let entry = entry.clone();
                let pick_entity = cx.entity().clone();
                let pick_tab_id = tab_id.clone();
                let qos = Qos::try_from(entry.qos).unwrap_or(Qos::AtMostOnce);
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py_1p5()
                    .cursor_pointer()
                    .hover(|d| d.bg(theme.border))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_xs()
                            .font_family("JetBrains Mono")
                            .text_color(theme.foreground)
                            .text_ellipsis()
                            .child(entry.topic.clone()),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(theme.secondary)
                                    .text_color(theme.secondary_foreground)
                                    .text_xs()
                                    .child(qos_label(qos)),
                            )
                            .when(entry.retain, |d| {
                                d.child(
                                    div()
                                        .px_1p5()
                                        .py_0p5()
                                        .rounded_md()
                                        .bg(theme.secondary)
                                        .text_color(theme.secondary_foreground)
                                        .text_xs()
                                        .child("R"),
                                )
                            }),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        move |_event, window: &mut Window, cx: &mut App| {
                            let entry = entry.clone();
                            pick_entity.update(cx, |app, cx| {
                                app.apply_mqtt_topic_history(&pick_tab_id, entry, window, cx);
                            });
                        },
                    )
                    .into_any_element()
            })
            .collect();

        let body: AnyElement = if history.is_empty() {
            div()
                .flex_1()
                .items_center()
                .justify_center()
                .p_6()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(t!("mqtt_history.empty").to_string())
                .into_any_element()
        } else {
            div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(div().size_full().overflow_y_scrollbar().children(rows))
                .into_any_element()
        };

        let popup = anchored()
            .anchor(Anchor::TopRight)
            .position(bounds.bottom_right())
            .offset(point(px(0.0), px(4.0)))
            .snap_to_window_with_margin(px(8.0))
            .child(
                div()
                    .occlude()
                    .w(px(320.0))
                    .max_h(px(360.0))
                    .flex()
                    .flex_col()
                    .bg(theme.background)
                    .border_1()
                    .border_color(theme.border)
                    .rounded_md()
                    .shadow_lg()
                    .overflow_hidden()
                    .on_mouse_down_out(dismiss_handler)
                    .child(body)
                    .child(clear_button),
            );

        Some(
            deferred(popup)
                .with_priority(gpui_kit::base::POPUP_PRIORITY)
                .into_any_element(),
        )
    }

    /// 视图菜单：数据视图（原始 / 各命名管道）× 输出格式（原始 / 美化 / 压缩）。
    ///
    /// 规划 D8：两个维度放进同一个浮层，但格式用三段式而不是循环按钮——
    /// 组合从 3 种变成 3×N，循环按钮会让高频操作退化成多次点击。
    fn render_view_menu_overlay(
        &self,
        theme: &Theme,
        cx: &mut Context<NetAssistantApp>,
    ) -> Option<AnyElement> {
        if !self.tab_state.view_menu_open {
            return None;
        }
        let bounds = self.tab_state.view_button_bounds?;
        let view = self.app.pipeline_views.get(&self.tab_id)?;
        let pipelines = self.app.storage.display_pipelines().clone();
        let selection = view.selection.clone();
        let view_error = view.error.clone();
        let counters = self.tab_state.message_list.view_counters;
        let unprotected = !self.app.secrets.backend().is_protected();
        let tab_id = self.tab_id.clone();

        // 面板外点击收起
        let dismiss_entity = cx.entity().clone();
        let dismiss_tab_id = tab_id.clone();
        let dismiss_handler: Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static> =
            Box::new(move |_event, _window, cx| {
                dismiss_entity.update(cx, |app, cx| {
                    if let Some(tab) = app.connection_tabs.get_mut(&dismiss_tab_id) {
                        tab.view_menu_open = false;
                    }
                    cx.notify();
                });
            });

        let mut rows: Vec<AnyElement> = Vec::new();

        // 原始视图
        rows.push({
            let pick_tab = tab_id.clone();
            let active = selection.is_raw();
            div()
                .id("view-row-raw")
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .py_1p5()
                .cursor_pointer()
                .text_xs()
                .when(active, |d| d.text_color(theme.primary))
                .hover(|d| d.bg(theme.secondary))
                .child(t!("pipeline_view.raw").to_string())
                .when(active, |d| d.child("✓"))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _event, _window, cx| {
                        app.select_display_pipeline(pick_tab.clone(), None, cx);
                    }),
                )
                .into_any_element()
        });

        for pipeline in &pipelines.items {
            let pick_tab = tab_id.clone();
            let id = pipeline.id.clone();
            let active = selection.pipeline_id.as_deref() == Some(id.as_str());
            rows.push(
                div()
                    .id(format!("view-row-{}", id))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py_1p5()
                    .cursor_pointer()
                    .text_xs()
                    .when(active, |d| d.text_color(theme.primary))
                    .hover(|d| d.bg(theme.secondary))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_ellipsis()
                            .child(pipeline.name.clone()),
                    )
                    .when(active, |d| d.child("✓"))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _event, _window, cx| {
                            app.select_display_pipeline(pick_tab.clone(), Some(id.clone()), cx);
                        }),
                    )
                    .into_any_element(),
            );
        }

        // 输出格式（三段式）
        let format_row = {
            let mut segmented = div().flex().gap_1();
            for mode in [
                MessageDisplayMode::Normal,
                MessageDisplayMode::JsonPretty,
                MessageDisplayMode::JsonMinified,
            ] {
                let pick_tab = tab_id.clone();
                let active = selection.format == mode;
                segmented = segmented.child(
                    div()
                        .id(format!("view-format-{:?}", mode))
                        .flex_1()
                        .text_center()
                        .py_1()
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .text_xs()
                        .when(active, |d| {
                            d.bg(theme.primary).text_color(theme.primary_foreground)
                        })
                        .when(!active, |d| d.bg(theme.secondary))
                        .child(mode.label().to_string())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |app, _event, _window, cx| {
                                app.set_display_format(pick_tab.clone(), mode, cx);
                            }),
                        ),
                );
            }
            div()
                .px_3()
                .py_1p5()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(t!("pipeline_view.format_label").to_string()),
                )
                .child(segmented)
        };

        // 三态计数（窗口口径）
        let counters_row = div()
            .px_3()
            .pb_1()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(
                t!(
                    "pipeline_view.counters",
                    ok = counters.ok,
                    failed = counters.failed,
                    skipped = counters.skipped
                )
                .to_string(),
            );

        // 底部动作
        let manage_row = {
            let manage_tab = tab_id.clone();
            div()
                .id("view-manage")
                .px_3()
                .py_2()
                .border_t_1()
                .border_color(theme.border)
                .cursor_pointer()
                .text_xs()
                .hover(|d| d.bg(theme.secondary))
                .child(t!("pipeline_view.manage").to_string())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _event, window, cx| {
                        if let Some(tab) = app.connection_tabs.get_mut(&manage_tab) {
                            tab.view_menu_open = false;
                        }
                        app.open_pipeline_editor(manage_tab.clone(), window, cx);
                    }),
                )
        };
        let chart_row = {
            let chart_tab = tab_id.clone();
            div()
                .id("view-chart")
                .px_3()
                .py_2()
                .border_t_1()
                .border_color(theme.border)
                .cursor_pointer()
                .text_xs()
                .hover(|d| d.bg(theme.secondary))
                .child(t!("chart_dock.edit").to_string())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _event, window, cx| {
                        if let Some(tab) = app.connection_tabs.get_mut(&chart_tab) {
                            tab.view_menu_open = false;
                        }
                        app.open_chart_dialog(chart_tab.clone(), window, cx);
                    }),
                )
        };

        let error_row = view_error.map(|error| {
            div()
                .px_3()
                .py_1()
                .text_xs()
                .text_color(theme.danger)
                .child(error)
        });
        let unprotected_row = unprotected.then(|| {
            div()
                .px_3()
                .pb_1()
                .text_xs()
                .text_color(theme.warning)
                .child(t!("pipeline_view.keys_unprotected").to_string())
        });
        let empty_row = pipelines.items.is_empty().then(|| {
            div()
                .px_3()
                .py_1()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(t!("pipeline_view.empty").to_string())
        });

        let popup = anchored()
            .anchor(Anchor::TopRight)
            .position(bounds.bottom_right())
            .offset(point(px(0.0), px(4.0)))
            .snap_to_window_with_margin(px(8.0))
            .child(
                div()
                    .occlude()
                    .w(px(300.0))
                    .max_h(px(440.0))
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
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("pipeline_view.data_label").to_string()),
                    )
                    .children(rows)
                    .children(error_row)
                    .children(empty_row)
                    .child(format_row)
                    .child(counters_row)
                    .children(unprotected_row)
                    .child(manage_row)
                    .child(chart_row),
            );

        Some(
            deferred(popup)
                .with_priority(gpui_kit::base::POPUP_PRIORITY)
                .into_any_element(),
        )
    }

    /// 折叠竖条开关（日志 / 自动回复）点击后的反馈气泡。
    ///
    /// 不复用 `.tooltip()`：框架 tooltip 在鼠标按下时会主动 hide，且在指针离开
    /// 触发区前不再显示（见 gpui-component `tooltip.rs`），正好与"点完给反馈"
    /// 相反；这里只借用 `Tooltip` 的渲染外观，显示时机由自己控制。
    fn render_rail_hint_overlay(
        &self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> Option<AnyElement> {
        // 只有折叠态才有竖条图标；展开后图标不存在，锚点坐标已失效
        if !self.app.info_panel_collapsed {
            return None;
        }
        let hint = self.tab_state.rail_hint.as_ref()?;
        // 图标右侧起、向上偏 6px，视觉上近似与 22px 图标垂直居中
        let position = point(
            hint.anchor.origin.x + hint.anchor.size.width + px(8.0),
            hint.anchor.origin.y - px(6.0),
        );
        let positive = hint.positive;
        let text = hint.text.clone();
        let detail = hint.detail.clone();
        let tone = if positive {
            theme.success
        } else {
            theme.muted_foreground
        };
        let muted = theme.muted_foreground;
        let foreground = theme.foreground;

        let tip = Tooltip::element(move |_window, _cx| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .w(px(5.0))
                                .h(px(5.0))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(tone),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_medium()
                                .text_color(foreground)
                                .whitespace_nowrap()
                                .child(text.clone()),
                        ),
                )
                .when(!detail.is_empty(), |col| {
                    col.child(
                        div()
                            .text_size(px(10.0))
                            .text_color(muted)
                            .whitespace_nowrap()
                            .child(detail.clone()),
                    )
                })
        })
        .build(window, cx);

        let popup = anchored()
            .anchor(Anchor::TopLeft)
            .position(position)
            .snap_to_window_with_margin(px(8.0))
            .child(tip);

        Some(
            deferred(popup)
                .with_priority(gpui_kit::base::POPUP_PRIORITY)
                .into_any_element(),
        )
    }

    /// 渲染「插入变量」浮层(消息区与自动回复区共用一个, 按 target 选择锚点与插入目标)
    ///
    /// 返回 None 表示当前无浮层(target 未开启, 或按钮尚未 on_prepaint 拿到坐标)。
    fn render_variable_picker_overlay(
        &self,
        theme: &Theme,
        cx: &mut Context<NetAssistantApp>,
    ) -> Option<AnyElement> {
        // 浮层挂在 ConnectionTab 根节点, 不随调试内容卸载:
        // 切到压测视图时消息区/自动回复区均不可见, 若继续渲染会残留一个锚在旧坐标的浮层
        if self.tab_state.view_mode != TabViewMode::Debug {
            return None;
        }
        let target = self.tab_state.variable_picker_target?;
        let bounds = match target {
            VariablePickerTarget::Message => self.tab_state.message_var_button_bounds?,
        };

        let tab_id = self.tab_id.clone();
        // 点击面板外: 仅收起浮层
        let dismiss_entity = cx.entity().clone();
        let dismiss_tab_id = tab_id.clone();
        // 点击某行变量: 插入到对应输入框的光标处并收起
        let pick_entity = cx.entity().clone();

        Some(
            render_variable_picker(
                message_variable_items(),
                bounds,
                theme,
                Box::new(
                    move |_event: &MouseDownEvent, _window: &mut Window, cx: &mut App| {
                        dismiss_entity.update(cx, |app, cx| {
                            if let Some(tab_state) = app.connection_tabs.get_mut(&dismiss_tab_id) {
                                tab_state.variable_picker_target = None;
                            }
                            cx.notify();
                        });
                    },
                ),
                Box::new(
                    move |item: &VariableItem, window: &mut Window, cx: &mut App| {
                        pick_entity.update(cx, |app, cx| {
                            app.insert_message_variable(&tab_id, item.insert_text, window, cx);
                        });
                    },
                ),
            )
            .into_any_element(),
        )
    }

    /// 右侧面板: 顶部 调试/压测 tab 切换 + 内容区
    fn render_right_panel(
        &self,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> AnyElement {
        let theme = cx.theme().clone();
        let is_client = self.tab_state.connection_config.is_client();
        let is_mqtt = self.tab_state.connection_config.protocol() == ConnectionType::Mqtt;
        let view_mode = self.tab_state.view_mode;
        let tab_id = self.tab_id.clone();

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            // 顶部 tab 切换栏(仅客户端且有压测能力时显示; MQTT 隐藏压测 tab, 规划 D-8)
            .when(is_client && !is_mqtt, |d| {
                d.child(self.render_view_mode_tabs(&theme, view_mode, tab_id.clone(), cx))
            })
            // 内容区
            .child(if view_mode == TabViewMode::Stress {
                StressPanel::new(tab_id.clone(), self.tab_state)
                    .render(window, cx)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .child(self.render_message_area(window, cx))
                    .child(self.render_send_area(window, cx))
                    .into_any_element()
            })
            .into_any_element()
    }

    /// 渲染 调试/压测 视图模式 tab 切换栏
    fn render_view_mode_tabs(
        &self,
        theme: &Theme,
        view_mode: TabViewMode,
        tab_id: String,
        cx: &mut Context<NetAssistantApp>,
    ) -> Div {
        let is_debug = view_mode == TabViewMode::Debug;
        let is_stress = view_mode == TabViewMode::Stress;
        let tab_id_debug = tab_id.clone();
        let tab_id_stress = tab_id.clone();

        div()
            .flex()
            .items_center()
            .gap_1()
            .px_2()
            .py_1()
            .border_b_1()
            .border_color(theme.border)
            .bg(theme.secondary)
            // 调试 tab
            .child(
                div()
                    .id("tab-debug")
                    .px_4()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when(is_debug, |d| d.bg(theme.primary).hover(|s| s.opacity(0.9)))
                    .when(!is_debug, |d| d.hover(|s| s.bg(theme.border)))
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(if is_debug {
                                theme.primary_foreground
                            } else {
                                theme.muted_foreground
                            })
                            .child(t!("connection_tab.tab_debug").to_string()),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app: &mut NetAssistantApp, _, _, cx| {
                            app.switch_tab_view_mode(tab_id_debug.clone(), TabViewMode::Debug, cx);
                        }),
                    ),
            )
            // 压测 tab
            .child(
                div()
                    .id("tab-stress")
                    .px_4()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .when(is_stress, |d| d.bg(theme.primary).hover(|s| s.opacity(0.9)))
                    .when(!is_stress, |d| d.hover(|s| s.bg(theme.border)))
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(if is_stress {
                                theme.primary_foreground
                            } else {
                                theme.muted_foreground
                            })
                            .child(t!("connection_tab.tab_stress").to_string()),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app: &mut NetAssistantApp, _, _, cx| {
                            app.switch_tab_view_mode(
                                tab_id_stress.clone(),
                                TabViewMode::Stress,
                                cx,
                            );
                        }),
                    ),
            )
    }

    /// 渲染连接信息区域（左侧面板）
    fn render_connection_info(
        &self,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tab_id = self.tab_id.clone();
        let dark = matches!(theme.mode, ThemeMode::Dark);

        let is_connected = self.tab_state.is_connected;
        let is_client = self.tab_state.connection_config.is_client();
        let is_mqtt = self.tab_state.connection_config.protocol() == ConnectionType::Mqtt;

        // 自动回复总闸：竖条图标的填充态与它同源，保证两处状态一致
        let gate_on = self.app.reply_connection_enabled(&self.tab_id);
        // 折叠态角标数据源：服务端客户端条目数 / MQTT 订阅数
        let client_count = self.tab_state.client_list_state.item_count();
        let subs_count = self.tab_state.mqtt_subscriptions.len();

        // 折叠态：28px 竖条，三段分区（顶部徽标 / 中段图标 / 底部操作）。
        // 目的是"窄而不空"：状态点承担异常提醒，分区让留白看起来是有意的。
        if self.app.info_panel_collapsed {
            // 状态点：出错（红）> 已连接（绿）> 其它（灰）。
            // 重连中的黄色在接入 error_queue 后细化。
            let has_error = self.tab_state.error_message.is_some();
            let status_color: Hsla = if has_error {
                theme.danger
            } else if is_connected {
                theme.success
            } else {
                gpui_kit::rgb(0x9ca3af).into()
            };
            let status_text: String = if has_error {
                self.tab_state.error_message.clone().unwrap_or_default()
            } else {
                format!("{}", self.tab_state.connection_status)
            };

            return div()
                .id("info-panel-rail")
                .flex()
                .flex_col()
                .items_center()
                .w(px(28.0))
                .h_full()
                .flex_shrink_0()
                // 用浅灰底与右侧白色消息区区分：去掉了边框线，靠底色差分隔
                .bg(theme.secondary)
                // 左侧状态色只在异常时出现：正常态不画，避免常驻竖线噪音
                .when(has_error, |panel| {
                    panel.child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .w(px(2.0))
                            .bg(theme.danger),
                    )
                })
                // 顶部区：协议徽标 + 叠角状态点
                .child(
                    div()
                        .id("info-rail-top")
                        .w_full()
                        .h(px(40.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(theme.secondary_hover)
                        // 折叠态看不到统计，悬停顶部区给出收发总量
                        .tooltip({
                            let stats = format!(
                                "{} · {} · {}",
                                t!(
                                    "connection_tab.sent_stat",
                                    count = self.tab_state.message_list.total_sent
                                ),
                                t!(
                                    "connection_tab.received_stat",
                                    count = self.tab_state.message_list.total_received
                                ),
                                t!(
                                    "connection_tab.total_stat",
                                    count = self.tab_state.message_list.total_messages()
                                ),
                            );
                            move |window, cx| Tooltip::new(stats.clone()).build(window, cx)
                        })
                        .child(
                            div()
                                .child(protocol_badge(
                                    self.tab_state.connection_config.protocol(),
                                    dark,
                                    px(16.0),
                                    theme.mono_font_family.clone(),
                                ))
                                .child(
                                    div()
                                        .id("info-panel-rail-status")
                                        .absolute()
                                        .top(px(-2.0))
                                        .right(px(-2.0))
                                        .w(px(8.0))
                                        .h(px(8.0))
                                        .rounded_full()
                                        .bg(status_color)
                                        .border_1()
                                        .border_color(theme.secondary)
                                        .cursor_pointer()
                                        .tooltip(move |window, cx| {
                                            Tooltip::new(status_text.clone()).build(window, cx)
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|app, _event, _window, cx| {
                                                // 点状态点直接回到面板看错误全文
                                                if app.info_panel_collapsed {
                                                    app.toggle_info_panel(cx);
                                                }
                                            }),
                                        ),
                                ),
                        ),
                )
                // 中段：图标锚点（填充=开 / 描边=关；点击立即生效，不弹面板）
                .child(
                    div()
                        .w_full()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .pt(px(8.0))
                        // 自动回复总闸：复用展开态开关的完整入口（改配置 + 同步到网络），
                        // 不能只调 storage，否则会出现"开着但不回复"
                        .child({
                            // tooltip 带上当前状态与动作方向：hover 时就能知道"点下去会怎样"
                            let reply_tip = if gate_on {
                                t!("connection_tab.rail_reply_tooltip_on").to_string()
                            } else {
                                t!("connection_tab.rail_reply_tooltip_off").to_string()
                            };
                            // on_prepaint 需挂在 Div 上, 必须在 .id()/.tooltip() 之前调用
                            let prepaint_entity = cx.entity().clone();
                            let prepaint_tab_id = tab_id.clone();
                            let prepaint_handler: Box<
                                dyn Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
                            > = Box::new(move |bounds, _window, cx| {
                                prepaint_entity.update(cx, |app, _| {
                                    if let Some(tab) = app.connection_tabs.get_mut(&prepaint_tab_id)
                                    {
                                        tab.rail_reply_bounds = Some(bounds);
                                    }
                                });
                            });
                            div()
                                .on_prepaint(prepaint_handler)
                                .id("info-rail-reply")
                                .w(px(22.0))
                                .h(px(22.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .when(gate_on, |d| {
                                    d.bg(theme.background)
                                        .border_1()
                                        .border_color(theme.border)
                                        .text_color(theme.primary)
                                })
                                .when(!gate_on, |d| d.text_color(gpui_kit::rgb(0x7C8798)))
                                .hover(|s| s.bg(theme.secondary_hover))
                                .tooltip(move |window, cx| {
                                    Tooltip::new(reply_tip.clone()).build(window, cx)
                                })
                                .child(Icon::new(CustomIconName::Repeat).size(px(14.0)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener({
                                        let tab_id_gate = tab_id.clone();
                                        move |app, _event, _window, cx| {
                                            app.storage.set_reply_connection_enabled(
                                                &tab_id_gate,
                                                !gate_on,
                                            );
                                            app.sync_reply_rules_to_network(cx);
                                            cx.notify();
                                            // 竖条只亮一下说明不了"发生了什么"，补一条位置反馈
                                            let anchor = app
                                                .connection_tabs
                                                .get(&tab_id_gate)
                                                .and_then(|t| t.rail_reply_bounds);
                                            if let Some(anchor) = anchor {
                                                let (text, detail) = if gate_on {
                                                    (
                                                        t!("connection_tab.reply_off_hint")
                                                            .to_string(),
                                                        t!("connection_tab.reply_off_detail")
                                                            .to_string(),
                                                    )
                                                } else {
                                                    (
                                                        t!("connection_tab.reply_on_hint")
                                                            .to_string(),
                                                        t!("connection_tab.reply_on_detail")
                                                            .to_string(),
                                                    )
                                                };
                                                app.show_rail_hint(
                                                    tab_id_gate.clone(),
                                                    anchor,
                                                    text,
                                                    detail,
                                                    !gate_on,
                                                    cx,
                                                );
                                            }
                                        }
                                    }),
                                )
                        })
                        // 日志记录：使用频率低于自动回复，排在第二；
                        // 价值主要在于"是否正在落盘"这个状态本身可见
                        .child({
                            let log_on = self.tab_state.log_enabled;
                            let log_tip = if log_on {
                                t!("connection_tab.rail_log_tooltip_on").to_string()
                            } else {
                                t!("connection_tab.rail_log_tooltip_off").to_string()
                            };
                            let prepaint_entity = cx.entity().clone();
                            let prepaint_tab_id = tab_id.clone();
                            let prepaint_handler: Box<
                                dyn Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
                            > = Box::new(move |bounds, _window, cx| {
                                prepaint_entity.update(cx, |app, _| {
                                    if let Some(tab) = app.connection_tabs.get_mut(&prepaint_tab_id)
                                    {
                                        tab.rail_log_bounds = Some(bounds);
                                    }
                                });
                            });
                            div()
                                .on_prepaint(prepaint_handler)
                                .id("info-rail-log")
                                .w(px(22.0))
                                .h(px(22.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .when(log_on, |d| {
                                    d.bg(theme.background)
                                        .border_1()
                                        .border_color(theme.border)
                                        .text_color(theme.primary)
                                })
                                .when(!log_on, |d| d.text_color(gpui_kit::rgb(0x7C8798)))
                                .hover(|s| s.bg(theme.secondary_hover))
                                .tooltip(move |window, cx| {
                                    Tooltip::new(log_tip.clone()).build(window, cx)
                                })
                                .child(Icon::new(CustomIconName::File).size(px(14.0)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener({
                                        let tab_id_log = tab_id.clone();
                                        move |app, _event, _window, cx| {
                                            app.toggle_log(tab_id_log.clone(), cx);
                                            // 开启是异步落盘，气泡按"点击前的意图"提示，避免读到
                                            // 尚未落定的 log_enabled 而显示成相反的结果
                                            let anchor = app
                                                .connection_tabs
                                                .get(&tab_id_log)
                                                .and_then(|t| t.rail_log_bounds);
                                            if let Some(anchor) = anchor {
                                                let (text, detail) = if log_on {
                                                    (
                                                        t!("connection_tab.log_off_hint")
                                                            .to_string(),
                                                        t!("connection_tab.log_off_detail")
                                                            .to_string(),
                                                    )
                                                } else {
                                                    (
                                                        t!("connection_tab.log_on_hint")
                                                            .to_string(),
                                                        t!("connection_tab.log_on_detail")
                                                            .to_string(),
                                                    )
                                                };
                                                app.show_rail_hint(
                                                    tab_id_log.clone(),
                                                    anchor,
                                                    text,
                                                    detail,
                                                    !log_on,
                                                    cx,
                                                );
                                            }
                                        }
                                    }),
                                )
                        })
                        // 服务端：客户端列表入口，角标 = 当前条目数（0 时不显示角标）
                        .when(!is_client, |panel| {
                            panel.child(
                                div()
                                    .child(
                                        div()
                                            .id("info-rail-clients")
                                            .w(px(22.0))
                                            .h(px(22.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(4.0))
                                            .cursor_pointer()
                                            .text_color(gpui_kit::rgb(0x7C8798))
                                            .hover(|s| s.bg(theme.secondary_hover))
                                            .tooltip(|window, cx| {
                                                Tooltip::new(
                                                    t!("connection_tab.client_list").to_string(),
                                                )
                                                .build(window, cx)
                                            })
                                            .child(Icon::new(CustomIconName::Users).size(px(14.0)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|app, _event, _window, cx| {
                                                    // 只负责展开面板，不重置列表滚动位置（避免列表跳动）
                                                    if app.info_panel_collapsed {
                                                        app.toggle_info_panel(cx);
                                                    }
                                                }),
                                            ),
                                    )
                                    .when(client_count > 0, |slot| {
                                        slot.child(
                                            div()
                                                .absolute()
                                                .top(px(-2.0))
                                                .right(px(-2.0))
                                                .min_w(px(11.0))
                                                .h(px(11.0))
                                                .px(px(2.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(3.0))
                                                .bg(theme.primary)
                                                .text_color(theme.primary_foreground)
                                                .text_size(px(8.0))
                                                .font_medium()
                                                .child(if client_count > 99 {
                                                    "99+".to_string()
                                                } else {
                                                    client_count.to_string()
                                                }),
                                        )
                                    }),
                            )
                        })
                        // MQTT：订阅入口，角标 = 订阅条数
                        .when(
                            self.tab_state.connection_config.protocol() == ConnectionType::Mqtt,
                            |panel| {
                                panel.child(
                                    div()
                                        .child(
                                            div()
                                                .id("info-rail-subs")
                                                .w(px(22.0))
                                                .h(px(22.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(4.0))
                                                .cursor_pointer()
                                                .text_color(gpui_kit::rgb(0x7C8798))
                                                .hover(|s| s.bg(theme.secondary_hover))
                                                .tooltip(|window, cx| {
                                                    Tooltip::new(
                                                        t!("connection_tab.subscriptions")
                                                            .to_string(),
                                                    )
                                                    .build(window, cx)
                                                })
                                                .child(
                                                    Icon::new(CustomIconName::ListTree)
                                                        .size(px(14.0)),
                                                )
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener({
                                                        let id = tab_id.clone();
                                                        move |app, _event, _window, cx| {
                                                            if app.info_panel_collapsed {
                                                                app.toggle_info_panel(cx);
                                                            }
                                                            if let Some(tab) =
                                                                app.connection_tabs.get_mut(&id)
                                                            {
                                                                tab.mqtt_side_view =
                                                                    MqttSideView::Subscriptions;
                                                            }
                                                            cx.notify();
                                                        }
                                                    }),
                                                ),
                                        )
                                        .when(subs_count > 0, |slot| {
                                            slot.child(
                                                div()
                                                    .absolute()
                                                    .top(px(-2.0))
                                                    .right(px(-2.0))
                                                    .min_w(px(11.0))
                                                    .h(px(11.0))
                                                    .px(px(2.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(3.0))
                                                    .bg(theme.primary)
                                                    .text_color(theme.primary_foreground)
                                                    .text_size(px(8.0))
                                                    .font_medium()
                                                    .child(if subs_count > 99 {
                                                        "99+".to_string()
                                                    } else {
                                                        subs_count.to_string()
                                                    }),
                                            )
                                        }),
                                )
                            },
                        ),
                )
                // 底部区：连接/断开 + 展开入口（整条不再可点，避免与中段图标抢事件）
                .child(
                    div()
                        .w_full()
                        .h(px(84.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .bg(theme.secondary_hover)
                        // 编辑连接：低频且会弹出模态窗，放在最下方降低误触成本
                        .child(
                            div()
                                .id("info-rail-edit")
                                .w(px(22.0))
                                .h(px(22.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .text_color(gpui_kit::rgb(0x7C8798))
                                .hover(|s| s.bg(theme.secondary_hover))
                                .tooltip(|window, cx| {
                                    Tooltip::new(t!("connection_tab.edit_connection").to_string())
                                        .build(window, cx)
                                })
                                .child(Icon::new(CustomIconName::Pencil).size(px(14.0)))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener({
                                        let tab_id_edit = tab_id.clone();
                                        move |app, _event, window, cx| {
                                            app.open_edit_connection(
                                                tab_id_edit.clone(),
                                                window,
                                                cx,
                                            );
                                        }
                                    }),
                                ),
                        )
                        // 连接/断开：折叠态下唯一的高频主操作
                        .child(
                            div()
                                .id("info-rail-connect")
                                .w(px(22.0))
                                .h(px(22.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .when(is_connected, |d| d.text_color(theme.danger))
                                .when(!is_connected, |d| d.text_color(theme.success))
                                .hover(|s| s.bg(theme.secondary_hover))
                                .tooltip({
                                    let label = if is_connected {
                                        t!("connection_tab.disconnect").to_string()
                                    } else {
                                        t!("connection_tab.connect").to_string()
                                    };
                                    move |window, cx| Tooltip::new(label.clone()).build(window, cx)
                                })
                                .child(
                                    Icon::new(if is_connected {
                                        CustomIconName::CircleStop
                                    } else {
                                        CustomIconName::CirclePlay
                                    })
                                    .size(px(14.0)),
                                )
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener({
                                        let tab_id_conn = tab_id.clone();
                                        move |app, _event, _window, cx| {
                                            app.toggle_connection(tab_id_conn.clone(), cx);
                                        }
                                    }),
                                ),
                        )
                        .child(
                            div()
                                .id("info-panel-rail-expand")
                                .w(px(20.0))
                                .h(px(20.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(theme.border)
                                .bg(theme.background)
                                .cursor_pointer()
                                .hover(|style| style.bg(theme.secondary_hover))
                                .child(Icon::new(IconName::ChevronRight).size(px(12.0)))
                                .tooltip(|window, cx| {
                                    Tooltip::new(t!("connection_tab.expand_info_panel").to_string())
                                        .build(window, cx)
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|app, _event, _window, cx| {
                                        app.toggle_info_panel(cx);
                                    }),
                                ),
                        ),
                );
        }

        div()
            .id("info-panel-body")
            .flex()
            .flex_col()
            .h_full() // 显式撑满 flex row 高度
            .w(self.app.info_panel_width.unwrap_or_else(|| px(225.0)))
            .flex_shrink_0()
            .p_2()     // 减少内边距
            .gap_2()   // 信息块之间保留呼吸
            .border_r_1()
            .border_color(theme.border)
            .bg(theme.secondary)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_lg()
                            .font_semibold()
                            .text_color(theme.foreground)
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            // 有名称时标题显示名称，地址仍由下方「地址:」行展示
                            .child(
                                self.tab_state
                                    .connection_config
                                    .name()
                                    .map(|name| name.to_string())
                                    .unwrap_or_else(|| self.tab_state.address()),
                            ),
                    )
                    // 折叠信息栏（折叠后仍保留 28px 竖条）
                    .child(
                        div()
                            .id("info-panel-collapse")
                            .p_1()
                            .rounded_md()
                            .cursor_pointer()
                            .flex_shrink_0()
                            .text_color(theme.muted_foreground)
                            .hover(|style| style.bg(theme.border))
                            .child(Icon::new(IconName::ChevronLeft).size(px(14.0)))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|app, _event, _window, cx| {
                                    app.toggle_info_panel(cx);
                                }),
                            ),
                    )
                    // 编辑连接（与右键菜单同一入口）
                    .child(
                        div()
                            .p_1()
                            .rounded_md()
                            .cursor_pointer()
                            .flex_shrink_0()
                            .text_color(theme.muted_foreground)
                            .hover(|style| style.bg(theme.border))
                            .child(Icon::new(CustomIconName::Pencil).size(px(14.0)))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let tab_id_edit = tab_id.clone();
                                move |app: &mut NetAssistantApp, _event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                    app.open_edit_connection(tab_id_edit.clone(), window, cx);
                                }
                            })),
                    )
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        // 状态工具条: 协议徽标 / 状态点+文字+时长 / 右端主操作
                        // 用浅底与上方标题行分层, 后续加重连次数也不会挤
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .px_1()
                            .py_1()
                            .rounded(px(5.0))
                            .bg(theme.background)
                            .child(protocol_badge(
                                self.tab_state.connection_config.protocol(),
                                dark,
                                px(16.0),
                                theme.mono_font_family.clone(),
                            ))
                            // 协议名: 徽标只给字母, 这里补全称(U 这类字母不够直观)
                            .child(
                                div()
                                    .text_size(px(9.0))
                                    .font_medium()
                                    .flex_shrink_0()
                                    .text_color(theme.muted_foreground)
                                    .child(self.tab_state.protocol().to_string()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .flex_1()
                                    .min_w_0()
                                    // 面板可拖到 160px: 放不下时在这里裁掉, 不允许压到右侧按钮
                                    .overflow_hidden()
                                    .child(
                                        div().w(px(6.0)).h(px(6.0)).flex_shrink_0().rounded_full().bg(
                                            if self.tab_state.is_connected {
                                                theme.success
                                            } else {
                                                gpui_kit::rgb(0x9ca3af).into()
                                            },
                                        ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_medium()
                                            .whitespace_nowrap()
                                            .when(self.tab_state.is_connected, |d| {
                                                d.text_color(theme.success)
                                            })
                                            .when(!self.tab_state.is_connected, |d| {
                                                // TODO: 等待主题增加 disabled.foreground 键后迁移
                                                d.text_color(gpui_kit::rgb(0x9ca3af))
                                            })
                                            .child(format!("{}", self.tab_state.connection_status)),
                                    )
                                    .when(self.tab_state.is_connected, |row| {
                                        row.child(
                                            div()
                                                .text_size(px(10.0))
                                                .text_color(theme.muted_foreground)
                                                .whitespace_nowrap()
                                                .child(AnyView::from(
                                                    self.tab_state.uptime_label.clone(),
                                                )),
                                        )
                                    }),
                            )
                            // 分隔线: 把「状态」与「操作」切成两段(设计图 B 的三段式)
                            .child(
                                div()
                                    .w(px(1.0))
                                    .h(px(12.0))
                                    .flex_shrink_0()
                                    .bg(theme.border),
                            )
                            .child(
                                div()
                                    .id("info-main-action")
                                    .px_2()
                                    .py_1()
                                    .rounded(px(4.0))
                                    .cursor_pointer()
                                    .flex_shrink_0()
                                    .when(is_connected, |d| {
                                        d.bg(theme.danger)
                                            .hover(|style| style.bg(theme.danger_hover))
                                    })
                                    .when(!is_connected, |d| {
                                        d.bg(theme.success)
                                            .hover(|style| style.bg(theme.success_hover))
                                    })
                                    .child(
                                        div()
                                            .text_size(px(10.0))
                                            .font_semibold()
                                            .whitespace_nowrap()
                                            .text_color(if is_connected {
                                                theme.danger_foreground
                                            } else {
                                                theme.success_foreground
                                            })
                                            .child(if is_connected {
                                                if is_client {
                                                    t!("connection_tab.disconnect").to_string()
                                                } else {
                                                    t!("connection_tab.stop").to_string()
                                                }
                                            } else {
                                                if is_client {
                                                    t!("connection_tab.connect").to_string()
                                                } else {
                                                    t!("connection_tab.start").to_string()
                                                }
                                            }),
                                    )
                                    .on_mouse_down(MouseButton::Left, cx.listener({
                                        let tab_id_clone = tab_id.clone();
                                        move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                            app.toggle_connection(tab_id_clone.clone(), cx);
                                        }
                                    }))
                            ),
                    )
                    // 无自定义名称时标题就是地址, 这里不再重复占一行
                    .when(self.tab_state.connection_config.name().is_some(), |this| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("connection_tab.address_label").to_string()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(theme.foreground)
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .child(self.tab_state.address()),
                                ),
                        )
                    })
                    // 实际生效的本地端点(仅客户端; 服务端监听地址本身就是本地地址, 不重复显示)。
                    // MQTT 不渲染: Connected 事件上报的是 broker 端点(非本地地址), 且该地址
                    // 已由上方「地址:」行展示, 显示为「本地地址」会误导。
                    .when(is_client && !is_mqtt, |div_builder| {
                        div_builder.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("connection_tab.local_address_label").to_string()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(theme.foreground)
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .child(
                                            self.tab_state
                                                .local_endpoint
                                                .clone()
                                                .unwrap_or_else(|| "—".to_string()),
                                        ),
                                ),
                        )
                    })
                    // 用户名（仅 MQTT；未填写显示占位符）
                    .when(is_mqtt, |div_builder| {
                        let username = match &self.tab_state.connection_config {
                            ConnectionConfig::Client(client) => {
                                client.mqtt.as_ref().and_then(|m| m.username.clone())
                            }
                            ConnectionConfig::Server(_) => None,
                        };
                        div_builder.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("connection_tab.username_label").to_string()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(theme.foreground)
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .child(username.unwrap_or_else(|| "—".to_string())),
                                ),
                        )
                    })
                    // 状态已并入上方协议行, 不再单独占一行
                    // 只在TCP协议下显示解码器信息
                    .when(self.tab_state.connection_config.protocol() == ConnectionType::Tcp, |div_builder| {
                        div_builder.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("connection_tab.decoder_label").to_string()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(theme.foreground)
                                        .min_w_0()
                                        .child(self.tab_state.decoder()),
                                )
                                // 编辑解码器配置(运行中也可修改, 即时下发到在线连接)
                                .child(
                                    div()
                                        .p_1()
                                        .rounded_md()
                                        .cursor_pointer()
                                        .text_color(theme.muted_foreground)
                                        .hover(|style| style.bg(theme.border))
                                        .child(Icon::new(CustomIconName::Pencil).size(px(12.0)))
                                        .on_mouse_down(MouseButton::Left, cx.listener({
                                            let tab_id_clone = tab_id.clone();
                                            move |app: &mut NetAssistantApp, _event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                                // 打开解码器选择对话框
                                                debug!("Edit decoder clicked for tab: {}", tab_id_clone);
                                                let tab_state = app.connection_tabs.get(&tab_id_clone).unwrap();
                                                let current_config = match &tab_state.connection_config {
                                                    ConnectionConfig::Client(config) => config.decoder_config.clone(),
                                                    ConnectionConfig::Server(config) => config.decoder_config.clone(),
                                                };

                                                app.decoder_selection_dialog = Some(
                                                    DecoderSelectionDialogState::new(
                                                        tab_id_clone.clone(),
                                                        current_config,
                                                        window,
                                                        cx,
                                                    ),
                                                );
                                                // 命令式打开对话框(由 Root 管理层叠)
                                                open_decoder_selection_dialog(
                                                    cx.entity().downgrade(),
                                                    window,
                                                    cx,
                                                );
                                                cx.notify();
                                            }
                                        }))
                                ),
                        )
                    }),
            )
            // 统计: 发送 / 接收 / 总计, 用文字标签而不是箭头符号
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    // flex_shrink_0: 数字再长也按内容宽度排, 放不下就整项换行, 不被压扁
                    .child(
                        div()
                            .flex_1()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(15.0))
                                    .font_family(theme.mono_font_family.clone())
                                    .font_semibold()
                                    .text_color(theme.foreground)
                                    .child(self.tab_state.message_list.total_sent.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(theme.muted_foreground)
                                    .child(t!("connection_tab.sent_label").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(15.0))
                                    .font_family(theme.mono_font_family.clone())
                                    .font_semibold()
                                    .text_color(theme.foreground)
                                    .child(self.tab_state.message_list.total_received.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(theme.muted_foreground)
                                    .child(t!("connection_tab.received_label").to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(
                                div()
                                    .text_size(px(15.0))
                                    .font_family(theme.mono_font_family.clone())
                                    .font_semibold()
                                    .text_color(theme.foreground)
                                    .child(self.tab_state.message_list.total_messages().to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(theme.muted_foreground)
                                    .child(t!("connection_tab.total_label").to_string()),
                            ),
                    )
            )
            // 连接时长与重连次数：判断"连上多久断的""是否在反复重连"
            .when(self.tab_state.is_connected, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(theme.muted_foreground)
                                .child(t!("connection_tab.connected_for").to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .font_medium()
                                .text_color(theme.success)
                                .child(AnyView::from(self.tab_state.uptime_label.clone())),
                        )
                        .when(self.tab_state.reconnect_count > 0, |row| {
                            row.child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(theme.muted_foreground)
                                    .child(
                                        t!(
                                            "connection_tab.reconnect_times",
                                            count = self.tab_state.reconnect_count
                                        )
                                        .to_string(),
                                    ),
                            )
                        }),
                )
            })
            // 日志记录: 开关一行, 文件名单独一行并缩进对齐
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .w(px(14.0))
                                    .h(px(14.0))
                                    .border_1()
                                    .border_color(theme.border)
                                    .rounded(px(3.))
                                    .cursor_pointer()
                                    .when(self.tab_state.log_enabled, |this| {
                                        this.bg(theme.primary)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.primary_foreground)
                                                    .font_bold()
                                                    .child("✓"),
                                            )
                                    })
                                    .on_mouse_down(MouseButton::Left, cx.listener({
                                        let tab_id_log = tab_id.clone();
                                        move |app, _event, _window, cx| {
                                            app.toggle_log(tab_id_log.clone(), cx);
                                        }
                                    })),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(t!("connection_tab.log_record").to_string()),
                            )
                            // 修改路径按钮(与开关同一行)
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .text_color(gpui_kit::rgb(0x9ca3af))
                                    .hover(|style| style.text_color(theme.muted_foreground))
                                    .child(Icon::new(CustomIconName::Pencil).size(px(12.0)))
                                    .on_mouse_down(MouseButton::Left, cx.listener({
                                        let tab_id_path = tab_id.clone();
                                        move |app, _event, _window, cx| {
                                            app.change_log_path(tab_id_path.clone(), cx);
                                        }
                                    })),
                            ),
                    )
                    // 日志文件路径：单独一行, 左侧缩进与开关文案对齐, 可点击打开目录
                    .when(self.tab_state.log_file_path.is_some(), |this| {
                        let display_name = self.tab_state.log_file_path.as_ref().map(|path| {
                            std::path::Path::new(path)
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or(path)
                                .to_string()
                        }).unwrap_or_default();
                        this.child(
                            div()
                                .pl(px(20.0))
                                .min_w_0()
                                .cursor_pointer()
                                .text_xs()
                                .text_color(theme.primary)
                                .hover(|style| style.text_color(theme.primary_hover))
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(display_name)
                                .on_mouse_down(MouseButton::Left, cx.listener({
                                    let tab_id_dir = tab_id.clone();
                                    move |app, _event, _window, _cx| {
                                        app.open_log_directory(tab_id_dir.clone());
                                    }
                                })),
                        )
                    }),
            )
                    // 消息模式: 一行两段控, 与统计/日志保持同一密度
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .flex_wrap() // 允许自动换行
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(t!("connection_tab.message_mode_label").to_string()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_1()
                                    .child(
                                        div()
                                            .px_1p5()
                                            .py_0p5()
                                            .when(self.tab_state.message_input_mode == "text", |div| {
                                                div.bg(theme.primary)
                                                    .text_color(theme.primary_foreground)
                                                    .hover(|style| style.bg(theme.primary_hover))
                                            })
                                            .when(self.tab_state.message_input_mode != "text", |div| {
                                                div.bg(theme.secondary)
                                                    .text_color(theme.muted_foreground)
                                                    .hover(|style| style.bg(theme.border))
                                            })
                                            .rounded_md()
                                            .cursor_pointer()
                                            .child(div().text_xs().font_medium().child(t!("connection_tab.mode_text").to_string()))
                                            .on_mouse_down(MouseButton::Left, cx.listener({
                                                let tab_id_text = tab_id.clone();
                                                move |app, _event, window, cx| {
                                                    let mut from_mode = String::new();
                                                    let updated = app.connection_tabs.get_mut(&tab_id_text).map(|tab_state| {
                                                        from_mode = tab_state.message_input_mode.clone();
                                                        tab_state.message_input_mode = String::from("text");
                                                        match &mut tab_state.connection_config {
                                                            ConnectionConfig::Client(c) => c.message_input_mode = "text".to_string(),
                                                            ConnectionConfig::Server(c) => c.message_input_mode = "text".to_string(),
                                                        }
                                                        tab_state.connection_config.clone()
                                                    });
                                                    if let Some(cfg) = updated {
                                                        app.storage.update_connection(cfg);
                                                    }
                                                    // 转换型语义: 切模式时把输入内容整体互转(hex → 文本)
                                                    app.convert_input_on_mode_switch(&tab_id_text, &from_mode, "text", window, cx);
                                                    cx.notify();
                                                }
                                            })),
                                    )
                                    .child(
                                        div()
                                            .px_1p5()
                                            .py_0p5()
                                            .when(self.tab_state.message_input_mode == "hex", |div| {
                                                div.bg(theme.primary)
                                                    .text_color(theme.primary_foreground)
                                                    .hover(|style| style.bg(theme.primary_hover))
                                            })
                                            .when(self.tab_state.message_input_mode != "hex", |div| {
                                                div.bg(theme.secondary)
                                                    .text_color(theme.muted_foreground)
                                                    .hover(|style| style.bg(theme.border))
                                            })
                                            .rounded_md()
                                            .cursor_pointer()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_medium()
                                                    .child(t!("connection_tab.mode_hex").to_string()),
                                            )
                                            .on_mouse_down(MouseButton::Left, cx.listener({
                                                let tab_id_hex = tab_id.clone();
                                                move |app, _event, window, cx| {
                                                    let mut from_mode = String::new();
                                                    let updated = app.connection_tabs.get_mut(&tab_id_hex).map(|tab_state| {
                                                        from_mode = tab_state.message_input_mode.clone();
                                                        tab_state.message_input_mode = String::from("hex");
                                                        match &mut tab_state.connection_config {
                                                            ConnectionConfig::Client(c) => c.message_input_mode = "hex".to_string(),
                                                            ConnectionConfig::Server(c) => c.message_input_mode = "hex".to_string(),
                                                        }
                                                        tab_state.connection_config.clone()
                                                    });
                                                    if let Some(cfg) = updated {
                                                        app.storage.update_connection(cfg);
                                                    }
                                                    // 转换型语义: 切模式时把输入内容整体互转(文本 → hex)并规范化
                                                    app.convert_input_on_mode_switch(&tab_id_hex, &from_mode, "hex", window, cx);
                                                    // 切到 hex 后聚焦编辑器: 光标立刻可见, 可直接键入
                                                    if let Some(tab_state) = app.connection_tabs.get(&tab_id_hex) {
                                                        if let Some(editor) = tab_state.message_hex_editor.as_ref() {
                                                            let focus = editor.read(cx).focus.clone();
                                                            focus.focus(window, cx);
                                                        }
                                                    }
                                                    cx.notify();
                                                }
                                            })),
                                    ),
                            ),
                    )
            // 错误与提示紧贴信息区顶部: 放在面板底部时, 窗口高度不足会被截掉看不见
            // 非错误提示（重连后已重新发起订阅等）: 成功色 + 到期自动消失，
            // 不能复用上面的红色错误行，否则会常驻面板被误认为故障。
            .when(self.tab_state.status_hint.is_some(), |this| {
                let hint = self
                    .tab_state
                    .status_hint
                    .as_ref()
                    .map(|(text, _)| text.clone())
                    .unwrap_or_default();
                this.child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.success)
                        .child(hint),
                )
            })
            // 回复规则入口: 客户端与服务端都显示(F-04)。
            .child(self.render_reply_rules_section(window, cx))
            // MQTT 订阅/主题块（仅 MQTT 客户端；规划 §8.3.1）: 置于「自动回复」之下
            .when(is_client && is_mqtt, |this| {
                this.child(self.render_mqtt_side_panel(&theme, cx))
            })
            // 服务端专属: 客户端连接列表
            .when(!is_client, |this| {
                this.child(self.render_client_connections(window, cx))
            })
    }

    /// 渲染 MQTT 侧栏（仅 MQTT 客户端；订阅 / 主题单区分段）。
    ///
    /// 同一时刻只显示一个列表：消除原先「订阅块 + 主题块」两块 `flex_1` 抢高度的问题。
    /// 订阅行交互（开关 / 双击复制 / 右键菜单 / ＋新增 / 错误红字）保持原逻辑不变。
    fn render_mqtt_side_panel(&self, theme: &Theme, cx: &mut Context<NetAssistantApp>) -> Div {
        let view = self.tab_state.mqtt_side_view;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .mt_3()
            .flex_1()
            .min_h_0()
            .child(self.render_mqtt_side_header(view, theme, cx))
            .child(match view {
                MqttSideView::Subscriptions => self.render_mqtt_subscription_body(theme, cx),
                MqttSideView::Topics => self.render_topic_tree_body(theme, cx),
            })
    }

    /// 侧栏分段头：[订阅 (N)] [主题 (M)]；右侧按视图挂动作（订阅=＋ / 主题=全部）。
    fn render_mqtt_side_header(
        &self,
        view: MqttSideView,
        theme: &Theme,
        cx: &mut Context<NetAssistantApp>,
    ) -> Div {
        let tab_id = self.tab_id.clone();
        let subs_count = self.tab_state.mqtt_subscriptions.len();
        let topic_count = self.tab_state.topic_stats.len();

        // 分段项：选中项底部 brand 边框 + 前景色加重
        let make_segment = |target: MqttSideView,
                            label: String,
                            count: usize,
                            theme: &Theme,
                            cx: &mut Context<NetAssistantApp>|
         -> Stateful<Div> {
            let seg_tab = tab_id.clone();
            let is_active = view == target;
            div()
                .id(ElementId::Name(
                    format!("mqtt-side-seg-{:?}", target).into(),
                ))
                .flex()
                .items_center()
                .gap_1()
                .pb_1()
                .border_b_2()
                .border_color(if is_active {
                    theme.primary
                } else {
                    theme.secondary
                })
                .cursor_pointer()
                .child(
                    div()
                        .text_xs()
                        .when(is_active, |el| el.font_semibold())
                        .text_color(if is_active {
                            theme.foreground
                        } else {
                            theme.muted_foreground
                        })
                        .child(label),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!("({})", count)),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(
                        move |app: &mut NetAssistantApp,
                              _event: &MouseDownEvent,
                              _window: &mut Window,
                              cx: &mut Context<NetAssistantApp>| {
                            if let Some(tab) = app.connection_tabs.get_mut(&seg_tab) {
                                tab.mqtt_side_view = target;
                            }
                            cx.notify();
                        },
                    ),
                )
        };

        let mut header = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap_3()
            .child(make_segment(
                MqttSideView::Subscriptions,
                t!("connection_tab.mqtt_subscriptions_title").to_string(),
                subs_count,
                theme,
                cx,
            ))
            .child(make_segment(
                MqttSideView::Topics,
                t!("connection_tab.topic_filter_title").to_string(),
                topic_count,
                theme,
                cx,
            ));

        match view {
            MqttSideView::Subscriptions => {
                // 右侧「＋」新增入口（照同侧栏「＋新建连接」）
                let add_tab = tab_id.clone();
                header = header.child(
                    div()
                        .id("mqtt-sub-add-btn")
                        .ml_auto()
                        .flex_shrink_0()
                        .px_1p5()
                        .py_0p5()
                        .rounded_md()
                        .text_xs()
                        .cursor_pointer()
                        .text_color(theme.primary)
                        .hover(|this| this.text_color(gpui_kit::white()).bg(theme.primary))
                        .tooltip(|window, cx| {
                            Tooltip::new(
                                t!("connection_tab.mqtt_new_subscription").to_string(),
                            )
                            .build(window, cx)
                        })
                        .child("＋")
                        .on_mouse_down(MouseButton::Left, cx.listener(
                            move |app: &mut NetAssistantApp, _event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                // 弹窗状态必须在这里建好: 表单的输入实体只能在此上下文创建。
                                // 此处直接改字段而非 app.update, 避免在已持有租约时重入 update。
                                app.mqtt_subscriptions_dialog =
                                    Some(MqttSubscriptionDialogState::new_add(
                                        add_tab.clone(),
                                        window,
                                        cx,
                                    ));
                                if let Some(tab) = app.connection_tabs.get_mut(&add_tab) {
                                    tab.mqtt_sub_error = None;
                                }
                                open_mqtt_subscriptions_dialog(
                                    cx.entity().downgrade(),
                                    window,
                                    cx,
                                );
                                cx.notify();
                            },
                        )),
                );
            }
            MqttSideView::Topics => {
                if self.tab_state.topic_filter.is_active() {
                    let clear_tab = tab_id.clone();
                    header = header.child(
                        div()
                            .id("topic-filter-clear")
                            .ml_auto()
                            .flex_shrink_0()
                            .px_1p5()
                            .py_0p5()
                            .rounded_md()
                            .text_xs()
                            .whitespace_nowrap()
                            .cursor_pointer()
                            .text_color(theme.primary)
                            .hover(|this| this.text_color(gpui_kit::white()).bg(theme.primary))
                            .tooltip(|window, cx| {
                                Tooltip::new(
                                    t!("connection_tab.topic_filter_clear").to_string(),
                                )
                                .build(window, cx)
                            })
                            .child(t!("connection_tab.topic_filter_all").to_string())
                            .on_mouse_down(MouseButton::Left, cx.listener(
                                move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                    if let Some(tab) = app.connection_tabs.get_mut(&clear_tab) {
                                        tab.set_topic_filter(TopicFilter::None);
                                    }
                                    cx.notify();
                                },
                            )),
                    );
                }
            }
        }

        header
    }

    /// 渲染订阅列表体（标题行与右侧动作由分段头承担）。
    fn render_mqtt_subscription_body(
        &self,
        theme: &Theme,
        cx: &mut Context<NetAssistantApp>,
    ) -> Div {
        let tab_id = self.tab_id.clone();
        let subs = self.tab_state.mqtt_subscriptions.clone();
        let error = self.tab_state.mqtt_sub_error.clone();

        let mut block = div().flex().flex_col().gap_1().flex_1().min_h_0();

        // ===== 只读一览列表: 带边框盒 + 固定高度(同服务端「客户端连接」列表) + 超出时内部滚动 =====
        // 外层块与盒子都挂 flex_1(占满面板剩余高度), 内层 div 挂 overflow_y_scrollbar():
        // 高度由面板决定、与订阅条数无关 ⇒ 列表不会随订阅变多而长高（遵循 dialog/mod.rs 的约定）。
        let mut rows: Vec<AnyElement> = Vec::new();
        if subs.is_empty() {
            rows.push(
                div()
                    .size_full()
                    .py_2()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("connection_tab.mqtt_no_subscriptions").to_string()),
                    )
                    .into_any_element(),
            );
        } else {
            for sub in subs.iter() {
                let topic = sub.topic.clone();
                let row_qos = sub.qos;
                let is_on = sub.enabled && !sub.pending;
                let pending = sub.pending;
                let row_error = sub.error.clone();
                let topic_color = if is_on {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                // 框架右键菜单的项闭包用: 渲染期捕获（菜单只在打开那一刻惰性构建）
                let menu_weak = cx.entity().downgrade();
                let menu_tab = tab_id.clone();
                let menu_topic = topic.clone();
                // 开关回调: 与右键菜单同款弱引用, 避免渲染单元长期持有 app
                let switch_weak = cx.entity().downgrade();
                let switch_tab = tab_id.clone();
                let switch_topic = topic.clone();
                rows.push(
                    // 悬停提示改为**向上**弹出: gpui 原生 `.tooltip()` 固定落在光标右下方且
                    // 无方向参数, 这里改用 HoverCard —— `Anchor::BottomCenter` 把内容底边
                    // 居中贴住整行顶边 ⇒ 提示显示在行上方; 内容走 deferred 浮层, 不会被
                    // 滚动容器裁剪, 也不会把行撑高。
                    HoverCard::new(ElementId::Name(format!("mqtt-sub-tip-{}", topic).into()))
                        .anchor(Anchor::BottomCenter)
                        .open_delay(Duration::from_millis(300))
                        .close_delay(Duration::from_millis(100))
                        // 悬停提示是一张小卡片(框架默认外观), 收紧内边距贴近 tooltip 观感
                        .p_2()
                        .trigger(
                            div()
                                .id(format!("mqtt-sub-row-{}", topic))
                                .w_full()
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_2()
                                .py_0p5()
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .text_xs()
                                        .text_color(topic_color)
                                        .child(topic.clone()),
                                )
                                // QoS 小徽标(行宽紧张时优先让 topic 截断; 停用行降透明度)
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .px_1p5()
                                        .py_0p5()
                                        .rounded_md()
                                        .bg(theme.border)
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .opacity(if is_on { 1.0 } else { 0.5 })
                                        .child(qos_label(row_qos)),
                                )
                                // 失败原因: 行内红色感叹号 + hover tooltip（不占纵向空间）
                                .when_some(row_error, |row, err| {
                                    row.child(
                                        div()
                                            .id(format!("mqtt-sub-error-{}", topic))
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .child(
                                                Icon::new(IconName::CircleAlert)
                                                    .size(px(12.0))
                                                    .text_color(theme.danger),
                                            )
                                            .tooltip(move |window, cx| {
                                                Tooltip::new(err.clone()).build(window, cx)
                                            }),
                                    )
                                })
                                // 等待 SUBACK: 开关保持关闭并禁用, 用 Spinner 表达进行中
                                .when(pending, |row| {
                                    row.child(
                                        div()
                                            .flex_shrink_0()
                                            .child(Spinner::new().with_size(Size::XSmall)),
                                    )
                                })
                                // 订阅开关: pending 期间禁用; 只在 SUBACK 成功后点亮
                                .child(
                                    div().flex_shrink_0().child(
                                        Switch::new(format!("mqtt-sub-switch-{}", topic))
                                            .checked(is_on)
                                            .disabled(pending)
                                            .with_size(Size::Small)
                                            .on_change(move |next, window, cx| {
                                                let Some(app) = switch_weak.upgrade() else {
                                                    return;
                                                };
                                                let next = *next;
                                                let (tab_id, topic) =
                                                    (switch_tab.clone(), switch_topic.clone());
                                                app.update(cx, |app, cx| {
                                                    app.mqtt_set_subscription_enabled(
                                                        &tab_id, &topic, next, window, cx,
                                                    );
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                                )
                                // 双击行复制 topic 名称, 复制成功推一条通知(右上角轻提示, 自动消失)
                                .on_mouse_down(MouseButton::Left, {
                                    let copy_topic = topic.clone();
                                    move |event: &MouseDownEvent,
                                          window: &mut Window,
                                          cx: &mut App| {
                                        if event.click_count == 2 {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                copy_topic.clone(),
                                            ));
                                            window.push_notification(
                                                Notification::success(
                                                    t!("connection_tab.mqtt_topic_copied")
                                                        .to_string(),
                                                ),
                                                cx,
                                            );
                                        }
                                    }
                                })
                                // 右键菜单: 编辑订阅… / 取消订阅(由框架 ContextMenuExt 承载, 自动收敛到窗口内)
                                .context_menu(move |menu, _window, _cx| {
                                    let edit_weak = menu_weak.clone();
                                    let edit_tab = menu_tab.clone();
                                    let edit_topic = menu_topic.clone();
                                    let unsub_weak = menu_weak.clone();
                                    let unsub_tab = menu_tab.clone();
                                    let unsub_topic = menu_topic.clone();
                                    menu
                                        // 编辑订阅…（开弹窗编辑模式）
                                        .item(
                                            PopupMenuItem::new(
                                                t!("context_menu.edit_subscription").to_string(),
                                            )
                                            .on_click(
                                                move |_, window, cx| {
                                                    let Some(app) = edit_weak.upgrade() else {
                                                        return;
                                                    };
                                                    let (tab_id, topic) =
                                                        (edit_tab.clone(), edit_topic.clone());
                                                    app.update(cx, |app, cx| {
                                                        // 弹窗状态必须先建好: 表单的输入实体只能在此上下文创建
                                                        app.mqtt_subscriptions_dialog = Some(
                                                            MqttSubscriptionDialogState::new_edit(
                                                                tab_id.clone(),
                                                                topic,
                                                                row_qos,
                                                                window,
                                                                cx,
                                                            ),
                                                        );
                                                        if let Some(tab) =
                                                            app.connection_tabs.get_mut(&tab_id)
                                                        {
                                                            tab.mqtt_sub_error = None;
                                                        }
                                                        open_mqtt_subscriptions_dialog(
                                                            cx.entity().downgrade(),
                                                            window,
                                                            cx,
                                                        );
                                                        cx.notify();
                                                    });
                                                },
                                            ),
                                        )
                                        .separator()
                                        // 取消订阅(直接执行, 像连接列表「删除连接」)
                                        .item(
                                            PopupMenuItem::new(
                                                t!("context_menu.unsubscribe").to_string(),
                                            )
                                            .on_click(
                                                move |_, _window, cx| {
                                                    let Some(app) = unsub_weak.upgrade() else {
                                                        return;
                                                    };
                                                    let (tab_id, topic) =
                                                        (unsub_tab.clone(), unsub_topic.clone());
                                                    app.update(cx, |app, cx| {
                                                        app.mqtt_unsubscribe(&tab_id, topic, cx);
                                                        cx.notify();
                                                    });
                                                },
                                            ),
                                        )
                                }),
                        )
                        // 提示内容: 只有完整 topic, 不再带「双击复制」小字
                        .content({
                            let tip_topic = topic.clone();
                            let tip_color = theme.foreground;
                            move |_state, _window, _cx| {
                                div()
                                    .max_w(px(420.0))
                                    .text_xs()
                                    .text_color(tip_color)
                                    .child(tip_topic.clone())
                            }
                        })
                        .into_any_element(),
                );
            }
        }
        block = block.child(
            div()
                .w_full()
                // 与服务端「客户端连接」列表同款: flex_1 占满面板剩余高度 ⇒ 高度不随订阅条数变化
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .bg(theme.background)
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .child(
                    div()
                        .id("mqtt-subscriptions-list-scroll")
                        .size_full()
                        .overflow_y_scrollbar()
                        .children(rows),
                ),
        );

        // ===== 块内红字错误(订阅/取消失败等) =====
        if let Some(err) = error {
            block = block.child(
                div()
                    .text_xs()
                    .font_medium()
                    .text_color(theme.danger)
                    .child(err),
            );
        }

        block
    }

    /// 渲染主题树列表体（仅 MQTT 客户端）。
    ///
    /// 数据来自事件泵 250ms 节流重建的 `topic_tree_rows`；render 只按下标读取，
    /// 不做任何树构建或消息扫描。行内箭头只切换展开，主题名只切换过滤。
    fn render_topic_tree_body(&self, theme: &Theme, cx: &mut Context<NetAssistantApp>) -> Div {
        let tab_id = self.tab_id.clone();
        let rows = self.tab_state.topic_tree_rows.clone();
        let filter = self.tab_state.topic_filter.clone();

        // 空态：单行提示（不再画大盒子）
        if rows.is_empty() {
            return div()
                .w_full()
                .flex_1()
                .min_h_0()
                .flex()
                .items_start()
                .p_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(t!("connection_tab.topic_filter_empty").to_string()),
                );
        }

        let entity = cx.entity().clone();
        let scrollbar_state = self.tab_state.topic_list_state.clone();
        let row_theme = theme.clone();

        div()
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(theme.background)
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .child(
                div()
                    .relative()
                    .size_full()
                    .child(
                        div().pr_1().pl_1().size_full().child(
                            list(
                                self.tab_state.topic_list_state.clone(),
                                move |ix, _window, _cx| {
                                    let Some(row) = rows.get(ix) else {
                                        return div().into_any();
                                    };
                                    let full_path = row.full_path.clone();
                                    // 空段（topic 以 `/` 开头产生的层级）显示为 `/`，避免行内出现空白标签
                                    let segment = if row.segment.is_empty() {
                                        "/".to_string()
                                    } else {
                                        row.segment.clone()
                                    };
                                    let depth = row.depth;
                                    let total_count = row.total_count;
                                    let has_children = row.has_children;
                                    let expanded = row.expanded;
                                    let is_selected =
                                        filter.selected_path() == Some(full_path.as_str());
                                    let theme = row_theme.clone();

                                    // 箭头：只切换展开（独立点击区，不与名称点击叠加）
                                    let arrow = if has_children {
                                        let entity = entity.clone();
                                        let tab_id_toggle = tab_id.clone();
                                        let path_toggle = full_path.clone();
                                        div()
                                            .id(ElementId::Name(
                                                format!("topic-tree-toggle-{}", full_path)
                                                    .into(),
                                            ))
                                            .w(px(14.0))
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .child(
                                                Icon::new(if expanded {
                                                    IconName::ChevronDown
                                                } else {
                                                    IconName::ChevronRight
                                                })
                                                .size(px(12.0))
                                                .text_color(theme.muted_foreground),
                                            )
                                            .on_mouse_down(MouseButton::Left, move |_event: &MouseDownEvent, _window: &mut Window, cx: &mut App| {
                                                entity.update(cx, |app, cx| {
                                                    if let Some(tab) = app.connection_tabs.get_mut(&tab_id_toggle) {
                                                        tab.toggle_topic_node_expanded(&path_toggle);
                                                    }
                                                    cx.notify();
                                                });
                                            })
                                    } else {
                                        // 叶子留空占位，保持同级名称左边界对齐
                                        div()
                                            .id(ElementId::Name(
                                                format!("topic-tree-leaf-{}", full_path)
                                                    .into(),
                                            ))
                                            .w(px(14.0))
                                            .flex_shrink_0()
                                    };

                                    // 名称 + 条数：点击切换过滤（重复点击取消）
                                    let entity_click = entity.clone();
                                    let tab_id_click = tab_id.clone();
                                    let path_click = full_path.clone();
                                    // tooltip 显示完整路径；空段根路径为空串，同样显示 `/`
                                    let tip_path = if full_path.is_empty() {
                                        "/".to_string()
                                    } else {
                                        full_path.clone()
                                    };
                                    let name = div()
                                        .id(ElementId::Name(
                                            format!("topic-tree-name-{}", full_path).into(),
                                        ))
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .text_ellipsis()
                                                .whitespace_nowrap()
                                                .text_xs()
                                                .text_color(theme.foreground)
                                                .child(segment),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child(format!("{}", total_count)),
                                        )
                                        .on_mouse_down(MouseButton::Left, move |_event: &MouseDownEvent, _window: &mut Window, cx: &mut App| {
                                            entity_click.update(cx, |app, cx| {
                                                if let Some(tab) = app.connection_tabs.get_mut(&tab_id_click) {
                                                    let target = if has_children {
                                                        TopicFilter::Prefix(path_click.clone())
                                                    } else {
                                                        TopicFilter::Exact(path_click.clone())
                                                    };
                                                    let next = if tab.topic_filter == target {
                                                        TopicFilter::None
                                                    } else {
                                                        target
                                                    };
                                                    tab.set_topic_filter(next);
                                                }
                                                cx.notify();
                                            });
                                        })
                                        .tooltip(move |window, cx| {
                                            Tooltip::new(tip_path.clone()).build(window, cx)
                                        });

                                    let indent = depth.min(TOPIC_TREE_INDENT_CAP) as f32 * 12.0;

                                    div()
                                        .id(ElementId::named_usize("topic-tree-item", ix))
                                        .w_full()
                                        .py_0p5()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_1()
                                                .px_1p5()
                                                .py_1()
                                                .rounded_md()
                                                .when(is_selected, |el| el.bg(theme.success))
                                                .hover(|style| style.bg(theme.border))
                                                .child(div().w(px(indent)).flex_shrink_0())
                                                .child(arrow)
                                                .child(name),
                                        )
                                        .into_any()
                                },
                            )
                            .size_full(),
                        ),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .bottom_0()
                            .w(px(12.0))
                            .child(
                                Scrollbar::vertical(&scrollbar_state)
                                    .mode(ScrollbarMode::Always),
                            ),
                    ),
            )
    }

    /// 渲染 MQTT 发布行: topic 输入 + QoS 芯片 + retain 勾选 + 块内红字（仅 MQTT 客户端; 规划 §8.3.2）。
    ///
    /// topic 的空值 / 通配符校验在发送时由 `NetAssistantApp::send_message_from_tab` 完成，
    /// 失败写入 `mqtt_publish_error` 并在此显示。
    fn render_mqtt_publish_row(&self, theme: &Theme, cx: &mut Context<NetAssistantApp>) -> Div {
        let tab_id = self.tab_id.clone();
        let qos = self.tab_state.mqtt_publish_qos;
        let retain = self.tab_state.mqtt_publish_retain;
        let error = self.tab_state.mqtt_publish_error.clone();

        // QoS 芯片: 写发布 QoS 并同步共享 meta cell
        let on_qos = {
            let entity = cx.entity().clone();
            let qos_tab = tab_id.clone();
            move |qos: Qos, _window: &mut Window, cx: &mut App| {
                entity.update(cx, |app, cx| {
                    if let Some(tab) = app.connection_tabs.get_mut(&qos_tab) {
                        tab.mqtt_publish_qos = qos;
                        // D-G: QoS 无中间态, 即时写共享 cell(topic 取输入框当前值)
                        let topic = tab
                            .mqtt_publish_topic_input
                            .read(cx)
                            .value()
                            .trim()
                            .to_string();
                        let meta = Some(MqttPublishMeta {
                            topic,
                            qos,
                            retain: tab.mqtt_publish_retain,
                        });
                        if let Ok(mut m) = tab.mqtt_publish_meta_cell.write() {
                            *m = meta;
                        }
                    }
                    cx.notify();
                });
            }
        };
        let qos_chips = qos_chips_row(theme, qos, "mqtt-publish-qos", on_qos);

        // retain 勾选: 仅改变发布元数据, 不改发送逻辑（规划 §8.3.2）
        let retain_tab_id = tab_id.clone();
        let entity = cx.entity().clone();
        let retain_toggle = div().flex_shrink_0().child(
            Checkbox::new(format!("mqtt-publish-retain-{}", self.tab_id))
                .label(t!("connection_tab.mqtt_publish_retain_label").to_string())
                .checked(retain)
                .on_click(move |checked: &bool, _window, cx| {
                    let checked = *checked;
                    let tab_id = retain_tab_id.clone();
                    entity.update(cx, |app, cx| {
                        if let Some(tab) = app.connection_tabs.get_mut(&tab_id) {
                            tab.mqtt_publish_retain = checked;
                            // D-G: retain 无中间态, 即时写共享 cell(topic 取输入框当前值)
                            let topic = tab
                                .mqtt_publish_topic_input
                                .read(cx)
                                .value()
                                .trim()
                                .to_string();
                            let meta = Some(MqttPublishMeta {
                                topic,
                                qos: tab.mqtt_publish_qos,
                                retain: checked,
                            });
                            if let Ok(mut m) = tab.mqtt_publish_meta_cell.write() {
                                *m = meta;
                            }
                        }
                        cx.notify();
                    });
                }),
        );

        let mut row = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                div().flex_1().min_w_0().child(
                                    Input::new(&self.tab_state.mqtt_publish_topic_input)
                                        .cleanable(true),
                                ),
                            )
                            // 发布 topic 历史下拉: 切换浮层显隐, on_prepaint 追踪坐标供浮层锚定
                            .child({
                                let prepaint_entity = cx.entity().clone();
                                let prepaint_tab_id = tab_id.clone();
                                let prepaint_handler: Box<
                                    dyn Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
                                > = Box::new(move |bounds, _window, cx| {
                                    prepaint_entity.update(cx, |app, _| {
                                        if let Some(tab) =
                                            app.connection_tabs.get_mut(&prepaint_tab_id)
                                        {
                                            tab.mqtt_history_button_bounds = Some(bounds);
                                        }
                                    });
                                });
                                let toggle_tab_id = tab_id.clone();
                                div()
                                    // on_prepaint 需挂在 Div 上, 必须在 .id()/.tooltip() 之前调用
                                    .on_prepaint(prepaint_handler)
                                    .id("mqtt-topic-history-btn")
                                    .flex_shrink_0()
                                    .px_1p5()
                                    .py_1()
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.secondary_hover))
                                    .tooltip(|window, cx| {
                                        Tooltip::new(
                                            t!("mqtt_history.tooltip").to_string(),
                                        )
                                        .build(window, cx)
                                    })
                                    .on_mouse_down(MouseButton::Left, cx.listener(
                                        move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                            if let Some(tab) = app.connection_tabs.get_mut(&toggle_tab_id) {
                                                tab.mqtt_history_open = !tab.mqtt_history_open;
                                            }
                                            cx.notify();
                                        },
                                    ))
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(14.0))
                                            .text_color(theme.muted_foreground),
                                    )
                            }),
                    )
                    .child(qos_chips)
                    .child(retain_toggle),
            );
        if let Some(err) = error {
            row = row.child(
                div()
                    .text_xs()
                    .font_medium()
                    .text_color(theme.danger)
                    .child(err),
            );
        }
        row
    }

    ///
    /// 单行入口: 标题 + 开关 + 状态 + 「管理规则」按钮; 具体规则在弹窗里维护。
    fn render_reply_rules_section(
        &self,
        _window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        // 严格按连接隔离: 计数与活跃判定都只看本连接(tab_id)的规则
        let enabled_rules = self
            .app
            .reply_rules_store
            .enabled_rule_count_for(&self.tab_id);
        let rules_active = self.app.reply_rules_active(&self.tab_id);
        let gate_on = self.app.reply_connection_enabled(&self.tab_id);

        // 三态文案: 总闸开且有活跃规则→已启用 · N 条规则; 总闸开但无启用规则→提示;
        // 总闸关→未启用
        let status_text = if gate_on && rules_active {
            t!("connection_tab.auto_reply_active", n = enabled_rules).to_string()
        } else if gate_on {
            t!("reply_rules.no_enabled_rule").to_string()
        } else {
            t!("connection_tab.reply_rules_off").to_string()
        };

        // 连接级开关: 决定该连接是否运行自动回复(标题即开关标签, 不再重复文案)
        let switch_entity = cx.entity().clone();
        let switch_tab_id = self.tab_id.clone();
        // 「管理规则」弹窗的所属连接: 规则严格隔离, 弹窗只展示/编辑该连接的规则
        let dialog_tab_id = self.tab_id.clone();

        div()
            .flex()
            .items_start() // 按钮始终贴首行顶部: 状态文案变长时只让左侧内容换行, 按钮不掉到下一行
            .gap_2()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(
                // 左侧: 标题 + 开关 + 状态; 侧栏偏窄时在内部换行, 不挤压右侧按钮
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(theme.foreground)
                            .flex_shrink_0()
                            .child(t!("connection_tab.auto_reply").to_string()),
                    )
                    .child(
                        div().flex_shrink_0().child(
                            Switch::new(format!("reply-gate-switch-{}", self.tab_id))
                                .checked(gate_on)
                                .with_size(Size::Small)
                                .on_change(move |next, _window, cx| {
                                    let tab_id = switch_tab_id.clone();
                                    switch_entity.update(cx, |app, cx| {
                                        app.storage.set_reply_connection_enabled(&tab_id, *next);
                                        app.sync_reply_rules_to_network(cx);
                                    });
                                }),
                        ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .flex_shrink_0()
                            .child(status_text),
                    ),
            )
            // 「管理规则」: 打开规则管理弹窗(客户端/服务端通用)
            .child(
                div()
                    .id("manage-reply-rules-btn")
                    .flex_shrink_0()
                    .px_1p5()
                    .py_0p5()
                    .rounded_md()
                    .text_xs()
                    .font_medium()
                    .cursor_pointer()
                    .text_color(theme.primary)
                    .bg(theme.primary.opacity(0.06))
                    .hover(|this| this.text_color(gpui_kit::white()).bg(theme.primary))
                    .tooltip(|window, cx| {
                        Tooltip::new(t!("connection_tab.manage_reply_rules_tooltip").to_string())
                            .build(window, cx)
                    })
                    .child(t!("connection_tab.manage_reply_rules").to_string())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(
                            move |app: &mut NetAssistantApp,
                                  _event: &MouseDownEvent,
                                  window: &mut Window,
                                  cx: &mut Context<NetAssistantApp>| {
                                // 弹窗状态必须在这里建好: 删除的二次确认态存在该状态里,
                                // 为空时删除按钮永远只走到「未确认」分支, 点了没反应。
                                // 此处直接改字段而非 app.update, 避免在已持有租约时重入 update。
                                app.reply_rules_dialog =
                                    Some(ReplyRulesDialogState::new(dialog_tab_id.clone()));
                                open_reply_rules_dialog(cx.entity().downgrade(), window, cx);
                                cx.notify();
                            },
                        ),
                    ),
            )
    }

    /// 渲染服务端「客户端连接」列表(仅服务端 tab 有内容)
    fn render_client_connections(
        &self,
        _window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tab_id = self.tab_id.clone();
        let is_connected = self.tab_state.is_connected;
        let is_udp_server = self.tab_state.connection_config.protocol()
            == crate::config::connection::ConnectionType::Udp;

        div()
            .flex()
            .flex_col()
            .gap_2()
            .flex_1()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_semibold()
                            .text_color(theme.foreground)
                            .child(t!("connection_tab.client_connections").to_string()),
                    )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!(
                                        "({})",
                                        self.tab_state.client_connections.len()
                                    )),
                            )
                            // 添加客户端按钮（仅UDP服务端显示）
                            .when(is_udp_server && is_connected, |this| {
                                let tab_id_for_add = tab_id.clone();
                                this.child(
                                    div()
                                        .id("add-client-btn")
                                        .ml_auto()
                                        .cursor_pointer()
                                        .hover(|style| style.opacity(0.7))
                                        .tooltip(|window, cx| {
                                            Tooltip::new(t!("connection_tab.add_client_tooltip").to_string()).build(window, cx)
                                        })
                                        .on_mouse_down(MouseButton::Left, cx.listener(move |_app: &mut NetAssistantApp, _event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                            let input = cx.new(|cx| {
                                                InputState::new(window, cx)
                                            });
                                            // 命令式打开对话框(由 Root 管理层叠)
                                            open_add_client_dialog(
                                                cx.entity().downgrade(),
                                                tab_id_for_add.clone(),
                                                input,
                                                window,
                                                cx,
                                            );
                                            cx.notify();
                                        }))
                                        .child(
                                            Icon::new(IconName::Plus).size(px(12.0)),
                                        )
                                )
                            }),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .bg(theme.background)
                            .rounded_md()
                            .border_1()
                            .border_color(theme.border)
                            .child(
                                if self.tab_state.client_connections.is_empty() {
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .flex_1()
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.muted_foreground)
                                                .child(t!("connection_tab.no_client_connections").to_string()),
                                        )
                                        .into_any()
                                } else {
                                    let client_connections = self.tab_state.client_connections.clone();
                                    let selected_client = self.tab_state.selected_client.clone();
                                    let scrollbar_state = self.tab_state.client_list_state.clone();
                                    let app_entity = cx.entity().clone();
                                    let tab_id_for_clients = tab_id.clone();

                                    div()
                                        .relative()
                                        .w_full()
                                        .flex_1()
                                        .child(
                                            div()
                                                .pr_1()
                                                .pl_1()
                                                .size_full()
                                                .child(
                                                    list(
                                                        self.tab_state.client_list_state.clone(),
                                                        move |ix, _window, _cx| {
                                                            let addr = match client_connections.get(ix) {
                                                                Some(a) => a.clone(),
                                                                None => return div().into_any(),
                                                            };
                                                            let is_selected = Some(&addr) == selected_client.as_ref();
                                                            let addr_for_click = addr.clone();
                                                            let tab_id_clone = tab_id_for_clients.clone();
                                                            let entity = app_entity.clone();

                                                            div()
                                                                .id(ElementId::named_usize("client-item", ix))
                                                                .w_full()
                                                                .py_1()
                                                                .on_mouse_down(
                                                                    MouseButton::Left,
                                                                    move |_event: &MouseDownEvent, _window: &mut Window, cx: &mut App| {
                                                                        entity.update(cx, |app, cx| {
                                                                            if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id_clone) {
                                                                                // 切换选中状态：如果已经选中则取消选中，否则选中
                                                                                tab_state.selected_client = if tab_state.selected_client.as_ref() == Some(&addr_for_click) {
                                                                                    None
                                                                                } else {
                                                                                    Some(addr_for_click)
                                                                                };
                                                                                // 可见集合变了，命中集合需要重算（由事件泵限流消费）
                                                                                tab_state.search_dirty = true;
                                                                                cx.notify();
                                                                            }
                                                                        });
                                                                    },
                                                                )
                                                                .child(
                                                                    div()
                                                                        .flex_1()
                                                                        .flex()
                                                                        .items_center()
                                                                        .gap_2()
                                                                        .p_2()
                                                                        .bg(if is_selected {
                                                                            theme.success
                                                                        } else {
                                                                            theme.secondary
                                                                        })
                                                                        .rounded_md()
                                                                        .hover(|style| {
                                                                            style.bg(theme.border)
                                                                        })
                                                                        .child(
                                                                            div()
                                                                                .w_2()
                                                                                .h_2()
                                                                                .rounded_full()
                                                                                .bg(theme.success),
                                                                        )
                                                                        .child(
                                                                            div()
                                                                                .text_xs()
                                                                                .text_color(theme.foreground)
                                                                                .child(addr.to_string()),
                                                                        ),
                                                                )
                                                                .into_any()
                                                        },
                                                    )
                                                    .size_full(),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .absolute()
                                                .top_0()
                                                .right_0()
                                                .bottom_0()
                                                .w(px(12.0))
                                                .child(
                                                    Scrollbar::vertical(&scrollbar_state)
                                                        .mode(ScrollbarMode::Always),
                                                ),
                                        )
                                        .into_any()
                                },
                            ),
                    )
    }

    /// 消息区底部的图表停靠条（方案 A）
    ///
    /// 展开态 = grip + 头部（统计 / 显示档位 / 失败徽标 / 操作）+ 曲线区；
    /// 折叠态 = 36px 摘要行。没有点时不画空坐标轴，只给等待文案。
    fn render_chart_dock(
        &self,
        theme: &Theme,
        cx: &mut Context<NetAssistantApp>,
    ) -> Option<AnyElement> {
        let tab_id = self.tab_id.clone();
        let view = self.app.pipeline_views.get(&tab_id)?;
        let dock = &view.chart_dock;
        if !dock.visible {
            return None;
        }
        // 没配置过图表时不占位：只有真正开了图表才显示停靠条
        if !view.chart_configured {
            return None;
        }
        let display = view.chart.as_ref().map(|chart| chart.display).unwrap_or(50);
        let points = visible_points(view.series.points(), display);
        let stats = chart_stats(&points);
        let chart_error = view.chart_error.clone();
        let failed = self.tab_state.message_list.view_counters.failed;
        let only_failed = self.tab_state.only_failed;

        // 失败徽标：失败为 0 时不占位；点击切换「只看失败」
        let fail_badge = (failed > 0).then(|| {
            let fail_tab = tab_id.clone();
            div()
                .id("chart-dock-fail")
                .flex()
                .items_center()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(2.0))
                .cursor_pointer()
                .text_xs()
                .when(only_failed, |d| {
                    d.bg(theme.danger).text_color(theme.primary_foreground)
                })
                .when(!only_failed, |d| {
                    d.text_color(theme.danger)
                        .bg(theme.danger.opacity(0.12))
                        .hover(|d| d.bg(theme.danger.opacity(0.2)))
                })
                .child(t!("chart_dock.fail", count = failed).to_string())
                .tooltip(|window, cx| {
                    Tooltip::new(t!("chart_dock.fail_tooltip").to_string()).build(window, cx)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _event, _window, cx| {
                        // 阻止传播：折叠态整行点击会展开，失败徽标只切换筛选
                        cx.stop_propagation();
                        app.toggle_only_failed(&fail_tab, cx);
                    }),
                )
        });

        let title = div()
            .text_xs()
            .font_medium()
            .text_color(theme.muted_foreground)
            .child(t!("chart_dock.title").to_string());

        let stats_text = match stats {
            Some(stats) => t!(
                "chart_dock.stats",
                points = stats.count,
                mean = format_stat(stats.mean),
                max = format_stat(stats.max)
            )
            .to_string(),
            None => t!("chart_dock.waiting").to_string(),
        };
        let stats_el = div()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(stats_text);

        // 显示档位（只过滤绘制，不重跑管道）
        let mut chips = div().flex().items_center().gap_1();
        for choice in CHART_DISPLAY_CHOICES {
            let active = display == choice;
            let pick_tab = tab_id.clone();
            chips = chips.child(
                div()
                    .id(("chart-dock-display", choice))
                    .cursor_pointer()
                    .text_xs()
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(px(2.0))
                    .when(active, |d| {
                        d.bg(theme.primary).text_color(theme.primary_foreground)
                    })
                    .when(!active, |d| {
                        d.text_color(theme.secondary_foreground)
                            .bg(theme.secondary)
                            .hover(|d| d.bg(theme.secondary_hover))
                    })
                    .child(t!("chart_view.display_choice", n = choice).to_string())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _event, _window, cx| {
                            app.set_chart_display(&pick_tab, choice, cx);
                        }),
                    ),
            );
        }

        let edit_button = {
            let edit_tab = tab_id.clone();
            div()
                .id("chart-dock-edit")
                .cursor_pointer()
                .text_xs()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(2.0))
                .text_color(theme.secondary_foreground)
                .hover(|d| d.bg(theme.secondary_hover))
                .child(t!("chart_dock.edit").to_string())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _event, window, cx| {
                        app.open_chart_dialog(edit_tab.clone(), window, cx);
                    }),
                )
        };

        let collapse_button = {
            let collapse_tab = tab_id.clone();
            div()
                .id("chart-dock-collapse")
                .cursor_pointer()
                .text_xs()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(2.0))
                .text_color(theme.secondary_foreground)
                .hover(|d| d.bg(theme.secondary_hover))
                .child("▾")
                .tooltip(|window, cx| {
                    Tooltip::new(t!("chart_dock.collapse").to_string()).build(window, cx)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, _event, _window, cx| {
                        app.set_chart_dock_collapsed(&collapse_tab, true, cx);
                    }),
                )
        };

        // 折叠态：火花线 + 摘要，整行点击展开
        if dock.collapsed {
            let expand_tab = tab_id.clone();
            // 折叠条只画形状：没有点或表达式报错时不占位，保留文字说明
            let spark = (!points.is_empty() && chart_error.is_none()).then(|| {
                div()
                    .w(px(96.0))
                    .h(px(20.0))
                    .flex_shrink_0()
                    .child(sparkline(
                        ElementId::Name(format!("chart-dock-sparkline-{}", tab_id).into()),
                        &points,
                    ))
            });
            return Some(
                div()
                    .id("chart-dock-collapsed")
                    .flex()
                    .flex_shrink_0()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .h(px(36.0))
                    .px_2()
                    .pr_4()
                    .border_t_1()
                    .border_color(theme.border)
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _event, _window, cx| {
                            app.set_chart_dock_collapsed(&expand_tab, false, cx);
                        }),
                    )
                    .children(spark)
                    .child(title)
                    .child(stats_el)
                    .children(fail_badge)
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("chart-dock-expand")
                            .text_xs()
                            .px(px(6.0))
                            .py(px(2.0))
                            .rounded(px(2.0))
                            .text_color(theme.secondary_foreground)
                            .child("▴")
                            .tooltip(|window, cx| {
                                Tooltip::new(t!("chart_dock.expand").to_string()).build(window, cx)
                            }),
                    )
                    .into_any_element(),
            );
        }

        // 上沿拖拽手柄：拖动改高度，双击复位
        let grip = {
            let drag_tab = tab_id.clone();
            div()
                .id("chart-dock-grip")
                .h(px(6.0))
                .w_full()
                .flex()
                .justify_center()
                .items_center()
                .cursor_row_resize()
                .tooltip(|window, cx| {
                    Tooltip::new(t!("chart_dock.grip_tooltip").to_string()).build(window, cx)
                })
                .child(div().w(px(36.0)).h(px(2.0)).rounded_full().bg(theme.border))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |app, event: &MouseDownEvent, _window, cx| {
                        if event.click_count == 2 {
                            app.reset_chart_dock_height(&drag_tab, cx);
                        } else {
                            app.start_chart_dock_resize(&drag_tab, event.position.y, cx);
                        }
                    }),
                )
        };

        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .pb_1()
            .child(title)
            .child(chips)
            .child(stats_el)
            .children(fail_badge)
            .child(div().flex_1())
            .child(edit_button)
            .child(collapse_button);

        let body: AnyElement = if let Some(error) = chart_error {
            div()
                .p_2()
                .text_xs()
                .text_color(theme.danger)
                .child(error)
                .into_any_element()
        } else if points.is_empty() {
            div()
                .p_2()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(t!("chart_dock.waiting").to_string())
                .into_any_element()
        } else {
            chart_body(&points, true)
        };

        Some(
            div()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .w_full()
                .h(px(dock.height))
                .pr_4()
                .border_t_1()
                .border_color(theme.border)
                .child(grip)
                .child(header)
                .child(div().flex_1().min_h_0().w_full().px_2().pb_2().child(body))
                .into_any_element(),
        )
    }

    /// 渲染报文记录区域（聊天样式）- 使用 GPUI list 组件
    fn render_message_area(
        &self,
        _window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tab_id = self.tab_id.clone();
        let is_empty = self.tab_state.message_list.messages.is_empty();
        // 停靠条在构建根节点前取好（内部会读 self，避免与后续 move 冲突）
        let chart_dock = self.render_chart_dock(&theme, cx);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            // 右侧只留 8px：滚动条贴到面板右缘会显得局促，留一点呼吸空间；
            // 消息气泡的右边距由 list 的 `.pr_6()` 控制（与面板右缘共 32px）。
            // 工具栏 / 筛选提示条 / 图表停靠条各自保留 `.pr_4()`，右侧对齐不变。
            .pl_4()
            .pt_4()
            .pb_4()
            .pr_2()
            // 拖拽停靠条高度：事件挂在消息区整块上，鼠标移出手柄后仍能跟随
            .on_mouse_move(cx.listener(|app, event: &MouseMoveEvent, _window, cx| {
                let tab_id = app.active_tab.clone();
                let resizing = app
                    .pipeline_views
                    .get(&tab_id)
                    .map(|view| view.chart_dock.resizing)
                    .unwrap_or(false);
                if !resizing {
                    return;
                }
                if event.pressed_button.is_none() {
                    // 鼠标移出窗口后松开收不到 mouse_up，这里兜底结束拖拽
                    app.end_chart_dock_resize(&tab_id, cx);
                } else {
                    app.resize_chart_dock(&tab_id, event.position.y, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|app, _event, _window, cx| {
                    let tab_id = app.active_tab.clone();
                    let resizing = app
                        .pipeline_views
                        .get(&tab_id)
                        .map(|view| view.chart_dock.resizing)
                        .unwrap_or(false);
                    if resizing {
                        app.end_chart_dock_resize(&tab_id, cx);
                    }
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb_2()
                    .pr_4()
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .font_medium()
                            .text_color(theme.muted_foreground)
                            .child(t!("connection_tab.message_record").to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .w_4()
                                            .h_4()
                                            .border_1()
                                            .border_color(theme.border)
                                            .rounded(px(4.))
                                            .cursor_pointer()
                                            .when(self.tab_state.auto_scroll_enabled, |this| {
                                                this.bg(theme.primary)
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(theme.primary_foreground)
                                                            .font_bold()
                                                            .child("✓"),
                                                    )
                                            })
                                            .on_mouse_down(MouseButton::Left, cx.listener({
                                                let tab_id = tab_id.clone();
                                                move |app: &mut NetAssistantApp, _event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                                    let Some(tab_state) = app.connection_tabs.get(&tab_id) else { return };
                                                    let target = !tab_state.auto_scroll_enabled;
                                                    // 驱动引擎跟随模式：开 → Tail（立即吸附末尾）；
                                                    // 关 → Normal（暂停且不随滚到底部自动恢复，与手动开关语义一致）。
                                                    // 勾选框显示值不再手改，统一由跟随状态派生（见 sync_tab_follow_state）。
                                                    tab_state.message_list_state.set_follow_mode(if target {
                                                        FollowMode::Tail
                                                    } else {
                                                        FollowMode::Normal
                                                    });
                                                    app.sync_tab_follow_state(&tab_id, target, Some(window), cx);
                                                }
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(t!("connection_tab.auto_scroll").to_string()),
                                    ),
                            )
                            // 保留最后 N 条（与自动滚动联动：关闭自动滚动时不淘汰，固定为 0）
                            .child({
                                let disabled = !self.tab_state.auto_scroll_enabled;
                                div()
                                    .id(format!("keep-last-{}", tab_id))
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(t!("connection_tab.keep_last").to_string()),
                                    )
                                    .child(
                                        div()
                                            .w_20()
                                            .min_w_16()
                                            .h_7()
                                            .bg(theme.secondary)
                                            .rounded_md()
                                            .border_1()
                                            .border_color(theme.border)
                                            .when(disabled, |d| d.opacity(0.5))
                                            .child(
                                                Input::new(&self.tab_state.keep_last_input)
                                                    .disabled(disabled)
                                                    .w_full()
                                                    .h_full()
                                                    .bg(theme.secondary)
                                                    .rounded_md()
                                                    .border_0()
                                                    .text_center(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(t!("connection_tab.keep_last_unit").to_string()),
                                    )
                                    .tooltip(move |window, cx| {
                                        Tooltip::new(if disabled {
                                            t!("connection_tab.keep_last_disabled_tooltip")
                                                .to_string()
                                        } else {
                                            t!("connection_tab.keep_last_tooltip").to_string()
                                        })
                                        .build(window, cx)
                                    })
                            })
                            // 搜索消息：点击开合浮层（Ctrl+F 亦可唤起）
                            .child({
                                let search_open = self.tab_state.search_open;
                                let tab_id_search = tab_id.clone();
                                div()
                                    .id(format!("msg-search-{}", tab_id))
                                    .w_6()
                                    .h_6()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(2.0))
                                    .bg(if search_open {
                                        theme.primary
                                    } else {
                                        theme.secondary
                                    })
                                    .when(!is_empty, |el| {
                                        el.cursor_pointer()
                                            .hover(|style| style.bg(theme.secondary_hover))
                                    })
                                    .when(is_empty, |el| el.opacity(0.4))
                                    .child(
                                        Icon::new(IconName::Search).size(px(18.0)).text_color(
                                            if search_open {
                                                theme.primary_foreground
                                            } else {
                                                theme.secondary_foreground
                                            },
                                        ),
                                    )
                                    .tooltip(|window, cx| {
                                        Tooltip::new(
                                            t!("connection_tab.search_tooltip").to_string(),
                                        )
                                        .build(window, cx)
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(
                                            move |app, _event, window, cx| {
                                                app.toggle_search(&tab_id_search, window, cx);
                                            },
                                        ),
                                    )
                            })
                            // 数据视图 × 输出格式：单 chip + 浮层（规划 D8/F1）
                            .child({
                                let prepaint_entity = cx.entity().clone();
                                let prepaint_tab_id = tab_id.clone();
                                let prepaint_handler: Box<
                                    dyn Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
                                > = Box::new(move |bounds, _window, cx| {
                                    prepaint_entity.update(cx, |app, _| {
                                        if let Some(tab) =
                                            app.connection_tabs.get_mut(&prepaint_tab_id)
                                        {
                                            tab.view_button_bounds = Some(bounds);
                                        }
                                    });
                                });
                                let toggle_tab_id = tab_id.clone();
                                let (view_name, format_label) = match self
                                    .app
                                    .pipeline_views
                                    .get(&tab_id)
                                {
                                    Some(view) => {
                                        let name = view
                                            .selection
                                            .pipeline_id
                                            .as_ref()
                                            .and_then(|id| {
                                                self.app
                                                    .storage
                                                    .display_pipelines()
                                                    .find(id)
                                                    .map(|pipeline| pipeline.name.clone())
                                            })
                                            .unwrap_or_else(|| {
                                                t!("pipeline_view.raw").to_string()
                                            });
                                        (name, view.selection.format.label().to_string())
                                    }
                                    None => (
                                        t!("pipeline_view.raw").to_string(),
                                        self.tab_state.message_display_mode.label().to_string(),
                                    ),
                                };
                                let failed = self.tab_state.message_list.view_counters.failed;
                                let chip_label = t!(
                                    "pipeline_view.chip",
                                    name = view_name,
                                    format = format_label
                                )
                                .to_string();
                                let chip_tip = format!(
                                    "{}\n{}",
                                    chip_label,
                                    t!("pipeline_view.chip_tooltip")
                                );
                                div()
                                    // on_prepaint 需挂在 Div 上, 必须在 .id()/.tooltip() 之前调用
                                    .on_prepaint(prepaint_handler)
                                    .id("msg-view-chip")
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .min_w_0()
                                    .max_w(px(220.0))
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_medium()
                                    .text_color(theme.secondary_foreground)
                                    .bg(theme.secondary)
                                    .border(px(1.0))
                                    .border_color(theme.secondary)
                                    .rounded(px(2.0))
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .hover(|style| {
                                        style
                                            .bg(theme.secondary_hover)
                                            .border_color(theme.secondary_hover)
                                    })
                                    .child(
                                        div()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .whitespace_nowrap()
                                            .child(chip_label),
                                    )
                                    .when(failed > 0, |el| {
                                        el.child(
                                            div()
                                                .flex_shrink_0()
                                                .text_color(theme.danger)
                                                .child(format!("⚠ {}", failed)),
                                        )
                                    })
                                    .tooltip(move |window, cx| {
                                        Tooltip::new(chip_tip.clone()).build(window, cx)
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(
                                            move |app, _event: &MouseDownEvent, _window, cx| {
                                                if let Some(tab) =
                                                    app.connection_tabs.get_mut(&toggle_tab_id)
                                                {
                                                    tab.view_menu_open = !tab.view_menu_open;
                                                }
                                                cx.notify();
                                            },
                                        ),
                                    )
                            })
                            // 图表停靠条开关：与停靠条头部/关闭按钮共用同一状态
                            .child({
                                let chart_tab = tab_id.clone();
                                let (dock_visible, chart_ready) = self
                                    .app
                                    .pipeline_views
                                    .get(&tab_id)
                                    .map(|view| (view.chart_dock.visible, view.chart_configured))
                                    .unwrap_or((false, false));
                                let dock_active = dock_visible && chart_ready;
                                div()
                                    .id("msg-chart-toggle")
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_medium()
                                    .rounded(px(2.0))
                                    .border(px(1.0))
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .when(dock_active, |d| {
                                        d.bg(theme.primary)
                                            .border_color(theme.primary)
                                            .text_color(theme.primary_foreground)
                                    })
                                    .when(!dock_active, |d| {
                                        d.text_color(theme.secondary_foreground)
                                            .bg(theme.secondary)
                                            .border_color(theme.secondary)
                                            .hover(|style| {
                                                style
                                                    .bg(theme.secondary_hover)
                                                    .border_color(theme.secondary_hover)
                                            })
                                    })
                                    .child(t!("chart_dock.title").to_string())
                                    .tooltip(move |window, cx| {
                                        if chart_ready {
                                            Tooltip::new(
                                                t!("chart_dock.toggle_tooltip").to_string(),
                                            )
                                            .build(window, cx)
                                        } else {
                                            Tooltip::new(
                                                t!("chart_dock.configure_tooltip").to_string(),
                                            )
                                            .build(window, cx)
                                        }
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |app, _event, window, cx| {
                                            // 没配图表时点它直接开配置对话框；配了才切换显隐
                                            let configured = app
                                                .pipeline_views
                                                .get(&chart_tab)
                                                .map(|view| view.chart_configured)
                                                .unwrap_or(false);
                                            if configured {
                                                app.toggle_chart_dock(&chart_tab, cx);
                                            } else {
                                                app.open_chart_dialog(
                                                    chart_tab.clone(),
                                                    window,
                                                    cx,
                                                );
                                            }
                                        }),
                                    )
                            })
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_medium()
                                    .text_color(theme.secondary_foreground)
                                    .bg(theme.secondary)
                                    .border(px(1.0))
                                    .border_color(theme.secondary)
                                    .rounded(px(2.0))
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .hover(|style| {
                                        style.bg(theme.secondary_hover)
                                            .border_color(theme.secondary_hover)
                                    })
                                    .child(t!("connection_tab.export").to_string())
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener({
                                            let tab_id_export = tab_id.clone();
                                            move |app, _event, _window, cx| {
                                                app.export_messages(tab_id_export.clone(), cx);
                                            }
                                        }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .text_xs()
                                    .font_medium()
                                    .text_color(theme.secondary_foreground)
                                    .bg(theme.secondary)
                                    .border(px(1.0))
                                    .border_color(theme.secondary)
                                    .rounded(px(2.0))
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .hover(|style| {
                                        style.bg(theme.secondary_hover)
                                            .border_color(theme.secondary_hover)
                                    })
                                    .child(t!("connection_tab.clear").to_string())
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener({
                                            let tab_id_clear = tab_id.clone();
                                            move |app, _event, _window, cx| {
                                                app.connection_tabs.get_mut(&tab_id_clear).map(|tab_state| {
                                                    tab_state.message_list.clear_messages();
                                                    tab_state.message_list_state.reset(0);
                                                    // 清空后无「新到达」可言，避免切回时残留入场动画
                                                    tab_state.recent_message_ids.clear();
                                                    // 行高提示记账一并复位：下一条消息到达时立即重施一次
                                                    tab_state.row_hint_applied = None;
                                                    // 消息清空后命中集合必然失效：收起浮层并清空匹配
                                                    tab_state.search_open = false;
                                                    tab_state.search_match_ids.clear();
                                                    tab_state.search_cursor = 0;
                                                    tab_state.search_dirty = false;
                                                    // 主题来自消息本身：一并清空过滤、统计与树状态
                                                    tab_state.topic_filter = TopicFilter::None;
                                                    tab_state.topic_stats.clear();
                                                    tab_state.topics_dirty = false;
                                                    tab_state.topic_tree.clear();
                                                    tab_state.topic_tree_rows.clear();
                                                    tab_state.expanded_topic_paths.clear();
                                                    tab_state.topic_tree_init_done = false;
                                                    tab_state.topic_list_state.reset(0);
                                                    // 「只看失败」随消息一起清掉，否则新消息会被继续藏起来
                                                    tab_state.only_failed = false;
                                                });
                                                // 网络层计数一并归零(否则下一拍同步会覆盖回原值)
                                                app.reset_net_counters(&tab_id_clear);
                                                cx.notify();
                                            }
                                        }),
                                    ),
                            ),
                    ),
            )
            .child(if is_empty {
                div().flex().items_center().justify_center().flex_1().child(
                    div()
                        .text_sm()
                        .text_color(gpui_kit::rgb(0x9ca3af))
                        .child(t!("connection_tab.no_messages").to_string()),
                )
                .into_any()
            } else {
                let scrollbar_state =
                    MessageListScrollbarHandle(self.tab_state.message_list_state.clone());
                let tab_id_for_list = tab_id.clone();
                let app_entity = cx.entity().clone();
                let bubble_focus = self.tab_state.bubble_focus.clone();
                let favorited_contents = self.tab_state.favorited_contents.clone();
                let display_mode = self.tab_state.message_display_mode;
                // 视图：有管道时按管道结果渲染，否则按格式投影原始内容
                let view_fp = self
                    .app
                    .pipeline_views
                    .get(&tab_id)
                    .and_then(|view| view.compiled.as_ref().map(|pipeline| pipeline.fp));
                let compiled_for_render: Option<Arc<CompiledPipeline>> = self
                    .app
                    .pipeline_views
                    .get(&tab_id)
                    .and_then(|view| view.compiled.clone());

                div()
                    .relative()
                    .w_full()
                    .flex_1()
                    .flex()
                    .flex_col()
                    // 搜索浮层：非模态，悬浮在消息区右上角（不加全屏遮罩，可边看消息边搜索）
                    .when(self.tab_state.search_open, |this| {
                        let total = self.tab_state.search_match_ids.len();
                        // i 用 1-based 展示，无命中显示 0/0
                        let current = if total == 0 {
                            0
                        } else {
                            self.tab_state.search_cursor + 1
                        };
                        let has_match = total > 0;
                        let tab_id_prev = tab_id.clone();
                        let tab_id_next = tab_id.clone();
                        let tab_id_close = tab_id.clone();
                        this.child(
                            div()
                                .absolute()
                                .top_0()
                                .right(px(14.0))
                                .occlude()
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .shadow_lg()
                                .bg(theme.background)
                                .border_1()
                                .border_color(theme.border)
                                .child(
                                    Icon::new(IconName::Search)
                                        .size(px(12.0))
                                        .text_color(theme.muted_foreground),
                                )
                                .child(
                                    // Small 尺寸 = 24px 高，与浮层其余控件对齐
                                    div().w_40().h_6().child(
                                        Input::new(&self.tab_state.search_input)
                                            .with_size(Size::Small),
                                    ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .when(!has_match, |el| el.opacity(0.5))
                                        .child(format!("{}/{}", current, total)),
                                )
                                .child(
                                    div()
                                        .id(format!("search-prev-{}", tab_id))
                                        .w_5()
                                        .h_5()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(2.0))
                                        .when(has_match, |el| {
                                            el.cursor_pointer()
                                                .hover(|style| style.bg(theme.secondary))
                                        })
                                        .when(!has_match, |el| el.opacity(0.4))
                                        .tooltip(|window, cx| {
                                            Tooltip::new(
                                                t!("connection_tab.search_prev").to_string(),
                                            )
                                            .build(window, cx)
                                        })
                                        .child(
                                            Icon::new(IconName::ChevronUp)
                                                .size(px(14.0))
                                                .text_color(theme.foreground),
                                        )
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |app, _event, window, cx| {
                                                app.jump_to_match(&tab_id_prev, -1, window, cx);
                                            }),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(format!("search-next-{}", tab_id))
                                        .w_5()
                                        .h_5()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(2.0))
                                        .when(has_match, |el| {
                                            el.cursor_pointer()
                                                .hover(|style| style.bg(theme.secondary))
                                        })
                                        .when(!has_match, |el| el.opacity(0.4))
                                        .tooltip(|window, cx| {
                                            Tooltip::new(
                                                t!("connection_tab.search_next").to_string(),
                                            )
                                            .build(window, cx)
                                        })
                                        .child(
                                            Icon::new(IconName::ChevronDown)
                                                .size(px(14.0))
                                                .text_color(theme.foreground),
                                        )
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |app, _event, window, cx| {
                                                app.jump_to_match(&tab_id_next, 1, window, cx);
                                            }),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(format!("search-close-{}", tab_id))
                                        .w_5()
                                        .h_5()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(2.0))
                                        .cursor_pointer()
                                        .hover(|style| style.bg(theme.secondary))
                                        .tooltip(|window, cx| {
                                            Tooltip::new(
                                                t!("connection_tab.search_close").to_string(),
                                            )
                                            .build(window, cx)
                                        })
                                        .child(
                                            Icon::new(IconName::Close)
                                                .size(px(12.0))
                                                .text_color(theme.muted_foreground),
                                        )
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |app, _event, window, cx| {
                                                app.close_search(&tab_id_close, window, cx);
                                            }),
                                        ),
                                ),
                        )
                    })
                    // 主题过滤提示条：让用户明确知道当前只显示某个 topic（精确 / 前缀）
                    .when(self.tab_state.topic_filter.is_active(), |this| {
                        let filter_label = match &self.tab_state.topic_filter {
                            TopicFilter::Exact(_) => t!(
                                "connection_tab.topic_filter_active",
                                topic = self.tab_state.topic_filter.display_path().unwrap_or_default()
                            )
                            .to_string(),
                            TopicFilter::Prefix(_) => t!(
                                "connection_tab.topic_prefix_active",
                                prefix = self.tab_state.topic_filter.display_path().unwrap_or_default()
                            )
                            .to_string(),
                            TopicFilter::None => String::new(),
                        };
                        let clear_tab = tab_id.clone();
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .mb_2()
                                .mr_4()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(theme.secondary)
                                .border_1()
                                .border_color(theme.border)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(filter_label),
                                )
                                .child(
                                    div()
                                        .id("topic-filter-hint-clear")
                                        .w_5()
                                        .h_5()
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(2.0))
                                        .cursor_pointer()
                                        .hover(|style| style.bg(theme.secondary_hover))
                                        .tooltip(|window, cx| {
                                            Tooltip::new(
                                                t!("connection_tab.topic_filter_clear")
                                                    .to_string(),
                                            )
                                            .build(window, cx)
                                        })
                                        .child(
                                            Icon::new(IconName::Close)
                                                .size(px(12.0))
                                                .text_color(theme.muted_foreground),
                                        )
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(
                                                move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                                    if let Some(tab) = app.connection_tabs.get_mut(&clear_tab) {
                                                        tab.set_topic_filter(TopicFilter::None);
                                                    }
                                                    cx.notify();
                                                },
                                            ),
                                        ),
                                ),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            // SelectableText 把选区高亮画在元素自身 paint 里，而拖拽时
                            // gpui-base 只通知选择层自身（未订阅 refresh_window_on_change），
                            // 虚拟列表项不会重绘，表现为松手才整段变色。拖拽期间主动请求
                            // 重绘，让高亮跟随鼠标逐字变化。
                            .on_mouse_move(
                                |event: &MouseMoveEvent, window: &mut Window, cx: &mut App| {
                                    if event.pressed_button == Some(MouseButton::Left)
                                        && !TextSelection::selected_text(window, cx).is_empty()
                                    {
                                        window.refresh();
                                    }
                                },
                            )
                            // 浮层打开时列表整体下移 40px（浮层高约 34px），避免消息被悬浮的搜索框遮住
                            .when(self.tab_state.search_open, |div| div.pt_10())
                            .child(
                                list(
                                    self.tab_state.message_list_state.clone(),
                                    move |ix, _window, cx| {
                                        // 方案 B:闭包不捕获 Arc<Vec<Message>>,否则渲染元素树会一直持有
                                        // 一个额外引用计数,使事件泵侧 Arc::make_mut 退化为整体深拷贝。
                                        // 此处(列表 prepaint 阶段)App 实体未被借用,可安全 read。
                                        let app = app_entity.read(cx);
                                        let tab = app.connection_tabs.get(&tab_id_for_list);
                                        let message =
                                            tab.and_then(|tab| tab.message_list.messages.get(ix));
                                        // 当前命中项：浮层打开时才有意义（id 而非下标，淘汰不影响）
                                        let current_match_id: Option<u64> = tab
                                            .filter(|tab| tab.search_open)
                                            .and_then(|tab| {
                                                tab.search_match_ids.get(tab.search_cursor)
                                            })
                                            .copied();
                                        if let Some(message) = message {
                                            let is_sent = message.direction == MessageDirection::Sent;
                                            let is_current_match =
                                                current_match_id == Some(message.id);
                                            // 原始内容(未格式化),收藏 key 的基准
                                            let raw_text = message.raw_text();
                                            // 展示/复制按当前视图(管道结果或格式投影)。
                                            // 超过 64 KB 的管道文本不驻留，这里按需重算。
                                            let display_text: SharedString = match view_fp {
                                                Some(fp) => {
                                                    let compiled =
                                                        compiled_for_render.clone();
                                                    let text = message.pipeline_text(
                                                        fp,
                                                        display_mode,
                                                        || {
                                                            let compiled = compiled.as_ref()?;
                                                            let input = EvalInput {
                                                                rx: &message.raw_data,
                                                                at: message.at(),
                                                                main: None,
                                                                keys: &compiled.keys,
                                                            };
                                                            eval::run(
                                                                &compiled.program,
                                                                &input,
                                                            )
                                                            .ok()
                                                            .map(|out| {
                                                                Arc::from(out.value.to_text())
                                                            })
                                                        },
                                                    );
                                                    SharedString::from(text.as_ref())
                                                }
                                                None => {
                                                    if display_mode
                                                        == MessageDisplayMode::Normal
                                                    {
                                                        SharedString::from(raw_text.as_ref())
                                                    } else {
                                                        SharedString::from(
                                                            message
                                                                .display_text(display_mode)
                                                                .as_ref(),
                                                        )
                                                    }
                                                }
                                            };
                                            // 右键菜单取源：仅捕获展示文本本身，避免渲染树额外持有
                                            // Arc<Vec<Message>> 而拖慢入队侧的 Arc::make_mut
                                            let menu_text = display_text.clone();
                                            // 右键"设为图表纵轴"要写配置：捕获应用实体与标签页 id，
                                            // 菜单打开时才解析字段（不在正常渲染路径上花时间）
                                            let menu_app = app_entity.downgrade();
                                            let menu_tab = tab_id_for_list.clone();
                                            let bubble_focus_for_msg = bubble_focus.clone();
                                            let bubble_focus_on_click = bubble_focus.clone();
                                            // 收藏 key 固定用原始内容,与显示模式/管道解耦:
                                            // 切换视图不会让星标熄灭,也不会重复收藏（规划 D10）
                                            let favorite_key: SharedString =
                                                SharedString::from(raw_text.as_ref());
                                            let is_favorited =
                                                favorited_contents.contains(favorite_key.as_ref());
                                            // 搜索命中高亮：仅在浮层打开且查询词非空时，对「显示文本」
                                            // 重新扫描（JSON 美化会改变偏移，不能复用原始内容的匹配位置）
                                            let highlight_ranges: Vec<std::ops::Range<usize>> = tab
                                                .filter(|t| {
                                                    t.search_open && !t.search_query.is_empty()
                                                })
                                                .map(|t| {
                                                    find_match_ranges(
                                                        display_text.as_ref(),
                                                        t.search_query.as_str(),
                                                        TOPIC_HIGHLIGHT_CAP,
                                                    )
                                                })
                                                .unwrap_or_default();
                                            // 可见性口径统一：客户端过滤 + topic 过滤
                                            let should_show =
                                                tab.map_or(true, |t| t.message_visible(message));

                                            if !should_show {
                                                return div().into_any();
                                            }

                                            // 新到达的行播一次入场动画（洪泛拍已在入队侧整体跳过）
                                            let is_recent = tab.map_or(false, |t| {
                                                t.recent_message_ids
                                                    .iter()
                                                    .any(|(id, _)| *id == message.id)
                                            });

                                            let row = div()
                                                .flex()
                                                .flex_col()
                                                .gap_1()
                                                .w_full()
                                                .when(is_sent, |div| div.items_end())
                                                .when(!is_sent, |div| div.items_start())
                                                // 当前命中项：整行浅灰底（只加 bg 不加内边距，
                                                // 避免命中/未命中切换时行高变化导致列表跳动）
                                                .when(is_current_match, |div| {
                                                    div.bg(theme.muted)
                                                })
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_semibold()
                                                                .when(is_sent, |div| {
                                                                    div.text_color(theme.primary)
                                                                })
                                                                .when(!is_sent, |div| {
                                                                    div.text_color(theme.green)
                                                                })
                                                                .child(if is_sent {
                                                                    t!("connection_tab.sent_label").to_string()
                                                                } else {
                                                                    t!("connection_tab.received_label").to_string()
                                                                }),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(gpui_kit::rgb(0x9ca3af))
                                                                .child(message.timestamp_text()),
                                                        )
                                                        .when(
                                                            message.source.is_some(),
                                                            |this_div| {
                                                                if let Some(source) = &message.source {
                                                                    let is_unexpected = message.source_unexpected;

                                                                    // 双击复制来源地址（ip:port），与消息正文复制图标的行为区分：
                                                                    // 不改动行内其它交互，仅在 click_count == 2 时写入剪贴板并提示
                                                                    let source_copy = source.clone();
                                                                    let source_div = div()
                                                                        .id(ElementId::named_usize("source", ix))
                                                                        .text_xs()
                                                                        .text_color(if is_unexpected {
                                                                            theme.danger
                                                                        } else {
                                                                            theme.muted_foreground
                                                                        })
                                                                        .on_mouse_down(
                                                                            MouseButton::Left,
                                                                            move |event: &MouseDownEvent,
                                                                                  window: &mut Window,
                                                                                  cx: &mut App| {
                                                                                if event.click_count == 2 {
                                                                                    cx.write_to_clipboard(
                                                                                        ClipboardItem::new_string(
                                                                                            source_copy.clone(),
                                                                                        ),
                                                                                    );
                                                                                    window.push_notification(
                                                                                        Notification::success(
                                                                                            t!("connection_tab.source_copied")
                                                                                                .to_string(),
                                                                                        ),
                                                                                        cx,
                                                                                    );
                                                                                }
                                                                            },
                                                                        );

                                                                    let source_div = if is_unexpected {
                                                                        source_div.tooltip(|window, cx| {
                                                                            Tooltip::new(t!("connection_tab.unexpected_reply_tooltip").to_string()).build(window, cx)
                                                                        })
                                                                    } else {
                                                                        source_div
                                                                    };

                                                                    this_div.child(
                                                                        source_div.child(format!("({})", source)),
                                                                    )
                                                                } else {
                                                                    this_div
                                                                }
                                                            },
                                                        )
                                                        // MQTT topic pill（复用 source 渲染样式; 规划 §8.3.3）:
                                                        // topic 非空时展示，retain 为真时旁加小字标记。
                                                        .when(
                                                            message.topic.is_some(),
                                                            |this_div| {
                                                                if let Some(topic) = &message.topic {
                                                                    // 双击复制 topic 原文（不含展示用方括号），便于直接粘贴到订阅表单；
                                                                    // 复制成功弹一条通知（与订阅列表同一提示）
                                                                    let topic_copy = topic.clone();
                                                                    this_div.child(
                                                                        div()
                                                                            .id(ElementId::named_usize("topic", ix))
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_1()
                                                                            .text_xs()
                                                                            .text_color(theme.muted_foreground)
                                                                            .child(format!("[{}]", topic))
                                                                            .when(message.retain, |d| {
                                                                                d.child(
                                                                                    t!("connection_tab.mqtt_retain_mark")
                                                                                        .to_string(),
                                                                                )
                                                                            })
                                                                            .on_mouse_down(
                                                                                MouseButton::Left,
                                                                                move |event: &MouseDownEvent,
                                                                                      window: &mut Window,
                                                                                      cx: &mut App| {
                                                                                    if event.click_count == 2 {
                                                                                        cx.write_to_clipboard(
                                                                                            ClipboardItem::new_string(
                                                                                                topic_copy.clone(),
                                                                                            ),
                                                                                        );
                                                                                        window.push_notification(
                                                                                            Notification::success(
                                                                                                t!("connection_tab.mqtt_topic_copied")
                                                                                                    .to_string(),
                                                                                            ),
                                                                                            cx,
                                                                                        );
                                                                                    }
                                                                                },
                                                                            ),
                                                                    )
                                                                } else {
                                                                    this_div
                                                                }
                                                            },
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .w_full()
                                                        .when(!is_sent, |div| {
                                                            div.flex_row()
                                                        })
                                                        .when(is_sent, |div| {
                                                            div.flex_row_reverse()
                                                        })
                                                        .child(
                                                            div()
                                                                .id(ElementId::Name(
                                                                    format!(
                                                                        "msg-bubble-{}",
                                                                        message.id
                                                                    )
                                                                    .into(),
                                                                ))
                                                                .max_w(relative(0.75))
                                                                .p_3()
                                                                .rounded_md()
                                                                .when(is_sent, |div| {
                                                                    div.bg(theme.primary)
                                                                })
                                                                .when(!is_sent, |div| {
                                                                    div.bg(theme.secondary)
                                                                })
                                                                // 点气泡即聚焦（见 ConnectionTabState::bubble_focus）：
                                                                // Ctrl/Cmd+C 的 Copy 动作沿 气泡 → Root 派发，复制选中文本
                                                                .track_focus(&bubble_focus_for_msg)
                                                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                                                    window.focus(&bubble_focus_on_click, cx);
                                                                })
                                                                .context_menu(move |menu, window, cx| {
                                                                    build_message_context_menu(
                                                                        menu,
                                                                        menu_text.clone(),
                                                                        menu_app.clone(),
                                                                        menu_tab.clone(),
                                                                        window,
                                                                        cx,
                                                                    )
                                                                })
                                                                .child(
                                                                    div()
                                                                        .text_sm()
                                                                        .font_family("JetBrains Mono")
                                                                        .whitespace_normal()
                                                                        .when(is_sent, |div| {
                                                                            div.text_color(theme.primary_foreground)
                                                                        })
                                                                        .when(!is_sent, |div| {
                                                                            div.text_color(theme.foreground)
                                                                        })
                                                                        .child({
                                                                            // 选区配色按气泡底色分别取：
                                                                            // 发送气泡底色是 primary（实心蓝），用前景色做白蒙层；
                                                                            // 接收气泡底色是 secondary，用 primary 做蓝蒙层。
                                                                            // 统一用 theme.selection 会在蓝底上几乎不可见。
                                                                            let selection_color = if is_sent {
                                                                                theme
                                                                                    .primary_foreground
                                                                                    .opacity(0.30)
                                                                            } else {
                                                                                theme.primary.opacity(0.22)
                                                                            };
                                                                            // 可选中复制：拖选/双击选词/三击选行，
                                                                            // Ctrl/Cmd+C 由 gpui-base Root 的 Copy 动作处理。
                                                                            // 元素 id 用 message.id：虚拟列表淘汰后下标会漂移
                                                                            let text_id = ElementId::Name(
                                                                                format!(
                                                                                    "msg-text-{}",
                                                                                    message.id
                                                                                )
                                                                                .into(),
                                                                            );
                                                                            if highlight_ranges.is_empty() {
                                                                                SelectableText::new(
                                                                                    text_id,
                                                                                    display_text.clone(),
                                                                                )
                                                                                .selection_color(selection_color)
                                                                                .into_any()
                                                                            } else {
                                                                                // 高亮配色按气泡底色取：接收用黄色半透明，
                                                                                // 发送是实心蓝 + 白字，黄底对比度差，改用浅白蒙层。
                                                                                let highlight_style =
                                                                                    HighlightStyle {
                                                                                        background_color: Some(
                                                                                            if is_sent {
                                                                                                theme
                                                                                                    .primary_foreground
                                                                                                    .opacity(0.28)
                                                                                            } else {
                                                                                                theme
                                                                                                    .yellow
                                                                                                    .opacity(0.55)
                                                                                            },
                                                                                        ),
                                                                                        ..Default::default()
                                                                                    };
                                                                                HighlightSelectableText::new(
                                                                                    text_id,
                                                                                    display_text.clone(),
                                                                                )
                                                                                .highlights(
                                                                                    highlight_ranges
                                                                                        .iter()
                                                                                        .cloned()
                                                                                        .map(|range| {
                                                                                            (range, highlight_style)
                                                                                        }),
                                                                                )
                                                                                .selection_color(selection_color)
                                                                                .into_any()
                                                                            }
                                                                        }),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .items_center()
                                                                .gap_1()
                                                                .child(
                                                                    div()
                                                                        .opacity(0.2)
                                                                        .hover(|div| {
                                                                            div.opacity(1.0)
                                                                        })
                                                                        .child(
                                                                            Clipboard::new(ElementId::named_usize("copy-message", ix))
                                                                                .value(display_text.clone())
                                                                                .on_copied(|value, _, _| {
                                                                                    debug!("Copied message content: {}", value);
                                                                                })
                                                                        )
                                                                )
                                                                .child({
                                                                    let tab_id_fav = tab_id_for_list.clone();
                                                                    // 收藏与取消收藏都用原始内容作 key(见 favorite_key)
                                                                    let content = favorite_key.clone();
                                                                    let is_fav = is_favorited;
                                                                    let message_type = message.message_type;
                                                                    let entity = app_entity.clone();
                                                                    div()
                                                                        .id(ElementId::named_usize("fav-message", ix))
                                                                        .cursor_pointer()
                                                                        .when(!is_fav, |el| el.opacity(0.2).hover(|el| el.opacity(1.0)))
                                                                        .child(
                                                                            Icon::new(IconName::Star)
                                                                                .size(px(14.0))
                                                                                .when(is_fav, |icon| icon.text_color(theme.yellow))
                                                                        )
                                                                        .on_mouse_down(MouseButton::Left, move |_event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                                                                            entity.update(cx, |app, cx| {
                                                                                if is_fav {
                                                                                    if let Some(fav) = app.storage.find_favorite_by_content(&tab_id_fav, content.as_ref()) {
                                                                                        app.storage.remove_favorite(&tab_id_fav, &fav.id);
                                                                                        if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id_fav) {
                                                                                            Arc::make_mut(&mut tab_state.favorited_contents).remove(content.as_ref());
                                                                                        }
                                                                                        cx.notify();
                                                                                    }
                                                                                } else {
                                                                                    app.favorite_remark_content = Some(content.to_string());
                                                                                    app.favorite_remark_message_type = Some(message_type);
                                                                                    app.favorite_remark_tab_id = Some(tab_id_fav.clone());
                                                                                    app.favorite_remark_input.update(cx, |state, inner_cx| {
                                                                                        state.set_value("", window, inner_cx);
                                                                                    });
                                                                                    // 命令式打开对话框(由 Root 管理层叠)
                                                                                    open_favorite_remark_dialog(
                                                                                        cx.entity().downgrade(),
                                                                                        window,
                                                                                        cx,
                                                                                    );
                                                                                    cx.notify();
                                                                                }
                                                                            });
                                                                        })
                                                                }),
                                                        ),
                                                );

                                            if is_recent {
                                                // 入场动画：上滑 10px + 淡入，200ms ease_out_quint。
                                                // ID 用 message.id（单调递增，跨头部淘汰稳定），不能用下标 ix
                                                // —— 淘汰会使下标整体前移，动画状态会错位到别的消息。
                                                // position: relative + top 只做视觉位移，不影响相邻行布局。
                                                row.with_animation(
                                                    format!("msg-in-{}", message.id),
                                                    Animation::new(ROW_ANIM_DURATION)
                                                        .with_easing(ease_out_quint()),
                                                    |el, t| {
                                                        el.relative()
                                                            .top(px(10.0) * (1.0 - t))
                                                            .opacity(t)
                                                    },
                                                )
                                                .into_any()
                                            } else {
                                                row.into_any()
                                            }
                                        } else {
                                            div().into_any()
                                        }
                                    },
                                )
                                .size_full()
                                // 右侧留白必须挂在 List 自身 padding 上：滚动条按
                                // ListState::viewport_bounds() 定位在视口右缘内侧，若把
                                // pr 放在外层 wrapper 上，视口会连同滚动条一起内移并压住
                                // 右对齐的发送气泡（Issue #19）。
                                // pr_6 = 24px：扣除根节点 pr_2(8px) 后，轨道(16px)落在这 24px
                                // 内，气泡到滑块约 14px，滑块到面板右缘约 12px。
                                .pr_6(),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .bottom_0()
                            .w(px(12.0))
                            .child(
                                Scrollbar::vertical(&scrollbar_state)
                                    .mode(ScrollbarMode::Always),
                            ),
                    )
                    .into_any()
            })
            // 图表停靠条：消息列表下方常驻（隐藏时不占位）
            .children(chart_dock)
    }

    /// 渲染发送区域
    fn render_send_area(
        &self,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let tab_id = self.tab_id.clone();
        let tab_id_periodic = tab_id.clone();
        let tab_id_auto_clear = tab_id.clone();
        let tab_id_send = tab_id.clone();

        let is_client = self.tab_state.connection_config.is_client();
        let is_mqtt = self.tab_state.connection_config.protocol() == ConnectionType::Mqtt;
        let selected_client = &self.tab_state.selected_client;
        let send_block = self.app.manual_send_block_reason(&self.tab_id);
        let send_tooltip = match send_block {
            None => t!("connection_tab.send_shortcut_tooltip").to_string(),
            Some(ManualSendBlock::Connecting) => t!("app_ui.mqtt_connecting_wait").to_string(),
            Some(ManualSendBlock::NoClients) => {
                t!("connection_tab.error_no_client_connections").to_string()
            }
            Some(ManualSendBlock::NotConnected) => t!("app_ui.send_not_connected").to_string(),
        };

        div()
            .flex()
            .flex_col()
            .p_3()
            .gap_2()
            .border_t_1()
            .border_color(theme.border)
            .bg(theme.background)
            .when(!is_client, |el| {
                let target_text = if let Some(addr) = selected_client {
                    t!("connection_tab.send_to", addr = addr).to_string()
                } else {
                    t!("connection_tab.send_to_all").to_string()
                };
                el.child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(target_text),
                )
            })
            // MQTT 发布行: topic 输入 + QoS 芯片 + 块内红字（仅 MQTT 客户端; 规划 §8.3.2）
            .when(
                is_client && self.tab_state.connection_config.protocol() == ConnectionType::Mqtt,
                |el| el.child(self.render_mqtt_publish_row(&theme, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        self.render_input_with_mode(
                            self.tab_state.message_input.as_ref().unwrap(),
                            self.tab_state.message_hex_editor.as_ref(),
                            &self.tab_state.message_input_mode,
                            &theme,
                            window,
                            cx,
                        ),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .gap_2()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_wrap() // 允许内部元素自动换行
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("open-file-btn")
                                    .px_3()
                                    .py_1()
                                    .bg(theme.secondary)
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|style| {
                                        style.bg(theme.secondary_hover)
                                    })
                                    .tooltip(|window, cx| {
                                        Tooltip::new(t!("connection_tab.open_file_tooltip").to_string()).build(window, cx)
                                    })
                                    .on_mouse_down(MouseButton::Left, cx.listener({
                                        let tab_id = tab_id.clone();
                                        move |app: &mut NetAssistantApp, _event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                            // 打开「从文件导入」对话框：选文件 → 选编码 → 确定回填发送框
                                            app.open_import_file_dialog_for_tab(tab_id.clone(), window, cx);
                                        }
                                    }))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_medium()
                                            .text_color(theme.secondary_foreground)
                                            .child(t!("connection_tab.open_file").to_string()),
                                    ),
                            )
                            .child(
                                div()
                                    .px_3()
                                    .py_1()
                                    .bg(theme.secondary)
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|style| {
                                        style.bg(theme.secondary_hover)
                                    })
                                    .on_mouse_down(MouseButton::Left, cx.listener({
                                        let tab_id = tab_id.clone();
                                        move |app: &mut NetAssistantApp, _event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                            // 清空输入框内容
                                            if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id) {
                                                if let Some(message_input) = &tab_state.message_input {
                                                    message_input.update(cx, |input: &mut EditorState, cx| {
                                                        input.set_value("", window, cx);
                                                    });
                                                }
                                            }
                                        }
                                    }))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_medium()
                                        .text_color(theme.secondary_foreground)
                                        .child(t!("connection_tab.clear").to_string()),
                                ),
                            )
                            .child({
                                // 「插入变量」按钮: 切换浮层显隐, on_prepaint 追踪位置供浮层锚定
                                let prepaint_entity = cx.entity().clone();
                                let prepaint_tab_id = tab_id.clone();
                                let prepaint_handler: Box<
                                    dyn Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
                                > = Box::new(move |bounds, _window, cx| {
                                    prepaint_entity.update(cx, |app, _| {
                                        if let Some(tab_state) =
                                            app.connection_tabs.get_mut(&prepaint_tab_id)
                                        {
                                            tab_state.message_var_button_bounds = Some(bounds);
                                        }
                                    });
                                });
                                let toggle_tab_id = tab_id.clone();
                                div()
                                    // on_prepaint 需挂在 Div 上(ElementExt 仅对 ParentElement 实现),
                                    // 必须在 .id()/.tooltip() 转为 Stateful 之前调用
                                    .on_prepaint(prepaint_handler)
                                    .id("insert-var-btn")
                                    .px_3()
                                    .py_1()
                                    .bg(theme.secondary)
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(theme.secondary_hover))
                                    .tooltip(|window, cx| {
                                        Tooltip::new(
                                            t!("connection_tab.insert_variable_tooltip").to_string(),
                                        )
                                        .build(window, cx)
                                    })
                                    .on_mouse_down(MouseButton::Left, cx.listener(
                                        move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                            if let Some(tab_state) = app.connection_tabs.get_mut(&toggle_tab_id) {
                                                tab_state.variable_picker_target =
                                                    if tab_state.variable_picker_target == Some(VariablePickerTarget::Message) {
                                                        None
                                                    } else {
                                                        Some(VariablePickerTarget::Message)
                                                    };
                                            }
                                            cx.notify();
                                        },
                                    ))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_medium()
                                            .text_color(theme.secondary_foreground)
                                            .child(t!("connection_tab.insert_variable").to_string()),
                                    )
                            })
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .w_4()
                                            .h_4()
                                            .border_1()
                                            .border_color(theme.border)
                                            .rounded(px(4.))
                                            .cursor_pointer()
                                            .when(self.tab_state.auto_clear_input, |this| {
                                                this.bg(theme.primary)
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(theme.primary_foreground)
                                                            .font_bold()
                                                            .child("✓"),
                                                    )
                                            })
                                            .on_mouse_down(MouseButton::Left, cx.listener({
                                                let tab_id_auto_clear = tab_id_auto_clear.clone();
                                                move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                                    // 获取当前标签页的状态
                                                    let mut turned_on = false;
                                                    if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id_auto_clear) {
                                                        tab_state.auto_clear_input = !tab_state.auto_clear_input;
                                                        // 互斥逻辑：勾选自动清除时禁用周期发送
                                                        if tab_state.auto_clear_input {
                                                            tab_state.periodic_send_enabled = false;
                                                            turned_on = true;
                                                        }
                                                    }
                                                    // 互斥关闭周期发送时, 同步停止并移除运行中的周期发送任务, 避免后台继续发送
                                                    if turned_on {
                                                        app.stop_periodic_task(&tab_id_auto_clear, cx);
                                                    }
                                                    cx.notify();
                                                }
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(t!("connection_tab.auto_clear").to_string()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .w_4()
                                            .h_4()
                                            .border_1()
                                            .border_color(theme.border)
                                            .rounded(px(4.))
                                            .cursor_pointer()
                                            .when(self.tab_state.periodic_send_enabled, |this| {
                                                this.bg(theme.primary)
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(theme.primary_foreground)
                                                            .font_bold()
                                                            .child("✓"),
                                                    )
                                            })
                                            .on_mouse_down(MouseButton::Left, cx.listener({
                                                let tab_id_periodic = tab_id_periodic.clone();
                                                move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                                    // 获取当前标签页的状态
                                                    if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id_periodic) {
                                                        tab_state.periodic_send_enabled = !tab_state.periodic_send_enabled;
                                                        // 互斥逻辑：勾选周期发送时禁用自动清除
                                                        if tab_state.periodic_send_enabled {
                                                            tab_state.auto_clear_input = false;
                                                        }
                                                    }
                                                    // 取消勾选: 停止并移除周期发送任务(若在跑)
                                                    let still_enabled = app
                                                        .connection_tabs
                                                        .get(&tab_id_periodic)
                                                        .map(|t| t.periodic_send_enabled)
                                                        .unwrap_or(false);
                                                    if !still_enabled {
                                                        app.stop_periodic_task(&tab_id_periodic, cx);
                                                    }
                                                    cx.notify();
                                                }
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(t!("connection_tab.periodic_send").to_string()),
                                    )
                                    // 只有在周期发送选中时才显示时间间隔输入框
                                    .when(self.tab_state.periodic_send_enabled, |builder| {
                                        builder.child(
                                            div()
                                                .w_20()
                                                .min_w_16()
                                                .h_7()
                                                .bg(theme.secondary)
                                                .rounded_md()
                                                .border_1()
                                                .border_color(theme.border)
                                                .child(
                                                    Input::new(self.tab_state.periodic_interval_input.as_ref().unwrap())
                                                        .w_full()
                                                        .h_full()
                                                        .bg(theme.secondary)
                                                        .rounded_md()
                                                        .border_0()
                                                        .text_center(),
                                                ),
                                        )
                                    }),
                            )
                            // MQTT 隐藏 trailer 下拉(配置层强制 None, 规划 D-7)与发送任务按钮(D-8)
                            .when(!is_mqtt, |this| {
                                this
                            // 「结尾」下拉: 无 / LF / CRLF 三态循环, 改动即时生效并持久化
                            .child({
                                let tab_id_trailer = tab_id.clone();
                                let label = match self.tab_state.send_trailer_setting.get() {
                                    TrailerKind::None => {
                                        t!("connection_tab.trailer_none").to_string()
                                    }
                                    TrailerKind::Lf => "LF".to_string(),
                                    TrailerKind::CrLf => "CRLF".to_string(),
                                };
                                div()
                                    .id("send-trailer-btn")
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .px_3()
                                    .py_1()
                                    .bg(theme.secondary)
                                    .rounded_md()
                                    .cursor_pointer()
                                    .hover(|style| style.bg(theme.secondary_hover))
                                    .tooltip(|window, cx| {
                                        Tooltip::new(
                                            t!("connection_tab.trailer_tooltip").to_string(),
                                        )
                                        .build(window, cx)
                                    })
                                    .on_mouse_down(MouseButton::Left, cx.listener(
                                        move |app: &mut NetAssistantApp, _event: &MouseDownEvent, _window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                            if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id_trailer) {
                                                let next = tab_state.send_trailer_setting.get().next_cycle();
                                                // 即时生效(已建立连接无需重连) + 持久化
                                                tab_state.send_trailer_setting.set(next);
                                                tab_state.connection_config.set_send_trailer(next);
                                                app.storage.update_connection(tab_state.connection_config.clone());
                                            }
                                            cx.notify();
                                        }
                                    ))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.secondary_foreground)
                                            .child(format!(
                                                "{}: {}",
                                                t!("connection_tab.trailer_label"),
                                                label
                                            )),
                                    )
                                    .child(Icon::new(IconName::ChevronDown).size(px(10.0)))
                            })
                            })
                            // 发送任务: 图标按钮(状态色 + 角标) + 逐行发送任务面板。
                            // MQTT 也放开(规划 D-C): 发布 topic/QoS/retain 由每 tab 共享 cell 兜底补齐
                            .child(
                                SendTaskPanel::new(tab_id.clone(), self.tab_state)
                                    .render_button(&theme, cx),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child({
                                let tab_id_fav = tab_id.clone();
                                div()
                                    .relative()
                                    .child(
                                        div()
                                            .px_3()
                                            .py_2()
                                            .bg(theme.secondary)
                                            .rounded_md()
                                            .cursor_pointer()
                                            .hover(|style| {
                                                style.bg(theme.secondary_hover)
                                            })
                                            .on_mouse_down(MouseButton::Left, cx.listener({
                                                let tab_id_fav = tab_id_fav.clone();
                                                move |app: &mut NetAssistantApp, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<NetAssistantApp>| {
                                                    app.show_favorite_list = !app.show_favorite_list;
                                                    app.favorite_list_tab_id = Some(tab_id_fav.clone());
                                                    app.favorite_list_position = Some(event.position.x);
                                                    app.favorite_list_position_y = Some(event.position.y);
                                                    app.favorite_list_search_input.update(cx, |state, inner_cx| {
                                                        state.set_value("", window, inner_cx);
                                                    });
                                                    cx.notify();
                                                }
                                            }))
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1()
                                                    .child(Icon::new(IconName::Star).size(px(12.0)))
                                                    .child(Icon::new(if self.app.show_favorite_list { IconName::ChevronDown } else { IconName::ChevronUp }).size(px(10.0))),
                                            )
                                    )
                            })
                            .child(
                                div()
                                    .px_4()
                                    .py_2()
                                    .bg(theme.primary)
                                    .rounded_md()
                                    .when(send_block.is_none(), |this| {
                                        let tab_id_send = tab_id_send.clone();
                                        this.cursor_pointer()
                                            .hover(|style| style.bg(theme.primary_hover))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |app, _event, window, cx| {
                                                    debug!(
                                                        "[发送按钮] 点击事件触发，tab_id: {}",
                                                        tab_id_send
                                                    );
                                                    // 发送逻辑与 Ctrl+Enter 快捷键共用同一方法
                                                    app.send_message_from_tab(
                                                        &tab_id_send,
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                            )
                                    })
                                    .when(send_block.is_some(), |this| this.opacity(0.5))
                                    .id(format!("send-btn-{}", tab_id_send))
                                    .tooltip(move |window, cx| {
                                        Tooltip::new(send_tooltip.clone()).build(window, cx)
                                    })
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_semibold()
                                            .text_color(theme.primary_foreground)
                                            .child(t!("connection_tab.send").to_string()),
                                    ),
                            ),
                    ),
            )
    }
}

/// 构建消息气泡右键菜单。
///
/// 处理范围：气泡内有选中文本时用选中，否则用整条展示文本。`TextSelection` 是
/// 窗口级的，选区可能来自其它气泡（每个气泡独立本地 handle），故用 `contains`
/// 校验归属，不在本气泡内则回退全文，避免误处理别处选区。
///
/// 转换/校验沿用 `core::toolbox` 注册表：校验仅当源内容为合法 hex 时可用，
/// 不可用时子菜单顶部用一条灰标说明原因（与输入框右键菜单一致）。
fn build_message_context_menu(
    mut menu: PopupMenu,
    message_text: SharedString,
    app: WeakEntity<NetAssistantApp>,
    tab_id: String,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let selected = TextSelection::selected_text(window, cx);
    // 行级选区可能在末尾带换行；去掉后再做归属判定/转换，避免误判成「不在本气泡内」
    let selected = selected.trim_end_matches('\n').to_string();
    let source: String = if !selected.is_empty() && message_text.contains(selected.as_str()) {
        selected.clone()
    } else {
        message_text.to_string()
    };
    // 供右键"设为图表纵轴"解析字段：`source` 后面会被移进校验子菜单闭包，先留一份
    let field_source = source.clone();

    menu = menu
        .item(
            PopupMenuItem::new(t!("context_menu.copy_selection").to_string())
                .disabled(selected.is_empty())
                .on_click({
                    let selected = selected.clone();
                    move |_, _, cx| {
                        if !selected.is_empty() {
                            cx.write_to_clipboard(ClipboardItem::new_string(selected.clone()));
                        }
                    }
                }),
        )
        .item(
            PopupMenuItem::new(t!("context_menu.copy_full").to_string()).on_click({
                let full = message_text.to_string();
                move |_, _, cx| {
                    if !full.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(full.clone()));
                    }
                }
            }),
        )
        .separator();

    // 转换：文本 → Hex 恒可用（空源禁用），Hex → 文本要求源为合法 hex。
    // 两种模式各出一项，合并后即「Hex ⇄ 文本」。
    for state in resolve_tools("text", &source, ToolCategory::Convert)
        .into_iter()
        .chain(resolve_tools("hex", &source, ToolCategory::Convert))
    {
        let label = t!(state.tool.label_key).to_string();
        // 与输入框保持一致：to_hex 空源禁用
        let disabled = !state.enabled || (state.tool.id == "to_hex" && source.is_empty());
        let tool = state.tool;
        let src = source.clone();
        let title = label.clone();
        menu = menu.item(PopupMenuItem::new(label).disabled(disabled).on_click(
            move |_, window, cx| {
                let result = compute_tool(tool, &src);
                let title = title.clone();
                // 菜单确认后本帧还要关菜单、归还焦点，弹窗延后一帧打开避免同期打架
                window.defer(cx, move |window, cx| {
                    open_tool_result_dialog(title, result, window, cx);
                });
            },
        ));
    }

    // 校验子菜单：仅源为合法 hex 时逐项可用
    let checks = resolve_tools("hex", &source, ToolCategory::Checksum);
    if !checks.is_empty() {
        let shared_reason = checks
            .iter()
            .filter(|c| !c.enabled)
            .find_map(|c| c.disabled_reason);
        menu = menu.submenu(
            t!("input_mode.checksum").to_string(),
            window,
            cx,
            move |sub: PopupMenu, _window: &mut Window, _cx: &mut Context<PopupMenu>| {
                // 置顶一条灰标说明禁用原因（含变量 / 非合法 hex / 空内容）
                let sub = if let Some(reason) = shared_reason {
                    sub.label(t!(reason).to_string())
                } else {
                    sub
                };
                checks.iter().fold(sub, |sub, state| {
                    let label = t!(state.tool.label_key).to_string();
                    let tool = state.tool;
                    let src = source.clone();
                    let title = label.clone();
                    sub.item(PopupMenuItem::new(label).disabled(!state.enabled).on_click(
                        move |_, window, cx| {
                            let result = compute_tool(tool, &src);
                            let title = title.clone();
                            window.defer(cx, move |window, cx| {
                                open_tool_result_dialog(title, result, window, cx);
                            });
                        },
                    ))
                })
            },
        );
    }

    // 反向入口：把这条报文的字段直接设为图表纵轴（发现式交互，比手写表达式好找）
    //
    // 字段来自**气泡里看到的展示文本**：它是求值时的主值来源，所以生成的
    // `float(json_parse[...])` 在"有管道 / 无管道"两种口径下都成立。
    let menu_app = app.clone();
    let menu_tab = tab_id.clone();
    menu = menu.separator().submenu(
        t!("context_menu.chart_axis").to_string(),
        window,
        cx,
        move |sub: PopupMenu, _window: &mut Window, _cx: &mut Context<PopupMenu>| {
            let leaves = serde_json::from_str::<serde_json::Value>(&field_source)
                .map(|value| crate::ui::dialog::chart_fields::json_leaves(&value))
                .unwrap_or_default();
            let mut sub = if leaves.is_empty() {
                sub.label(t!("context_menu.chart_no_json").to_string())
            } else {
                sub
            };
            for leaf in leaves {
                let label = format!("{}  =  {}", leaf.path.join("."), leaf.preview);
                let insert = crate::ui::dialog::chart_fields::field_expression(&leaf.path);
                let leaf_app = menu_app.clone();
                let leaf_tab = menu_tab.clone();
                sub = sub.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
                    let _ = leaf_app.update(cx, |app, cx| {
                        app.set_chart_y_from_expression(leaf_tab.clone(), insert.clone(), cx);
                    });
                }));
            }
            // 整包主值：非 JSON 报文也有一个可用项（如整条就是一个数字）
            let whole_app = menu_app.clone();
            let whole_tab = menu_tab.clone();
            sub.item(
                PopupMenuItem::new(t!("context_menu.chart_whole").to_string()).on_click(
                    move |_, _, cx| {
                        let _ = whole_app.update(cx, |app, cx| {
                            app.set_chart_y_from_expression(
                                whole_tab.clone(),
                                "float(self)".to_string(),
                                cx,
                            );
                        });
                    },
                ),
            )
        },
    );

    menu
}

/// QoS 文本标签（订阅列表 / 芯片共用）。
pub(crate) fn qos_label(qos: Qos) -> String {
    match qos {
        Qos::AtMostOnce => t!("connection_tab.mqtt_qos_0").to_string(),
        Qos::AtLeastOnce => t!("connection_tab.mqtt_qos_1").to_string(),
        Qos::ExactlyOnce => t!("connection_tab.mqtt_qos_2").to_string(),
    }
}

/// QoS 语义词（芯片 hover 提示：至多一次 / 至少一次 / 仅一次）。
pub(crate) fn qos_tooltip(qos: Qos) -> String {
    match qos {
        Qos::AtMostOnce => t!("qos_semantics.at_most_once").to_string(),
        Qos::AtLeastOnce => t!("qos_semantics.at_least_once").to_string(),
        Qos::ExactlyOnce => t!("qos_semantics.exactly_once").to_string(),
    }
}

/// QoS 选择芯片行（侧栏快捷新增 / 发布行 / 订阅弹窗共用）。
///
/// **不依赖 `Context<NetAssistantApp>`**：点击回调由调用方在构造处拼好，
/// 因为弹窗内容闭包只拿得到 `App` + `Entity<NetAssistantApp>`，没有 `Context`，
/// 旧版把 `cx.listener` 内联在此处的写法弹窗根本调不到。
/// `on_click` 逐芯片捕获 `qos`，故要求 `Clone`。
/// `id_prefix` 用于生成芯片的 element id（tooltip 需要 Stateful），不同调用点需传不同前缀。
pub(crate) fn qos_chips_row(
    theme: &Theme,
    selected: Qos,
    id_prefix: &'static str,
    on_click: impl Fn(Qos, &mut Window, &mut App) + Clone + 'static,
) -> Div {
    let mut row = div().flex().items_center().gap_1();
    for qos in [Qos::AtMostOnce, Qos::AtLeastOnce, Qos::ExactlyOnce] {
        let is_selected = selected == qos;
        let on_click = on_click.clone();
        row = row.child(
            div()
                .id(ElementId::Name(
                    format!("{}-{}", id_prefix, qos as u8).into(),
                ))
                .flex_shrink_0()
                .px_1p5()
                .py_0p5()
                .rounded_md()
                .cursor_pointer()
                .when(is_selected, |d| {
                    d.bg(theme.primary).text_color(theme.primary_foreground)
                })
                .when(!is_selected, |d| {
                    d.bg(theme.secondary).text_color(theme.secondary_foreground)
                })
                .child(div().text_xs().font_medium().child(qos_label(qos)))
                .tooltip(move |window, cx| Tooltip::new(qos_tooltip(qos)).build(window, cx))
                .on_mouse_down(
                    MouseButton::Left,
                    move |_event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                        on_click(qos, window, cx);
                    },
                ),
        );
    }
    row
}

#[cfg(test)]
mod bubble_verify_tests {
    use gpui_kit::component::{ActiveTheme as _, Root, input::InputState};
    use gpui_kit::{
        App, AppContext as _, Context, Entity, FocusHandle, Focusable as _,
        InteractiveElement as _, IntoElement, Modifiers, MouseButton, MouseMoveEvent,
        ParentElement as _, Render, SharedString, Styled as _, TestAppContext, Window, div, point,
        px,
    };

    use super::{ElementId, Input, SelectableText, TextSelection};

    struct Host {
        editor: Entity<InputState>,
        bubble_focus: FocusHandle,
    }

    impl Host {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            Self {
                editor: cx.new(|cx| InputState::new(window, cx)),
                bubble_focus: cx.focus_handle(),
            }
        }
    }

    impl Render for Host {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = cx.theme().clone();
            let bubble_focus = self.bubble_focus.clone();
            let focus_on_click = self.bubble_focus.clone();
            div()
                .flex()
                .flex_col()
                .size_full()
                // 与真实消息列表一致：拖拽期间主动请求重绘，选区高亮才能跟随鼠标
                .on_mouse_move(
                    |event: &MouseMoveEvent, window: &mut Window, cx: &mut App| {
                        if event.pressed_button == Some(MouseButton::Left)
                            && !TextSelection::selected_text(window, cx).is_empty()
                        {
                            window.refresh();
                        }
                    },
                )
                .child(div().h(px(4.0)))
                .child(
                    div()
                        .h(px(60.0))
                        .w(px(400.0))
                        .child(Input::new(&self.editor)),
                )
                .child(
                    div()
                        .id("bubble")
                        .w(px(400.0))
                        .h(px(80.0))
                        .p_2()
                        .track_focus(&bubble_focus)
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.focus(&focus_on_click, cx);
                        })
                        .child(
                            SelectableText::new(
                                ElementId::Name("msg-text-1".into()),
                                SharedString::from("hello world payload 11 22 33"),
                            )
                            // 与发送气泡同色（蓝底白蒙层）
                            .selection_color(theme.primary_foreground.opacity(0.30)),
                        ),
                )
        }
    }

    /// 拖选 → 失焦 → Ctrl+C 的完整链路（与消息气泡同构）
    #[gpui_kit::test]
    fn bubble_text_selection_and_copy(cx: &mut TestAppContext) {
        cx.update(gpui_kit::component::init);
        let (_, cx) = cx.add_window_view(|window, cx| {
            let host = cx.new(|cx| Host::new(window, cx));
            Root::new(host, window, cx)
        });
        cx.update(|window, cx| {
            _ = window.draw(cx);
        });
        cx.update(|window, cx| {
            _ = window.draw(cx);
        });

        // 先让输入框获得焦点，模拟真实场景（编辑器抢先消费 ctrl-c 的风险点）
        cx.update(|window, cx| {
            let root = window.root::<Root>().unwrap().unwrap();
            let host = root.read(cx).view().clone().downcast::<Host>().unwrap();
            let handle = host.read(cx).editor.read(cx).focus_handle(cx);
            window.focus(&handle, cx);
        });
        // 拖选气泡正文（bubble 从 y=64 开始，p_2 = 8 → 文本基线约 y=76）
        cx.simulate_mouse_down(
            point(px(10.0), px(76.0)),
            MouseButton::Left,
            Modifiers::default(),
        );
        cx.simulate_mouse_move(
            point(px(150.0), px(76.0)),
            Some(MouseButton::Left),
            Modifiers::default(),
        );

        // 松手前选区应已随鼠标更新（证明是「重绘滞后」而非「选择状态不更新」）
        let mid_drag = cx.update(|window, cx| TextSelection::selected_text(window, cx));
        assert!(
            !mid_drag.trim().is_empty(),
            "拖拽移动过程中选区就应实时更新"
        );

        cx.simulate_mouse_up(
            point(px(150.0), px(76.0)),
            MouseButton::Left,
            Modifiers::default(),
        );

        let selected = cx.update(|window, cx| TextSelection::selected_text(window, cx));
        assert!(
            !selected.trim().is_empty(),
            "拖选应产生非空选区，实际为空（选择层未生效）"
        );

        cx.simulate_keystrokes("ctrl-c");
        let clip = cx
            .update(|_, cx| cx.read_from_clipboard())
            .and_then(|item| item.text());
        assert_eq!(
            clip.map(|s| s.trim().to_string()),
            Some(selected.trim().to_string()),
            "Ctrl+C 应把选中文本写入剪贴板"
        );
    }
}

#[cfg(test)]
mod scrollbar_bottom_tests {
    use gpui_kit::component::scroll::ScrollbarHandle as _;
    use gpui_kit::{
        Context, Element as _, IntoElement, ListAlignment, ListState, Render, Styled as _,
        TestAppContext, VisualTestContext, Window, div, list, point, px,
    };

    use super::{MESSAGE_ROW_HINT_HEIGHT, MessageListScrollbarHandle};

    /// 实际行高（200px）远大于统一行高提示（96px），复现总高被低估的场景。
    const ACTUAL_ROW_HEIGHT: f32 = 200.0;

    struct TestList(ListState);

    impl Render for TestList {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            list(self.0.clone(), |_, _, _| {
                div().h(px(ACTUAL_ROW_HEIGHT)).w_full().into_any()
            })
            .size_full()
        }
    }

    /// 与真实消息列表同构：右侧留白挂在 List 自身 padding 上（而非外层 wrapper）。
    struct PaddedList(ListState);

    impl Render for PaddedList {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            list(self.0.clone(), |_, _, _| {
                div().h(px(ACTUAL_ROW_HEIGHT)).w_full().into_any()
            })
            .size_full()
            .pr_6()
        }
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| {
            _ = window.draw(cx);
        });
    }

    /// 拖拽滚动条到轨道底部必须锚定到最新消息。
    ///
    /// 修复前：拖拽期间 `ListState` 冻结的是「行数 × 96px」的估算总高，实际行高
    /// 200px 时轨道底部只映射到列表中部，最后若干条消息无法通过滚动条到达。
    #[gpui_kit::test]
    fn drag_to_bottom_reveals_latest_message(cx: &mut TestAppContext) {
        cx.update(gpui_kit::component::init);
        let state = ListState::new(100, ListAlignment::Top, px(100.));
        let _ = state
            .clone()
            .with_uniform_item_height(MESSAGE_ROW_HINT_HEIGHT);
        let (_, cx) = cx.add_window_view(|_, _| TestList(state.clone()));
        let cx: &mut VisualTestContext = cx;
        cx.simulate_resize(gpui_kit::Size {
            width: px(300.),
            height: px(300.),
        });
        draw(cx);

        // 首次布局会把未测量条目的行高提示清空，生产中由 `refresh_row_hint`
        // 在后续消息到达时重施。这里手动重施，复现「总高按 96px 估算」的真实场景。
        let _ = state
            .clone()
            .with_uniform_item_height(MESSAGE_ROW_HINT_HEIGHT);

        let last = state.item_count() - 1;
        assert!(
            state.bounds_for_item(last).is_none(),
            "初始应停在列表顶部，最后一条尚未渲染"
        );

        // 模拟按下拇指：冻结滚动条总高（此处为低估的估算值）
        let handle = MessageListScrollbarHandle(state.clone());
        handle.start_drag();
        let max = state.max_offset_for_scrollbar().y;
        assert!(max > px(0.), "内容应可滚动，实际 max_offset={max:?}");
        handle.set_offset(point(px(0.), -max));
        draw(cx);

        assert!(
            state.bounds_for_item(last).is_some(),
            "拖到滚动条底部后应渲染最后一条消息（实际 logical_scroll_top={:?}）",
            state.logical_scroll_top()
        );
        assert_eq!(
            state.item_is_below_viewport(last),
            Some(false),
            "最后一条消息必须位于视口内"
        );

        handle.end_drag();
    }

    /// Issue #19 回归：右侧留白挂在 List 自身 padding 上时，视口必须铺满容器，
    /// 条目右缘与视口右缘之间保留至少一个滚动条轨道宽度，避免滚动条压住消息文字。
    #[gpui_kit::test]
    fn list_padding_reserves_scrollbar_gutter(cx: &mut TestAppContext) {
        use gpui_kit::component::scroll::Scrollbar;

        cx.update(gpui_kit::component::init);
        let state = ListState::new(10, ListAlignment::Top, px(100.));
        let (_, cx) = cx.add_window_view(|_, _| PaddedList(state.clone()));
        let cx: &mut VisualTestContext = cx;
        cx.simulate_resize(gpui_kit::Size {
            width: px(300.),
            height: px(300.),
        });
        draw(cx);

        let viewport = state.viewport_bounds();
        assert_eq!(
            viewport.size.width,
            px(300.),
            "padding 在 List 上时视口应铺满容器，滚动条才会落在容器最右缘"
        );

        let item = state.bounds_for_item(0).expect("首条消息应已被渲染测量");
        let track = Scrollbar::width();
        assert!(
            item.right() <= viewport.right() - track,
            "条目右缘 {:?} 进入了滚动条轨道区（视口右缘 {:?}，轨道宽 {track:?}）",
            item.right(),
            viewport.right()
        );
        assert!(
            item.size.width < viewport.size.width,
            "条目宽度应扣除右侧留白：item={:?}, viewport={:?}",
            item.size,
            viewport.size
        );
    }
}

#[cfg(test)]
mod topic_tree_tests {
    use std::collections::HashSet;

    use super::{TopicFilter, build_topic_tree, flatten_topic_tree, topic_matches_prefix};

    fn stats(entries: &[(&str, usize)]) -> Vec<(String, usize)> {
        entries
            .iter()
            .map(|(topic, c)| (topic.to_string(), *c))
            .collect()
    }

    /// 前缀必须按 `/` 段边界匹配：`a` 命中 `a` / `a/b`，不命中 `ab` / `a-b`。
    #[test]
    fn prefix_matches_on_segment_boundary() {
        assert!(topic_matches_prefix("a", "a"));
        assert!(topic_matches_prefix("a/b", "a"));
        assert!(topic_matches_prefix("a/b/c", "a/b"));
        assert!(!topic_matches_prefix("ab", "a"));
        assert!(!topic_matches_prefix("a-b", "a"));
        assert!(!topic_matches_prefix("a/b", "a/b/c"));
    }

    #[test]
    fn filter_match_and_display() {
        let stats = stats(&[("a/b", 2), ("ab", 1)]);
        assert!(TopicFilter::Prefix("a".into()).has_match(&stats));
        assert!(!TopicFilter::Prefix("ac".into()).has_match(&stats));
        assert!(TopicFilter::Exact("ab".into()).has_match(&stats));
        assert_eq!(
            TopicFilter::Prefix("a".into()).display_path().as_deref(),
            Some("a/#")
        );
        assert_eq!(
            TopicFilter::Exact("a/b".into()).display_path().as_deref(),
            Some("a/b")
        );
        // 无过滤恒有效（空统计也不应触发「过滤失效清空」）
        assert!(TopicFilter::None.has_match(&[]));
    }

    /// 分组、合计、同级排序（条数降序，条数相同按段名升序）。
    #[test]
    fn tree_groups_counts_and_sorts() {
        let tree = build_topic_tree(&stats(&[("a/b", 2), ("a/b/c", 1), ("a/c", 1), ("ab", 3)]));
        assert_eq!(tree.len(), 2);
        // a 合计 4 > ab 3
        assert_eq!(tree[0].segment, "a");
        assert_eq!(tree[0].total_count, 4);
        assert_eq!(tree[0].own_count, 0);
        assert_eq!(tree[1].segment, "ab");
        assert_eq!(tree[1].own_count, 3);

        // a 的子节点：b(3) 先于 c(1)
        let children = &tree[0].children;
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].segment, "b");
        // a/b 既是 topic 又是 a/b/c 的父节点
        assert_eq!(children[0].own_count, 2);
        assert_eq!(children[0].total_count, 3);
        assert_eq!(children[0].children[0].segment, "c");
        assert_eq!(children[1].segment, "c");
        assert_eq!(children[1].total_count, 1);
    }

    #[test]
    fn flatten_respects_expanded_paths() {
        let tree = build_topic_tree(&stats(&[("a/b", 1), ("a/c", 1)]));
        let mut expanded = HashSet::new();

        let collapsed = flatten_topic_tree(&tree, &expanded);
        assert_eq!(collapsed.len(), 1);
        assert_eq!(collapsed[0].full_path, "a");
        assert!(collapsed[0].has_children);
        assert!(!collapsed[0].expanded);

        expanded.insert("a".to_string());
        let rows = flatten_topic_tree(&tree, &expanded);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].expanded);
        assert_eq!(rows[1].depth, 1);
        assert_eq!(rows[2].depth, 1);
        assert!(!rows[1].has_children);
    }

    #[test]
    fn empty_stats_produce_empty_tree() {
        assert!(build_topic_tree(&[]).is_empty());
    }

    /// 以 `/` 开头的 topic（如 `/dev/2/status`）首段为空串：必须保留空段根节点，
    /// 且子孙的 full_path 也要带开头 `/`（否则计数与过滤都失配）。
    #[test]
    fn leading_slash_topic_keeps_empty_root_and_absolute_paths() {
        let tree = build_topic_tree(&stats(&[("/dev/2/status", 3), ("1", 2)]));
        // 根层：空段根 与 "1"，按合计降序（空段根 3 > "1" 2）
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].segment, "");
        assert_eq!(tree[0].full_path, "");
        assert_eq!(tree[0].total_count, 3);
        assert_eq!(tree[1].segment, "1");
        assert_eq!(tree[1].total_count, 2);

        // 空段根下的 full_path 必须是「绝对路径」：/dev → /dev/2 → /dev/2/status
        let dev = &tree[0].children[0];
        assert_eq!(dev.segment, "dev");
        assert_eq!(dev.full_path, "/dev");
        assert_eq!(dev.total_count, 3);
        let status = &dev.children[0].children[0];
        assert_eq!(status.full_path, "/dev/2/status");
        assert_eq!(status.total_count, 3);

        // 前缀过滤按绝对路径命中：/dev 命中 /dev/2/status
        assert!(topic_matches_prefix("/dev/2/status", "/dev"));
        assert!(TopicFilter::Prefix("/dev".into()).has_match(&stats(&[("/dev/2/status", 3)])));
        // 平面统计里的原始 topic 直接命中该节点
        assert!(
            TopicFilter::Exact("/dev/2/status".into()).has_match(&stats(&[("/dev/2/status", 3)]))
        );
    }
}
