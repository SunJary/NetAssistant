use gpui_kit::component::input::{EditorState, InputEvent, InputState};
use gpui_kit::*;
use log::{debug, error, info, warn};
use rust_i18n::t;

use crate::config;
use crate::config::app_stats::AppStats;
use crate::config::connection::{
    ConnectionConfig, ConnectionStatus, ConnectionType, DecoderConfig, MqttScheme, MqttSettings,
    MqttVersion, Qos, TlsSettings, TlsVerifyMode, TrailerKind, WillSettings,
    generate_mqtt_client_id, normalize_mqtt_ws_path,
};
use crate::config::storage::{ConfigStorage, MqttTopicHistoryEntry};
use crate::core::random::{
    self, CharsetOptions, RandomError, RandomKind, RandomParams, RandomResult,
};
use crate::core::toolbox::ToolCategory;
use crate::core::toolbox_extra::{
    FILE_HASH_ALGOS, file_digest_set, file_hash_algo_by_hex_len, now_local_string,
    now_millis_string, password_argon2id, password_bcrypt, password_pbkdf2_sha256,
};
use crate::export::{self, ExportFormat};
use crate::i18n::tr;
use crate::log_writer::LogWriter;
use crate::message::{
    Derived, MAX_KEEP_LAST, Message, MessageDirection, MessageDisplayMode, MessageType, PipeStatus,
};
use crate::network::events::{
    ConnectionEvent, MqttCommand, MqttPublishMeta, NetCounters, WireMessage,
};
use crate::pipeline::eval::{self, EvalInput};
use crate::pipeline::registry::Tag;
use crate::pipeline::secret::SecretStore;
use crate::pipeline::{
    self, ChartView, CompiledChart, CompiledPipeline, DisplayPipeline, DisplayPipelines,
    SeriesStore, ViewSelection,
};
use crate::reply::ReplyRulesStore;
use crate::reply::model::{ReplyRule, ReplyRulesConfig};
use crate::reply::transfer::{BundleError, MAX_BUNDLE_BYTES, MAX_BUNDLE_RULES, RuleBundle};
use crate::send_task::{
    IntervalHandle, PeriodicSource, SendTaskConfig, SendTaskEngine, SendTaskEntry, SendTaskState,
    TaskEndReason, TaskStatus, TaskTarget, TimedTaskProfile, build_periodic_config,
    build_timed_config,
};
use crate::stress::engine::StressTestEngine;
use crate::stress::port_range::EphemeralPortRange;
use crate::stress::{StressEvent, StressStats, StressTestConfig, TabViewMode};
use crate::utils::file_source::{FileSourceError, validate_len};
use crate::utils::hex::convert_value;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::notification::Notification;

use crate::ui::connection_tab::{
    ConnectionTabState, MqttSubscriptionState, RAIL_HINT_TTL, ROW_RECENT_CAP, ROW_RECENT_WINDOW,
    RailHint, SEARCH_RECALC_MIN_INTERVAL, STATUS_HINT_TTL, TopicFilter,
};
use crate::ui::dialog::{
    DecoderSelectionDialogState, ImportFileDialogState, MqttSubscriptionDialogState,
    ReplyRuleEditDialogState, ReplyRulesCopyDialogState, ReplyRulesDialogState,
    StressConfigDialogState, TimedTaskDialogState, TransferStatusKind, open_chart_dialog,
    open_import_file_dialog, open_new_connection_dialog, open_pipeline_editor_dialog,
    open_rename_connection_dialog, open_stress_config_dialog, open_timed_task_dialog,
};
use crate::ui::main_window::MainWindow;

use indexmap::IndexMap;
use smol::channel::{Receiver, Sender, unbounded as smol_unbounded};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

/// 工具箱标签页的特殊 id：不占据 connection_tabs（连接体系），仅占据一个标签栏位置
pub const TOOLBOX_TAB_ID: &str = "__toolbox__";

/// 工具箱 JSON 块的两栏
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JsonPane {
    Input,
    Output,
}

/// JSON 块隐含分隔条拖拽状态（按下瞬间的锚点，拖动中据此换算左栏比例）
#[derive(Clone, Copy, Debug)]
pub struct JsonSplitDrag {
    /// 按下时的鼠标 x（窗口坐标）
    pub start_x: f32,
    /// 按下时的左栏比例
    pub start_ratio: f32,
    /// 两栏可用宽度（列容器宽 - 分隔条宽 - 两处间距）
    pub usable_px: f32,
    /// 未夹取的左栏意图宽度：松手时小于吸附阈值即折叠该栏
    pub desired_left_px: f32,
}

/// MQTT 发布失败通知去重窗口：相同文案（已含主题与原因）在该时间内只弹一次。
///
/// 发送任务/周期发送会高频发布同一主题，ACL 拒绝时若逐条弹通知会刷屏；
/// 日志仍逐条记录，不受此限制影响。
const PUBLISH_TOAST_COOLDOWN: Duration = Duration::from_secs(3);

/// 文件哈希任务代数计数器：每次选新文件递增，后台结果回写时校验
static TOOLBOX_HASH_JOB_SEQ: AtomicU64 = AtomicU64::new(0);

/// 手动发送被阻塞的原因（发送按钮禁用 + 快捷键静默忽略 + 发送入口守卫共用）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManualSendBlock {
    /// 客户端连接未建立（未连接 / 已断开 / 出错）
    NotConnected,
    /// 客户端连接中（如 MQTT 等待 broker 确认）
    Connecting,
    /// 服务端监听中但无已连接客户端
    NoClients,
}

/// 发送投递失败原因(由 `send_dispatch_with_errors` 映射为既有错误文案)
enum SendDispatchError {
    /// 标签页不存在
    NoTab,
    /// 连接未建立
    NotConnected,
    /// 客户端写通道不可用
    ClientWriteUnavailable,
    /// 投递到写通道失败
    SendFailed,
}

/// 规则包读取失败原因（文件 IO / 体积 / 包解析）
enum ReplyBundleReadError {
    Io(String),
    TooLarge(u64),
    Bundle(BundleError),
}

/// MQTT TLS 文件选择目标（CA / 客户端证书 / 客户端私钥）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MqttTlsFile {
    Ca,
    ClientCert,
    ClientKey,
}

/// 读取输入框并 trim；空串 → None（TLS 证书路径/ALPN 等可选字段共用）
fn trimmed_input(cx: &App, input: &Entity<InputState>) -> Option<String> {
    let value = input.read(cx).value().trim().to_string();
    if value.is_empty() { None } else { Some(value) }
}

/// 把规则包解析错误映射成用户可读文案（区分"不是规则包"与"内容损坏"）
fn describe_bundle_error(err: &BundleError) -> String {
    match err {
        BundleError::NotBundle => t!("reply_rules.import_not_bundle").to_string(),
        BundleError::UnsupportedVersion(version) => {
            t!("reply_rules.import_unsupported_version", version = version).to_string()
        }
        BundleError::EmptyRules => t!("reply_rules.import_empty").to_string(),
        BundleError::TooManyRules(count) => t!(
            "reply_rules.import_too_many",
            n = count,
            max = MAX_BUNDLE_RULES
        )
        .to_string(),
        BundleError::Json(detail) => {
            t!("reply_rules.import_invalid_json", reason = detail).to_string()
        }
    }
}

/// 把连接标识转成安全的文件名片段（IPv6 地址含 `:`，Windows 文件名非法）
fn sanitize_file_stem(label: &str) -> String {
    label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Hash 块文件摘要任务：Some=已选过文件（active=false 时处于文本模式，任务保留可秒恢复）
pub struct FileHashJob {
    pub path: std::path::PathBuf,
    pub file_name: String,
    pub size_bytes: u64,
    /// 任务代数：每次选新文件递增。后台结果回写前校验，防止旧文件的计算结果串入新任务
    pub generation: u64,
    /// 是否处于文件模式（false=用户切回文本，任务与结果缓存保留）
    pub active: bool,
    /// 勾选的算法 id（FILE_HASH_ALGOS 顺序 = 行序）
    pub selected: Vec<&'static str>,
    /// 已完成结果：算法 id → hex（勾选变化只补算缺失项）
    pub done: std::collections::HashMap<&'static str, String>,
    /// 后台补算中的算法 id
    pub computing: Vec<&'static str>,
    /// 读取失败原因（OS 错误文案），Some 时行区显示 error 行
    pub error: Option<String>,
}

/// 单次批量入队允许计算管道消息的上限。
///
/// 洪泛/压测场景下，一批可能是数万条；逐条解密会让 UI 线程卡住数秒。
/// 超过上限时整批标记为「未处理」（Skipped），既不阻塞也不假装成功。
const PIPELINE_BATCH_LIMIT: usize = 1000;

/// 管道输出文本驻留上限（规划 D13）：超过则只留状态，显示时按需重算。
const PIPELINE_TEXT_LIMIT: usize = 64 * 1024;

/// 图表停靠条的会话级状态（按标签页；高度与可见性另存全局配置）
pub struct ChartDockState {
    /// 是否显示停靠条
    pub visible: bool,
    /// 折叠为 36px 摘要条
    pub collapsed: bool,
    /// 展开高度（px，180–480）
    pub height: f32,
    /// 是否正在拖拽调整高度
    pub resizing: bool,
    /// 拖拽起点（鼠标 y）
    pub anchor_y: Pixels,
    /// 拖拽开始时的展开高度
    pub start_height: f32,
}

impl ChartDockState {
    fn new(visible: bool, height: f32) -> Self {
        Self {
            visible,
            collapsed: false,
            height,
            resizing: false,
            anchor_y: px(0.0),
            start_height: height,
        }
    }
}

/// 单连接的展示视图运行时状态。
///
/// 只持有**编译结果**：运行期不访问钥匙串、不重复解析步骤。
pub struct TabViewState {
    /// 当前选中的管道 + 输出格式（持久化到配置）
    pub selection: ViewSelection,
    /// 编译后的管道；`None` = 原始视图或编译失败
    pub compiled: Option<Arc<CompiledPipeline>>,
    /// 编译/加载错误（UI 在视图菜单里展示）
    pub error: Option<String>,
    /// 编译后的图表表达式
    pub chart: Option<CompiledChart>,
    pub chart_error: Option<String>,
    /// 是否显式配置过图表（决定停靠条默认是否出现：没配就不占位）
    pub chart_configured: bool,
    /// 图表点集（独立于消息保留窗口）
    pub series: SeriesStore,
    /// 消息区底部图表停靠条状态
    pub chart_dock: ChartDockState,
}

impl TabViewState {
    /// 图表序列的指纹：管道指纹与表达式指纹的组合
    fn chart_fp(&self) -> u64 {
        self.compiled
            .as_ref()
            .map(|pipeline| pipeline.fp)
            .unwrap_or(0)
            ^ self.chart.as_ref().map(|chart| chart.fp).unwrap_or(0)
    }
}

/// 把一条接收消息送进管道，结果写入消息的派生槽。
///
/// 返回管道主值（供图表取值）；失败/跳过返回 None。
fn apply_pipeline_to_message(
    compiled: &CompiledPipeline,
    message: &Message,
) -> Option<crate::pipeline::value::Value> {
    if message.direction != MessageDirection::Received {
        return None;
    }
    let input = EvalInput {
        rx: &message.raw_data,
        at: message.at(),
        main: None,
        keys: &compiled.keys,
    };
    match eval::run(&compiled.program, &input) {
        Ok(out) => {
            let text = out.value.to_text();
            let stored = if text.len() <= PIPELINE_TEXT_LIMIT {
                Some(Arc::from(text))
            } else {
                None
            };
            message.set_derived(Derived {
                view_fp: compiled.fp,
                text: stored,
                status: PipeStatus::Ok,
            });
            Some(out.value)
        }
        Err(failure) => {
            debug!(
                "[管道] 标签连接 {} 消息 {} 失败: {}",
                compiled.name,
                message.id,
                failure.describe()
            );
            message.set_derived(Derived {
                view_fp: compiled.fp,
                text: None,
                status: PipeStatus::Failed {
                    step: failure.step.min(u8::MAX as usize) as u8,
                },
            });
            None
        }
    }
}

/// 按配置编译管道与图表（不触发重算）；`state.selection` 为唯一依据。
///
/// 密钥是全局的：`secrets` 由 `NetAssistantApp` 统一持有，所有标签页共用一份。
fn load_view_compiled(
    storage: &ConfigStorage,
    secrets: &SecretStore,
    tab_id: &str,
    state: &mut TabViewState,
) {
    state.compiled = None;
    state.error = None;
    if let Some(id) = state.selection.pipeline_id.clone() {
        match storage.display_pipelines().find(&id) {
            Some(config) => match pipeline::store::compile(config, secrets) {
                Ok(compiled) => {
                    // 引用但未录入的密钥不会阻止保存，但要在视图菜单里说清楚
                    if !compiled.missing_keys.is_empty() {
                        state.error = Some(tr(
                            "app_error.pipeline_missing_keys",
                            &[("names", compiled.missing_keys.join(", "))],
                        ));
                    }
                    state.compiled = Some(Arc::new(compiled));
                }
                Err(error) => state.error = Some(error.describe()),
            },
            None => {
                // 规划 E3：悬空引用回落原始视图，并给出可读提示
                state.error = Some(tr("app_error.pipeline_not_found", &[("id", id.clone())]));
                state.selection.pipeline_id = None;
            }
        }
    }
    // 图表始终编译（未配置时使用默认表达式），序列独立累积
    state.chart = None;
    state.chart_error = None;
    state.chart_configured = storage.has_chart_view(tab_id);
    match pipeline::store::compile_chart(&storage.chart_view(tab_id)) {
        Ok(chart) => state.chart = Some(chart),
        Err(error) => state.chart_error = Some(error.describe()),
    }
}

/// 空密钥表（原始视图下的图表求值用）
fn empty_keys() -> &'static HashMap<String, Arc<str>> {
    static EMPTY: std::sync::OnceLock<HashMap<String, Arc<str>>> = std::sync::OnceLock::new();
    EMPTY.get_or_init(HashMap::new)
}

/// 图表横轴/纵轴取值：只接受数值。
fn chart_number(value: &crate::pipeline::value::Value) -> Option<f64> {
    value.to_number().ok().filter(|n| n.is_finite())
}

/// 把编译错误的「第 N 步第 M 列」换算成编辑器里的（行、起列、止列）
///
/// 行列都是 0 基字符下标。解析器对**去掉首尾空白后的行**计数，所以列要再补回缩进。
/// 行内没有内容时不给标记（空行画不出波浪线）。
fn editor_error_mark(text: &str, error: &pipeline::store::CompileError) -> Option<(u32, u32, u32)> {
    let line_index = error.step?.checked_sub(1)?;
    let line = text.lines().nth(line_index)?;
    let body = line.trim();
    let body_chars = body.chars().count();
    if body_chars == 0 {
        return None;
    }
    let lead_bytes = line.len() - line.trim_start().len();
    let lead_chars = line[..lead_bytes].chars().count();
    let column = error.column.unwrap_or(1).saturating_sub(1);
    let start = (lead_chars + column).min(body_chars - 1);
    Some((line_index as u32, start as u32, (start + 1) as u32))
}

/// 编辑器右栏的页签：函数列表 / 语法文档 / 密钥
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorRightTab {
    Functions,
    Doc,
    Keys,
}

/// 管道编辑器对话框状态
pub struct PipelineEditorState {
    pub tab_id: String,
    /// 正在编辑的管道 id；None = 新建
    pub selected_id: Option<String>,
    pub name_input: Entity<InputState>,
    pub steps_input: Entity<EditorState>,
    pub key_name_input: Entity<InputState>,
    /// 密钥内容输入框（掩码显示，保存时取 `unmask_value()`）
    pub key_value_input: Entity<InputState>,
    /// 函数面板搜索框
    pub function_query: Entity<InputState>,
    /// 搜索词快照（渲染时不必再读 Entity）
    pub function_query_text: String,
    /// 函数面板标签筛选（多选取并集；与搜索词取交集）
    pub function_tags: Vec<Tag>,
    /// 标签筛选区是否展开（默认折叠，只显示已选标签）
    pub tags_expanded: bool,
    /// 右栏当前页签（函数 / 文档 / 密钥）
    pub right_tab: EditorRightTab,
    /// 待确认删除的密钥名（点一次变成「确认删除」，再点一次才真正删除）
    pub pending_key_delete: Option<String>,
    /// 当前步骤引用但还没有值的密钥名（密钥页签里置顶提示 + 一键录入）
    pub missing_keys: Vec<String>,
    /// (是否成功, 文案)
    pub status: Option<(bool, String)>,
    /// 预览文本（第一条接收消息跑管道的输出或错误）
    pub preview: Option<String>,
    /// 最近一次编译错误（用于编辑器波浪线诊断）
    pub error: Option<pipeline::store::CompileError>,
    /// 预览防抖代数：只有最新一次改动会刷新
    pub preview_seq: u64,
    /// 步骤输入变化 → 触发防抖预览
    pub steps_subscription: Option<Subscription>,
    /// 函数搜索框变化 → 重绘列表
    pub function_subscription: Option<Subscription>,
}

/// 图表对话框状态
pub struct ChartDialogState {
    pub tab_id: String,
    pub x_input: Entity<InputState>,
    pub y_input: Entity<InputState>,
    /// 显示最近多少个点（100 / 500 / 2000 三档）
    pub display: usize,
    /// 保存期失败原因（表达式无法编译）
    pub status: Option<String>,
    /// 正在用哪一轴的「取字段」浮层
    pub picker: Option<pipeline::ChartAxis>,
    /// 两个「取字段」按钮的窗口坐标（on_prepaint 更新，供浮层锚定）
    pub x_bounds: Option<Bounds<Pixels>>,
    pub y_bounds: Option<Bounds<Pixels>>,
    /// 实时校验：每轴独立，口径是「哪一轴 + 第几列」（单表达式没有步骤号）
    pub x_error: Option<String>,
    pub y_error: Option<String>,
    /// 用最近一条接收消息试算纵轴的结果
    pub probe: Option<ChartProbe>,
    /// 输入变化 → 实时校验 + 试算；对话框关闭即释放（只保活，不读取）
    #[allow(dead_code)]
    pub subscriptions: Vec<Subscription>,
}

/// 图表试算结果（等价于管道编辑器的 trace，只是只取一条消息）
pub struct ChartProbe {
    /// 纵轴取值结果
    pub value: Result<f64, String>,
    /// 接收时刻（本地 %H:%M:%S%.3f）
    pub at_text: Option<String>,
    /// 数据来源：原始帧 / 管道「名字」
    pub source: String,
}

/// 图表试算与字段来源的输入：最近一条接收消息 + 它的主值
struct ChartContext {
    rx: Arc<[u8]>,
    at: chrono::DateTime<chrono::Utc>,
    main: Option<pipeline::value::Value>,
    keys: HashMap<String, Arc<str>>,
    source: String,
    /// 选了管道但本条执行失败：与入队口径一致，本条不参与图表
    pipeline_failed: bool,
}

impl ChartContext {
    fn input(&self) -> EvalInput<'_> {
        EvalInput {
            rx: &self.rx,
            at: self.at,
            main: self.main.clone(),
            keys: &self.keys,
        }
    }

    /// 用这条消息求值一个表达式（图表纵轴的试算）
    fn probe(&self, expr: &pipeline::parse::Expr, pipeline_failed_note: &str) -> ChartProbe {
        let at_text = Some(
            self.at
                .with_timezone(&chrono::Local)
                .format("%H:%M:%S%.3f")
                .to_string(),
        );
        if self.pipeline_failed {
            return ChartProbe {
                value: Err(pipeline_failed_note.to_string()),
                at_text,
                source: self.source.clone(),
            };
        }
        let value = match eval::eval_standalone(expr, &self.input()) {
            Ok(value) => match chart_number(&value) {
                Some(number) => Ok(number),
                None => Err(format!(
                    "{}（{}）",
                    t!("chart_view.probe_not_number"),
                    value.type_name()
                )),
            },
            Err(reason) => Err(reason),
        };
        ChartProbe {
            value,
            at_text,
            source: self.source.clone(),
        }
    }
}

pub struct NetAssistantApp {
    // 配置存储
    pub storage: ConfigStorage,

    // 客户端连接相关状态
    pub client_expanded: bool,
    pub new_connection_is_client: bool,
    /// 连接名称输入（可选；留空时列表仅显示地址）
    pub connection_name_input: Entity<InputState>,
    pub host_input: Entity<InputState>,
    pub port_input: Entity<InputState>,
    /// 本地绑定地址输入(仅客户端, 留空=自动选择网卡)
    pub local_address_input: Entity<InputState>,
    /// 本地绑定端口输入(仅客户端, 留空=自动分配临时端口)
    pub local_port_input: Entity<InputState>,
    pub new_connection_protocol: String,
    /// 连接表单校验错误文案(None=无错误; 校验失败时写入, 打开对话框时清空)
    pub connection_form_error: Option<String>,

    // 连接编辑对话框状态（新建/编辑共用）
    // None=新建模式, Some(id)=编辑模式
    pub editing_connection_id: Option<String>,
    /// 复制连接模式来源 id（None = 普通新建/编辑；Some = 从该连接复制并新建）
    pub copying_from_id: Option<String>,
    pub edit_message_input_mode: String,
    pub edit_decoder_config: DecoderConfig,
    pub show_connection_advanced: bool,

    // 重命名连接对话框状态
    /// Some(id) = 打开态；确认后写入该连接名称
    pub rename_connection_id: Option<String>,
    pub rename_connection_input: Entity<InputState>,

    // MQTT 表单状态（仅协议为 MQTT 时渲染与回填；规划 §8.1）
    /// Broker 地址复用 `host_input`，端口复用 `port_input`；以下为 MQTT 专属字段
    pub mqtt_client_id_input: Entity<InputState>,
    pub mqtt_username_input: Entity<InputState>,
    /// 密码输入框（创建时 `.masked(true)`，遮蔽显示）
    pub mqtt_password_input: Entity<InputState>,
    pub mqtt_keep_alive_input: Entity<InputState>,
    pub edit_mqtt_clean_session: bool,
    /// 协议版本（仅 MQTT；3.1.1 / 5.0）
    pub edit_mqtt_version: MqttVersion,
    /// 会话过期秒数（仅 5.0 提交；留空不下发）
    pub mqtt_session_expiry_input: Entity<InputState>,
    /// 接收最大值（仅 5.0 提交；留空不下发）
    pub mqtt_receive_max_input: Entity<InputState>,
    /// 遗嘱消息启用开关（关闭时不下发 will）
    pub mqtt_will_enabled: bool,
    pub mqtt_will_topic_input: Entity<InputState>,
    pub mqtt_will_payload_input: Entity<InputState>,
    pub edit_mqtt_will_qos: Qos,
    pub mqtt_will_retain: bool,
    /// 连接方式（mqtt/mqtts/ws/wss；由 transport + tls.enabled 派生，不持久化）
    pub edit_mqtt_scheme: MqttScheme,
    /// WebSocket 路径输入（仅 ws/wss 生效；留空 = 默认 /mqtt）
    pub mqtt_ws_path_input: Entity<InputState>,
    /// TLS 证书校验模式
    pub edit_mqtt_tls_verify: TlsVerifyMode,
    /// CA 证书路径（自定义 CA 模式必填）
    pub mqtt_tls_ca_input: Entity<InputState>,
    /// 客户端证书路径（双向认证，可选）
    pub mqtt_tls_cert_input: Entity<InputState>,
    /// 客户端私钥路径（双向认证，可选）
    pub mqtt_tls_key_input: Entity<InputState>,
    /// ALPN 列表（逗号分隔，可选）
    pub mqtt_tls_alpn_input: Entity<InputState>,

    // 解码器选择对话框状态(打开时创建, 关闭时置 None)
    pub decoder_selection_dialog: Option<DecoderSelectionDialogState>,

    // 服务端连接相关状态
    pub server_expanded: bool,

    // Tab页状态（每个标签页独立管理自己的网络连接）
    pub active_tab: String,
    pub connection_tabs: IndexMap<String, ConnectionTabState>,
    pub tab_multiline: bool,

    // 连接事件通道（用于通知UI更新）- 使用smol channel与GPUI兼容
    pub connection_event_sender: Option<Sender<ConnectionEvent>>,
    pub connection_event_receiver: Option<Receiver<ConnectionEvent>>,

    // 网络层精确计数器(每 tab 一份, 随连接创建; UI 每拍读快照覆盖显示计数)
    pub net_counters: HashMap<String, NetCounters>,

    // 压测事件通道（引擎→UI，同 smol channel 模式）
    pub stress_event_sender: Option<Sender<StressEvent>>,
    pub stress_event_receiver: Option<Receiver<StressEvent>>,

    // 压测配置弹窗状态(打开时创建, 关闭时置 None)
    pub stress_config_dialog: Option<StressConfigDialogState>,

    // 「从文件导入发送内容」弹窗状态(打开时创建, 关闭时置 None)
    pub import_file_dialog: Option<ImportFileDialogState>,

    // 「添加到定时任务」(心跳)弹窗状态(打开时创建, 关闭时置 None)
    pub timed_task_dialog: Option<TimedTaskDialogState>,

    // 「回复规则」管理弹窗状态(打开时创建, 关闭时置 None)
    pub reply_rules_dialog: Option<ReplyRulesDialogState>,
    // 「复制规则到其他连接」目标选择弹窗状态(叠在规则弹窗之上)
    pub reply_rules_copy_dialog: Option<ReplyRulesCopyDialogState>,
    // 「回复规则」编辑弹窗状态(打开时创建, 关闭时置 None)
    pub reply_rule_edit_dialog: Option<ReplyRuleEditDialogState>,

    // 「MQTT 订阅管理」弹窗状态(打开时创建, 关闭时置 None)
    pub mqtt_subscriptions_dialog: Option<MqttSubscriptionDialogState>,

    // 本机临时端口范围检测结果 (懒检测 + 手动重新检测, 全局共享)
    // None + !detecting: 尚未检测 或 检测失败 (UI 应提示用户手动获取而非回退默认值)
    // Some: 已检测的真实系统配置
    pub detected_port_range: Option<EphemeralPortRange>,
    // 是否已尝试检测端口范围 (true=已尝试, 无论成功失败; 防止 render 时疯狂 spawn netsh)
    pub port_range_detected: bool,
    // 是否正在检测中 (trigger_port_range_detect 置 true, 异步完成置 false)
    // 用于区分 "检测中" (detected=true && range=None && detecting=true) 与 "检测失败" (detecting=false)
    pub port_range_detecting: bool,

    // 网络连接管理器
    pub network_manager: std::sync::Arc<
        tokio::sync::Mutex<crate::network::connection::manager::NetworkConnectionManager>,
    >,

    // 写入发送器映射（无锁设计，每个标签页独立管理）- 使用smol channel
    //
    // 通道类型为 `WireMessage`：回复规则可能要求"原样输出"（绕过连接 trailer），
    // 该意图必须与数据一起传递。既有发送点直接 `send(vec)` 仍然可用。
    pub client_write_senders: HashMap<String, Sender<WireMessage>>,
    pub server_clients: HashMap<String, HashMap<SocketAddr, Sender<WireMessage>>>,
    // 解码器控制发送器映射（用于运行时下发解码器配置，无需重连）
    pub decoder_control_senders: HashMap<String, Sender<DecoderConfig>>,
    pub server_decoder_controls: HashMap<String, HashMap<SocketAddr, Sender<DecoderConfig>>>,
    // MQTT 订阅控制发送器映射（用于运行时订阅/取消，无需重连；规划 §5.3）
    pub mqtt_control_senders: HashMap<String, Sender<MqttCommand>>,
    // MQTT 发布失败通知去重：key = 完整文案（含主题与原因），value = 上次弹出时刻。
    // 发送任务高频发布同一无权限主题时，避免右上角通知刷屏。
    pub mqtt_publish_toast_at: HashMap<String, Instant>,
    // 回复规则集共享状态(UI 下发整表 → 网络层按规则求值)
    //
    // 全局唯一：规则是**可分享的知识资产**，不绑定连接（决策 D-2）。
    // 客户端在构造时注入，服务端通过 `ReplyRulesStoreReady` 事件运行时下发。
    pub reply_rules_store: Arc<ReplyRulesStore>,
    pub server_reply_rules_stores: HashMap<String, Arc<ReplyRulesStore>>,

    // 全局密钥存储（系统钥匙串优先）：密钥不绑定连接，所有管道共用同一份
    pub secrets: Arc<SecretStore>,

    // 展示管线运行时状态（按 tab_id 索引）：编译结果与图表序列。
    // 只在 tab 打开时创建；配置里的视图选择是持久化真源。
    pub pipeline_views: HashMap<String, TabViewState>,
    /// 管道编辑器对话框
    pub pipeline_editor: Option<PipelineEditorState>,
    /// 图表对话框
    pub chart_dialog: Option<ChartDialogState>,

    // 语言切换下拉菜单状态
    pub show_language_menu: bool,

    // 添加客户端对话框状态（UDP服务端专用）
    pub add_client_dialog_error: Option<String>,

    // 侧边栏布局状态
    pub sidebar_width: Option<Pixels>,
    pub sidebar_resizing: bool,
    pub sidebar_collapsed: bool,

    // 连接信息栏布局状态（宽度可拖拽 / 可折叠）
    /// 用户拖动后的宽度；None = 默认 225px
    pub info_panel_width: Option<Pixels>,
    /// 是否已折叠为竖条
    pub info_panel_collapsed: bool,
    /// 是否正在拖拽调整宽度
    pub info_panel_resizing: bool,
    /// 拖拽起点（鼠标 x）
    pub info_resize_anchor: Pixels,
    /// 拖拽开始时的宽度
    pub info_resize_start_width: Pixels,

    // 连接列表过滤（方案 A：搜索 + 协议徽标筛选）
    /// 连接列表面板的搜索框（输入即过滤，本地字符串匹配）
    pub connection_search_input: Entity<InputState>,
    /// 搜索词（与输入框同步，避免每帧读 entity）
    pub connection_query: String,
    /// 协议筛选（None = 全部）
    pub connection_protocol_filter: Option<ConnectionType>,
    /// 当前鼠标悬停的连接行 id（用于行尾"圆点 ↔ ×"的切换）
    pub hovered_connection: Option<String>,
    /// 搜索框订阅（drop 即退订，必须持有）
    pub connection_search_subscription: Option<Subscription>,

    // 性能优化：限制UI更新频率
    pub last_update_time: Instant,

    // 消息容器尺寸信息（用于计算消息气泡宽度）
    pub message_container_width: Option<Pixels>,

    // 收藏功能状态
    pub favorite_remark_content: Option<String>,
    pub favorite_remark_message_type: Option<MessageType>,
    pub favorite_remark_tab_id: Option<String>,
    pub favorite_remark_input: Entity<InputState>,

    pub show_favorite_list: bool,
    pub favorite_list_tab_id: Option<String>,
    pub favorite_list_search_input: Entity<InputState>,
    pub favorite_list_position: Option<Pixels>,
    pub favorite_list_position_y: Option<Pixels>,

    // 版本更新状态（检查 / 下载 / 待安装）
    pub update: crate::update::state::UpdateState,

    // GitHub Star 数
    pub star_count: Option<u32>,

    // Star 引导提示
    pub show_star_prompt: bool,

    // 统计存储
    pub stats: AppStats,

    // 根元素焦点句柄: 保证未聚焦任何输入框时, 全局快捷键也能命中主窗口 on_key_down
    pub root_focus: FocusHandle,
    // 消息输入框 Ctrl+Enter 发送订阅(每个标签页一份, 随关闭清理)
    pub message_input_enter_subscriptions: HashMap<String, Subscription>,
    // 「保留最后 N 条」输入框的回车/失焦提交订阅(每个标签页一份, 随关闭清理)
    pub keep_last_subscriptions: HashMap<String, Subscription>,
    // 搜索浮层输入框的输入/回车订阅(每个标签页一份, 随关闭清理)
    pub search_subscriptions: HashMap<String, Subscription>,
    // 周期发送实时同步订阅(发送框内容 / 间隔变化, 每个标签页一份, 随关闭清理)
    pub periodic_sync_subscriptions: HashMap<String, Vec<Subscription>>,
    // MQTT 发布 topic 输入订阅(输入变化即清除发送块内红字, 每个标签页一份, 随关闭清理)
    pub mqtt_publish_subscriptions: HashMap<String, Vec<Subscription>>,

    // 工具箱标签页（Tab 栏固定成员，常驻不可关闭；不属于连接体系）
    // 当前分组（左导航纯切换；各组输入互相独立、随 Tab 常驻保留）
    pub toolbox_active_group: ToolCategory,
    // 转换组「文本 → Hex」输入框（随应用创建；多行 Editor，与消息输入一致）
    pub toolbox_convert_text_input: Entity<EditorState>,
    // 转换组「Hex → 文本」输入框
    pub toolbox_convert_hex_input: Entity<EditorState>,
    // 校验组输入框（hex 输入 → 六种算法即时输出）
    pub toolbox_checksum_input: Entity<EditorState>,
    // 哈希组输入框（单输入 → 摘要 6 行 + 密码哈希 3 行）
    pub toolbox_hash_input: Entity<EditorState>,
    // 哈希组 KDF 输出缓存：(触发时的输入文本, [bcrypt, Argon2id, PBKDF2] 结果)
    // 随机盐只在哈希输入变化时重新生成（防抖 300ms 后台计算，见订阅），无关重绘
    // 不刷新，保证展示值与复制值一致
    pub toolbox_kdf_cache: Option<(String, Vec<Result<String, ()>>)>,
    // 时间组双单行输入（tool.lu 式双块布局）：块①时间戳→日期、块②日期→时间戳，
    // 两块输入独立无联动
    pub toolbox_ts_input: Entity<InputState>,
    /// Hash 块「对比哈希值」输入（与摘要行逐行比对）
    pub toolbox_hash_compare_input: Entity<InputState>,
    /// Hash 块文件摘要任务：Some=文件模式（文本输入保留，✕ 后恢复）
    pub toolbox_file_hash: Option<FileHashJob>,
    pub toolbox_date_input: Entity<InputState>,
    // JSON 组输入框（美化/压缩）
    pub toolbox_json_input: Entity<EditorState>,
    // JSON 组右栏显示模式：true=美化 / false=压缩（chip 切换）
    pub toolbox_json_pretty: bool,
    // JSON 组分栏聚焦：None=双栏（可拖拽分隔条）；Some=聚焦该栏，另一栏折叠为缩略条
    pub toolbox_json_focus: Option<JsonPane>,
    // JSON 双栏时左栏（输入）占可用宽度的比例，默认 0.5，夹在 0.2–0.8
    pub toolbox_json_split: f32,
    // JSON 两栏容器实测宽度（px），on_prepaint 更新，供分隔条拖拽换算
    pub toolbox_json_cols_width: f32,
    // JSON 分隔条拖拽状态；None 表示未在拖拽
    pub toolbox_json_drag: Option<JsonSplitDrag>,
    // JSON 输出区文本选区焦点句柄：点击输出区聚焦后 Ctrl/Cmd+C 才能复制选中文本
    pub toolbox_json_output_focus: FocusHandle,
    // 编码组「Base64」输入框
    pub toolbox_base64_input: Entity<EditorState>,
    // 编码组「URL」输入框
    pub toolbox_url_input: Entity<EditorState>,
    // 随机组：类型选择、长度 / 数量输入、大写开关、字符集点选
    pub toolbox_random_kind: RandomKind,
    pub toolbox_random_length_input: Entity<InputState>,
    pub toolbox_random_count_input: Entity<InputState>,
    pub toolbox_random_uppercase: bool,
    pub toolbox_random_charset: CharsetOptions,
    // 随机组生成快照：Some=最近一次生成结果（重绘不变），错误与结果互斥
    pub toolbox_random_result: Option<RandomResult>,
    pub toolbox_random_error: Option<RandomError>,
    // 生成序号：连续点击时只接受最后一次结果
    pub toolbox_random_gen_seq: u64,
    // 工具箱输入变化订阅：内容变化即重绘以刷新输出区
    pub toolbox_input_subscriptions: Vec<Subscription>,
}

impl NetAssistantApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let storage = ConfigStorage::new();

        // 使用window创建InputState实体
        let connection_name_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.name_placeholder").to_string())
        });
        let rename_connection_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("rename_connection.placeholder").to_string())
        });
        let host_input = cx.new(|cx| InputState::new(window, cx));
        let port_input = cx.new(|cx| InputState::new(window, cx));
        let local_address_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.local_address_placeholder").to_string())
        });
        let local_port_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.local_port_placeholder").to_string())
        });
        // MQTT 表单输入框（仅协议为 MQTT 时渲染）
        let mqtt_client_id_input = cx.new(|cx| InputState::new(window, cx));
        let mqtt_username_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_optional_placeholder").to_string())
        });
        let mqtt_password_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_optional_placeholder").to_string())
                .masked(true)
        });
        let mqtt_keep_alive_input = cx.new(|cx| InputState::new(window, cx));
        let mqtt_session_expiry_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_optional_placeholder").to_string())
        });
        let mqtt_receive_max_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_optional_placeholder").to_string())
        });
        let mqtt_will_topic_input = cx.new(|cx| InputState::new(window, cx));
        let mqtt_will_payload_input = cx.new(|cx| InputState::new(window, cx));
        // WebSocket 路径输入（占位符为默认 /mqtt）
        let mqtt_ws_path_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_ws_path_placeholder").to_string())
        });
        // TLS 证书路径输入（可手动填写，也可由「选择文件」回填）
        let mqtt_tls_ca_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_tls_ca_placeholder").to_string())
        });
        let mqtt_tls_cert_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_optional_placeholder").to_string())
        });
        let mqtt_tls_key_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_optional_placeholder").to_string())
        });
        let mqtt_tls_alpn_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("new_connection.mqtt_optional_placeholder").to_string())
        });

        // 初始化空的连接标签页状态（不预先创建）
        let connection_tabs = IndexMap::new();
        let active_tab = String::new();

        // 工具箱输入框：各组独立（转换文本 / 转换 Hex / 校验），随应用创建；
        // 内容变化订阅在构造完成后统一挂接
        let toolbox_convert_text_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .placeholder(t!("toolbox.convert_text_placeholder"))
        });
        let toolbox_convert_hex_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .placeholder(t!("toolbox.convert_hex_placeholder"))
        });
        let toolbox_checksum_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .placeholder(t!("toolbox.checksum_placeholder"))
        });
        let toolbox_hash_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .placeholder(t!("toolbox.hash_placeholder"))
        });
        // 时间组两块输入默认预填当前时刻（此后由「填入当前」按钮随时刷新）
        let toolbox_ts_input = cx.new(|cx| {
            let mut state = InputState::new(window, cx)
                .placeholder(t!("toolbox.time_ts_placeholder").to_string());
            state.set_value(now_millis_string(), window, cx);
            state
        });
        // Hash 块对比输入：粘贴待比对的哈希值（单行，输入即与摘要行比对）
        let toolbox_hash_compare_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("toolbox.hash_compare_placeholder").to_string())
        });
        let toolbox_date_input = cx.new(|cx| {
            let mut state = InputState::new(window, cx)
                .placeholder(t!("toolbox.time_date_placeholder").to_string());
            state.set_value(now_local_string(), window, cx);
            state
        });
        let toolbox_json_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .placeholder(t!("toolbox.json_placeholder"))
        });
        let toolbox_base64_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .placeholder(t!("toolbox.b64_placeholder"))
        });
        let toolbox_url_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .placeholder(t!("toolbox.url_placeholder"))
        });
        // 随机组：长度 / 数量（单行数字输入，默认 UUID 的固定长度与 10 条）
        let toolbox_random_length_input = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_value(RandomKind::Uuid.default_length().to_string(), window, cx);
            state
        });
        let toolbox_random_count_input = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_value("10", window, cx);
            state
        });

        // 创建连接事件通道 - 使用smol channel与GPUI兼容
        let (connection_event_sender, connection_event_receiver) =
            smol_unbounded::<ConnectionEvent>();

        // 创建压测事件通道（引擎→UI，同 smol channel 模式）
        let (stress_event_sender, stress_event_receiver) = smol_unbounded::<StressEvent>();

        // 初始化网络连接管理器
        //
        // 回复规则集在这里先建好，再注入网络管理器：客户端连接构造时直接拿到
        // 同一份 store（决策 D-12），UI 改规则即刻对已连接客户端生效。
        let reply_rules_store = ReplyRulesStore::new();
        let loaded_reply_rules = storage.reply_rules().clone();
        reply_rules_store.replace(&loaded_reply_rules);
        // 连接级「全局规则开关」同步下发（缺省 false）
        reply_rules_store.set_connection_gates(storage.reply_connection_enabled_map());

        let network_manager = std::sync::Arc::new(tokio::sync::Mutex::new(
            crate::network::connection::manager::NetworkConnectionManager::new()
                .with_reply_rules(reply_rules_store.clone()),
        ));

        // 初始化写入发送器映射
        let client_write_senders = HashMap::new();
        let server_clients = HashMap::new();
        // 初始化解码器控制发送器映射
        let decoder_control_senders = HashMap::new();
        let server_decoder_controls = HashMap::new();
        // 初始化 MQTT 订阅控制发送器映射
        let mqtt_control_senders = HashMap::new();

        // 从配置加载侧边栏宽度和折叠状态
        let sidebar_width = storage.load_sidebar_width().map(|w| gpui_kit::px(w as f32));
        let sidebar_collapsed = storage.load_sidebar_collapsed().unwrap_or(false);

        let mut app = Self {
            storage,
            client_expanded: true,
            new_connection_is_client: true,
            connection_name_input,
            host_input,
            port_input,
            local_address_input,
            local_port_input,
            new_connection_protocol: String::from("TCP"),
            connection_form_error: None,
            // 初始化连接编辑对话框状态
            editing_connection_id: None,
            copying_from_id: None,
            edit_message_input_mode: String::from("text"),
            edit_decoder_config: DecoderConfig::default(),
            show_connection_advanced: false,
            rename_connection_id: None,
            rename_connection_input,
            // 初始化 MQTT 表单状态
            mqtt_client_id_input,
            mqtt_username_input,
            mqtt_password_input,
            mqtt_keep_alive_input,
            edit_mqtt_clean_session: true,
            edit_mqtt_version: MqttVersion::V311,
            mqtt_session_expiry_input,
            mqtt_receive_max_input,
            mqtt_will_enabled: false,
            mqtt_will_topic_input,
            mqtt_will_payload_input,
            edit_mqtt_will_qos: Qos::AtMostOnce,
            mqtt_will_retain: false,
            edit_mqtt_scheme: MqttScheme::Mqtt,
            mqtt_ws_path_input,
            edit_mqtt_tls_verify: TlsVerifyMode::SystemRoots,
            mqtt_tls_ca_input,
            mqtt_tls_cert_input,
            mqtt_tls_key_input,
            mqtt_tls_alpn_input,
            // 初始化解码器选择对话框状态
            decoder_selection_dialog: None,
            server_expanded: true,
            active_tab,
            connection_tabs,
            tab_multiline: false,
            connection_event_sender: Some(connection_event_sender),
            connection_event_receiver: Some(connection_event_receiver),
            net_counters: HashMap::new(),
            stress_event_sender: Some(stress_event_sender),
            stress_event_receiver: Some(stress_event_receiver),
            stress_config_dialog: None,
            import_file_dialog: None,
            timed_task_dialog: None,
            reply_rules_dialog: None,
            reply_rules_copy_dialog: None,
            reply_rule_edit_dialog: None,
            mqtt_subscriptions_dialog: None,
            detected_port_range: None,
            port_range_detected: false,
            port_range_detecting: false,
            network_manager,
            client_write_senders,
            server_clients,
            decoder_control_senders,
            server_decoder_controls,
            mqtt_control_senders,
            mqtt_publish_toast_at: HashMap::new(),
            // 回复规则集：从持久化配置构造，并把同一份 store 注入网络管理器，
            // 使客户端连接与 UI 共享同一个规则集（UDP/TCP 客户端构造时注入）
            reply_rules_store,
            server_reply_rules_stores: HashMap::new(),
            secrets: Arc::new(SecretStore::new()),
            pipeline_views: HashMap::new(),
            pipeline_editor: None,
            chart_dialog: None,
            // 语言切换下拉菜单
            show_language_menu: false,
            // 添加客户端对话框状态（UDP服务端专用）
            add_client_dialog_error: None,
            // 初始化侧边栏布局状态
            sidebar_width,
            sidebar_resizing: false,
            sidebar_collapsed,
            // 连接信息栏默认展开、默认宽度由 render 侧兜底
            info_panel_width: None,
            info_panel_collapsed: false,
            info_panel_resizing: false,
            info_resize_anchor: px(0.0),
            info_resize_start_width: px(225.0),
            // 连接列表过滤（默认无搜索词、无协议筛选）
            connection_search_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(t!("connection_panel.search_placeholder").to_string())
            }),
            connection_query: String::new(),
            connection_protocol_filter: None,
            hovered_connection: None,
            connection_search_subscription: None,
            // 最后更新时间
            last_update_time: Instant::now(),
            // 初始化消息容器宽度
            message_container_width: None,
            // 初始化收藏功能状态
            favorite_remark_content: None,
            favorite_remark_message_type: None,
            favorite_remark_tab_id: None,
            favorite_remark_input: cx.new(|cx| InputState::new(window, cx)),
            show_favorite_list: false,
            favorite_list_tab_id: None,
            favorite_list_search_input: cx.new(|cx| InputState::new(window, cx)),
            favorite_list_position: None,
            favorite_list_position_y: None,
            // 版本更新状态
            update: crate::update::state::UpdateState::default(),
            // GitHub Star 数
            star_count: None,
            // Star 引导提示
            show_star_prompt: false,
            // 统计存储
            stats: AppStats::default(),
            root_focus: cx.focus_handle(),
            message_input_enter_subscriptions: HashMap::new(),
            keep_last_subscriptions: HashMap::new(),
            search_subscriptions: HashMap::new(),
            periodic_sync_subscriptions: HashMap::new(),
            mqtt_publish_subscriptions: HashMap::new(),
            // 工具箱（Tab 栏固定成员；默认落在转换组）
            toolbox_active_group: ToolCategory::Convert,
            toolbox_convert_text_input,
            toolbox_convert_hex_input,
            toolbox_checksum_input,
            toolbox_hash_input,
            toolbox_kdf_cache: None,
            toolbox_file_hash: None,
            toolbox_ts_input,
            toolbox_hash_compare_input,
            toolbox_date_input,
            toolbox_json_input,
            toolbox_json_pretty: true,
            toolbox_json_focus: None,
            toolbox_json_split: 0.5,
            toolbox_json_cols_width: 0.0,
            toolbox_json_drag: None,
            toolbox_json_output_focus: cx.focus_handle(),
            toolbox_base64_input,
            toolbox_url_input,
            toolbox_random_kind: RandomKind::Uuid,
            toolbox_random_length_input,
            toolbox_random_count_input,
            toolbox_random_uppercase: false,
            toolbox_random_charset: CharsetOptions::password(),
            toolbox_random_result: None,
            toolbox_random_error: None,
            toolbox_random_gen_seq: 0,
            toolbox_input_subscriptions: Vec::new(),
        };

        // 启动时聚焦根元素, 保证未点击任何输入框时快捷键也全局生效
        app.root_focus.focus(window, cx);

        // 连接列表搜索：输入即过滤（纯本地字符串匹配，无异步扫描）
        let connection_search_input = app.connection_search_input.clone();
        app.connection_search_subscription = Some(cx.subscribe(
            &connection_search_input,
            move |app, input, event, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = input.read(cx).value().to_string();
                    if app.connection_query != value {
                        app.connection_query = value;
                        cx.notify();
                    }
                }
            },
        ));

        // 工具箱输入变化 → 重绘以即时刷新输出区（输入 → 即时输出骨架）
        let toolbox_inputs = [
            app.toolbox_convert_text_input.clone(),
            app.toolbox_convert_hex_input.clone(),
            app.toolbox_checksum_input.clone(),
            app.toolbox_json_input.clone(),
            app.toolbox_base64_input.clone(),
            app.toolbox_url_input.clone(),
        ];
        for input in toolbox_inputs {
            app.toolbox_input_subscriptions.push(cx.subscribe(
                &input,
                move |_app, _input, event, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                },
            ));
        }

        // 单行输入（时间组两块）：内容变化即重绘（输出行渲染现算，独立无联动）
        for input in [app.toolbox_ts_input.clone(), app.toolbox_date_input.clone()] {
            app.toolbox_input_subscriptions.push(cx.subscribe(
                &input,
                move |_app, _input, event, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                },
            ));
        }

        // 随机组长度 / 数量变化：清空旧结果，避免复制到过期参数的结果
        for input in [
            app.toolbox_random_length_input.clone(),
            app.toolbox_random_count_input.clone(),
        ] {
            app.toolbox_input_subscriptions.push(cx.subscribe(
                &input,
                move |app, _input, event, cx| {
                    if matches!(event, InputEvent::Change) {
                        app.toolbox_random_result = None;
                        app.toolbox_random_error = None;
                        cx.notify();
                    }
                },
            ));
        }

        // Hash 对比框单独订阅：除重绘外，文件模式下按对比值 digest 长度自动勾选
        // 对应算法并补算（粘贴官网哈希 → 无需手动勾选即可命中）
        app.toolbox_input_subscriptions.push(cx.subscribe(
            &app.toolbox_hash_compare_input,
            move |app, _input, event, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                app.ensure_hash_algo_for_compare(cx);
                cx.notify();
            },
        ));

        // 哈希组输入单独订阅：KDF 三行（随机盐每次生成唯一）防抖 300ms 后丢后台
        // 线程计算并缓存，打字全程不阻塞主线程；渲染层只读缓存，其余重绘不刷新
        app.toolbox_input_subscriptions.push(cx.subscribe(
            &app.toolbox_hash_input,
            move |app, _input, event, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                let password = app.toolbox_hash_input.read(cx).value().to_string();
                if password.trim().is_empty() {
                    // 清空立即生效：KDF 行渲染要求缓存与输入一致，置 None 即隐藏
                    app.toolbox_kdf_cache = None;
                    cx.notify();
                    return;
                }
                // 防抖 300ms + 后台计算：到点后输入已变则本次作废（新按键已排了
                // 自己的任务）；计算完成回写前再次比对，期间输入变化则丢弃结果。
                // 随机盐下同密码重复计算无害，无需严格代数，比对文本即可。
                cx.spawn(
                    async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                        async_cx
                            .background_executor()
                            .timer(Duration::from_millis(300))
                            .await;
                        let unchanged = this
                            .update(async_cx, |app, cx| {
                                let current = app.toolbox_hash_input.read(cx).value().to_string();
                                !current.trim().is_empty() && current == password
                            })
                            .unwrap_or(false);
                        if !unchanged {
                            return;
                        }
                        let pwd = password.clone();
                        let results = async_cx
                            .background_executor()
                            .spawn(async move {
                                vec![
                                    password_bcrypt(&pwd),
                                    password_argon2id(&pwd),
                                    password_pbkdf2_sha256(&pwd),
                                ]
                            })
                            .await;
                        let _ = this.update(async_cx, |app, cx| {
                            let current = app.toolbox_hash_input.read(cx).value().to_string();
                            if current == password {
                                app.toolbox_kdf_cache = Some((password, results));
                                cx.notify();
                            }
                        });
                    },
                )
                .detach();
            },
        ));

        // 创建专门的异步任务来处理连接事件
        // 驱动源: GPUI BackgroundExecutor::timer (Windows ThreadPoolTimer)
        //   - 不依赖 smol::Timer 的全局 reactor (项目未启 smol runtime, 不可靠)
        //   - 不依赖 smol channel recv().await 的 waker (跨 tokio/GPUI runtime 时 wake 路径丢失)
        // timer 到期 → 唤醒 cx.spawn future 的 waker → dispatch_on_main_thread + PostMessageW
        //   → GetMessageW 唤醒主循环 → poll future → try_recv 排空 → app.update 批量处理。
        // 50ms 节拍 (10Hz): 消息显示延迟上限 50ms, 可接受; try_recv 排空为微秒级, 无 CPU 压力。
        let weak_app = cx.entity().clone().downgrade();
        let event_receiver = app.connection_event_receiver.take();

        cx.spawn(async move |_, async_app: &mut gpui_kit::AsyncApp| {
            let receiver = match event_receiver {
                Some(receiver) => receiver,
                None => return,
            };
            let bg_executor_conn = async_app.background_executor().clone();
            // 快节拍 16ms 对齐帧率(约 60fps): 同一帧内到达的网络事件合并成一次渲染。
            // 没有已建立的连接时放慢到 250ms, 避免空闲空转(最迟 250ms 发现新事件)。
            let mut delay = Duration::from_millis(16);
            loop {
                bg_executor_conn.timer(delay).await;
                // 排空优先: 一次 try_recv 循环把可用事件全部取出, 去掉旧的 500 条上限,
                // 通道积压在整批渲染时一次性消化, 不产生"结束后仍在回放积压"的问题
                let mut batch: Vec<ConnectionEvent> = Vec::with_capacity(128);
                while let Ok(event) = receiver.try_recv() {
                    batch.push(event);
                    if batch.len() >= 100_000 {
                        break;
                    }
                }
                let has_events = !batch.is_empty();
                let Some(app) = weak_app.upgrade() else {
                    return;
                };
                let fast = app.update(async_app, |app, cx| {
                    // 每拍同步网络层精确计数到显示(洪泛下 UI 侧批次累加可能漏计,且手动发送不产生连接事件,
                    // 故必须周期同步才能反映真实的发送/接收总数)。仅计数变化时才触发重绘。
                    let counters_changed = app.sync_net_counters_to_ui();
                    if has_events {
                        app.handle_connection_events_batch(batch, cx);
                    }
                    // 跟随态派生同步：勾选框显示值取引擎 is_following_tail() 的反相，
                    // 覆盖滚轮/拖拽滚动条/layout 自动重新吸附等全部路径（内部按需 notify）。
                    app.sync_tab_follow_states(cx);
                    // 入场动画「新到达」记录的过期清理（不触发重绘）
                    app.sweep_recent_message_ids();
                    // 非错误提示到期清理：需重绘才能撤掉已经显示的文案
                    let hints_expired = app.sweep_status_hints();
                    // 搜索匹配重算挂在同一节拍上并做下限流：消息洪泛时只置 search_dirty，
                    // 由这里最多 4 次/秒地重算，避免每拍做一次 O(N) 全量扫描。
                    let searches_changed = app.throttled_recalc_searches();
                    // 主题统计同拍限流重算（仅 MQTT 客户端；内部按 250ms 节流）
                    let topics_changed = app.throttled_recalc_topic_stats();
                    if !has_events
                        && (counters_changed || searches_changed || topics_changed || hints_expired)
                    {
                        cx.notify();
                    }
                    // 有连接时保持 16ms 快节拍；否则放慢，减少空闲唤醒
                    app.has_live_connection()
                });
                delay = if fast {
                    Duration::from_millis(16)
                } else {
                    Duration::from_millis(250)
                };
            }
        })
        .detach();

        // 创建压测事件泵任务（引擎→UI）
        // 驱动源: GPUI BackgroundExecutor::timer, 走 Windows ThreadPoolTimer, 可靠。
        // 250ms 节拍对齐 aggregator 的 SNAPSHOT_INTERVAL, 每快照刷一次 (4Hz)。
        // 关键: timer 不依赖 vsync/窗口可见, 最小化/遮挡时仍能唤醒主循环 poll future。
        let weak_app_stress = cx.entity().clone().downgrade();
        let stress_receiver = app.stress_event_receiver.take();
        cx.spawn(async move |_, async_app: &mut gpui_kit::AsyncApp| {
            let receiver = match stress_receiver {
                Some(receiver) => receiver,
                None => return,
            };
            let bg_executor_stress = async_app.background_executor().clone();
            // 压测运行中 250ms（对齐统计快照 4Hz）；未运行时放慢到 1s
            let mut delay = Duration::from_millis(250);
            loop {
                bg_executor_stress.timer(delay).await;
                let mut batch: Vec<StressEvent> = Vec::with_capacity(8);
                while let Ok(event) = receiver.try_recv() {
                    batch.push(event);
                    if batch.len() >= 64 {
                        break;
                    }
                }
                if batch.is_empty() {
                    let Some(app) = weak_app_stress.upgrade() else {
                        return;
                    };
                    let running = app.update(async_app, |app, _| app.has_running_stress());
                    delay = if running {
                        Duration::from_millis(250)
                    } else {
                        Duration::from_millis(1000)
                    };
                    continue;
                }
                delay = Duration::from_millis(250);
                if let Some(app) = weak_app_stress.upgrade() {
                    let _ = app.update(async_app, |app, cx| {
                        for event in batch {
                            app.handle_stress_event(event, cx);
                        }
                    });
                } else {
                    return;
                }
            }
        })
        .detach();

        // 主题事件处理已由GPUI窗口的observe_window_appearance处理，不再需要定期检查

        // 加载统计信息，记录打开天数，判断是否显示 Star 提示
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        app.stats = AppStats::load();
        app.stats.record_open_day(&today);
        app.show_star_prompt = app.stats.should_show_star_prompt(&today);
        app.star_count = app.stats.cached_star_count;

        // 上次更新回执：安装前写入，新版本启动后在这里确认结果。
        // 通知延迟到首帧渲染时弹出（此时 gpui-component 的 Root 已就绪）。
        if let Some(applied) = crate::update::take_applied() {
            let current = crate::update::verify::normalize_version(env!("APP_VERSION")).to_string();
            let to = crate::update::verify::normalize_version(&applied.to).to_string();
            if current == to {
                app.update.applied_notice = Some((true, to));
            } else if current == crate::update::verify::normalize_version(&applied.from) {
                app.update.applied_notice = Some((false, current));
            }
        }

        // 后台检查更新 + 获取 star 数（在 tokio 运行时上发起 HTTP 请求）
        let weak_app_update = cx.entity().clone().downgrade();
        let current_version = env!("APP_VERSION").to_string();
        let tokio_handle = tokio::runtime::Handle::current();

        cx.spawn(async move |_, async_app: &mut gpui_kit::AsyncApp| {
            // 清理旧版本下载缓存与上次安装残留（阻塞 IO 交给线程池）
            let cleanup_version = current_version.clone();
            let _ = tokio::task::spawn_blocking(move || {
                crate::update::downloader::clean_old_versions(&cleanup_version);
                crate::update::installer::clean_up(&cleanup_version);
            })
            .await;

            let star_handle =
                tokio_handle.spawn(async { crate::update_checker::fetch_star_count().await });

            // 开发版（8 位日期号）没有发布清单，跳过更新检查。
            let update_enabled = !crate::update::verify::is_dev_version(&current_version);
            let manifest_handle = if update_enabled {
                Some(tokio_handle.spawn(async { crate::update::fetch_manifest().await }))
            } else {
                None
            };

            let star_count = star_handle.await.ok().flatten();
            let manifest = match manifest_handle {
                Some(handle) => match handle.await {
                    Ok(Ok(manifest)) => Some(manifest),
                    Ok(Err(e)) => {
                        log::debug!("[update] 检查更新失败: {e}");
                        None
                    }
                    Err(e) => {
                        log::debug!("[update] 更新检查任务异常: {e}");
                        None
                    }
                },
                None => None,
            };

            if let Some(app) = weak_app_update.upgrade() {
                let _ = app.update(async_app, |app, cx| {
                    // 更新 star 数并写入缓存
                    if let Some(stars) = star_count {
                        app.star_count = Some(stars);
                        app.stats.cached_star_count = Some(stars);
                        // 读-改-写磁盘，避免陈旧内存快照覆盖其他实例刚写入的关闭记录
                        AppStats::update_cached_star_count(stars);
                    }
                    cx.notify();
                });
            }

            let Some(manifest) = manifest else {
                return;
            };
            if !crate::update::verify::is_newer(&current_version, &manifest.version) {
                return;
            }

            let version = manifest.version.clone();
            let asset = manifest.asset_for_current_platform().cloned();

            // 先展示"发现新版本"，再进入后台下载
            if let Some(app) = weak_app_update.upgrade() {
                let version_for_ui = version.clone();
                let size = asset.as_ref().map(|a| a.size).unwrap_or(0);
                let manual_only = asset.is_none();
                let asset_for_state = asset.clone();
                let _ = app.update(async_app, |app, cx| {
                    app.update.phase = crate::update::state::UpdatePhase::Available {
                        version: version_for_ui,
                        size,
                    };
                    app.update.asset = asset_for_state;
                    app.update.show_tooltip = true;
                    app.update.manual_only = manual_only;
                    cx.notify();
                });
            }

            let Some(asset) = asset else {
                // 当前平台没有自动更新产物：收起提示，用户可从对话框跳转下载页。
                smol::Timer::after(std::time::Duration::from_secs(5)).await;
                if let Some(app) = weak_app_update.upgrade() {
                    let _ = app.update(async_app, |app, cx| {
                        app.update.show_tooltip = false;
                        cx.notify();
                    });
                }
                return;
            };

            // 安装形态前置检查：便携版 / dmg 等无法自动更新时不下载，
            // 直接把对话框切到「手动下载」，避免白白拉几十 MB。
            if let Err(e) = crate::update::installer::auto_update_supported() {
                log::info!("[update] 不支持自动更新，改为手动下载: {e}");
                // 按安装形态挑更合适的包：便携版给 zip、非 AppImage 的 Linux 给 tar.gz；
                // 清单里没有对应资产时退回标准资产。
                let manual_key = crate::update::installer::manual_asset_key();
                let manual_asset = match manual_key.and_then(|key| manifest.assets.get(key)) {
                    Some(found) => found.clone(),
                    None => {
                        if manual_key.is_some() {
                            log::info!("[update] 清单缺少该形态的资产，回退到标准资产");
                        }
                        asset.clone()
                    }
                };
                log::info!(
                    "[update] 手动下载包: {}",
                    manual_asset
                        .urls
                        .first()
                        .map(String::as_str)
                        .unwrap_or("<无地址>")
                );
                if let Some(app) = weak_app_update.upgrade() {
                    let version_for_ui = version.clone();
                    let size = manual_asset.size;
                    let asset_for_state = manual_asset.clone();
                    let _ = app.update(async_app, |app, cx| {
                        app.update.phase = crate::update::state::UpdatePhase::Available {
                            version: version_for_ui,
                            size,
                        };
                        app.update.asset = Some(asset_for_state);
                        app.update.manual_only = true;
                        app.update.show_tooltip = true;
                        cx.notify();
                    });
                }
                smol::Timer::after(std::time::Duration::from_secs(5)).await;
                if let Some(app) = weak_app_update.upgrade() {
                    let _ = app.update(async_app, |app, cx| {
                        app.update.show_tooltip = false;
                        cx.notify();
                    });
                }
                return;
            }

            // 后台下载（流式写盘 + SHA-256 校验）
            let progress = Arc::new(crate::update::downloader::DownloadProgress::default());
            let progress_for_task = progress.clone();
            let asset_for_task = asset.clone();
            let version_for_task = version.clone();
            let download_handle = tokio_handle.spawn(async move {
                crate::update::downloader::download_asset(
                    &asset_for_task,
                    &version_for_task,
                    progress_for_task,
                )
                .await
            });

            let tip_until = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while !download_handle.is_finished() {
                smol::Timer::after(std::time::Duration::from_millis(200)).await;
                let (received, total) = progress.snapshot();
                if let Some(app) = weak_app_update.upgrade() {
                    let version_for_ui = version.clone();
                    let hide_tip = std::time::Instant::now() >= tip_until;
                    let _ = app.update(async_app, |app, cx| {
                        app.update.phase = crate::update::state::UpdatePhase::Downloading {
                            version: version_for_ui,
                            received,
                            total,
                        };
                        if hide_tip {
                            app.update.show_tooltip = false;
                        }
                        cx.notify();
                    });
                }
            }

            let result = match download_handle.await {
                Ok(result) => result,
                Err(e) => Err(tr(
                    "app_error.update_download_crashed",
                    &[("error", e.to_string())],
                )),
            };

            match result {
                Ok(package) => {
                    // 下载完成后立即预置：mac/Linux 解压或复制到安装目录旁，
                    // 退出时只做 rename；Windows 这一步直接复用安装包。
                    let stage_plan = crate::update::installer::InstallPlan {
                        version: version.clone(),
                        package,
                    };
                    let staged = match tokio_handle
                        .spawn_blocking(move || crate::update::installer::stage(&stage_plan))
                        .await
                    {
                        Ok(result) => result,
                        Err(e) => Err(crate::update::installer::InstallError::Failed(tr(
                            "app_error.update_stage_crashed",
                            &[("error", e.to_string())],
                        ))),
                    };

                    match staged {
                        Ok(staged) => {
                            let package = staged.path.clone();
                            crate::update::installer::set_pending(staged);
                            if let Some(app) = weak_app_update.upgrade() {
                                let version_for_ui = version.clone();
                                let _ = app.update(async_app, |app, cx| {
                                    app.update.phase = crate::update::state::UpdatePhase::Ready {
                                        version: version_for_ui,
                                        package,
                                    };
                                    app.update.show_tooltip = true;
                                    cx.notify();
                                });
                            }
                            smol::Timer::after(std::time::Duration::from_secs(5)).await;
                            if let Some(app) = weak_app_update.upgrade() {
                                let _ = app.update(async_app, |app, cx| {
                                    app.update.show_tooltip = false;
                                    cx.notify();
                                });
                            }
                        }
                        Err(crate::update::installer::InstallError::Unsupported(message)) => {
                            log::warn!("[update] 当前安装形态不支持自动更新: {message}");
                            if let Some(app) = weak_app_update.upgrade() {
                                let _ = app.update(async_app, |app, cx| {
                                    app.update.phase =
                                        crate::update::state::UpdatePhase::Failed { message };
                                    app.update.manual_only = true;
                                    app.update.show_tooltip = false;
                                    cx.notify();
                                });
                            }
                        }
                        Err(e) => {
                            let message = e.to_string();
                            log::warn!("[update] 预置更新失败: {message}");
                            if let Some(app) = weak_app_update.upgrade() {
                                let _ = app.update(async_app, |app, cx| {
                                    app.update.phase =
                                        crate::update::state::UpdatePhase::Failed { message };
                                    app.update.show_tooltip = false;
                                    cx.notify();
                                });
                            }
                        }
                    }
                }
                Err(message) => {
                    log::warn!("[update] 下载更新失败: {message}");
                    if let Some(app) = weak_app_update.upgrade() {
                        let _ = app.update(async_app, |app, cx| {
                            app.update.phase =
                                crate::update::state::UpdatePhase::Failed { message };
                            app.update.show_tooltip = false;
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();

        app
    }

    /// 立即退出并安装已下载的更新（由 `on_app_quit` 执行安装）。
    pub fn install_update_now(&mut self, cx: &mut Context<Self>) {
        if self.update.ready_package().is_none() {
            return;
        }
        self.update.dialog_open = false;
        // 标记为显式安装：开发构建下只有这条路径会真正执行安装
        crate::update::installer::request_install_now();
        cx.quit();
    }

    /// 关闭更新对话框。
    pub fn close_update_dialog(&mut self, cx: &mut Context<Self>) {
        self.update.dialog_open = false;
        cx.notify();
    }

    /// 手动下载更新包到「下载」目录（保留原始文件名）。
    ///
    /// 用于便携版 / dmg / deb 等不支持自动更新的安装形态，
    /// 用户不必再去 GitHub Release 里翻找对应文件。
    pub fn download_update_manually(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.update.phase,
            crate::update::state::UpdatePhase::Downloading { .. }
        ) {
            return;
        }
        let Some(asset) = self.update.asset.clone() else {
            return;
        };
        let crate::update::state::UpdatePhase::Available { version, .. } = &self.update.phase
        else {
            return;
        };
        let version = version.clone();
        let size = asset.size;
        let dir = crate::update::downloader::download_target_dir();

        self.update.phase = crate::update::state::UpdatePhase::Downloading {
            version: version.clone(),
            received: 0,
            total: size,
        };
        self.update.downloaded_package = None;
        cx.notify();

        let progress = Arc::new(crate::update::downloader::DownloadProgress::default());
        let progress_for_task = progress.clone();
        let tokio_handle = tokio::runtime::Handle::current();
        let handle = tokio_handle.spawn(async move {
            crate::update::downloader::download_to(&asset, &dir, progress_for_task).await
        });

        let weak = cx.entity().downgrade();
        let progress_for_ui = progress;
        cx.spawn(async move |_, async_app: &mut gpui_kit::AsyncApp| {
            while !handle.is_finished() {
                smol::Timer::after(Duration::from_millis(200)).await;
                let (received, total) = progress_for_ui.snapshot();
                let version = version.clone();
                if let Some(app) = weak.upgrade() {
                    let _ = app.update(async_app, |app, cx| {
                        app.update.phase = crate::update::state::UpdatePhase::Downloading {
                            version,
                            received,
                            total: if total > 0 { total } else { size },
                        };
                        cx.notify();
                    });
                }
            }

            let result = handle
                .await
                .map_err(|e| {
                    tr(
                        "app_error.update_download_failed",
                        &[("error", e.to_string())],
                    )
                })
                .and_then(|r| r);
            let Some(app) = weak.upgrade() else {
                return;
            };
            let _ = app.update(async_app, |app, cx| match result {
                Ok(path) => {
                    app.update.downloaded_package = Some(path);
                    app.update.phase =
                        crate::update::state::UpdatePhase::Available { version, size };
                    cx.notify();
                }
                Err(message) => {
                    app.update.phase = crate::update::state::UpdatePhase::Failed { message };
                    app.update.show_tooltip = false;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// 在文件管理器中定位手动下载的安装包。
    pub fn open_downloaded_package_dir(&self) {
        let Some(path) = &self.update.downloaded_package else {
            return;
        };
        let dir = path.parent().unwrap_or(path);
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("explorer").arg(dir).spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open").arg(dir).spawn();
        }
        #[cfg(target_os = "linux")]
        {
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }

    pub fn toggle_connection(&mut self, tab_id: String, cx: &mut Context<Self>) {
        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            if tab_state.is_connected {
                // 断开连接
                if tab_state.connection_config.is_client() {
                    self.disconnect_client(tab_id, cx);
                } else {
                    self.disconnect_server(tab_id, cx);
                }
            } else {
                // 建立连接
                if tab_state.connection_config.is_client() {
                    // MQTT: TCP 握手与 CONNACK 由网络层异步完成, UI 若无中间态会显得
                    // "点击无反应"。发起连接即置「连接中」(纯展示; 发送准入仍由
                    // is_connected 控制, 后者要等 CONNACK 到达的 Connected 事件才置位)。
                    if tab_state.connection_config.protocol() == ConnectionType::Mqtt {
                        tab_state.connection_status = ConnectionStatus::Connecting;
                    }
                    self.connect_to_server(tab_id);
                } else {
                    self.start_server(tab_id, cx);
                }
            }
        }
        cx.notify();
    }

    /// 启动周期发送(hidden)任务: 复用 send_task 引擎, 每轮实时读取发送框内容与间隔。
    ///
    /// 与现状一致的启动时机: 勾选周期发送 + 按发送 → 本次按发送即首次发送, 之后每轮 sleep-first。
    /// 已在跑时先停止并移除旧任务(替换), 避免重复。
    pub fn start_periodic_task(
        &mut self,
        tab_id: String,
        interval: IntervalHandle,
        source: Arc<PeriodicSource>,
        cx: &mut Context<Self>,
    ) {
        self.stop_periodic_task(&tab_id, cx);
        let name = t!("send_task.periodic_name").to_string();
        let config = build_periodic_config(source, interval, name);
        self.create_send_task(tab_id, config, cx);
    }

    /// 停止并移除该 tab 的周期发送(hidden)任务(取消勾选时调用)。
    pub fn stop_periodic_task(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let Some(tab_state) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        let ids: Vec<String> = tab_state
            .send_tasks
            .iter()
            .filter(|(_, e)| e.state.config.is_periodic())
            .map(|(id, _)| id.clone())
            .collect();
        for id in ids {
            if let Some(entry) = tab_state.send_tasks.shift_remove(&id) {
                if let Ok(mut guard) = entry.engine.lock() {
                    if let Some(engine) = guard.as_mut() {
                        engine.stop();
                    }
                }
            }
        }
        cx.notify();
    }

    // ===== MQTT 订阅/取消(乐观维护 + 失败回滚; 规划 D-10/§8.3) =====

    /// 订阅指定 topic（乐观入列 + 下发 `MqttCommand::Subscribe`）。
    ///
    /// 弹窗「新增订阅」入口调用本方法；错误写入订阅块局部 `mqtt_sub_error`。
    /// 乐观模型：SUBACK 报文按协议仅含 pkid+返回码、不含 topic，topic↔确认无法关联，
    /// 故点击即入列；本地投递失败（未连接/通道满）→ 提示且不入列（规划 D-10）。
    ///
    /// 返回值：`true` = 订阅已生效（含"已订阅则更新 QoS"的幂等情形）。
    pub fn mqtt_subscribe_topic(
        &mut self,
        tab_id: &str,
        topic: &str,
        qos: Qos,
        cx: &mut Context<Self>,
    ) -> bool {
        let topic = topic.trim().to_string();
        if topic.is_empty() {
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.mqtt_sub_error = Some(t!("connection_tab.mqtt_topic_empty").to_string());
            }
            cx.notify();
            return false;
        }

        let is_connected = self
            .connection_tabs
            .get(tab_id)
            .is_some_and(|tab| tab.is_connected);
        let delivered = match self.mqtt_control_senders.get(tab_id) {
            Some(sender) => sender
                .try_send(MqttCommand::Subscribe {
                    topic: topic.clone(),
                    qos,
                })
                .is_ok(),
            None => false,
        };

        if !delivered {
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.mqtt_sub_error = Some(t!("connection_tab.mqtt_subscribe_failed").to_string());
            }
            cx.notify();
            return false;
        }
        // 持久化订阅（按连接隔离）：重开标签页/重启后自动恢复，与收藏同款心智。
        // 先写 storage 再改 tab 状态，避免同时可变借用 self.storage 与 self.connection_tabs。
        self.storage
            .add_mqtt_subscription(tab_id, &topic, qos as u8, true);
        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
            // 已订阅则更新 QoS 并重新进入 pending；新条目默认开启
            if let Some(entry) = tab.mqtt_subscriptions.iter_mut().find(|s| s.topic == topic) {
                entry.qos = qos;
                entry.enabled = true;
                entry.pending = is_connected;
                entry.error = None;
            } else {
                let mut state = MqttSubscriptionState::new(topic, qos, true);
                state.pending = is_connected;
                tab.mqtt_subscriptions.push(state);
            }
            tab.mqtt_sub_error = None;
        }
        cx.notify();
        true
    }

    /// 编辑一条已订阅项：`old_topic` → `new_topic` 并更新 QoS。
    ///
    /// - 新 topic 命中**其它**行 ⇒ 拒绝 + `mqtt_subscriptions.exists`（不静默合并）；
    /// - 与**自身**相同 ⇒ 仅改 QoS（重发 `Subscribe` 幂等）；
    /// - 已连接 ⇒ **先 Subscribe(新) 成功后**再 `Unsubscribe(旧)`（订新失败即中止、旧订阅保持）；
    /// - 未连接 ⇒ 仅更新列表与持久化。
    ///
    /// 返回值：`true` = 编辑已生效（列表与持久化均已更新；"退旧失败"仍算已生效，仅额外提示）。
    pub fn mqtt_edit_subscription(
        &mut self,
        tab_id: &str,
        old_topic: &str,
        new_topic: &str,
        qos: Qos,
        cx: &mut Context<Self>,
    ) -> bool {
        let new_topic = new_topic.trim().to_string();
        if new_topic.is_empty() {
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.mqtt_sub_error = Some(t!("connection_tab.mqtt_topic_empty").to_string());
            }
            cx.notify();
            return false;
        }
        // 判重：新 topic 命中其它行 ⇒ 拒绝（避免"两行合并"这类静默歧义）
        if new_topic != old_topic
            && self
                .connection_tabs
                .get(tab_id)
                .is_some_and(|tab| tab.mqtt_subscriptions.iter().any(|s| s.topic == new_topic))
        {
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.mqtt_sub_error = Some(t!("mqtt_subscriptions.exists").to_string());
            }
            cx.notify();
            return false;
        }

        // 已连接且该条处于启用态才下发；停用态编辑只改列表与持久化
        let is_connected = self
            .connection_tabs
            .get(tab_id)
            .is_some_and(|tab| tab.is_connected);
        let enabled = self
            .connection_tabs
            .get(tab_id)
            .and_then(|tab| {
                tab.mqtt_subscriptions
                    .iter()
                    .find(|s| s.topic == old_topic)
                    .map(|s| s.enabled)
            })
            .unwrap_or(true);

        let mut unsub_failed = false;
        if is_connected && enabled {
            // 先订新：失败即中止，旧订阅与列表保持不变（无状态漂移）
            let sub_ok = self
                .mqtt_control_senders
                .get(tab_id)
                .map(|sender| {
                    sender
                        .try_send(MqttCommand::Subscribe {
                            topic: new_topic.clone(),
                            qos,
                        })
                        .is_ok()
                })
                .unwrap_or(false);
            if !sub_ok {
                if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                    tab.mqtt_sub_error =
                        Some(t!("connection_tab.mqtt_subscribe_failed").to_string());
                }
                cx.notify();
                return false;
            }
            // 后退旧（old == new 时跳过，避免自我退订）
            if new_topic != old_topic {
                unsub_failed = !self
                    .mqtt_control_senders
                    .get(tab_id)
                    .map(|sender| {
                        sender
                            .try_send(MqttCommand::Unsubscribe {
                                topic: old_topic.to_string(),
                            })
                            .is_ok()
                    })
                    .unwrap_or(false);
            }
        }

        // 就地更新持久化 + 列表（保持原位置）；退旧失败仅提示，不静默也不回滚新订阅
        self.storage
            .update_mqtt_subscription(tab_id, old_topic, &new_topic, qos as u8);
        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
            if let Some(entry) = tab
                .mqtt_subscriptions
                .iter_mut()
                .find(|s| s.topic == old_topic)
            {
                entry.topic = new_topic;
                entry.qos = qos;
                if enabled {
                    entry.pending = is_connected;
                    entry.error = None;
                }
            }
            tab.mqtt_sub_error = if unsub_failed {
                Some(t!("connection_tab.mqtt_unsubscribe_failed").to_string())
            } else {
                None
            };
        }
        cx.notify();
        true
    }

    /// 取消订阅：乐观移除 + 下发 `MqttCommand::Unsubscribe`；投递失败回滚提示。
    pub fn mqtt_unsubscribe(&mut self, tab_id: &str, topic: String, cx: &mut Context<Self>) {
        let delivered = match self.mqtt_control_senders.get(tab_id) {
            Some(sender) => sender
                .try_send(MqttCommand::Unsubscribe {
                    topic: topic.clone(),
                })
                .is_ok(),
            None => false,
        };

        if !delivered {
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.mqtt_sub_error = Some(t!("connection_tab.mqtt_unsubscribe_failed").to_string());
            }
            cx.notify();
            return;
        }
        // 同步删除持久化订阅（投递失败时上面已提前返回，保持乐观语义不误删）
        self.storage.remove_mqtt_subscription(tab_id, &topic);
        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
            tab.mqtt_subscriptions.retain(|s| s.topic != topic);
            tab.mqtt_sub_error = None;
        }
        cx.notify();
    }

    /// 切换一条订阅的启用状态（侧栏行内开关入口）。
    ///
    /// - 开启：已连接则下发 `Subscribe` 并进入 pending（等 SUBACK 成功才点亮）；未连接仅记录期望态；
    /// - 关闭：已连接则下发 `Unsubscribe` 并立即关闭；未连接时，持久会话（broker 仍保留订阅）
    ///   拒绝本地关闭并提示，clean session 下允许纯本地关闭（对齐 MQTTX）。
    pub fn mqtt_set_subscription_enabled(
        &mut self,
        tab_id: &str,
        topic: &str,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (current_enabled, current_qos, is_connected) = {
            let Some(tab) = self.connection_tabs.get(tab_id) else {
                return;
            };
            let Some(current) = tab.mqtt_subscriptions.iter().find(|s| s.topic == topic) else {
                return;
            };
            (current.enabled, current.qos, tab.is_connected)
        };
        if current_enabled == enabled {
            return;
        }
        let has_control = self.mqtt_control_senders.contains_key(tab_id);

        if enabled {
            if has_control {
                let delivered = self
                    .mqtt_control_senders
                    .get(tab_id)
                    .map(|sender| {
                        sender
                            .try_send(MqttCommand::Subscribe {
                                topic: topic.to_string(),
                                qos: current_qos,
                            })
                            .is_ok()
                    })
                    .unwrap_or(false);
                if !delivered {
                    if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                        tab.mqtt_sub_error =
                            Some(t!("connection_tab.mqtt_subscribe_failed").to_string());
                    }
                    cx.notify();
                    return;
                }
            }
            self.storage
                .set_mqtt_subscription_enabled(tab_id, topic, true);
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                if let Some(sub) = tab.mqtt_subscriptions.iter_mut().find(|s| s.topic == topic) {
                    sub.enabled = true;
                    sub.pending = is_connected && has_control;
                    sub.error = None;
                }
                tab.mqtt_sub_error = None;
            }
            cx.notify();
            return;
        }

        // 关闭：离线且持久会话时 broker 仍保留订阅，拒绝本地关闭（对齐 MQTTX）
        if !is_connected && self.mqtt_persistent_session(tab_id) {
            let message = t!(
                "connection_tab.mqtt_unsubscribe_persistent_offline",
                topic => topic
            )
            .to_string();
            window.push_notification(Notification::warning(message.clone()), cx);
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.mqtt_sub_error = Some(message);
            }
            cx.notify();
            return;
        }

        if is_connected {
            let delivered = self
                .mqtt_control_senders
                .get(tab_id)
                .map(|sender| {
                    sender
                        .try_send(MqttCommand::Unsubscribe {
                            topic: topic.to_string(),
                        })
                        .is_ok()
                })
                .unwrap_or(false);
            if !delivered {
                if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                    tab.mqtt_sub_error =
                        Some(t!("connection_tab.mqtt_unsubscribe_failed").to_string());
                }
                cx.notify();
                return;
            }
        }
        self.storage
            .set_mqtt_subscription_enabled(tab_id, topic, false);
        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
            if let Some(sub) = tab.mqtt_subscriptions.iter_mut().find(|s| s.topic == topic) {
                sub.enabled = false;
                sub.pending = false;
                sub.error = None;
            }
            tab.mqtt_sub_error = None;
        }
        cx.notify();
    }

    /// 该 tab 的连接是否使用持久会话（broker 会在离线期间保留订阅）。
    ///
    /// - MQTT 3.1.1：`clean_session == false` 即持久会话；
    /// - MQTT 5：还要求 `session_expiry_secs > 0`（否则会话在断开时即过期）。
    fn mqtt_persistent_session(&self, tab_id: &str) -> bool {
        let Some(tab) = self.connection_tabs.get(tab_id) else {
            return false;
        };
        let ConnectionConfig::Client(config) = &tab.connection_config else {
            return false;
        };
        let Some(settings) = config.mqtt.as_ref() else {
            return false;
        };
        if settings.clean_session {
            return false;
        }
        match settings.protocol_version {
            MqttVersion::V311 => true,
            MqttVersion::V5 => settings.session_expiry_secs.unwrap_or(0) > 0,
        }
    }

    /// 把该 tab 当前 `enabled == true` 的订阅合并成一条 `SubscribeBatch` 下发。
    ///
    /// 首次连接（控制通道就绪）与自动重连共用；返回实际下发的 topic 数。
    fn resend_mqtt_subscriptions(&self, tab_id: &str) -> usize {
        let Some(tab) = self.connection_tabs.get(tab_id) else {
            return 0;
        };
        let batch: Vec<(String, Qos)> = tab
            .mqtt_subscriptions
            .iter()
            .filter(|s| s.enabled)
            .map(|s| (s.topic.clone(), s.qos))
            .collect();
        if batch.is_empty() {
            return 0;
        }
        let count = batch.len();
        match self.mqtt_control_senders.get(tab_id) {
            Some(sender) if sender.try_send(MqttCommand::SubscribeBatch(batch)).is_ok() => count,
            _ => 0,
        }
    }

    // ===== 定时任务(心跳) =====

    /// 该 tab 是否已有定时任务(心跳)运行期条目。
    fn has_timed_task(&self, tab_id: &str) -> bool {
        self.connection_tabs
            .get(tab_id)
            .map(|t| t.send_tasks.values().any(|e| e.state.config.is_timed()))
            .unwrap_or(false)
    }

    /// 该 tab 的定时任务 id(每连接仅 1 个)。
    fn timed_task_id(&self, tab_id: &str) -> Option<String> {
        self.connection_tabs
            .get(tab_id)?
            .send_tasks
            .iter()
            .find(|(_, e)| e.state.config.is_timed())
            .map(|(id, _)| id.clone())
    }

    /// 打开「定时任务」对话框(新建; 已存在则为编辑)。
    pub fn open_timed_task_dialog_for_tab(
        &mut self,
        tab_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.connection_tabs.get(&tab_id) else {
            return;
        };
        let existing = self.storage.get_timed_profile(&tab_id).cloned();
        // 模式以持久化 profile 为准(编辑时恢复上次保存的模式); 仅新建时沿用连接当前输入模式。
        // 若编辑时改用连接模式, 已是 hex 的存量内容会以文本形态呈现, 再切 hex 会被二次编码。
        let (editing, enabled, hex_mode, message, interval_ms) = match existing {
            Some(p) => (true, p.enabled, p.hex_mode, p.message, p.interval_ms),
            None => (
                false,
                true,
                tab.message_input_mode == "hex",
                String::new(),
                30_000,
            ),
        };
        self.timed_task_dialog = Some(TimedTaskDialogState::new(
            tab_id,
            editing,
            enabled,
            hex_mode,
            message,
            interval_ms,
            window,
            cx,
        ));
        open_timed_task_dialog(cx.entity().downgrade(), window, cx);
    }

    /// 保存对话框内容: 持久化 profile + 重建运行期任务。返回 true 表示已保存。
    pub fn save_timed_task(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(dialog) = self.timed_task_dialog.as_ref() else {
            return false;
        };
        if !dialog.can_confirm(cx) {
            return false;
        }
        let tab_id = dialog.tab_id.clone();
        let profile = dialog.to_profile(cx);
        self.timed_task_dialog = None;
        self.storage.save_timed_profile(&tab_id, profile.clone());
        // 消息/间隔变化需重建(间隔虽可热更新, 消息不可); enabled 保留
        self.rebuild_timed_task(&tab_id, &profile, cx);
        cx.notify();
        true
    }

    /// 删除该 tab 的定时任务(profile + 运行期条目一起移除)。
    pub fn delete_timed_task(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        self.storage.remove_timed_profile(tab_id);
        if let Some(id) = self.timed_task_id(tab_id) {
            self.delete_send_task(tab_id, &id, cx);
        }
        cx.notify();
    }

    /// 暂停定时任务: `enabled = false` 持久化 + 暂停引擎(卡片保留)。
    pub fn pause_timed_task(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        self.set_timed_enabled(tab_id, false, cx);
    }

    /// 继续定时任务: `enabled = true` 持久化 + 恢复引擎。
    pub fn resume_timed_task(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        self.set_timed_enabled(tab_id, true, cx);
    }

    /// 连接挂点: 有 profile 且无运行期条目 → 创建(启用态立即开始, 停用态先暂停)。
    pub fn ensure_timed_task(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let Some(profile) = self.storage.get_timed_profile(tab_id).cloned() else {
            return;
        };
        if self.has_timed_task(tab_id) {
            return;
        }
        let name = t!("send_task.timed_name").to_string();
        let config = build_timed_config(&profile, profile.enabled, name);
        self.create_send_task(tab_id.to_string(), config, cx);
    }

    /// 重连挂点: 恢复周期发送(hidden)与「已启用」的定时任务(逐行任务仍需手动继续)。
    pub fn resume_auto_send_tasks(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let timed_enabled = self
            .storage
            .get_timed_profile(tab_id)
            .map(|p| p.enabled)
            .unwrap_or(false);
        let Some(tab_state) = self.connection_tabs.get(tab_id) else {
            return;
        };
        let ids: Vec<String> = tab_state
            .send_tasks
            .iter()
            .filter(|(_, e)| {
                let c = &e.state.config;
                (c.is_periodic() || (c.is_timed() && timed_enabled))
                    && e.state.status == TaskStatus::Paused
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in ids {
            self.resume_send_task(tab_id, &id, cx);
        }
    }

    /// 切换定时任务的持久化启用态并同步引擎暂停/恢复。
    fn set_timed_enabled(&mut self, tab_id: &str, enabled: bool, cx: &mut Context<Self>) {
        let Some(mut profile) = self.storage.get_timed_profile(tab_id).cloned() else {
            return;
        };
        profile.enabled = enabled;
        self.storage.save_timed_profile(tab_id, profile);
        match self.timed_task_id(tab_id) {
            Some(task_id) => {
                if enabled {
                    self.resume_send_task(tab_id, &task_id, cx);
                } else {
                    self.pause_send_task(tab_id, &task_id, None, cx);
                }
            }
            // 尚无运行期条目(理论上连接后 ensure 已创建): 启用时补建
            None => {
                if enabled {
                    self.ensure_timed_task(tab_id, cx);
                }
                cx.notify();
            }
        }
    }

    /// 依 profile 重建定时任务: 先停旧, 再按 `enabled` 创建(停用态创建即暂停)。
    fn rebuild_timed_task(
        &mut self,
        tab_id: &str,
        profile: &TimedTaskProfile,
        cx: &mut Context<Self>,
    ) {
        if let Some(id) = self.timed_task_id(tab_id) {
            self.delete_send_task(tab_id, &id, cx);
        }
        let name = t!("send_task.timed_name").to_string();
        let config = build_timed_config(profile, profile.enabled, name);
        self.create_send_task(tab_id.to_string(), config, cx);
    }

    /// 模式切换时转换输入框内容（转换型语义：文本 ↔ Hex 双向互转）。
    ///
    /// - `text → hex`：内容按 UTF-8 逐字节编码为 hex（`${...}` 变量原样保留），
    ///   再按既有规范格式化为「两位一组、空格分隔」
    /// - `hex → text`：内容为合法 hex 时解码回字符（不可打印字节用 `\xNN` 转义）；
    ///   内容非法时不动内容（与既有「不擅自改动用户内容」一致）
    ///
    /// 覆盖消息输入框；`from_mode == to_mode` 时不做任何事。
    pub fn convert_input_on_mode_switch(
        &mut self,
        tab_id: &str,
        from_mode: &str,
        to_mode: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if from_mode == to_mode {
            return;
        }
        let inputs: Vec<Entity<EditorState>> = self
            .connection_tabs
            .get(tab_id)
            .and_then(|tab| tab.message_input.clone())
            .into_iter()
            .collect();
        for input in inputs {
            let value = input.read(cx).value().to_string();
            let Some(converted) = convert_value(&value, from_mode, to_mode) else {
                continue;
            };
            let next = if to_mode == "hex" {
                crate::ui::components::hex_editor::adapter::normalize_hex_value(&converted)
                    .unwrap_or(converted)
            } else {
                converted
            };
            if next != value {
                input.update(cx, |input, cx| input.replace_all(next, window, cx));
            }
        }
        // 同步周期发送的实时模式: 正在跑的 hidden 任务下一轮即按新模式渲染
        if let Some(tab) = self.connection_tabs.get(tab_id) {
            tab.periodic_source.set_hex_mode(to_mode == "hex");
        }
    }

    pub fn ensure_tab_exists(
        &mut self,
        tab_id: String,
        connection_config: config::connection::ConnectionConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.connection_tabs.contains_key(&tab_id) {
            let mut tab_state = ConnectionTabState::new(connection_config, window, cx);
            // 回填该连接已有收藏的内容 key,否则重开标签页后星标全部不亮
            let favorited: HashSet<String> = self
                .storage
                .get_favorites_ref(&tab_id)
                .iter()
                .map(|item| item.content.clone())
                .collect();
            if !favorited.is_empty() {
                tab_state.favorited_contents = Arc::new(favorited);
            }
            // 回灌该连接已持久化的 MQTT 订阅（含启用状态）：连接建立后由
            // MqttControlSenderReady / Reconnected 统一重发启用项，故重开标签页 /
            // 重启后订阅自动恢复，关闭项保持关闭（与收藏同款）。
            let saved_subs: Vec<MqttSubscriptionState> = self
                .storage
                .mqtt_subscriptions(&tab_id)
                .iter()
                .map(|e| {
                    MqttSubscriptionState::new(
                        e.topic.clone(),
                        Qos::try_from(e.qos).unwrap_or(Qos::AtMostOnce),
                        e.enabled,
                    )
                })
                .collect();
            if !saved_subs.is_empty() {
                tab_state.mqtt_subscriptions = saved_subs;
            }
            self.connection_tabs.insert(tab_id.clone(), tab_state);
        }
        self.ensure_pipeline_view(&tab_id);
        self.ensure_message_input_enter_subscription(&tab_id, cx);
        self.ensure_keep_last_subscription(&tab_id, cx);
        self.ensure_search_input_subscription(&tab_id, cx);
        self.ensure_periodic_sync_subscription(&tab_id, cx);
        self.ensure_mqtt_publish_subscription(&tab_id, cx);
    }

    /// 订阅消息输入框的 Ctrl+Enter 事件, 复用发送逻辑完成发送。
    ///
    /// 说明: 焦点在消息输入框时, Ctrl+Enter 会被 gpui-component Input 内部的
    /// 多行换行绑定拦截, 不会冒泡到主窗口的 on_key_down。故在此订阅
    /// `InputEvent::PressEnter { secondary: true }`(即 Ctrl/Cmd+Enter)。
    ///
    /// Input 在 emit 该事件前已把 `"\n" + 缩进` 插到光标处, 这里按光标位置反推
    /// 该片段并精准删除(而非整段回写), 以免 `set_value` 把光标重置到 0 位、
    /// 把滚动归零、清空撤销栈。
    fn ensure_message_input_enter_subscription(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        if self.message_input_enter_subscriptions.contains_key(tab_id) {
            return;
        }
        let Some(message_input) = self
            .connection_tabs
            .get(tab_id)
            .and_then(|t| t.message_input.clone())
        else {
            return;
        };
        let sub_tab_id = tab_id.to_string();
        let app_handle = cx.entity().clone();
        let subscription = cx.subscribe(&message_input, {
            move |app, _input, event, cx| {
                if !matches!(
                    event,
                    InputEvent::PressEnter {
                        secondary: true,
                        ..
                    }
                ) {
                    return;
                }
                let Some(window_handle) = cx.active_window() else {
                    return;
                };
                let Some(input_entity) = app
                    .connection_tabs
                    .get(&sub_tab_id)
                    .and_then(|t| t.message_input.clone())
                else {
                    return;
                };
                // 多行 Input 按下 Ctrl+Enter 时已把 "\n" + 缩进 插到光标处, 这里反推
                // 该片段并剔除, 使输入框内容与发送内容都回到用户输入的原样。
                let (raw, caret) = {
                    let state = input_entity.read(cx);
                    (state.text().to_string(), state.selected_range().end)
                };
                let span = inserted_newline_span(&raw, caret);
                let cleaned = match &span {
                    Some(span) => format!("{}{}", &raw[..span.start], &raw[span.end..]),
                    // 兜底(多行模式必插换行, 理论上不可达): 不改动输入框, 仅用于空内容判定
                    None => raw.trim_end_matches(['\n', '\r']).to_string(),
                };
                // 内容为空时仍要删掉插入的换行, 只是不发送
                // 连接未就绪/服务端无客户端时同样只清理换行，不触发发送
                let blocked = app.manual_send_block_reason(&sub_tab_id).is_some();
                let should_send = !cleaned.trim().is_empty() && !blocked;

                // 当前处于 app 实体更新(订阅回调)期间, 不能同步重入 app 实体。
                // 用 cx.defer 推迟到本次更新结束、实体解锁后再真正发送。
                let app_handle = app_handle.clone();
                let sub_tab_id = sub_tab_id.clone();
                let input_entity = input_entity.clone();
                cx.defer(move |cx: &mut App| {
                    let _ = window_handle.update(cx, |_view, window, cx| {
                        // 先删掉 Input 自动插入的换行, 再发送(发送内部按 auto_clear 决定是否清空)
                        let _ = input_entity.update(cx, |input, cx| {
                            if let Some(span) = span {
                                input.set_selected_range(span, cx);
                                input.replace("", window, cx);
                            }
                        });
                        if should_send {
                            let _ = app_handle.update(cx, |app, cx| {
                                app.send_message_from_tab(&sub_tab_id, window, cx);
                            });
                        }
                    });
                });
            }
        });
        self.message_input_enter_subscriptions
            .insert(tab_id.to_string(), subscription);
    }

    /// 订阅周期发送的实时同步源: 发送框内容变化 → `PeriodicSource.content`;
    /// 间隔框提交(回车/失焦) → `IntervalHandle.set` + 唤醒引擎(从当前时刻重新计时)。
    ///
    /// 内容变化**只写不唤醒**(载荷在下一 tick 自然读到), 间隔变化**写 + 唤醒**,
    /// 避免「改了 1ms 还要等旧的 60s」。间隔取提交时机(回车/失焦)而非逐字符,
    /// 防止输入 "5000" 过程中临时值("5"/"50")导致高频突发发送。
    fn ensure_periodic_sync_subscription(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        if self.periodic_sync_subscriptions.contains_key(tab_id) {
            return;
        }
        let Some(tab_state) = self.connection_tabs.get(tab_id) else {
            return;
        };
        let message_input = tab_state.message_input.clone();
        let interval_input = tab_state.periodic_interval_input.clone();
        let source = tab_state.periodic_source.clone();
        let interval_handle = tab_state.periodic_interval_handle.clone();
        let sub_tab_id = tab_id.to_string();
        let mut subs: Vec<Subscription> = Vec::new();

        if let Some(message_input) = message_input {
            subs.push(cx.subscribe(&message_input, move |_app, input, event, cx| {
                if !matches!(event, InputEvent::Change) {
                    return;
                }
                source.set_content(input.read(cx).text().to_string());
            }));
        }

        if let Some(interval_input) = interval_input {
            let sub_tab_id_for_interval = sub_tab_id.clone();
            subs.push(cx.subscribe(&interval_input, move |app, input, event, cx| {
                if !matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    return;
                }
                let Ok(ms) = input.read(cx).value().trim().parse::<u64>() else {
                    return;
                };
                if ms == interval_handle.get() {
                    return;
                }
                interval_handle.set(ms);
                // 唤醒正在跑的周期发送任务: 立即按新间隔重算 deadline
                if let Some(tab_state) = app.connection_tabs.get(&sub_tab_id_for_interval) {
                    for entry in tab_state.send_tasks.values() {
                        if entry.state.config.is_periodic() {
                            if let Ok(guard) = entry.engine.lock() {
                                if let Some(engine) = guard.as_ref() {
                                    engine.wake();
                                }
                            }
                        }
                    }
                }
            }));
        }

        self.periodic_sync_subscriptions.insert(sub_tab_id, subs);
    }

    /// 订阅 MQTT 发布 topic 输入框：① 变化清红字 ② 回车/失焦提交到共享 cell。
    ///
    /// 提交时机取**回车/失焦**而非逐字符（规划 D-G，与 `periodic_interval_input` 同款）：
    /// 输入过程中的中间态（如 `sen`）仍是**合法** MQTT topic，会被真的发出去，
    /// 必须延迟到提交点才写入 cell。`Change` 只做清红字。
    ///
    /// 建立订阅时先**播种** cell（规划 D-C/D-H）：MQTT 写 `Some`（topic 可为空串），
    /// 非 MQTT 写 `None`。空 topic 提交出有效值时按原因恢复暂停的任务（规划 D-I/D-J）。
    fn ensure_mqtt_publish_subscription(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        if self.mqtt_publish_subscriptions.contains_key(tab_id) {
            return;
        }
        let Some(tab_state) = self.connection_tabs.get(tab_id) else {
            return;
        };
        let publish_input = tab_state.mqtt_publish_topic_input.clone();
        let meta_cell = tab_state.mqtt_publish_meta_cell.clone();
        let is_mqtt = tab_state.connection_config.protocol() == ConnectionType::Mqtt;

        // 播种: 读发送区当前 topic/QoS/retain 写入共享 cell
        let seed_topic = publish_input.read(cx).value().trim().to_string();
        if let Ok(mut g) = meta_cell.write() {
            *g = if is_mqtt {
                Some(MqttPublishMeta {
                    topic: seed_topic,
                    qos: tab_state.mqtt_publish_qos,
                    retain: tab_state.mqtt_publish_retain,
                })
            } else {
                None
            };
        }

        let sub_tab_id = tab_id.to_string();
        let subscription = cx.subscribe(&publish_input, move |app, input, event, cx| match event {
            // 输入变化: 仅清红字(避免「发送失败留红字后改对 topic 仍残留」)
            InputEvent::Change => {
                if let Some(tab) = app.connection_tabs.get_mut(&sub_tab_id) {
                    if tab.mqtt_publish_error.is_some() {
                        tab.mqtt_publish_error = None;
                        cx.notify();
                    }
                }
            }
            // 提交: 写共享 cell; topic 变为有效时恢复「空 topic」暂停的任务
            InputEvent::PressEnter { .. } | InputEvent::Blur => {
                if !is_mqtt {
                    return;
                }
                let topic = input.read(cx).value().trim().to_string();
                if let Some(tab) = app.connection_tabs.get(&sub_tab_id) {
                    let meta = Some(MqttPublishMeta {
                        topic: topic.clone(),
                        qos: tab.mqtt_publish_qos,
                        retain: tab.mqtt_publish_retain,
                    });
                    if let Ok(mut g) = meta_cell.write() {
                        *g = meta;
                    }
                }
                // D-J: 提交出有效 topic(非空且无通配符) → 恢复因此原因暂停的任务
                if !topic.is_empty() && !topic.contains('+') && !topic.contains('#') {
                    app.resume_mqtt_topic_empty_tasks(&sub_tab_id, cx);
                }
            }
            _ => {}
        });
        self.mqtt_publish_subscriptions
            .insert(tab_id.to_string(), vec![subscription]);
    }

    /// 恢复该 tab 中因「发布 topic 为空」而暂停的发送任务(规划 D-J)。
    ///
    /// `resume_auto_send_tasks` 只在 Connected/ServerClientConnected 触发，
    /// 用户补齐 topic 不会触发连接事件，故需在此按原因精准恢复。
    fn resume_mqtt_topic_empty_tasks(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let reason = t!("send_task.reason_mqtt_topic_empty").to_string();
        let ids: Vec<String> = match self.connection_tabs.get(tab_id) {
            Some(tab) => tab
                .send_tasks
                .iter()
                .filter(|(_, e)| {
                    e.state.status == TaskStatus::Paused
                        && e.state.pause_reason.as_deref() == Some(reason.as_str())
                })
                .map(|(id, _)| id.clone())
                .collect(),
            None => return,
        };
        for id in ids {
            self.resume_send_task(tab_id, &id, cx);
        }
    }

    /// 回填一条 MQTT 发布历史（规划 D6）：写输入框文本 + QoS + retain + 共享 cell，
    /// **不自动发送**。topic 有效时按原因恢复「空 topic」暂停的发送任务。
    pub fn apply_mqtt_topic_history(
        &mut self,
        tab_id: &str,
        entry: MqttTopicHistoryEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.connection_tabs.get(tab_id) else {
            return;
        };
        let input = tab.mqtt_publish_topic_input.clone();
        let cell = tab.mqtt_publish_meta_cell.clone();
        let topic = entry.topic.clone();
        // u8 → Qos; 越界值兜底 AtMostOnce（Qos 无 from_u8，用 TryFrom）
        let qos = Qos::try_from(entry.qos).unwrap_or(Qos::AtMostOnce);
        let retain = entry.retain;

        // 写输入框文本（qos/retain 无中间态，直接同步）
        input.update(cx, |i, cx| i.set_value(topic.clone(), window, cx));
        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
            tab.mqtt_publish_qos = qos;
            tab.mqtt_publish_retain = retain;
            tab.mqtt_publish_error = None;
            tab.mqtt_history_open = false;
            if let Ok(mut g) = cell.write() {
                *g = Some(MqttPublishMeta {
                    topic: topic.clone(),
                    qos,
                    retain,
                });
            }
        }
        // D-J: 回填有效 topic → 恢复因此原因暂停的任务
        if !topic.is_empty() && !topic.contains('+') && !topic.contains('#') {
            self.resume_mqtt_topic_empty_tasks(tab_id, cx);
        }
        cx.notify();
    }

    /// 清空当前连接的 MQTT 发布历史（规划 D8）。
    pub fn clear_mqtt_topic_history_for_tab(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        self.storage.clear_mqtt_topic_history(tab_id);
        cx.notify();
    }

    /// 订阅「保留最后 N 条」输入框：回车 / 失焦时提交。
    ///
    /// 生效时机取回车/失焦而非逐字符：逐字符输入 50000 的过程中会先按 5 裁到 5 条，
    /// 破坏性且不可撤销。
    fn ensure_keep_last_subscription(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        if self.keep_last_subscriptions.contains_key(tab_id) {
            return;
        }
        let Some(input) = self
            .connection_tabs
            .get(tab_id)
            .map(|t| t.keep_last_input.clone())
        else {
            return;
        };
        let sub_tab_id = tab_id.to_string();
        let subscription = cx.subscribe(&input, move |app, _input, event, cx| {
            if !matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                return;
            }
            app.apply_keep_last_from_input(&sub_tab_id, cx);
        });
        self.keep_last_subscriptions
            .insert(tab_id.to_string(), subscription);
    }

    /// 提交「保留最后 N 条」输入框的值：解析 → 校验 → 立即裁剪。
    ///
    /// 非法输入（空 / 非数字 / 超 MAX_KEEP_LAST）回填当前值，不改动现有设置。
    fn apply_keep_last_from_input(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        // 先取值，避免同时借用 connection_tabs 与输入框实体
        let Some(input) = self
            .connection_tabs
            .get(tab_id)
            .map(|t| t.keep_last_input.clone())
        else {
            return;
        };
        let raw = input.read(cx).value().trim().to_string();

        let Some(tab_state) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        if !tab_state.auto_scroll_enabled {
            return; // 禁用态不应有提交
        }

        let parsed = raw.parse::<usize>().ok().filter(|n| *n <= MAX_KEEP_LAST);
        let n = match parsed {
            Some(n) => n,
            None => {
                // 非法输入：回填当前值。此处仍在订阅回调内，不能同步重入输入框实体，
                // 故用 defer 推迟到本次更新结束后再回填。
                let cur = tab_state.message_list.keep_last.to_string();
                if let Some(window_handle) = cx.active_window() {
                    cx.defer(move |cx: &mut App| {
                        let _ = window_handle.update(cx, |_view, window, cx| {
                            let _ = input.update(cx, |i, cx| i.set_value(cur, window, cx));
                        });
                    });
                }
                return;
            }
        };

        if n == tab_state.message_list.keep_last {
            return; // 值未变，不做任何事
        }

        let dropped = tab_state.message_list.set_keep_last(n);
        if dropped > 0 {
            tab_state.message_list_state.splice(0..dropped, 0);
            // 头部淘汰会让命中集合失效，置脏交给事件泵限流重算
            tab_state.search_dirty = true;
        }
        cx.notify();
    }

    /// 订阅搜索浮层输入框：输入即重算（立即出计数），回车跳到下一个命中。
    ///
    /// Enter 会被 gpui-component Input 的 enter action 消费（不冒泡到根元素），
    /// 故这里走 InputEvent 订阅；Esc 交给根元素（Input 的 escape 末尾会 propagate）。
    fn ensure_search_input_subscription(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        if self.search_subscriptions.contains_key(tab_id) {
            return;
        }
        let Some(input) = self
            .connection_tabs
            .get(tab_id)
            .map(|t| t.search_input.clone())
        else {
            return;
        };
        let sub_tab_id = tab_id.to_string();
        let app_handle = cx.entity().clone();
        let subscription = cx.subscribe(&input, move |app, input, event, cx| {
            match event {
                InputEvent::Change => {
                    // 输入即生效：用户主动输入的瞬间必须即时反馈，不受事件泵限流影响
                    let value = input.read(cx).value().to_string();
                    let Some(tab_state) = app.connection_tabs.get_mut(&sub_tab_id) else {
                        return;
                    };
                    if tab_state.search_query == value {
                        return;
                    }
                    tab_state.search_query = value;
                    // 查询词变了，旧光标无意义，归零避免越界
                    tab_state.search_cursor = 0;
                    app.recalc_search_matches(&sub_tab_id);
                    cx.notify();
                }
                // Enter 下一个 / Shift+Enter 上一个
                InputEvent::PressEnter {
                    secondary: false,
                    shift,
                } => {
                    let delta: isize = if *shift { -1 } else { 1 };
                    // 当前处于 app 实体更新(订阅回调)期间，不能同步重入 app 实体，用 cx.defer
                    let Some(window_handle) = cx.active_window() else {
                        return;
                    };
                    let app_handle = app_handle.clone();
                    let sub_tab_id = sub_tab_id.clone();
                    cx.defer(move |cx: &mut App| {
                        let _ = window_handle.update(cx, |_view, window, cx| {
                            let _ = app_handle.update(cx, |app, cx| {
                                app.jump_to_match(&sub_tab_id, delta, window, cx);
                            });
                        });
                    });
                }
                _ => {}
            }
        });
        self.search_subscriptions
            .insert(tab_id.to_string(), subscription);
    }

    /// 打开搜索浮层并聚焦输入框；已打开时仅重新聚焦（幂等）。
    ///
    /// Ctrl+F 只用于「打开并聚焦」，关闭交给 Esc / ✕ / 图标点击（对齐浏览器行为）。
    pub fn open_search(&mut self, tab_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        // 空列表没有可搜索内容，不响应
        let Some(tab_state) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        if tab_state.message_list.messages.is_empty() {
            return;
        }
        tab_state.search_open = true;
        let input = tab_state.search_input.clone();
        // 浮层一出现就要有计数：立即重算一次（查询词为空时零开销直接返回）
        self.recalc_search_matches(tab_id);
        input.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// 关闭搜索浮层并把焦点归还根元素。
    ///
    /// 焦点不归还的话会留在已卸载的输入框上，导致后续全局快捷键失灵。
    pub fn close_search(&mut self, tab_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab_state) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        if !tab_state.search_open {
            return;
        }
        tab_state.search_open = false;
        // 命中集合只在浮层打开期间维持，关闭即释放（洪泛下可能上万条 id）
        tab_state.search_match_ids.clear();
        tab_state.search_cursor = 0;
        tab_state.search_dirty = false;
        self.root_focus.focus(window, cx);
        cx.notify();
    }

    /// 工具栏图标点击：开合切换。
    pub fn toggle_search(&mut self, tab_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let open = self
            .connection_tabs
            .get(tab_id)
            .map(|t| t.search_open)
            .unwrap_or(false);
        if open {
            self.close_search(tab_id, window, cx);
        } else {
            self.open_search(tab_id, window, cx);
        }
    }

    /// 重算某个标签页的命中集合（按 `Message.id` 缓存，永不缓存下标）。
    ///
    /// 匹配目标为消息原始内容 `raw_text_transient()`（与显示格式解耦），
    /// 范围限定为当前可见集合（已应用客户端过滤），保证计数与用户所见一致。
    fn recalc_search_matches(&mut self, tab_id: &str) {
        let Some(tab_state) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        tab_state.search_dirty = false;
        tab_state.search_last_recalc = Instant::now();

        // 查询词为空 → 零扫描（绝大多数时间处于此态）
        if tab_state.search_query.is_empty() {
            tab_state.search_match_ids.clear();
            tab_state.search_cursor = 0;
            return;
        }

        let needle = tab_state.search_query.to_lowercase();
        // 可见性过滤与渲染处保持同一口径（客户端过滤 + topic 过滤）
        let mut ids: Vec<u64> = Vec::new();
        for message in tab_state.message_list.messages.iter() {
            if !tab_state.message_visible(message) {
                continue;
            }
            if message
                .raw_text_transient()
                .to_lowercase()
                .contains(&needle)
            {
                ids.push(message.id);
            }
        }
        tab_state.search_match_ids = ids;
        // 重算后光标可能越界（消息被淘汰/过滤变化），归零
        if tab_state.search_cursor >= tab_state.search_match_ids.len() {
            tab_state.search_cursor = 0;
        }
    }

    /// 事件泵节拍上的限流重算：只处理「浮层打开 + 查询词非空 + 已置脏」的标签页。
    ///
    /// 返回本次是否有标签页被重算（调用方据此决定是否重绘）。
    fn throttled_recalc_searches(&mut self) -> bool {
        let now = Instant::now();
        let due: Vec<String> = self
            .connection_tabs
            .iter()
            .filter(|(_, tab)| {
                tab.search_open
                    && tab.search_dirty
                    && !tab.search_query.is_empty()
                    && now.duration_since(tab.search_last_recalc) >= SEARCH_RECALC_MIN_INTERVAL
            })
            .map(|(tab_id, _)| tab_id.clone())
            .collect();
        for tab_id in &due {
            self.recalc_search_matches(tab_id);
        }
        !due.is_empty()
    }

    /// 重算某个标签页的主题统计（仅 MQTT 客户端）。
    ///
    /// 统计范围基于「客户端过滤」而非当前可见集合：已选中某 topic 时仍要能看到
    /// 其它 topic（否则列表坍缩成单项，无法切换）。选中 topic 因消息淘汰而消失时
    /// 自动清空过滤并置 `search_dirty`，保证计数与可见内容重新对齐。
    fn recalc_topic_stats(&mut self, tab_id: &str) {
        let Some(tab_state) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        tab_state.topics_dirty = false;
        tab_state.topics_last_recalc = Instant::now();

        let mut counts: HashMap<&str, usize> = HashMap::new();
        for message in tab_state.message_list.messages.iter() {
            if !tab_state.client_visible(message) {
                continue;
            }
            if let Some(topic) = message.topic.as_deref() {
                *counts.entry(topic).or_insert(0) += 1;
            }
        }
        let mut sorted: Vec<(String, usize)> = counts
            .into_iter()
            .map(|(topic, count)| (topic.to_string(), count))
            .collect();
        // 条数降序，条数相同按 topic 升序
        sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        // 选中的精确 topic 或前缀下已无消息时自动取消过滤（前缀按段边界匹配）
        if !tab_state.topic_filter.has_match(&sorted) {
            tab_state.topic_filter = TopicFilter::None;
            tab_state.search_dirty = true;
        }

        tab_state.topic_stats = sorted;
        // 树重建与可见行 splice 都收敛在此处（事件泵 250ms 节流），render 不扫描消息
        tab_state.rebuild_topic_tree();
    }

    /// 事件泵节拍上的主题统计限流重算：只处理「MQTT 客户端 + 已置脏」的标签页。
    fn throttled_recalc_topic_stats(&mut self) -> bool {
        let now = Instant::now();
        let due: Vec<String> = self
            .connection_tabs
            .iter()
            .filter(|(_, tab)| {
                tab.topics_dirty
                    && tab.connection_config.is_client()
                    && tab.connection_config.protocol() == ConnectionType::Mqtt
                    && now.duration_since(tab.topics_last_recalc) >= SEARCH_RECALC_MIN_INTERVAL
            })
            .map(|(tab_id, _)| tab_id.clone())
            .collect();
        for tab_id in &due {
            self.recalc_topic_stats(tab_id);
        }
        !due.is_empty()
    }

    /// 在命中集合内环形前进/后退，并滚动定位到目标消息。
    ///
    /// 跳转前必然关闭自动滚动（复用「开 → 关」分支语义）：否则跳过去会立刻被新消息
    /// 拉回尾部，且淘汰持续发生会让下标漂移——关掉后 `keep_last` 置 0、不再淘汰，
    /// 这是本功能依赖的既有不变式。
    pub fn jump_to_match(
        &mut self,
        tab_id: &str,
        delta: isize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab_state) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        let total = tab_state.search_match_ids.len();
        if total == 0 {
            return;
        }

        // 环形推进（delta 取 +1 / -1）
        let current = tab_state.search_cursor as isize;
        tab_state.search_cursor = (current + delta).rem_euclid(total as isize) as usize;

        if tab_state.auto_scroll_enabled {
            tab_state.auto_scroll_enabled = false;
            tab_state.keep_last_backup = tab_state.message_list.keep_last;
            // 0 不删任何消息，无需 splice
            tab_state.message_list.set_keep_last(0);
            let keep_last_input = tab_state.keep_last_input.clone();
            keep_last_input.update(cx, |input, cx| {
                input.set_value("0", window, cx);
            });
        }

        // id → 下标反查：只在跳转这种低频动作上做 O(N)；已被淘汰的 id 惰性剔除
        for _ in 0..total {
            let Some(target_id) = tab_state.search_match_ids.get(tab_state.search_cursor) else {
                break;
            };
            let Some(item_ix) = tab_state
                .message_list
                .messages
                .iter()
                .position(|m| m.id == *target_id)
            else {
                // 该消息已被淘汰：剔除后落在同一位置的下一条候选上继续找
                tab_state.search_match_ids.remove(tab_state.search_cursor);
                if tab_state.search_match_ids.is_empty() {
                    tab_state.search_cursor = 0;
                    break;
                }
                if tab_state.search_cursor >= tab_state.search_match_ids.len() {
                    tab_state.search_cursor = 0;
                }
                continue;
            };
            tab_state
                .message_list_state
                .scroll_to(gpui_kit::ListOffset {
                    item_ix,
                    offset_in_item: px(0.),
                });
            break;
        }
        cx.notify();
    }

    /// 打开「新建连接」对话框（重置为新建模式）
    pub fn open_new_connection(
        &mut self,
        is_client: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editing_connection_id = None;
        self.copying_from_id = None;
        self.new_connection_is_client = is_client;
        self.new_connection_protocol = String::from("TCP");
        self.show_connection_advanced = false;
        self.connection_form_error = None;
        self.edit_message_input_mode = String::from("text");
        self.edit_decoder_config = DecoderConfig::default();
        self.connection_name_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        // MQTT 表单重置为默认值（Client ID 预填自动生成值，KeepAlive 60，Clean Session 开）
        self.mqtt_client_id_input.update(cx, |i, cx| {
            i.set_value(generate_mqtt_client_id(), window, cx)
        });
        self.mqtt_username_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_password_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_keep_alive_input
            .update(cx, |i, cx| i.set_value("60".to_string(), window, cx));
        self.edit_mqtt_clean_session = true;
        // 新建连接默认 MQTT 5.0；编辑连接仍按已保存的 protocol_version 回填
        self.edit_mqtt_version = MqttVersion::V5;
        self.mqtt_session_expiry_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_receive_max_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_will_enabled = false;
        self.mqtt_will_topic_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_will_payload_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.edit_mqtt_will_qos = Qos::AtMostOnce;
        self.mqtt_will_retain = false;
        // 连接方式默认 mqtt://（明文 TCP），WebSocket 路径清空
        self.edit_mqtt_scheme = MqttScheme::Mqtt;
        self.mqtt_ws_path_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.edit_mqtt_tls_verify = TlsVerifyMode::SystemRoots;
        self.mqtt_tls_ca_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_tls_cert_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_tls_key_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.mqtt_tls_alpn_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));

        let default_host = if is_client { "127.0.0.1" } else { "0.0.0.0" };
        self.host_input.update(cx, |i, cx| {
            i.set_value(default_host.to_string(), window, cx)
        });
        self.port_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        // 本地绑定默认留空 = 系统自动
        self.local_address_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        self.local_port_input
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        // 占位符跟随当前语言(placeholder 在 InputState 创建时固化, 语言切换后需刷新)
        self.refresh_placeholders(window, cx);

        // 命令式打开对话框(由 Root 管理层叠)
        open_new_connection_dialog(cx.entity().downgrade(), window, cx);
    }

    /// 打开「编辑连接」对话框（从现有配置回填）
    pub fn open_edit_connection(
        &mut self,
        connection_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(config) = self.find_connection_config(&connection_id) else {
            return;
        };

        self.editing_connection_id = Some(connection_id);
        self.copying_from_id = None;
        self.fill_connection_form(&config, window, cx);

        // 命令式打开对话框(由 Root 管理层叠)
        open_new_connection_dialog(cx.entity().downgrade(), window, cx);
    }

    /// 打开「复制连接」对话框：预填源配置，确认后作为新连接保存
    ///
    /// MQTT 必须换新 Client ID，否则同 Broker 上两个连接会互踢。
    pub fn open_copy_connection(
        &mut self,
        connection_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(config) = self.find_connection_config(&connection_id) else {
            return;
        };

        self.editing_connection_id = None;
        self.copying_from_id = Some(connection_id);
        self.fill_connection_form(&config, window, cx);

        let copied_name = match config.name() {
            Some(name) => format!("{name} copy"),
            None => "copy".to_string(),
        };
        self.connection_name_input
            .update(cx, |i, cx| i.set_value(copied_name, window, cx));
        if config.protocol() == ConnectionType::Mqtt {
            self.mqtt_client_id_input.update(cx, |i, cx| {
                i.set_value(generate_mqtt_client_id(), window, cx)
            });
        }

        open_new_connection_dialog(cx.entity().downgrade(), window, cx);
    }

    /// 打开「重命名连接」对话框（预填当前名称）
    pub fn open_rename_connection(
        &mut self,
        connection_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(config) = self.find_connection_config(&connection_id) else {
            return;
        };
        self.rename_connection_id = Some(connection_id);
        let current_name = config.name().unwrap_or_default().to_string();
        self.rename_connection_input
            .update(cx, |i, cx| i.set_value(current_name, window, cx));
        open_rename_connection_dialog(cx.entity().downgrade(), window, cx);
    }

    /// 保存重命名（空串 = 清除名称），返回是否成功（成功后由调用方关闭对话框）
    pub fn confirm_rename_connection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(connection_id) = self.rename_connection_id.take() else {
            return false;
        };
        let value = self
            .rename_connection_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let name = if value.is_empty() { None } else { Some(value) };
        self.storage.rename_connection(&connection_id, name.clone());
        // 已打开的标签页同步名称，标签栏与信息面板立即刷新
        if let Some(tab_state) = self.connection_tabs.get_mut(&connection_id) {
            match &mut tab_state.connection_config {
                ConnectionConfig::Client(c) => c.name = name,
                ConnectionConfig::Server(c) => c.name = name,
            }
        }
        cx.notify();
        true
    }

    /// 按 id 查找连接配置（客户端 + 服务端）
    fn find_connection_config(&self, connection_id: &str) -> Option<ConnectionConfig> {
        self.storage
            .client_connections()
            .iter()
            .chain(self.storage.server_connections().iter())
            .find(|c| c.id() == connection_id)
            .map(|c| (*c).clone())
    }

    /// 将连接配置回填到表单（编辑与复制共用）
    fn fill_connection_form(
        &mut self,
        config: &ConnectionConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.new_connection_is_client = config.is_client();
        self.new_connection_protocol = match config.protocol() {
            ConnectionType::Tcp => "TCP".to_string(),
            ConnectionType::Udp => "UDP".to_string(),
            ConnectionType::Mqtt => "MQTT".to_string(),
        };
        self.connection_form_error = None;
        self.connection_name_input.update(cx, |i, cx| {
            i.set_value(config.name().unwrap_or_default().to_string(), window, cx)
        });

        let (address, port, message_input_mode, decoder, local_address, local_port) = match config {
            ConnectionConfig::Client(c) => (
                c.server_address.clone(),
                c.server_port,
                c.message_input_mode.clone(),
                c.decoder_config.clone(),
                c.local_address.clone(),
                c.local_port,
            ),
            ConnectionConfig::Server(c) => (
                c.listen_address.clone(),
                c.listen_port,
                c.message_input_mode.clone(),
                c.decoder_config.clone(),
                None,
                None,
            ),
        };

        self.host_input
            .update(cx, |i, cx| i.set_value(address, window, cx));
        self.port_input
            .update(cx, |i, cx| i.set_value(port.to_string(), window, cx));
        // 本地绑定为 None 时回填空串(=自动)
        self.local_address_input.update(cx, |i, cx| {
            i.set_value(local_address.unwrap_or_default(), window, cx)
        });
        self.local_port_input.update(cx, |i, cx| {
            i.set_value(
                local_port.map(|p| p.to_string()).unwrap_or_default(),
                window,
                cx,
            )
        });
        // 占位符跟随当前语言(placeholder 在 InputState 创建时固化, 语言切换后需刷新)
        self.refresh_placeholders(window, cx);
        self.edit_message_input_mode = message_input_mode;
        self.edit_decoder_config = decoder;
        self.show_connection_advanced = true;

        // MQTT 字段回填（非 MQTT 配置回退为默认值，切到 MQTT 时表单即有合理默认）
        let settings = match config {
            ConnectionConfig::Client(c) => c.mqtt.clone(),
            ConnectionConfig::Server(_) => None,
        }
        .unwrap_or_default();
        self.mqtt_client_id_input.update(cx, |i, cx| {
            i.set_value(settings.client_id.clone(), window, cx)
        });
        self.mqtt_username_input.update(cx, |i, cx| {
            i.set_value(settings.username.clone().unwrap_or_default(), window, cx)
        });
        self.mqtt_password_input.update(cx, |i, cx| {
            i.set_value(settings.password.clone().unwrap_or_default(), window, cx)
        });
        self.mqtt_keep_alive_input.update(cx, |i, cx| {
            i.set_value(settings.keep_alive_secs.to_string(), window, cx)
        });
        self.edit_mqtt_clean_session = settings.clean_session;
        self.edit_mqtt_version = settings.protocol_version;
        // 连接方式与 WebSocket 路径回填（scheme 由 transport + tls.enabled 派生）
        self.edit_mqtt_scheme = settings.scheme();
        self.mqtt_ws_path_input.update(cx, |i, cx| {
            i.set_value(settings.ws_path.clone().unwrap_or_default(), window, cx)
        });
        self.mqtt_session_expiry_input.update(cx, |i, cx| {
            i.set_value(
                settings
                    .session_expiry_secs
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                window,
                cx,
            )
        });
        self.mqtt_receive_max_input.update(cx, |i, cx| {
            i.set_value(
                settings
                    .receive_maximum
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
                window,
                cx,
            )
        });
        match settings.will {
            Some(w) => {
                self.mqtt_will_enabled = true;
                self.mqtt_will_topic_input
                    .update(cx, |i, cx| i.set_value(w.topic, window, cx));
                self.mqtt_will_payload_input
                    .update(cx, |i, cx| i.set_value(w.payload, window, cx));
                self.edit_mqtt_will_qos = w.qos;
                self.mqtt_will_retain = w.retain;
            }
            None => {
                self.mqtt_will_enabled = false;
                self.mqtt_will_topic_input
                    .update(cx, |i, cx| i.set_value(String::new(), window, cx));
                self.mqtt_will_payload_input
                    .update(cx, |i, cx| i.set_value(String::new(), window, cx));
                self.edit_mqtt_will_qos = Qos::AtMostOnce;
                self.mqtt_will_retain = false;
            }
        }

        // TLS 明细回填（是否生效由 scheme 决定）
        let tls = settings.tls.unwrap_or_default();
        self.edit_mqtt_tls_verify = tls.verify;
        self.mqtt_tls_ca_input.update(cx, |i, cx| {
            i.set_value(tls.ca_path.clone().unwrap_or_default(), window, cx)
        });
        self.mqtt_tls_cert_input.update(cx, |i, cx| {
            i.set_value(tls.client_cert_path.clone().unwrap_or_default(), window, cx)
        });
        self.mqtt_tls_key_input.update(cx, |i, cx| {
            i.set_value(tls.client_key_path.clone().unwrap_or_default(), window, cx)
        });
        self.mqtt_tls_alpn_input.update(cx, |i, cx| {
            i.set_value(tls.alpn.clone().unwrap_or_default(), window, cx)
        });
    }

    /// 确认连接表单（新建或编辑），返回是否成功（成功后由调用方关闭对话框）
    ///
    /// 校验失败时把具体原因写入 `connection_form_error`（对话框内联红字提示）
    /// 并返回 false 让对话框保持打开，不再静默拒绝。
    pub fn confirm_connection_form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.connection_form_error = None;

        // 名称可选: 空串统一存为 None, 避免 Some("") 与 None 双态
        let name = {
            let v = self
                .connection_name_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            if v.is_empty() { None } else { Some(v) }
        };

        // 统一 trim: 尾随空白(复制粘贴常见)会把看似合法的输入判成非法
        let host = self.host_input.read(cx).value().trim().to_string();
        let port_str = self.port_input.read(cx).value().trim().to_string();
        if host.is_empty() {
            self.connection_form_error = Some(t!("new_connection.error_empty_host").to_string());
            cx.notify();
            return false;
        }
        if port_str.is_empty() {
            self.connection_form_error = Some(t!("new_connection.error_empty_port").to_string());
            cx.notify();
            return false;
        }
        let Ok(port) = port_str.parse::<u16>() else {
            self.connection_form_error = Some(t!("new_connection.error_bad_port").to_string());
            cx.notify();
            return false;
        };
        let is_mqtt = self.new_connection_protocol == "MQTT";
        // 网络层连接用 SocketAddr::from_str、监听用 bind, 均不支持域名, 提前拦截;
        // 例外: MQTT broker 允许域名(如 broker.emqx.io), 由网络层 lookup_host 解析
        if !is_mqtt && host.parse::<std::net::IpAddr>().is_err() {
            self.connection_form_error = Some(t!("new_connection.error_bad_host").to_string());
            cx.notify();
            return false;
        }

        // 本地绑定(仅客户端字段; 服务端忽略): 地址留空=自动选网卡, 端口留空=自动分配。
        // MQTT 无本地绑定语义, 表单不渲染该区, 一律忽略。
        let (local_address, local_port) = if is_mqtt {
            (None, None)
        } else {
            let local_addr_str = self.local_address_input.read(cx).value().trim().to_string();
            let local_address = if local_addr_str.is_empty() {
                None
            } else {
                match local_addr_str.parse::<std::net::IpAddr>() {
                    Ok(_) => Some(local_addr_str),
                    Err(_) => {
                        self.connection_form_error =
                            Some(t!("new_connection.error_bad_local_address").to_string());
                        cx.notify();
                        return false;
                    }
                }
            };
            let local_port_str = self.local_port_input.read(cx).value().trim().to_string();
            let local_port = if local_port_str.is_empty() {
                None
            } else {
                match local_port_str.parse::<u16>() {
                    Ok(p) => Some(p),
                    Err(_) => {
                        self.connection_form_error =
                            Some(t!("new_connection.error_bad_local_port").to_string());
                        cx.notify();
                        return false;
                    }
                }
            };
            (local_address, local_port)
        };

        let message_input_mode = self.edit_message_input_mode.clone();
        let decoder_config = self.edit_decoder_config.clone();
        let connection_type = if self.new_connection_protocol == "TCP" {
            ConnectionType::Tcp
        } else if is_mqtt {
            ConnectionType::Mqtt
        } else {
            ConnectionType::Udp
        };
        let is_client = self.new_connection_is_client;

        // MQTT 设置构造（含校验；仅协议为 MQTT 时；规划 §8.1）
        let mqtt_settings = if is_mqtt {
            // Client ID 留空则回退自动生成（Clean Session=false 时 broker 要求非空）
            let client_id = {
                let v = self
                    .mqtt_client_id_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                if v.is_empty() {
                    generate_mqtt_client_id()
                } else {
                    v
                }
            };
            let username = {
                let v = self.mqtt_username_input.read(cx).value().trim().to_string();
                if v.is_empty() { None } else { Some(v) }
            };
            // 密码不做 trim（可能是含空白的合法密码）
            let password = {
                let v = self.mqtt_password_input.read(cx).value().to_string();
                if v.is_empty() { None } else { Some(v) }
            };
            // MQTT 3.1.1 的 Password 标志必须依附 Username（`build_options` 亦按此实现），
            // 只填密码不填用户名会被静默丢弃 —— 这里显式报错，避免用户输入无声失效。
            if username.is_none() && password.is_some() {
                self.connection_form_error =
                    Some(t!("new_connection.error_password_requires_username").to_string());
                cx.notify();
                return false;
            }
            let keep_alive_str = self
                .mqtt_keep_alive_input
                .read(cx)
                .value()
                .trim()
                .to_string();
            let keep_alive_secs = match keep_alive_str.parse::<u16>() {
                // rumqttc 对 keep_alive 断言 >= 5s，低于该值会 panic，这里提前拦截
                Ok(v) if v >= 5 => v,
                _ => {
                    self.connection_form_error =
                        Some(t!("new_connection.error_bad_keep_alive").to_string());
                    cx.notify();
                    return false;
                }
            };
            // 仅 5.0 提交 v5 连接属性；切回 3.1.1 时输入保留在表单但不提交
            let (session_expiry_secs, receive_maximum) = if self.edit_mqtt_version
                == MqttVersion::V5
            {
                let expiry_str = self
                    .mqtt_session_expiry_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                let session_expiry_secs = if expiry_str.is_empty() {
                    None
                } else {
                    match expiry_str.parse::<u32>() {
                        Ok(v) => Some(v),
                        Err(_) => {
                            self.connection_form_error =
                                Some(t!("new_connection.error_bad_session_expiry").to_string());
                            cx.notify();
                            return false;
                        }
                    }
                };
                let max_str = self
                    .mqtt_receive_max_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                let receive_maximum = if max_str.is_empty() {
                    None
                } else {
                    // Receive Maximum 合法范围 1-65535，0 是协议禁止值
                    match max_str.parse::<u16>() {
                        Ok(v) if v >= 1 => Some(v),
                        _ => {
                            self.connection_form_error =
                                Some(t!("new_connection.error_bad_receive_maximum").to_string());
                            cx.notify();
                            return false;
                        }
                    }
                };
                (session_expiry_secs, receive_maximum)
            } else {
                (None, None)
            };
            let will = if self.mqtt_will_enabled {
                let topic = self
                    .mqtt_will_topic_input
                    .read(cx)
                    .value()
                    .trim()
                    .to_string();
                if topic.is_empty() {
                    self.connection_form_error =
                        Some(t!("new_connection.error_empty_will_topic").to_string());
                    cx.notify();
                    return false;
                }
                Some(WillSettings {
                    topic,
                    payload: self.mqtt_will_payload_input.read(cx).value().to_string(),
                    qos: self.edit_mqtt_will_qos,
                    retain: self.mqtt_will_retain,
                })
            } else {
                None
            };
            // TLS 设置（仅 mqtts/wss 时构造；路径留空视为未填写）
            let tls = if self.edit_mqtt_scheme.uses_tls() {
                let ca_path = trimmed_input(cx, &self.mqtt_tls_ca_input);
                let client_cert_path = trimmed_input(cx, &self.mqtt_tls_cert_input);
                let client_key_path = trimmed_input(cx, &self.mqtt_tls_key_input);
                if self.edit_mqtt_tls_verify == TlsVerifyMode::CustomCa && ca_path.is_none() {
                    self.connection_form_error =
                        Some(t!("new_connection.error_tls_ca_required").to_string());
                    cx.notify();
                    return false;
                }
                if client_cert_path.is_some() != client_key_path.is_some() {
                    self.connection_form_error =
                        Some(t!("new_connection.error_tls_client_auth_incomplete").to_string());
                    cx.notify();
                    return false;
                }
                Some(TlsSettings {
                    enabled: true,
                    verify: self.edit_mqtt_tls_verify,
                    ca_path,
                    client_cert_path,
                    client_key_path,
                    alpn: trimmed_input(cx, &self.mqtt_tls_alpn_input),
                })
            } else {
                None
            };
            let mut settings = MqttSettings {
                client_id,
                username,
                password,
                keep_alive_secs,
                clean_session: self.edit_mqtt_clean_session,
                will,
                protocol_version: self.edit_mqtt_version,
                session_expiry_secs,
                receive_maximum,
                tls,
                ..MqttSettings::default()
            };
            // 连接方式落库：transport 与 tls.enabled 由 scheme 统一写入
            settings.set_scheme(self.edit_mqtt_scheme);
            // 路径仅在 WebSocket 下有意义；空输入归一化为 None（网络层回退 /mqtt）
            settings.ws_path = if self.edit_mqtt_scheme.is_ws() {
                normalize_mqtt_ws_path(&self.mqtt_ws_path_input.read(cx).value())
            } else {
                None
            };
            Some(settings)
        } else {
            None
        };

        if let Some(edit_id) = self.editing_connection_id.take() {
            // 编辑模式：保留 id / 类型 / 协议，更新其余字段
            let existing = self
                .storage
                .client_connections()
                .iter()
                .chain(self.storage.server_connections().iter())
                .find(|c| c.id() == edit_id)
                .map(|c| (*c).clone());

            if let Some(mut existing) = existing {
                match &mut existing {
                    ConnectionConfig::Client(c) => {
                        c.name = name.clone();
                        c.server_address = host;
                        c.server_port = port;
                        c.message_input_mode = message_input_mode;
                        c.decoder_config = decoder_config;
                        c.local_address = local_address.clone();
                        c.local_port = local_port;
                        // MQTT 设置覆盖（非 MQTT 为 None，保持既有 mqtt 字段不变）
                        c.mqtt = mqtt_settings.clone();
                    }
                    ConnectionConfig::Server(c) => {
                        c.name = name.clone();
                        c.listen_address = host;
                        c.listen_port = port;
                        c.message_input_mode = message_input_mode;
                        c.decoder_config = decoder_config;
                    }
                }
                let updated_config = existing.clone();
                self.storage.update_connection(updated_config.clone());
                // 同步已打开的标签页; 模式变更时按「转换型语义」整体互转输入内容
                // (否则切到 hex 后原文本会被判为非法 hex)
                let to_mode = updated_config.message_input_mode().to_string();
                let from_mode = self
                    .connection_tabs
                    .get(&edit_id)
                    .map(|tab_state| tab_state.message_input_mode.clone())
                    .unwrap_or_else(|| to_mode.clone());
                if let Some(tab_state) = self.connection_tabs.get_mut(&edit_id) {
                    tab_state.connection_config = updated_config.clone();
                    tab_state.message_input_mode = to_mode.clone();
                }
                self.convert_input_on_mode_switch(&edit_id, &from_mode, &to_mode, window, cx);
            }
        } else {
            // 新建模式
            let mut config = if is_client {
                ConnectionConfig::new_client(host, port, connection_type)
            } else {
                ConnectionConfig::new_server(host, port, connection_type)
            };
            match &mut config {
                ConnectionConfig::Client(c) => {
                    c.name = name.clone();
                    c.message_input_mode = message_input_mode;
                    c.decoder_config = decoder_config;
                    c.local_address = local_address.clone();
                    c.local_port = local_port;
                    c.mqtt = mqtt_settings.clone();
                }
                ConnectionConfig::Server(c) => {
                    c.name = name.clone();
                    c.message_input_mode = message_input_mode;
                    c.decoder_config = decoder_config;
                }
            }
            self.storage.add_connection(config.clone());

            let new_tab_id = config.id().to_string();
            self.ensure_tab_exists(new_tab_id.clone(), config, window, cx);
            self.active_tab = new_tab_id;
        }

        // 复制模式在落库后结束
        self.copying_from_id = None;
        // 重置协议为默认
        self.new_connection_protocol = String::from("TCP");
        cx.notify();
        true
    }

    pub fn close_tab(&mut self, tab_id: String, _cx: &mut Context<Self>) {
        debug!("[关闭标签页] 开始关闭标签页: {}", tab_id);

        // 角色判定必须在移除 tab 状态之前: 决定后续走客户端断开还是服务端停止
        let is_client = self
            .connection_tabs
            .get(&tab_id)
            .map(|tab_state| tab_state.connection_config.is_client());

        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            tab_state.disconnect();
        }

        // 显式停止发送任务引擎(协作取消), 避免引擎句柄被 UI 克隆持有时 runner 泄漏;
        // 其后 shift_remove 丢弃 tab 状态时会再走一遍 Drop 兜底。
        if let Some(tab_state) = self.connection_tabs.get(&tab_id) {
            for entry in tab_state.send_tasks.values() {
                if let Ok(mut guard) = entry.engine.lock() {
                    if let Some(engine) = guard.as_mut() {
                        engine.stop();
                    }
                }
            }
        }

        if self.connection_tabs.shift_remove(&tab_id).is_some() {
            debug!("[关闭标签页] 移除标签页状态: {}", tab_id);
        }

        self.message_input_enter_subscriptions.remove(&tab_id);
        self.keep_last_subscriptions.remove(&tab_id);
        self.search_subscriptions.remove(&tab_id);
        self.periodic_sync_subscriptions.remove(&tab_id);
        self.mqtt_publish_subscriptions.remove(&tab_id);

        // 清理客户端连接发送器
        if self.client_write_senders.remove(&tab_id).is_some() {
            debug!("[关闭标签页] 移除客户端连接发送器: {}", tab_id);
        }

        // 清理服务端客户端连接
        if self.server_clients.remove(&tab_id).is_some() {
            debug!("[关闭标签页] 移除服务端客户端连接: {}", tab_id);
        }

        // 清理网络层计数器(避免残留条目被后续同步读取到已关闭的 tab)
        self.net_counters.remove(&tab_id);

        // 清理展示管线运行时（含密钥快照与图表序列）：序列可能保留上万个点，
        // 关闭标签页后必须释放，不能只靠进程退出
        self.pipeline_views.remove(&tab_id);

        // 清理解码器控制通道(此前仅由 Disconnected 事件分支清理, 关闭标签页不走该分支)
        self.decoder_control_senders.remove(&tab_id);
        self.server_decoder_controls.remove(&tab_id);
        // 清理 MQTT 订阅控制通道(同上, 关闭标签页不走 Disconnected 分支)
        self.mqtt_control_senders.remove(&tab_id);

        // 断开网络层: socket 与监听端口由 NetworkConnectionManager 持有, 不经过这里则
        // 端口不释放、读任务继续把消息投递给已关闭(或被重开复用同一 config.id)的 tab_id
        if let Some(is_client) = is_client {
            let network_manager_arc = self.network_manager.clone();
            let tab_id_clone = tab_id.clone();
            tokio::spawn(async move {
                let mut network_manager = network_manager_arc.lock().await;
                let result = if is_client {
                    network_manager.disconnect_client(&tab_id_clone).await
                } else {
                    network_manager.stop_server(&tab_id_clone).await
                };
                if let Err(e) = result {
                    error!(
                        "关闭标签页时断开网络连接失败: tab={}, {:?}",
                        tab_id_clone, e
                    );
                }
            });
        }

        debug!("[关闭标签页] 标签页 {} 已关闭", tab_id);
    }

    // ============== 快捷键相关方法 ==============

    /// 返回按插入顺序排列的标签页 id 列表(序号即快捷键 Ctrl+1..9 的定位)
    /// 工具箱由 Tab 栏右侧入口按钮进入，排在连接标签页之后参与循环切换
    pub fn tab_ids_in_order(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.connection_tabs.keys().cloned().collect();
        ids.push(TOOLBOX_TAB_ID.to_string());
        ids
    }

    // ============== 工具箱相关方法 ==============

    /// 工具箱入口按钮（Tab 栏右侧固定图标）：未激活则打开，已激活则关闭
    /// 关闭后回到第一个连接标签页（无连接标签页则保持空白）
    pub fn toggle_toolbox(&mut self, cx: &mut Context<Self>) {
        if self.active_tab == TOOLBOX_TAB_ID {
            self.active_tab = self
                .connection_tabs
                .keys()
                .next()
                .map(|id| id.to_string())
                .unwrap_or_default();
        } else {
            self.active_tab = TOOLBOX_TAB_ID.to_string();
        }
        cx.notify();
    }

    /// 按偏移量循环切换标签页(step>0 向后, step<0 向前)
    pub fn switch_tab(&mut self, step: isize, cx: &mut Context<Self>) {
        let ids = self.tab_ids_in_order();
        if ids.is_empty() {
            return;
        }
        let current = ids
            .iter()
            .position(|id| *id == self.active_tab)
            .unwrap_or(0);
        let len = ids.len() as isize;
        let mut next = (current as isize + step) % len;
        if next < 0 {
            next += len;
        }
        self.active_tab = ids[next as usize].clone();
        cx.notify();
    }

    /// 直接跳转到序号(从 1 计)对应的标签页, 越界或无标签时不生效
    pub fn activate_tab_by_index(&mut self, index_1_based: usize, cx: &mut Context<Self>) {
        let ids = self.tab_ids_in_order();
        if index_1_based == 0 || index_1_based > ids.len() {
            return;
        }
        self.active_tab = ids[index_1_based - 1].clone();
        cx.notify();
    }

    /// 关闭当前激活的标签页(快捷键 Ctrl+W), 复用时保留 close_tab 的清理与关闭后自动切换语义
    pub fn close_active_tab(&mut self, cx: &mut Context<Self>) {
        if self.active_tab.is_empty() {
            return;
        }
        let tab_id = self.active_tab.clone();
        self.close_tab_and_fix_active(tab_id, cx);
    }

    /// 关闭标签页并修正激活态（供标签栏 × 与 Ctrl+W 复用的统一关闭入口）
    pub fn close_tab_and_fix_active(&mut self, tab_id: String, cx: &mut Context<Self>) {
        // 工具箱为常驻标签页：不可关闭（× 与 Ctrl+W 对其无效）
        if tab_id == TOOLBOX_TAB_ID {
            return;
        }
        self.close_tab(tab_id.clone(), cx);
        // 关闭后自动切换到剩余第一个标签页；无连接标签页则保持空白（工具箱需显式点击进入）
        if self.active_tab == tab_id {
            if let Some(first_tab_id) = self.connection_tabs.keys().next() {
                self.active_tab = (*first_tab_id).to_string();
            } else {
                self.active_tab = String::new();
            }
        }
        cx.notify();
    }

    // ============== 压测相关方法 ==============

    /// 处理压测事件(由压测事件泵调用)
    /// 按 event 携带的 tab_id 路由, 而非 active_tab —— 用户切走 tab 后事件仍能投递到发起压测的 tab。
    pub fn handle_stress_event(&mut self, event: StressEvent, cx: &mut Context<Self>) {
        match event {
            StressEvent::StatsSnapshot { tab_id, stats } => {
                if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
                    tab.stress_stats = stats;
                    cx.notify();
                }
            }
            StressEvent::Finished { tab_id, report } => {
                if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
                    tab.stress_report = Some(report);
                    tab.stress_engine = None;
                    info!("[压测] 已完成，报告已存档 (tab={})", tab_id);
                    cx.notify();
                }
            }
            StressEvent::Error { tab_id, msg } => {
                if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
                    tab.record_error(msg);
                    cx.notify();
                }
            }
        }
    }

    /// 从连接配置回填压测目标(地址/端口/协议)，优先用已保存的压测配置
    pub fn build_stress_config_for_tab(&self, tab_id: &str) -> Option<StressTestConfig> {
        let tab = self.connection_tabs.get(tab_id)?;
        let (address, port, protocol) = match &tab.connection_config {
            ConnectionConfig::Client(c) => (c.server_address.clone(), c.server_port, c.protocol),
            ConnectionConfig::Server(c) => {
                // 服务端监听 0.0.0.0 时回填 127.0.0.1 作为压测目标
                let addr = if c.listen_address == "0.0.0.0" || c.listen_address.is_empty() {
                    "127.0.0.1".to_string()
                } else {
                    c.listen_address.clone()
                };
                (addr, c.listen_port, c.protocol)
            }
        };
        let mut config = self
            .storage
            .get_stress_profile(tab.connection_config.id())
            .cloned()
            .unwrap_or_else(|| StressTestConfig::for_target(address.clone(), port, protocol));
        // 确保目标地址/端口/协议与当前连接一致
        config.target_address = address;
        config.target_port = port;
        config.protocol = protocol;
        Some(config)
    }

    /// 触发本机临时端口范围检测 (异步, 不阻塞 UI)
    ///
    /// 无条件 spawn 后台检测任务, 适合以下场景:
    /// - 用户点击"重新检测"按钮时 (端口说明弹窗 / 压测配置弹窗警告行内联按钮)
    ///
    /// render 时的按需检测 (ensure_port_range_detected) 用 port_range_detected 守卫防 storm,
    /// 不会走到这里; 这里是主动触发, 绕过守卫。
    pub fn trigger_port_range_detect(&mut self, cx: &mut Context<Self>) {
        // 立即置 true, 防止 ensure_port_range_detected 在 detect 完成前重复 spawn
        self.port_range_detected = true;
        self.port_range_detecting = true;
        let weak_app = cx.entity().downgrade();
        cx.spawn(async move |_, async_app: &mut gpui_kit::AsyncApp| {
            let detected = smol::unblock(|| EphemeralPortRange::detect()).await;
            if let Some(app) = weak_app.upgrade() {
                let _ = app.update(async_app, |app: &mut NetAssistantApp, cx| {
                    app.detected_port_range = detected;
                    app.port_range_detecting = false;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// 打开压测配置弹窗(回填目标 + 已保存配置)
    pub fn open_stress_config(
        &mut self,
        tab_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let config = match self.build_stress_config_for_tab(&tab_id) {
            Some(c) => c,
            None => {
                error!("[压测] 未找到标签页: {}", tab_id);
                return;
            }
        };
        self.stress_config_dialog = Some(StressConfigDialogState::new(tab_id, config, window, cx));
        // 端口范围检测改为懒触发: 仅当用户填的并发数超过系统默认端口数时,
        // 由 render_port_warning -> ensure_port_range_detected 兜底检测。
        // 用户也可在端口说明弹窗点"重新检测"手动触发。
        // 命令式打开对话框(由 Root 管理层叠)
        open_stress_config_dialog(cx.entity().downgrade(), window, cx);
    }

    /// 打开「从文件导入」对话框
    ///
    /// 读取该标签页当前的输入模式: hex 模式按原始字节导入(隐藏编码选择),
    /// 文本模式提供 UTF-8/GBK/ANSI 三选。
    pub fn open_import_file_dialog_for_tab(
        &mut self,
        tab_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let hex_mode = self
            .connection_tabs
            .get(&tab_id)
            .map(|tab| tab.message_input_mode == "hex")
            .unwrap_or(false);
        self.import_file_dialog = Some(ImportFileDialogState::new(tab_id, hex_mode, window, cx));
        open_import_file_dialog(cx.entity().downgrade(), window, cx);
    }

    /// Hash 块头「文件」段：文件模式再点 = 重新选文件；文本模式有点且有
    /// 保留任务 = 秒恢复（缓存命中不重算）；从未选过 = 弹窗
    pub fn on_hash_file_button(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let file_mode_active = self
            .toolbox_file_hash
            .as_ref()
            .is_some_and(|job| job.active);
        if file_mode_active {
            self.pick_hash_file(window, cx);
        } else if self.toolbox_file_hash.is_some() {
            if let Some(job) = self.toolbox_file_hash.as_mut() {
                job.active = true;
            }
            cx.notify();
        } else {
            self.pick_hash_file(window, cx);
        }
    }

    /// Hash 块头「文本」段：切回文本模式，文件任务与结果缓存保留（再点「文件」秒恢复）
    pub fn hide_hash_file(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(job) = self.toolbox_file_hash.as_mut() {
            job.active = false;
        }
        cx.notify();
    }

    /// MQTT TLS：选择证书/私钥文件并回填对应输入框（取消则保持原值）
    pub fn pick_mqtt_tls_file(&mut self, kind: MqttTlsFile, cx: &mut Context<Self>) {
        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("PEM", &["pem", "crt", "cer", "key"])
                    .pick_file()
                    .await
                else {
                    return;
                };
                let path = file.path().display().to_string();
                let _ = this.update(async_cx, |app, cx| {
                    let input = match kind {
                        MqttTlsFile::Ca => app.mqtt_tls_ca_input.clone(),
                        MqttTlsFile::ClientCert => app.mqtt_tls_cert_input.clone(),
                        MqttTlsFile::ClientKey => app.mqtt_tls_key_input.clone(),
                    };
                    Self::set_input_value_synced(input, path, None, cx);
                    cx.notify();
                });
            },
        )
        .detach();
    }

    /// Hash 块：选择文件计算摘要（默认仅勾选 SHA-256，算法 chips 可加选）
    pub fn pick_hash_file(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        log::info!("[文件哈希] pick_hash_file 触发");
        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                log::info!("[文件哈希] 请求 rfd 文件对话框");
                let Some(file) = rfd::AsyncFileDialog::new().pick_file().await else {
                    log::info!("[文件哈希] rfd 返回：用户取消");
                    return; // 用户取消：保持现状
                };
                let path = file.path().to_path_buf();
                log::info!("[文件哈希] rfd 返回：{}", path.display());
                // 元数据（大小）后台线程获取
                let meta_path = path.clone();
                let meta =
                    smol::unblock(move || std::fs::metadata(&meta_path).map(|m| m.len())).await;
                let _ = this.update(async_cx, |app, cx| {
                    let (size_bytes, error) = match &meta {
                        Ok(size) => (*size, None),
                        Err(err) => (0, Some(err.to_string())),
                    };
                    let file_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.display().to_string());
                    app.toolbox_file_hash = Some(FileHashJob {
                        path,
                        file_name,
                        size_bytes,
                        generation: TOOLBOX_HASH_JOB_SEQ.fetch_add(1, Ordering::Relaxed),
                        active: true,
                        selected: vec!["sha256"],
                        done: Default::default(),
                        computing: Vec::new(),
                        error,
                    });
                    app.spawn_file_hash_compute(cx);
                    cx.notify();
                });
            },
        )
        .detach();
    }

    /// 对 selected−done 集合后台补算（256KB 固定块 · 单遍喂全部缺失算法，
    /// 磁盘只读一遍）。完成后回写缓存并通知重绘。
    fn spawn_file_hash_compute(&mut self, cx: &mut Context<Self>) {
        let Some(job) = self.toolbox_file_hash.as_mut() else {
            return;
        };
        if job.error.is_some() {
            return; // 文件不可读：error 行已展示原因，不空转
        }
        let missing: Vec<&'static str> = job
            .selected
            .iter()
            .filter(|id| !job.done.contains_key(*id) && !job.computing.contains(id))
            .copied()
            .collect();
        if missing.is_empty() {
            return;
        }
        job.computing.extend(missing.iter().copied());
        let path = job.path.clone();
        let generation = job.generation;

        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                let results = async_cx
                    .background_executor()
                    .spawn(async move { file_digest_set(&path, &missing) })
                    .await;
                let _ = this.update(async_cx, |app, cx| {
                    // 代数校验：计算期间用户换选了文件（generation 变化）则丢弃过期结果，
                    // 防止旧文件的哈希串写进新任务
                    if let Some(job) = app
                        .toolbox_file_hash
                        .as_mut()
                        .filter(|job| job.generation == generation)
                    {
                        match results {
                            Ok(list) => {
                                job.error = None;
                                for result in list {
                                    job.done.insert(result.id, result.hex);
                                }
                                job.computing.retain(|id| !job.done.contains_key(id));
                            }
                            Err(err) => {
                                job.error = Some(err.to_string());
                                job.computing.clear();
                            }
                        }
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    /// 勾选/取消算法。取消仅影响展示（缓存不删，重新勾选零成本）；
    /// 勾选触发缺失项补算。行序固定按 FILE_HASH_ALGOS 顺序。
    pub fn toggle_hash_algo(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let Some(job) = self.toolbox_file_hash.as_mut() else {
            return;
        };
        if let Some(pos) = job.selected.iter().position(|s| *s == id) {
            job.selected.remove(pos);
        } else {
            job.selected.push(id);
            job.selected.sort_by_key(|sel| {
                FILE_HASH_ALGOS
                    .iter()
                    .position(|a| a.id == *sel)
                    .unwrap_or(usize::MAX)
            });
            self.spawn_file_hash_compute(cx);
        }
        cx.notify();
    }

    /// 切换随机类型：重置该类型默认长度并清空旧结果（定长类型长度输入随之禁用）
    pub fn set_random_kind(
        &mut self,
        kind: RandomKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.toolbox_random_kind == kind {
            return;
        }
        self.toolbox_random_kind = kind;
        let length = kind.default_length().to_string();
        self.toolbox_random_length_input
            .update(cx, |input, cx| input.set_value(length, window, cx));
        self.toolbox_random_result = None;
        self.toolbox_random_error = None;
        cx.notify();
    }

    /// 十六进制大写开关（仅 Hex 类型可见）
    pub fn toggle_random_uppercase(&mut self, cx: &mut Context<Self>) {
        self.toolbox_random_uppercase = !self.toolbox_random_uppercase;
        self.toolbox_random_result = None;
        self.toolbox_random_error = None;
        cx.notify();
    }

    /// 点选字符类别（数字 / 小写 / 大写 / 符号）
    pub fn toggle_random_charset_class(&mut self, class: &'static str, cx: &mut Context<Self>) {
        let charset = &mut self.toolbox_random_charset;
        match class {
            "digits" => charset.digits = !charset.digits,
            "lower" => charset.lower = !charset.lower,
            "upper" => charset.upper = !charset.upper,
            "symbols" => charset.symbols = !charset.symbols,
            _ => {}
        }
        self.toolbox_random_result = None;
        self.toolbox_random_error = None;
        cx.notify();
    }

    /// 是否排除易混淆字符
    pub fn set_random_exclude_ambiguous(&mut self, exclude: bool, cx: &mut Context<Self>) {
        self.toolbox_random_charset.exclude_ambiguous = exclude;
        self.toolbox_random_result = None;
        self.toolbox_random_error = None;
        cx.notify();
    }

    /// 应用字符集预设（随机密码 / 字母数字）
    pub fn set_random_charset(&mut self, charset: CharsetOptions, cx: &mut Context<Self>) {
        self.toolbox_random_charset = charset;
        self.toolbox_random_result = None;
        self.toolbox_random_error = None;
        cx.notify();
    }

    /// 生成随机数据：参数校验 → 后台线程生成 → 序号守卫回写快照。
    ///
    /// 结果只在点击「生成」时刷新（重绘不变），保证展示值 = 复制值；
    /// 国密密钥批量生成可能耗时，故统一走后台执行器。
    pub fn generate_random(&mut self, cx: &mut Context<Self>) {
        let length = self
            .toolbox_random_length_input
            .read(cx)
            .value()
            .to_string()
            .trim()
            .parse::<usize>()
            .unwrap_or(0);
        let count = self
            .toolbox_random_count_input
            .read(cx)
            .value()
            .to_string()
            .trim()
            .parse::<usize>()
            .unwrap_or(0);

        let params = RandomParams {
            kind: self.toolbox_random_kind,
            length,
            count,
            uppercase: self.toolbox_random_uppercase,
            charset: self.toolbox_random_charset,
        };

        if let Err(error) = params.validate() {
            self.toolbox_random_result = None;
            self.toolbox_random_error = Some(error);
            cx.notify();
            return;
        }

        self.toolbox_random_gen_seq = self.toolbox_random_gen_seq.wrapping_add(1);
        let seq = self.toolbox_random_gen_seq;
        cx.notify();

        cx.spawn(async move |this, async_cx| {
            let result = async_cx
                .background_executor()
                .spawn(async move { random::generate(&params) })
                .await;
            let _ = this.update(async_cx, |app, cx| {
                // 连续点击时只接受最后一次生成的结果
                if app.toolbox_random_gen_seq != seq {
                    return;
                }
                match result {
                    Ok(result) => {
                        app.toolbox_random_result = Some(result);
                        app.toolbox_random_error = None;
                    }
                    Err(error) => {
                        app.toolbox_random_result = None;
                        app.toolbox_random_error = Some(error);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// 对比值中 hex 字符数命中某算法 digest 长度且该算法未勾选 →
    /// 自动勾选并补算（文件模式专用：粘贴官网哈希无需手动勾选即可命中）
    pub fn ensure_hash_algo_for_compare(&mut self, cx: &mut Context<Self>) {
        let Some(job) = self.toolbox_file_hash.as_ref() else {
            return;
        };
        let hex_len = self
            .toolbox_hash_compare_input
            .read(cx)
            .value()
            .chars()
            .filter(|c| c.is_ascii_hexdigit())
            .count();
        let Some(algo) = file_hash_algo_by_hex_len(hex_len) else {
            return;
        };
        if job.selected.contains(&algo.id) || job.done.contains_key(&algo.id) {
            return;
        }
        self.toggle_hash_algo(algo.id, cx);
    }

    /// 移除文件条 → 回文本模式（文本输入与 KDF 缓存原样保留）
    pub fn clear_hash_file(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.toolbox_file_hash = None;
        cx.notify();
    }

    /// 弹出系统文件对话框并读入所选文件
    ///
    /// 读取前先用元数据判超限(避免读入超大文件), 读入后按当前编码生成预览。
    /// 对话框可能在此期间被关闭, 故仅在 `import_file_dialog` 仍存在时回写。
    pub fn pick_import_file(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        if let Some(dialog) = self.import_file_dialog.as_mut() {
            dialog.reading = true;
            dialog.error = None;
        }
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                let Some(file) = rfd::AsyncFileDialog::new().pick_file().await else {
                    // 用户取消选择: 复位读取中状态, 保留此前已选文件
                    let _ = this.update(async_cx, |app, cx| {
                        if let Some(dialog) = app.import_file_dialog.as_mut() {
                            dialog.reading = false;
                        }
                        cx.notify();
                    });
                    return;
                };
                let path = file.path().to_path_buf();

                // 元数据判超限: 避免读入超大文件
                let meta = {
                    let path = path.clone();
                    smol::unblock(move || std::fs::metadata(&path).map(|m| m.len())).await
                };
                let size = match &meta {
                    Ok(size) => *size,
                    Err(err) => {
                        let message = err.to_string();
                        let _ = this.update(async_cx, |app, cx| {
                            if let Some(dialog) = app.import_file_dialog.as_mut() {
                                dialog.set_error(&FileSourceError::ReadFailed(message));
                            }
                            cx.notify();
                        });
                        return;
                    }
                };
                if let Err(err) = validate_len(size) {
                    let _ = this.update(async_cx, |app, cx| {
                        if let Some(dialog) = app.import_file_dialog.as_mut() {
                            dialog.path = Some(path.clone());
                            dialog.size = Some(size);
                            dialog.bytes = None;
                            dialog.set_error(&err);
                        }
                        cx.notify();
                    });
                    return;
                }

                let bytes = {
                    let path = path.clone();
                    smol::unblock(move || std::fs::read(&path)).await
                };
                let _ = this.update(async_cx, |app, cx| {
                    if let Some(dialog) = app.import_file_dialog.as_mut() {
                        match bytes {
                            Ok(bytes) => dialog.set_loaded(path.clone(), size, bytes),
                            Err(err) => {
                                dialog.path = Some(path.clone());
                                dialog.size = Some(size);
                                dialog.set_error(&FileSourceError::ReadFailed(err.to_string()));
                            }
                        }
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    /// 确认导入: 把完整内容回填到发送输入框
    ///
    /// 用 `replace_all` 保留撤销历史(用户可 Ctrl+Z 恢复导入前的草稿);
    /// 内容由缓存字节按当前编码重新生成, 与预览一致但为完整内容。
    pub fn confirm_import_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.import_file_dialog.as_ref() else {
            return;
        };
        let Some(text) = dialog.full_text() else {
            return;
        };
        let tab_id = dialog.tab_id.clone();
        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            if let Some(input) = tab_state.message_input.as_ref() {
                let input = input.clone();
                input.update(cx, |input, cx| {
                    input.replace_all(text, window, cx);
                });
            }
        }
        self.import_file_dialog = None;
        cx.notify();
    }

    /// 确认导入为「逐行发送」任务: 解析行 → 构建任务配置 → 创建后台任务。
    ///
    /// `start_immediately = false` 时创建即暂停(可稍后点继续);
    /// 解析失败(全空行 / 超上限 / hex 非法行)时把错误回填到对话框, 不创建半成品任务。
    ///
    /// 返回 `true` 表示已创建任务(对话框可关闭); `false` 表示失败, 对话框需保持打开以展示错误。
    pub fn confirm_import_file_as_task(
        &mut self,
        start_immediately: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(dialog) = self.import_file_dialog.as_ref() else {
            return false;
        };
        let (tab_id, build_result) = (
            dialog.tab_id.clone(),
            dialog.build_send_config(cx, start_immediately),
        );
        match build_result {
            Ok(config) => {
                self.import_file_dialog = None;
                self.create_send_task(tab_id, config, cx);
                true
            }
            Err(message) => {
                if let Some(dialog) = self.import_file_dialog.as_mut() {
                    dialog.error = Some(message);
                }
                cx.notify();
                false
            }
        }
    }

    /// 启动压测
    pub fn start_stress(
        &mut self,
        tab_id: String,
        config: StressTestConfig,
        cx: &mut Context<Self>,
    ) {
        let sender = match &self.stress_event_sender {
            Some(s) => s.clone(),
            None => {
                error!("[压测] 事件通道未初始化");
                return;
            }
        };

        // 持久化压测配置(按 connection_id)
        let connection_id = self
            .connection_tabs
            .get(&tab_id)
            .map(|t| t.connection_config.id().to_string())
            .unwrap_or_default();
        if !connection_id.is_empty() {
            self.storage
                .save_stress_profile(&connection_id, config.clone());
        }

        // 把「继承连接设置」解析为具体结尾字符: 取该连接当前的运行期 send_trailer
        let resolved_trailer = self
            .connection_tabs
            .get(&tab_id)
            .map(|t| config.trailer.resolve(t.send_trailer_setting.get()))
            .unwrap_or(TrailerKind::None);

        if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
            // 若已有引擎在运行，先停止
            if let Some(engine_arc) = &tab.stress_engine {
                if let Ok(mut guard) = engine_arc.lock() {
                    if let Some(mut engine) = guard.take() {
                        engine.stop();
                    }
                }
            }
            // 重置状态
            tab.stress_stats = StressStats::default();
            tab.stress_report = None;
            tab.error_message = None;
            tab.stress_config_snapshot = Some(config.clone());
            tab.view_mode = TabViewMode::Stress;

            // 启动引擎
            let engine = StressTestEngine::start(config, resolved_trailer, tab_id.clone(), sender);
            tab.stress_engine = Some(Arc::new(Mutex::new(Some(engine))));
            info!("[压测] 引擎已启动 (tab={})", tab_id);
        }

        cx.notify();
    }

    /// 停止压测
    pub fn stop_stress(&mut self, tab_id: String, cx: &mut Context<Self>) {
        if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
            if let Some(engine_arc) = &tab.stress_engine {
                if let Ok(mut guard) = engine_arc.lock() {
                    if let Some(mut engine) = guard.take() {
                        engine.stop();
                        info!("[压测] 引擎已停止 (tab={})", tab_id);
                    }
                }
            }
            // 清除外层 Option，让 UI 正确反映已停止状态
            tab.stress_engine = None;
        }
        cx.notify();
    }

    /// 导出压测 CSV 报告
    pub fn export_stress_report(&mut self, tab_id: String, _cx: &mut Context<Self>) {
        let report = match self
            .connection_tabs
            .get(&tab_id)
            .and_then(|t| t.stress_report.clone())
        {
            Some(r) => r,
            None => {
                debug!("[压测导出] 无可导出的报告");
                return;
            }
        };

        let address_label = self
            .connection_tabs
            .get(&tab_id)
            .map(|t| t.connection_config.address_label())
            .unwrap_or_else(|| "stress".to_string());
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let default_filename = format!("{}_stress_{}.csv", address_label, timestamp);

        tokio::spawn(async move {
            let file_path = rfd::AsyncFileDialog::new()
                .set_file_name(&default_filename)
                .add_filter(t!("app_ui.filter_csv").to_string(), &["csv"])
                .save_file()
                .await;

            if let Some(file_path) = file_path {
                let path = file_path.path();
                let content = crate::stress::report::format_stress_csv(&report);
                match std::fs::write(path, content) {
                    Ok(_) => debug!("[压测导出] 报告已导出到: {:?}", path),
                    Err(e) => error!("[压测导出] 写入文件失败: {:?}", e),
                }
            }
        });
    }

    /// 切换 Tab 视图模式(调试/压测)
    pub fn switch_tab_view_mode(
        &mut self,
        tab_id: String,
        view_mode: TabViewMode,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
            tab.view_mode = view_mode;
            cx.notify();
        }
    }

    pub fn disconnect_client(&mut self, tab_id: String, cx: &mut Context<Self>) {
        let sender = self.connection_event_sender.clone();
        let tab_id_clone = tab_id.clone();
        let network_manager_arc = self.network_manager.clone();

        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            tab_state.disconnect();
        }

        cx.notify();
        tokio::spawn(async move {
            // 断开网络连接
            let mut network_manager = network_manager_arc.lock().await;
            if let Err(e) = network_manager.disconnect_client(&tab_id_clone).await {
                error!("断开客户端连接失败: {:?}", e);
            }

            // 发送断开连接事件
            if let Some(sender) = sender {
                let _ = sender.try_send(ConnectionEvent::Disconnected(tab_id_clone));
            }
        });
    }

    /// 服务端断开连接
    pub fn disconnect_server(&mut self, tab_id: String, cx: &mut Context<Self>) {
        let sender = self.connection_event_sender.clone();
        let tab_id_clone = tab_id.clone();
        let network_manager_arc = self.network_manager.clone();

        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            tab_state.disconnect();
        }

        self.server_clients.remove(&tab_id);

        cx.notify();
        tokio::spawn(async move {
            let mut network_manager = network_manager_arc.lock().await;
            if let Err(e) = network_manager.stop_server(&tab_id_clone).await {
                error!("停止服务器失败: {:?}", e);
            }

            if let Some(sender) = sender {
                let _ = sender.try_send(ConnectionEvent::Disconnected(tab_id_clone));
            }
        });
    }

    /// 客户端连接到服务端
    pub fn connect_to_server(&mut self, tab_id: String) {
        if let Some(tab_state) = self.connection_tabs.get(&tab_id) {
            let client_config = if let ConnectionConfig::Client(client_config) =
                tab_state.connection_config.clone()
            {
                client_config
            } else {
                return;
            };

            let network_manager_arc = self.network_manager.clone();
            let client_config_clone = client_config.clone();
            let connection_event_sender_clone = self.connection_event_sender.clone();
            let tab_id_for_error = tab_id.clone();
            // 每 tab 一份网络层精确计数器: 重复连接时复用(计数在断开后仍累计需由 UI 层在断开时置零处理)
            let counters = self.net_counters.entry(tab_id.clone()).or_default().clone();
            // 运行期结尾追加设置: clone 共享同一 Arc, 下拉改动对已建立连接即时生效
            let trailer = tab_state.send_trailer_setting.clone();

            tokio::spawn(async move {
                let mut network_manager = network_manager_arc.lock().await;
                if let Err(e) = network_manager
                    .create_and_connect_client_with_counters(
                        &client_config_clone,
                        connection_event_sender_clone.clone(),
                        Some(counters),
                        trailer,
                    )
                    .await
                {
                    error!("客户端连接失败: {:?}", e);
                    // 复位乐观设置的连接状态并在 UI 提示(如目标端口不可达/连接被拒绝)
                    if let Some(sender) = &connection_event_sender_clone {
                        let _ = sender.try_send(ConnectionEvent::Error(
                            tab_id_for_error,
                            tr("app_error.connect_failed", &[("error", e.to_string())]),
                        ));
                    }
                }
            });
        }
    }

    /// 服务端启动
    pub fn start_server(&mut self, tab_id: String, _cx: &mut Context<Self>) {
        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            // 立即更新UI状态为正在启动
            tab_state.is_connected = true;
            tab_state.connection_status = ConnectionStatus::Connecting;

            if let ConnectionConfig::Server(server_config) = &tab_state.connection_config {
                let network_manager_arc = self.network_manager.clone();
                let server_config_clone = server_config.clone();
                let connection_event_sender_clone = self.connection_event_sender.clone();
                let tab_id_for_error = tab_id.clone();
                // 每 tab 一份网络层精确计数器
                let counters = self.net_counters.entry(tab_id.clone()).or_default().clone();
                // 运行期结尾追加设置: clone 共享同一 Arc, 下拉改动对已建立连接即时生效
                let trailer = tab_state.send_trailer_setting.clone();

                tokio::spawn(async move {
                    let mut network_manager = network_manager_arc.lock().await;
                    if let Err(e) = network_manager
                        .create_and_start_server_with_counters(
                            &server_config_clone,
                            connection_event_sender_clone.clone(),
                            Some(counters),
                            trailer,
                        )
                        .await
                    {
                        error!("服务端启动失败: {:?}", e);
                        // 复位乐观设置的连接状态并在 UI 提示(如端口被其他实例/进程占用)
                        if let Some(sender) = &connection_event_sender_clone {
                            let _ = sender.try_send(ConnectionEvent::Error(
                                tab_id_for_error,
                                tr("app_error.start_failed", &[("error", e.to_string())]),
                            ));
                        }
                    }
                });
            }
        }
    }

    /// 当前 tab 手动发送被阻塞的原因；`None` 表示可发送。
    ///
    /// 发送按钮禁用态、Ctrl+Enter 门控与 `send_message_from_tab` 入口守卫共用此口径：
    /// - 客户端：看 `is_connected`；连接中（如 MQTT 等待 CONNACK）单独区分。
    /// - 服务端：监听中但无已连接客户端也视为不可发送（与既有 `can_send` 判定一致）。
    pub fn manual_send_block_reason(&self, tab_id: &str) -> Option<ManualSendBlock> {
        let Some(tab_state) = self.connection_tabs.get(tab_id) else {
            return Some(ManualSendBlock::NotConnected);
        };
        if tab_state.connection_config.is_client() {
            if tab_state.is_connected {
                None
            } else if tab_state.connection_status == ConnectionStatus::Connecting {
                Some(ManualSendBlock::Connecting)
            } else {
                Some(ManualSendBlock::NotConnected)
            }
        } else if self
            .server_clients
            .get(tab_id)
            .is_some_and(|clients| !clients.is_empty())
        {
            None
        } else {
            Some(ManualSendBlock::NoClients)
        }
    }

    /// 从指定标签页的消息输入框读取内容并发送，供"发送按钮"和"Ctrl+Enter 快捷键"共用。
    /// 逻辑与原先发送按钮的 on_mouse_down 闭包保持一致（含 hex 校验、连接状态校验、
    /// 自动清空、周期发送、错误提示）。
    pub fn send_message_from_tab(
        &mut self,
        tab_id: &str,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) {
        if !self.connection_tabs.contains_key(tab_id) {
            error!("[发送] 发送失败: 标签页不存在");
            return;
        }
        if self.manual_send_block_reason(tab_id).is_some() {
            debug!("[发送] 连接未就绪或无客户端连接，忽略本次发送: {}", tab_id);
            return;
        }
        // 首先获取所有需要的值，避免后续的借用冲突
        let mut message_input_clone = None;
        let mut content = String::new();
        let mut tab_message_input_mode = String::new();
        let mut auto_clear_input = false;
        let mut periodic_send_enabled = false;
        let mut connection_config = None;
        let mut interval_ms: u64 = 1000;
        let mut message_seq: Option<Arc<AtomicU64>> = None;

        // 获取当前标签页的状态
        if let Some(tab_state) = self.connection_tabs.get_mut(tab_id) {
            // 获取消息输入内容
            if let Some(message_input) = &tab_state.message_input {
                content = message_input.read(cx).text().to_string();
                message_input_clone = Some(message_input.clone());

                // 读取周期发送间隔值
                let interval_str =
                    if let Some(periodic_interval_input) = &tab_state.periodic_interval_input {
                        periodic_interval_input.read(cx).text().to_string()
                    } else {
                        "1000".to_string()
                    };
                interval_ms = interval_str.parse::<u32>().map(u64::from).unwrap_or(1000);

                // 存储其他需要的值
                tab_message_input_mode = tab_state.message_input_mode.clone();
                auto_clear_input = tab_state.auto_clear_input;
                periodic_send_enabled = tab_state.periodic_send_enabled;
                connection_config = Some(tab_state.connection_config.clone());
                message_seq = Some(tab_state.message_seq.clone());

                // 在发送前再次验证十六进制输入是否有效
                let is_hex_valid = if tab_message_input_mode == "hex" {
                    let hex_content = message_input.read(cx).text().to_string();
                    crate::utils::hex::validate_hex_input(&hex_content)
                } else {
                    true
                };
                if !is_hex_valid {
                    debug!("[发送] 十六进制输入格式错误，不发送");
                    return;
                }
            }
        } else {
            // Tab not found
            error!("[发送] 发送失败: 标签页不存在");
            return;
        }

        // 检查消息内容是否为空
        if content.trim().is_empty() {
            debug!("[发送] 消息内容为空，不发送");
            return;
        }

        // 确保获取到了所有必要的值
        if let Some(connection_config) = connection_config {
            // Check connection status before sending
            let can_send = self.manual_send_block_reason(tab_id).is_none();

            if can_send {
                // 发送时替换变量：输入框始终保留模板原文，替换只发生在本次发送的载荷上。
                // 无 `${` 时全链路短路，行为与升级前完全一致。
                let is_hex_mode = tab_message_input_mode == "hex";
                let rendered = if content.contains("${") {
                    let compiled = crate::utils::message_vars::CompiledTemplate::new(&content);
                    let seq = if compiled.needs_seq() {
                        message_seq
                            .as_ref()
                            .map(|s| s.fetch_add(1, Ordering::Relaxed))
                    } else {
                        None
                    };
                    let ctx = crate::utils::message_vars::RenderContext::common(seq);
                    let mut out = String::with_capacity(compiled.template_len() + 32);
                    compiled.render(&ctx, is_hex_mode, &mut out);
                    out
                } else {
                    content.clone()
                };

                // MQTT 发布元数据: 读取发送区 topic/QoS; 校验 topic 非空且不含通配符
                // (规划 §十一 边界: 发布 topic 含 +/# → UI 拦截; 为空 → UI 拦截)。
                // 校验失败写入发送块内红字, 不发网络层。
                let mqtt_meta = if connection_config.protocol() == ConnectionType::Mqtt {
                    let (topic, qos, retain) = match self.connection_tabs.get(tab_id) {
                        Some(t) => (
                            t.mqtt_publish_topic_input
                                .read(cx)
                                .value()
                                .trim()
                                .to_string(),
                            t.mqtt_publish_qos,
                            t.mqtt_publish_retain,
                        ),
                        None => (String::new(), Qos::AtMostOnce, false),
                    };
                    let invalid = if topic.is_empty() {
                        Some(t!("connection_tab.mqtt_publish_topic_empty").to_string())
                    } else if topic.contains('+') || topic.contains('#') {
                        Some(t!("connection_tab.mqtt_publish_topic_invalid").to_string())
                    } else {
                        None
                    };
                    if let Some(err) = invalid {
                        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                            tab.mqtt_publish_error = Some(err);
                        }
                        cx.notify();
                        return;
                    }
                    if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                        tab.mqtt_publish_error = None;
                    }
                    Some(MqttPublishMeta { topic, qos, retain })
                } else {
                    None
                };

                // 发送消息
                if is_hex_mode {
                    let bytes = crate::utils::hex::hex_to_bytes(&rendered);
                    self.send_message_bytes(
                        tab_id.to_string(),
                        bytes,
                        rendered.clone(),
                        mqtt_meta.clone(),
                    );
                } else {
                    self.send_message(tab_id.to_string(), rendered.clone(), mqtt_meta.clone());
                }

                // 手动发送成功: 记录 MQTT 发布历史(topic+QoS+retain 三元组), 按连接隔离.
                // 定点/定时任务/逐行发送不记录(规划 D3); topic 已在上面校验非空且无通配符(规划 D5)。
                if let Some(meta) = &mqtt_meta {
                    self.storage.push_mqtt_topic_history(
                        tab_id,
                        MqttTopicHistoryEntry {
                            topic: meta.topic.clone(),
                            qos: meta.qos as u8,
                            retain: meta.retain,
                        },
                    );
                }

                // Clear input ONLY on successful send initiation and if auto_clear_input is true
                if auto_clear_input {
                    if let Some(message_input) = message_input_clone {
                        message_input.update(cx, |input: &mut EditorState, cx| {
                            input.set_value("", window, cx);
                        });
                    }
                }

                // 启动周期发送（如果启用）: 迁移到 send_task 引擎(hidden), 实时读取发送框内容/间隔
                if periodic_send_enabled {
                    let tab_id_periodic = tab_id.to_string();
                    let (interval, source) = {
                        let Some(tab_state) = self.connection_tabs.get(&tab_id_periodic) else {
                            return;
                        };
                        // 间隔句柄写入当前输入值; 载荷兜底写入当前内容(订阅已在 Change 时同步)
                        tab_state.periodic_interval_handle.set(interval_ms);
                        tab_state.periodic_source.set_content(content.clone());
                        tab_state
                            .periodic_source
                            .set_hex_mode(tab_message_input_mode == "hex");
                        // MQTT: 周期发送跟随发送区当前 topic/QoS(规划 D-8); 非 MQTT 为 None
                        tab_state.periodic_source.set_mqtt_meta(mqtt_meta.clone());
                        (
                            tab_state.periodic_interval_handle.clone(),
                            tab_state.periodic_source.clone(),
                        )
                    };
                    self.start_periodic_task(tab_id_periodic, interval, source, cx);
                }

                // 清除错误消息
                if let Some(tab_state) = self.connection_tabs.get_mut(tab_id) {
                    tab_state.error_message = None;
                }
            } else {
                // Send failed due to connection issue
                warn!("[发送] 发送失败: 连接未建立或无客户端连接");
                if let Some(tab_state) = self.connection_tabs.get_mut(tab_id) {
                    tab_state.error_message = Some(if connection_config.is_client() {
                        // MQTT 的 TCP 握手与 CONNACK 由网络层异步完成: 连接发起后到 CONNACK
                        // 到达前 is_connected 仍为 false, 消息不会发出。此处明确提示「连接中」
                        // 而非「连接未建立」, 避免用户刚点连接就被告知未连接、以为点击无效。
                        if connection_config.protocol() == ConnectionType::Mqtt
                            && tab_state.connection_status == ConnectionStatus::Connecting
                        {
                            t!("app_ui.mqtt_connecting_wait").to_string()
                        } else {
                            t!("app_ui.send_not_connected").to_string()
                        }
                    } else {
                        t!("connection_tab.error_no_client_connections").to_string()
                    });
                }
                cx.notify();
                // DO NOT clear input on connection failure
            }
        }
    }

    /// 「插入变量」浮层点击某变量后，将其插入到当前目标输入框的光标处。
    ///
    /// 目标由 `ConnectionTabState::variable_picker_target` 决定（普通消息框 / 自动回复框）。
    /// 插入的是变量占位符原文，输入框保留模板，替换只发生在发送瞬间。
    pub fn insert_message_variable(
        &mut self,
        tab_id: &str,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = self
            .connection_tabs
            .get(tab_id)
            .and_then(|s| s.variable_picker_target);

        match target {
            Some(crate::ui::dialog::variable_picker::VariablePickerTarget::Message) => {
                if let Some(input) = self
                    .connection_tabs
                    .get(tab_id)
                    .and_then(|s| s.message_input.clone())
                {
                    input.update(cx, |input, cx| input.insert(text.to_string(), window, cx));
                }
            }
            None => {}
        }

        // 插入后收起浮层
        if let Some(tab_state) = self.connection_tabs.get_mut(tab_id) {
            tab_state.variable_picker_target = None;
        }
        cx.notify();
    }

    pub fn send_message(
        &mut self,
        tab_id: String,
        content: String,
        mqtt_meta: Option<MqttPublishMeta>,
    ) {
        debug!(
            "[send_message] 开始，tab_id: {}, content: '{}'",
            tab_id, content
        );
        self.send_dispatch_with_errors(tab_id, content.into_bytes(), mqtt_meta);
    }

    pub fn send_message_bytes(
        &mut self,
        tab_id: String,
        bytes: Vec<u8>,
        hex_input: String,
        mqtt_meta: Option<MqttPublishMeta>,
    ) {
        debug!(
            "[send_message_bytes] 开始，tab_id: {}, bytes: {:?}, hex_input: '{}'",
            tab_id, bytes, hex_input
        );
        self.send_dispatch_with_errors(tab_id, bytes, mqtt_meta);
    }

    /// 发送一条消息到 tab 的目标(客户端 / 服务端定向 / 服务端广播), 并回传 Sent 簿记事件。
    ///
    /// 抽取自原 `send_message` / `send_message_bytes` 的重复逻辑:
    /// 「目标解析 + try_send 投递 + 造 Sent 消息回传」三步。
    /// 「投递到写通道」与「Sent 消息簿记」必须分两步: 前者是唯一数据通道(网络层负责
    /// 编码 + 结尾追加 + write_all + 计数), 后者走既有 16ms 事件泵(消息列表 + 日志)。
    fn dispatch_send(
        &self,
        tab_id: &str,
        bytes: Vec<u8>,
        mqtt_meta: Option<MqttPublishMeta>,
    ) -> Result<(), SendDispatchError> {
        let tab_state = self
            .connection_tabs
            .get(tab_id)
            .ok_or(SendDispatchError::NoTab)?;
        if !tab_state.is_connected {
            return Err(SendDispatchError::NotConnected);
        }
        let message_type = if tab_state.message_input_mode == "text" {
            MessageType::Text
        } else {
            MessageType::Hex
        };
        let is_client = tab_state.connection_config.is_client();
        let selected_client = tab_state.selected_client;
        let sender = self.connection_event_sender.clone();

        if is_client {
            let write_sender = self
                .client_write_senders
                .get(tab_id)
                .ok_or(SendDispatchError::ClientWriteUnavailable)?;
            // `inherit` = 由连接级 trailer 设置决定是否追加结尾（与升级前一致）;
            // MQTT 发布携带 topic/QoS 元数据, 走 `inherit_mqtt`(不追加 trailer, 规划 D-2/D-7)
            let wire = match &mqtt_meta {
                Some(meta) => WireMessage::inherit_mqtt(bytes.clone(), meta.clone()),
                None => WireMessage::inherit(bytes.clone()),
            };
            if write_sender.try_send(wire).is_err() {
                return Err(SendDispatchError::SendFailed);
            }
            if let Some(sender) = sender {
                // MQTT 发布: Sent 消息带上 topic/retain, 供消息列表 topic pill 展示
                let message = Message::new(MessageDirection::Sent, bytes, message_type)
                    .with_transport(
                        mqtt_meta.as_ref().map(|m| m.topic.clone()),
                        mqtt_meta.as_ref().is_some_and(|m| m.retain),
                    );
                let _ = sender.try_send(ConnectionEvent::MessageReceived(
                    tab_id.to_string(),
                    message,
                ));
            }
            return Ok(());
        }

        // 服务端模式: 根据 selected_client 决定定向发送还是广播
        let Some(clients) = self.server_clients.get(tab_id) else {
            warn!("[发送] 服务器客户端映射不可用");
            return Ok(());
        };
        if clients.is_empty() {
            // 服务端没有客户端连接，不应标记整个服务端为错误
            warn!("[发送] 没有可用的客户端连接");
            return Ok(());
        }
        if let Some(target_addr) = selected_client {
            let Some(write_sender) = clients.get(&target_addr) else {
                warn!("[发送] 客户端 {} 不存在或已断开", target_addr);
                return Ok(());
            };
            if write_sender
                .try_send(WireMessage::inherit(bytes.clone()))
                .is_err()
            {
                // 单个客户端发送失败不应影响整个服务端，仅记录日志
                // TCP/UDP 层会通过 ServerClientDisconnected 事件清理该客户端
                warn!(
                    "[发送] 发送给客户端 {} 失败（客户端可能已断开）",
                    target_addr
                );
                return Ok(());
            }
            if let Some(sender) = sender {
                let message = Message::new(MessageDirection::Sent, bytes, message_type)
                    .with_source(target_addr.to_string());
                let _ = sender.try_send(ConnectionEvent::MessageReceived(
                    tab_id.to_string(),
                    message,
                ));
            }
            return Ok(());
        }

        // 广播给所有客户端（并行发送）
        //
        // 先把 (addr, sender) 快照 clone 出来再 spawn：`tokio::spawn` 要求 'static，
        // 在闭包里直接引用 `self.server_clients` 会让借用逃逸出方法体。
        let broadcast_targets: Vec<(SocketAddr, Sender<WireMessage>)> =
            clients.iter().map(|(a, s)| (*a, s.clone())).collect();
        let bytes_arc = Arc::new(bytes.clone());
        for (addr, sender_clone) in broadcast_targets {
            let bytes_clone = bytes_arc.clone();
            let addr_str = addr.to_string();
            tokio::spawn(async move {
                // UDP 服务端需要显式目标地址；TCP 的发送任务天然绑定在一条 socket 上
                let wire = WireMessage::inherit_to((*bytes_clone).clone(), addr);
                if sender_clone.send(wire).await.is_err() {
                    error!("[发送] 广播发送给客户端 {} 失败", addr_str);
                }
            });
        }
        if let Some(sender) = sender {
            let message = Message::new(MessageDirection::Sent, bytes, message_type);
            let _ = sender.try_send(ConnectionEvent::MessageReceived(
                tab_id.to_string(),
                message,
            ));
        }
        Ok(())
    }

    /// 发送入口: 投递失败时回传既有错误事件(手动发送 / 周期发送共用)。
    fn send_dispatch_with_errors(
        &self,
        tab_id: String,
        bytes: Vec<u8>,
        mqtt_meta: Option<MqttPublishMeta>,
    ) {
        match self.dispatch_send(&tab_id, bytes, mqtt_meta) {
            Ok(()) => {}
            Err(SendDispatchError::NoTab) => {
                error!("[发送] 未找到标签页: {}", tab_id);
            }
            Err(SendDispatchError::NotConnected) => {
                if let Some(sender) = self.connection_event_sender.clone() {
                    let _ = sender.try_send(ConnectionEvent::Error(
                        tab_id,
                        t!("app_ui.send_not_connected").to_string(),
                    ));
                }
            }
            Err(SendDispatchError::ClientWriteUnavailable) => {
                error!("[发送] 客户端写入发送器不可用");
                if let Some(sender) = self.connection_event_sender.clone() {
                    let _ = sender.try_send(ConnectionEvent::Error(
                        tab_id,
                        t!("app_ui.send_client_write_unavailable").to_string(),
                    ));
                }
            }
            Err(SendDispatchError::SendFailed) => {
                error!("[发送] 无法发送消息到服务器");
                if let Some(sender) = self.connection_event_sender.clone() {
                    let _ = sender.try_send(ConnectionEvent::Error(
                        tab_id,
                        t!("app_ui.send_failed").to_string(),
                    ));
                }
            }
        }
    }

    // ===== 发送任务(逐行发送) =====

    /// 该 tab 当前的发送任务目标快照(无可用目标时返回 None)。
    ///
    /// - 客户端: 连接写通道(就绪即视为可用)
    /// - 服务端: `selected_client` 定向 = 单元素; 否则 = 全部客户端; 无客户端 → None
    fn task_target_snapshot(&self, tab_id: &str) -> Option<TaskTarget> {
        let tab_state = self.connection_tabs.get(tab_id)?;
        if tab_state.connection_config.is_client() {
            let sender = self.client_write_senders.get(tab_id)?.clone();
            return Some(TaskTarget::Client(sender));
        }
        let clients = self.server_clients.get(tab_id)?;
        let list: Vec<(SocketAddr, Sender<WireMessage>)> = match tab_state.selected_client {
            Some(addr) => clients
                .get(&addr)
                .map(|s| vec![(addr, s.clone())])
                .unwrap_or_default(),
            None => clients.iter().map(|(a, s)| (*a, s.clone())).collect(),
        };
        if list.is_empty() {
            return None;
        }
        Some(TaskTarget::ServerClients(list))
    }

    /// 把该 tab 的目标快照推送给其全部发送任务。
    ///
    /// 写通道会因重连而失效: 必须在 `ClientWriteSenderReady` / `ServerClientConnected` /
    /// `ServerClientDisconnected` 等挂点刷新, 否则重连后任务静默失败。
    fn refresh_send_task_targets(&self, tab_id: &str) {
        let snapshot = match self.task_target_snapshot(tab_id) {
            Some(snapshot) => snapshot,
            // 目标彻底不可用(未连接 / 服务端已无客户端): 推一个「空目标」而不是直接返回。
            // 否则引擎会保留已失效的旧目标: 服务端模式下每条 try_send 都失败却仍推进进度,
            // 任务「静默空转」跑到结束, 用户误以为已发送成功。
            None => {
                let is_client = self
                    .connection_tabs
                    .get(tab_id)
                    .map(|s| s.connection_config.is_client())
                    .unwrap_or(true);
                if is_client {
                    let (tx, rx) = smol_unbounded::<WireMessage>();
                    drop(rx);
                    TaskTarget::Client(tx)
                } else {
                    TaskTarget::ServerClients(Vec::new())
                }
            }
        };
        let Some(tab_state) = self.connection_tabs.get(tab_id) else {
            return;
        };
        for entry in tab_state.send_tasks.values() {
            if let Ok(guard) = entry.engine.lock() {
                if let Some(engine) = guard.as_ref() {
                    engine.set_target(snapshot.clone());
                }
            }
        }
    }

    /// 暂停该 tab 的全部发送任务(附原因), 保留任务以便重连后继续。
    fn pause_tab_send_tasks(&self, tab_id: &str, reason: Option<String>) {
        let Some(tab_state) = self.connection_tabs.get(tab_id) else {
            return;
        };
        for entry in tab_state.send_tasks.values() {
            if let Ok(guard) = entry.engine.lock() {
                if let Some(engine) = guard.as_ref() {
                    engine.pause(reason.clone());
                }
            }
        }
    }

    /// 创建一个逐行发送任务(任务项由导入对话框解析好并放进 `SendTaskConfig`)。
    ///
    /// 无可用目标(未连接 / 服务端暂无客户端)时创建即暂停, 待连接挂点刷新目标后由用户「继续」。
    pub fn create_send_task(
        &mut self,
        tab_id: String,
        config: SendTaskConfig,
        cx: &mut Context<Self>,
    ) {
        let task_id = config.id.clone();
        let start_immediately = config.start_immediately;
        let config = Arc::new(config);

        let Some(events) = self.connection_event_sender.clone() else {
            warn!("[发送任务] 事件通道不可用, 无法创建任务");
            return;
        };

        let snapshot = self.task_target_snapshot(&tab_id);
        let has_target = snapshot.is_some();
        // 占位目标: 无可用的写通道时给一个已关闭的通道, 引擎不会误发
        let target = snapshot.unwrap_or_else(|| {
            let (tx, rx) = smol_unbounded::<WireMessage>();
            drop(rx);
            TaskTarget::Client(tx)
        });

        let seq = self
            .connection_tabs
            .get(&tab_id)
            .map(|s| s.message_seq.clone())
            .unwrap_or_else(|| Arc::new(AtomicU64::new(0)));

        let mut state = SendTaskState::new(config.clone());
        let pause_reason = if has_target {
            None
        } else {
            Some(t!("send_task.reason_not_connected").to_string())
        };
        if pause_reason.is_some() || !start_immediately {
            state.status = TaskStatus::Paused;
            state.pause_reason = pause_reason.clone();
        }

        // 本 tab 共享的 MQTT 发布元数据 cell(规划 D-C): 传给引擎作为 topic/QoS/retain 兜底真源
        let meta_cell = self
            .connection_tabs
            .get(&tab_id)
            .map(|s| s.mqtt_publish_meta_cell.clone())
            .unwrap_or_else(|| Arc::new(RwLock::new(None)));
        let engine = SendTaskEngine::start(config, tab_id.clone(), target, events, seq, meta_cell);
        if state.status == TaskStatus::Paused {
            engine.pause(pause_reason);
        }

        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            tab_state.send_tasks.insert(
                task_id,
                SendTaskEntry {
                    engine: Arc::new(Mutex::new(Some(engine))),
                    state,
                },
            );
        }
        cx.notify();
    }

    /// 暂停单个发送任务(不影响该 tab 的其他任务)。
    pub fn pause_send_task(
        &mut self,
        tab_id: &str,
        task_id: &str,
        reason: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab_state) = self.connection_tabs.get(tab_id) {
            if let Some(entry) = tab_state.send_tasks.get(task_id) {
                if let Ok(guard) = entry.engine.lock() {
                    if let Some(engine) = guard.as_ref() {
                        engine.pause(reason);
                    }
                }
            }
        }
        cx.notify();
    }

    /// 继续单个发送任务; 无可用目标时保持暂停并附「未连接」原因。
    pub fn resume_send_task(&mut self, tab_id: &str, task_id: &str, cx: &mut Context<Self>) {
        self.refresh_send_task_targets(tab_id);
        let has_target = self.task_target_snapshot(tab_id).is_some();
        let reason = if has_target {
            None
        } else {
            Some(t!("send_task.reason_not_connected").to_string())
        };
        if let Some(tab_state) = self.connection_tabs.get(tab_id) {
            if let Some(entry) = tab_state.send_tasks.get(task_id) {
                if let Ok(guard) = entry.engine.lock() {
                    if let Some(engine) = guard.as_ref() {
                        if has_target {
                            engine.resume();
                        } else {
                            engine.pause(reason);
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    /// 停止单个发送任务(引擎协作取消, 结束后上报 `TaskFinished(Stopped)`).
    pub fn stop_send_task(&mut self, tab_id: &str, task_id: &str, cx: &mut Context<Self>) {
        if let Some(tab_state) = self.connection_tabs.get(tab_id) {
            if let Some(entry) = tab_state.send_tasks.get(task_id) {
                if let Ok(mut guard) = entry.engine.lock() {
                    if let Some(engine) = guard.as_mut() {
                        engine.stop();
                    }
                }
            }
        }
        cx.notify();
    }

    /// 删除单个发送任务(先停止再移除; 同时收起其行清单展开态)。
    pub fn delete_send_task(&mut self, tab_id: &str, task_id: &str, cx: &mut Context<Self>) {
        if let Some(tab_state) = self.connection_tabs.get_mut(tab_id) {
            if let Some(entry) = tab_state.send_tasks.shift_remove(task_id) {
                if let Ok(mut guard) = entry.engine.lock() {
                    if let Some(engine) = guard.as_mut() {
                        engine.stop();
                    }
                }
            }
            if tab_state.send_task_expanded.as_deref() == Some(task_id) {
                tab_state.send_task_expanded = None;
            }
        }
        cx.notify();
    }

    /// 向UDP服务端手动添加客户端地址
    pub fn add_client_to_server(
        &mut self,
        tab_id: String,
        addr_str: String,
        cx: &mut Context<Self>,
    ) {
        let addr: std::net::SocketAddr = match addr_str.parse() {
            Ok(a) => a,
            Err(_) => {
                error!("[add_client_to_server] 无效的地址格式: {}", addr_str);
                if let Some(sender) = &self.connection_event_sender {
                    let _ = sender.try_send(ConnectionEvent::Error(
                        tab_id,
                        t!("app_ui.invalid_address_format", addr = addr_str).to_string(),
                    ));
                }
                return;
            }
        };

        let manager = self.network_manager.clone();
        let event_sender = self.connection_event_sender.clone();

        tokio::spawn(async move {
            let mgr = manager.lock().await;
            match mgr.add_udp_client(&tab_id, addr).await {
                Ok(_) => {
                    info!("[add_client_to_server] 成功添加客户端: {}", addr);
                }
                Err(e) => {
                    error!("[add_client_to_server] 添加客户端失败: {}", e);
                    if let Some(sender) = &event_sender {
                        let _ = sender.try_send(ConnectionEvent::Error(
                            tab_id,
                            t!("app_ui.add_client_failed", error = e).to_string(),
                        ));
                    }
                }
            }
        });

        cx.notify();
    }

    /// 导出指定标签页的通信记录
    pub fn export_messages(&mut self, tab_id: String, _cx: &mut Context<Self>) {
        // 获取消息列表的克隆，避免长期借用
        let messages = match self.connection_tabs.get(&tab_id) {
            Some(tab_state) => tab_state.message_list.messages.clone(),
            None => {
                error!("[导出] 未找到标签页: {}", tab_id);
                return;
            }
        };

        if messages.is_empty() {
            debug!("[导出] 没有可导出的消息记录");
            return;
        }

        // 获取连接地址标识用于默认文件名（如 TCP_127.0.0.1_8080）
        let address_label = self
            .connection_tabs
            .get(&tab_id)
            .map(|t| t.connection_config.address_label())
            .unwrap_or_else(|| "export".to_string());

        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let default_filename = format!("{}_{}.txt", address_label, timestamp);

        // 在异步任务中弹出文件对话框并保存
        tokio::spawn(async move {
            let file_path = rfd::AsyncFileDialog::new()
                .set_file_name(&default_filename)
                .add_filter(t!("app_ui.filter_text").to_string(), &["txt"])
                .add_filter(t!("app_ui.filter_json").to_string(), &["json"])
                .add_filter(t!("app_ui.filter_csv").to_string(), &["csv"])
                .save_file()
                .await;

            if let Some(file_path) = file_path {
                let path = file_path.path();

                // 根据扩展名确定格式，默认为 txt
                let format = ExportFormat::from_extension(path).unwrap_or(ExportFormat::Txt);

                match export::format_messages(&messages, format) {
                    Ok(content) => match std::fs::write(path, content) {
                        Ok(_) => {
                            debug!("[导出] 消息记录已导出到: {:?}", path);
                        }
                        Err(e) => {
                            error!("[导出] 写入文件失败: {:?}", e);
                        }
                    },
                    Err(e) => {
                        error!("[导出] 格式化消息失败: {}", e);
                    }
                }
            }
        });
    }

    /// 按配置编译一条管道与图表（不触发重算）
    fn reload_view_compiled(&self, tab_id: &str, state: &mut TabViewState) {
        load_view_compiled(&self.storage, &self.secrets, tab_id, state)
    }

    /// 首次打开标签页时建立视图运行时（读取持久化的选择并编译）
    fn ensure_pipeline_view(&mut self, tab_id: &str) {
        if self.pipeline_views.contains_key(tab_id) {
            return;
        }
        let selection = self.storage.view_selection(tab_id);
        let chart_dock = ChartDockState::new(
            self.storage.chart_dock_visible(),
            self.storage.chart_dock_height(),
        );
        let mut state = TabViewState {
            selection,
            compiled: None,
            error: None,
            chart: None,
            chart_error: None,
            chart_configured: false,
            series: SeriesStore::new(),
            chart_dock,
        };
        self.reload_view_compiled(tab_id, &mut state);
        let format = state.selection.format;
        self.pipeline_views.insert(tab_id.to_string(), state);
        // 渲染层仍读 `message_display_mode`：保持与持久化选择一致
        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
            tab.message_display_mode = format;
        }
    }

    /// 切换数据视图（`None` = 原始视图）；会重算保留窗口并清空图表序列
    pub fn select_display_pipeline(
        &mut self,
        tab_id: String,
        pipeline_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.pipeline_views.get_mut(&tab_id) else {
            return;
        };
        if state.selection.pipeline_id == pipeline_id {
            return;
        }
        state.selection.pipeline_id = pipeline_id;
        state.error = None;
        load_view_compiled(&self.storage, &self.secrets, &tab_id, state);
        let selection = self.pipeline_views[&tab_id].selection.clone();
        self.storage.set_view_selection(&tab_id, selection.clone());
        if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
            tab.message_display_mode = selection.format;
            tab.view_menu_open = false;
            // 「只看失败」是图表徽标的临时筛选，切视图后必须退出，否则原始视图会把消息全藏起来
            tab.only_failed = false;
        }
        self.recompute_view(&tab_id);
        debug!(
            "[展示管线] 标签页 {} 切换视图: {:?}",
            tab_id, selection.pipeline_id
        );
        cx.notify();
    }

    /// 切换输出格式（原始 / JSON 美化 / JSON 压缩）
    pub fn set_display_format(
        &mut self,
        tab_id: String,
        format: MessageDisplayMode,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.pipeline_views.get_mut(&tab_id) else {
            return;
        };
        if state.selection.format == format {
            return;
        }
        state.selection.format = format;
        let selection = state.selection.clone();
        self.storage.set_view_selection(&tab_id, selection);
        if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
            tab.message_display_mode = format;
        }
        cx.notify();
    }

    /// 管道/密钥/图表配置变化后重新编译并重算保留窗口
    pub fn reload_pipeline_view(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        if let Some(state) = self.pipeline_views.get_mut(tab_id) {
            load_view_compiled(&self.storage, &self.secrets, tab_id, state);
        }
        self.recompute_view(tab_id);
        if let Some(state) = self.pipeline_views.get(tab_id) {
            let format = state.selection.format;
            let has_pipeline = state.compiled.is_some();
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.message_display_mode = format;
                // 管道没了（删除 / 编译失败）就退出「只看失败」，避免列表被永久过滤
                if !has_pipeline {
                    tab.only_failed = false;
                }
            }
        }
        cx.notify();
    }

    /// 保存管道集合后刷新所有打开标签页（只重编受影响的视图）
    pub fn save_display_pipelines(&mut self, pipelines: DisplayPipelines, cx: &mut Context<Self>) {
        self.storage.save_display_pipelines(pipelines);
        let tab_ids: Vec<String> = self.pipeline_views.keys().cloned().collect();
        for tab_id in tab_ids {
            self.reload_pipeline_view(&tab_id, cx);
        }
    }

    /// 对当前保留窗口逐条重算管道结果（切视图 / 换密钥 / 编辑管道后调用）
    fn recompute_view(&mut self, tab_id: &str) {
        let Some(pipeline) = self
            .pipeline_views
            .get(tab_id)
            .and_then(|state| state.compiled.clone())
        else {
            // 原始视图：丢弃全部派生结果
            if let Some(tab) = self.connection_tabs.get(tab_id) {
                let messages = tab.message_list.messages.clone();
                for message in messages.iter() {
                    message.clear_derived();
                }
            }
            if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
                tab.message_list.recount_views();
            }
            if let Some(state) = self.pipeline_views.get_mut(tab_id) {
                state.series.clear();
            }
            return;
        };
        if let Some(tab) = self.connection_tabs.get(tab_id) {
            let messages = tab.message_list.messages.clone();
            for message in messages.iter() {
                if message.direction == MessageDirection::Received {
                    apply_pipeline_to_message(&pipeline, message);
                }
            }
        }
        if let Some(tab) = self.connection_tabs.get_mut(tab_id) {
            tab.message_list.recount_views();
        }
        if let Some(state) = self.pipeline_views.get_mut(tab_id) {
            state.series.clear();
        }
    }

    /// 保存图表配置并重编译（不影响消息视图）
    pub fn save_chart_view(&mut self, tab_id: String, view: ChartView, cx: &mut Context<Self>) {
        self.storage.set_chart_view(&tab_id, view);
        if let Some(state) = self.pipeline_views.get_mut(&tab_id) {
            let previous_fp = state.chart.as_ref().map(|chart| chart.fp);
            match pipeline::store::compile_chart(&self.storage.chart_view(&tab_id)) {
                Ok(chart) => {
                    // 指纹不含 display：只改「显示最近 N 点」时保留历史点
                    let same_expression = previous_fp == Some(chart.fp);
                    state.chart = Some(chart);
                    state.chart_error = None;
                    if !same_expression {
                        state.series.clear();
                    }
                }
                Err(error) => {
                    state.chart = None;
                    state.chart_error = Some(error.describe());
                    state.series.clear();
                }
            }
            // 主动配置了图表：标记已配置，并把停靠条打开让用户直接看到曲线（或表达式错误）
            state.chart_configured = true;
            state.chart_dock.visible = true;
        }
        self.storage.set_chart_dock_visible(true);
        cx.notify();
    }

    // ========================================================================
    // 图表停靠条
    // ========================================================================

    /// 显示 / 隐藏停靠条（写全局配置，所有标签页下次打开沿用）
    pub fn toggle_chart_dock(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let Some(state) = self.pipeline_views.get_mut(tab_id) else {
            return;
        };
        state.chart_dock.visible = !state.chart_dock.visible;
        let visible = state.chart_dock.visible;
        self.storage.set_chart_dock_visible(visible);
        cx.notify();
    }

    /// 展开 / 折叠为摘要条（会话级，不落盘）
    pub fn set_chart_dock_collapsed(
        &mut self,
        tab_id: &str,
        collapsed: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.pipeline_views.get_mut(tab_id) else {
            return;
        };
        if state.chart_dock.collapsed == collapsed {
            return;
        }
        state.chart_dock.collapsed = collapsed;
        cx.notify();
    }

    /// 开始拖拽停靠条上沿（grip 或双击复位前调用）
    pub fn start_chart_dock_resize(
        &mut self,
        tab_id: &str,
        mouse_y: Pixels,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.pipeline_views.get_mut(tab_id) else {
            return;
        };
        state.chart_dock.resizing = true;
        state.chart_dock.anchor_y = mouse_y;
        state.chart_dock.start_height = state.chart_dock.height;
        cx.notify();
    }

    /// 拖拽中：向上拖变高（鼠标 y 减小 → 高度增加），夹在 180–480
    pub fn resize_chart_dock(&mut self, tab_id: &str, mouse_y: Pixels, cx: &mut Context<Self>) {
        let Some(state) = self.pipeline_views.get_mut(tab_id) else {
            return;
        };
        if !state.chart_dock.resizing {
            return;
        }
        let delta = f32::from(state.chart_dock.anchor_y - mouse_y);
        let target = (state.chart_dock.start_height + delta).clamp(
            crate::config::storage::CHART_DOCK_MIN_HEIGHT,
            crate::config::storage::CHART_DOCK_MAX_HEIGHT,
        );
        if (state.chart_dock.height - target).abs() > 0.5 {
            state.chart_dock.height = target;
            cx.notify();
        }
    }

    /// 结束拖拽：高度落盘
    pub fn end_chart_dock_resize(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let Some(state) = self.pipeline_views.get_mut(tab_id) else {
            return;
        };
        if !state.chart_dock.resizing {
            return;
        }
        state.chart_dock.resizing = false;
        let height = state.chart_dock.height;
        self.storage.set_chart_dock_height(height);
        cx.notify();
    }

    /// 双击 grip：高度复位为默认 240 并落盘
    pub fn reset_chart_dock_height(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let Some(state) = self.pipeline_views.get_mut(tab_id) else {
            return;
        };
        state.chart_dock.height = crate::config::storage::CHART_DOCK_DEFAULT_HEIGHT;
        state.chart_dock.collapsed = false;
        state.chart_dock.resizing = false;
        self.storage
            .set_chart_dock_height(crate::config::storage::CHART_DOCK_DEFAULT_HEIGHT);
        cx.notify();
    }

    /// 切换「最近 N 点」显示窗口：只过滤绘制，不重跑管道、不丢历史
    pub fn set_chart_display(&mut self, tab_id: &str, display: usize, cx: &mut Context<Self>) {
        let mut view = self.storage.chart_view(tab_id);
        if view.display == display {
            return;
        }
        view.display = display;
        self.storage.set_chart_view(tab_id, view.clone());
        if let Some(state) = self.pipeline_views.get_mut(tab_id) {
            if let Some(chart) = state.chart.as_mut() {
                chart.display = view.display_points();
            }
        }
        cx.notify();
    }

    /// 失败徽标：切换「仅看失败」筛选（图表停靠条头部与消息列表共用口径）
    pub fn toggle_only_failed(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        let Some(tab) = self.connection_tabs.get_mut(tab_id) else {
            return;
        };
        tab.only_failed = !tab.only_failed;
        // 可见集合变了，搜索命中需要重算
        tab.search_dirty = tab.search_open;
        cx.notify();
    }

    // ========================================================================
    // 管道编辑器 / 图表对话框
    // ========================================================================

    /// 打开管道编辑器（默认定位到第一条管道；没有管道时为新建）
    pub fn open_pipeline_editor(
        &mut self,
        tab_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use gpui_kit::component::ActiveTheme as _;

        let name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("pipeline_editor.name_placeholder"))
        });
        let steps_input = cx.new(|cx| {
            EditorState::new(window, cx)
                .line_number(true)
                .folding(false)
                .language(pipeline::highlight::LANGUAGE)
                .placeholder(t!("pipeline_editor.steps_placeholder"))
        });
        // 语法着色 + 错误波浪线依赖编辑器样式（默认样式没有配色解析器）
        steps_input.update(cx, |state, cx| {
            let theme = cx.theme();
            let mut style = gpui_kit::base::input::InputEditorStyle::default();
            style.highlight_styles = theme.highlight_theme.clone();
            style.diagnostics = gpui_kit::base::input::DiagnosticColors {
                error: theme.danger,
                ..Default::default()
            };
            state.set_editor_style(style);
            state.set_highlighter_factory(pipeline::highlight::factory(), cx);
        });
        let key_name_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t!("pipeline_editor.key_name_placeholder"))
        });
        let key_value_input = cx.new(|cx| {
            InputState::new(window, cx)
                // 密钥内容掩码显示：界面上只看得到圆点，保存时取 unmask_value()
                .masked(true)
                .placeholder(t!("pipeline_editor.key_value_placeholder"))
        });
        let function_query = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("pipeline_editor.function_search_placeholder"))
        });
        self.pipeline_editor = Some(PipelineEditorState {
            tab_id: tab_id.clone(),
            selected_id: None,
            name_input,
            steps_input: steps_input.clone(),
            key_name_input,
            key_value_input,
            function_query: function_query.clone(),
            function_query_text: String::new(),
            function_tags: Vec::new(),
            tags_expanded: false,
            right_tab: EditorRightTab::Functions,
            pending_key_delete: None,
            missing_keys: Vec::new(),
            status: None,
            preview: None,
            error: None,
            preview_seq: 0,
            steps_subscription: None,
            function_subscription: None,
        });
        // 步骤改动 → 防抖刷新 trace 预览与错误定位
        let steps_subscription = cx.subscribe(&steps_input, |app, _input, event, cx| {
            if matches!(event, InputEvent::Change) {
                app.schedule_editor_preview(cx);
            }
        });
        // 函数搜索 → 过滤列表
        let function_subscription = cx.subscribe(&function_query, |app, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                let query = input.read(cx).value().to_string();
                if let Some(editor) = app.pipeline_editor.as_mut()
                    && editor.function_query_text != query
                {
                    editor.function_query_text = query;
                    cx.notify();
                }
            }
        });
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.steps_subscription = Some(steps_subscription);
            editor.function_subscription = Some(function_subscription);
        }
        let first = self
            .storage
            .display_pipelines()
            .items
            .first()
            .map(|pipeline| pipeline.id.clone());
        if let Some(id) = first {
            self.editor_select_pipeline(Some(id), window, cx);
        }
        open_pipeline_editor_dialog(cx.entity().downgrade(), window, cx);
        cx.notify();
    }

    /// 步骤改动后延迟刷新预览（300ms），连续输入只算最后一次
    fn schedule_editor_preview(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.pipeline_editor.as_mut() else {
            return;
        };
        editor.preview_seq = editor.preview_seq.wrapping_add(1);
        let seq = editor.preview_seq;
        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                async_cx
                    .background_executor()
                    .timer(Duration::from_millis(300))
                    .await;
                let _ = this.update(async_cx, |app, cx| {
                    let is_latest = app
                        .pipeline_editor
                        .as_ref()
                        .is_some_and(|editor| editor.preview_seq == seq);
                    if is_latest {
                        app.refresh_editor_preview(cx);
                    }
                });
            },
        )
        .detach();
    }

    /// 函数面板双击：在光标处插入调用模板
    ///
    /// 加解密函数预填 `key: hex_decode(secret.)` 并把光标放在名字前，
    /// 用户只需要打密钥名，或者从右栏密钥页签点一下名字——这是管道里最容易漏的一步。
    pub fn editor_insert_function(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let crypto = pipeline::registry::is_crypto(name);
        let steps_input = editor.steps_input.clone();
        steps_input.update(cx, |state, cx| {
            if crypto {
                state.insert(format!("{}(key: hex_decode(secret.))", name), window, cx);
            } else {
                state.insert(format!("{}()", name), window, cx);
            }
            // 光标落到括号内，直接可以输参数
            let position = state.cursor_position();
            if position.character > 0 {
                // 往回挪两个字符：落在 `secret.` 之后、两个 `)` 之前
                state.set_cursor_position(
                    gpui_kit::base::input::Position::new(
                        position.line,
                        position.character.saturating_sub(2),
                    ),
                    window,
                    cx,
                );
            }
            state.focus(window, cx);
        });
        cx.notify();
    }

    /// 切换编辑器右栏页签（函数 / 文档 / 密钥）
    pub fn editor_set_right_tab(&mut self, tab: EditorRightTab, cx: &mut Context<Self>) {
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.right_tab = tab;
            // 离开密钥页签时清掉「确认删除」，避免下次进来直接误删
            editor.pending_key_delete = None;
        }
        cx.notify();
    }

    /// 函数面板标签多选（同一标签再点一次取消；多选之间取并集）
    pub fn editor_toggle_function_tag(&mut self, tag: Tag, cx: &mut Context<Self>) {
        if let Some(editor) = self.pipeline_editor.as_mut() {
            if let Some(index) = editor.function_tags.iter().position(|t| *t == tag) {
                editor.function_tags.remove(index);
            } else {
                editor.function_tags.push(tag);
            }
        }
        cx.notify();
    }

    /// 展开 / 折叠函数面板的标签筛选区
    pub fn editor_toggle_tag_panel(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.tags_expanded = !editor.tags_expanded;
        }
        cx.notify();
    }

    /// 清空函数面板的全部筛选（标签 + 搜索词）
    pub fn editor_clear_function_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let function_query = editor.function_query.clone();
        function_query.update(cx, |input, cx| input.set_value(String::new(), window, cx));
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.function_query_text.clear();
            editor.function_tags.clear();
        }
        cx.notify();
    }

    /// 在右栏打开语法文档（与编辑器并排，函数面板随时切回）
    pub fn editor_show_doc(&mut self, cx: &mut Context<Self>) {
        self.editor_set_right_tab(EditorRightTab::Doc, cx);
    }

    /// 编辑器载入指定管道（`None` = 新建空白）
    pub fn editor_select_pipeline(
        &mut self,
        id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let (name, steps) = match id
            .as_ref()
            .and_then(|id| self.storage.display_pipelines().find(id).cloned())
        {
            Some(pipeline) => (pipeline.name, pipeline.steps.join("\n")),
            None => (String::new(), String::new()),
        };
        let name_input = editor.name_input.clone();
        let steps_input = editor.steps_input.clone();
        name_input.update(cx, |input, cx| input.set_value(name, window, cx));
        steps_input.update(cx, |input, cx| input.set_value(steps, window, cx));
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.selected_id = id;
            editor.status = None;
            editor.preview = None;
            editor.error = None;
            editor.missing_keys.clear();
            editor.pending_key_delete = None;
        }
        self.refresh_editor_preview(cx);
        cx.notify();
    }

    /// 保存编辑器内容（校验通过才落盘）
    pub fn editor_save_pipeline(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return true;
        };
        let name = editor.name_input.read(cx).value().trim().to_string();
        let steps_text = editor.steps_input.read(cx).value().to_string();
        let selected_id = editor.selected_id.clone();
        if name.is_empty() {
            if let Some(editor) = self.pipeline_editor.as_mut() {
                editor.status = Some((false, t!("pipeline_editor.name_required").to_string()));
            }
            cx.notify();
            return false;
        }
        let steps: Vec<String> = steps_text.lines().map(|line| line.to_string()).collect();
        let id = selected_id
            .filter(|id| self.storage.display_pipelines().find(id).is_some())
            .unwrap_or_else(|| format!("p_{}", uuid::Uuid::new_v4().simple()));
        let pipeline = DisplayPipeline {
            id: id.clone(),
            name,
            steps,
        };
        // 保存期校验：语法 / 未知函数 / 参数个数 / 算法能力表
        if let Err(error) = pipeline::store::compile(&pipeline, &self.secrets) {
            // 编译错误统一走编辑器错误条 + 波浪线，避免和状态行重复显示
            if let Some(editor) = self.pipeline_editor.as_mut() {
                editor.status = None;
                editor.error = Some(error);
            }
            self.sync_editor_diagnostics(cx);
            cx.notify();
            return false;
        }
        let mut pipelines = self.storage.display_pipelines().clone();
        pipelines.upsert(pipeline);
        self.save_display_pipelines(pipelines, cx);
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.selected_id = Some(id);
            editor.status = Some((true, t!("pipeline_editor.saved").to_string()));
        }
        self.refresh_editor_preview(cx);
        let _ = window;
        cx.notify();
        true
    }

    /// 删除编辑器里选中的管道
    pub fn editor_delete_pipeline(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let Some(id) = editor.selected_id.clone() else {
            return;
        };
        let mut pipelines = self.storage.display_pipelines().clone();
        if !pipelines.remove(&id) {
            return;
        }
        // 引用该管道的标签页回落原始视图（E3）
        let affected: Vec<String> = self
            .pipeline_views
            .iter()
            .filter(|(_, state)| state.selection.pipeline_id.as_deref() == Some(id.as_str()))
            .map(|(tab_id, _)| tab_id.clone())
            .collect();
        self.save_display_pipelines(pipelines, cx);
        for tab_id in affected {
            self.select_display_pipeline(tab_id, None, cx);
        }
        self.editor_select_pipeline(None, window, cx);
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.status = Some((true, t!("pipeline_editor.deleted").to_string()));
        }
        cx.notify();
    }

    /// 保存密钥到系统钥匙串（配置只记录名称）
    ///
    /// 密钥是全局的：保存后所有管道的密钥快照都失效，需要整体重算。
    pub fn editor_save_secret(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let name = editor.key_name_input.read(cx).value().trim().to_string();
        // 输入框是掩码的，取值必须走 unmask_value，否则会把圆点当成密钥内容存进去
        let value = editor.key_value_input.read(cx).unmask_value().to_string();
        if name.is_empty() || value.is_empty() {
            if let Some(editor) = self.pipeline_editor.as_mut() {
                editor.status = Some((false, t!("pipeline_editor.key_required").to_string()));
            }
            cx.notify();
            return;
        }
        match self.secrets.set(&name, &value) {
            Ok(()) => {
                self.storage.add_key_name(&name);
                if let Some(editor) = self.pipeline_editor.as_mut() {
                    editor.status = Some((true, t!("pipeline_editor.key_saved").to_string()));
                    editor.pending_key_delete = None;
                    let key_value_input = editor.key_value_input.clone();
                    key_value_input.update(cx, |input, cx| {
                        input.set_value(String::new(), window, cx);
                    });
                }
                self.reload_all_pipeline_views(cx);
                // 密钥变化会改变解密结果，预览重新跑一遍
                self.refresh_editor_preview(cx);
            }
            Err(error) => {
                if let Some(editor) = self.pipeline_editor.as_mut() {
                    editor.status = Some((false, error));
                }
            }
        }
        cx.notify();
    }

    /// 删除一个密钥（材料 + 配置里的名称），并重算所有管道
    pub fn editor_delete_secret(&mut self, name: &str, cx: &mut Context<Self>) {
        match self.secrets.remove(name) {
            Ok(()) => {
                self.storage.remove_key_name(name);
                if let Some(editor) = self.pipeline_editor.as_mut() {
                    editor.pending_key_delete = None;
                    editor.status = Some((
                        true,
                        t!("pipeline_editor.key_deleted", name = name).to_string(),
                    ));
                }
                self.reload_all_pipeline_views(cx);
                self.refresh_editor_preview(cx);
            }
            Err(error) => {
                if let Some(editor) = self.pipeline_editor.as_mut() {
                    editor.status = Some((false, error));
                }
            }
        }
        cx.notify();
    }

    /// 把某个密钥名填进表单（覆盖已有密钥 / 补齐缺失密钥），光标落在内容框
    pub fn editor_use_key(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let key_name_input = editor.key_name_input.clone();
        let key_value_input = editor.key_value_input.clone();
        key_name_input.update(cx, |input, cx| {
            input.set_value(name.to_string(), window, cx)
        });
        key_value_input.update(cx, |input, cx| {
            input.set_value(String::new(), window, cx);
            input.focus(window, cx);
        });
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.pending_key_delete = None;
        }
        cx.notify();
    }

    /// 所有标签页重新编译（密钥是全局的，换一把钥匙即全量失效）
    fn reload_all_pipeline_views(&mut self, cx: &mut Context<Self>) {
        let tab_ids: Vec<String> = self.pipeline_views.keys().cloned().collect();
        for tab_id in tab_ids {
            self.reload_pipeline_view(&tab_id, cx);
        }
    }

    /// 点密钥名：把名称插到光标处。
    ///
    /// 只插名称、不插 `secret.`：双击加解密函数时已经预填了 `key: secret.`
    /// 并把光标放在点号后面，再插一整段就会变成 `secret.secret.x`。
    pub fn editor_insert_key_name(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let steps_input = editor.steps_input.clone();
        steps_input.update(cx, |state, cx| {
            state.insert(name.to_string(), window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    /// 删除密钥的两步确认：第一次点只标记，第二次点才真删
    pub fn editor_confirm_key_delete(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(editor) = self.pipeline_editor.as_mut() {
            if editor.pending_key_delete.as_deref() == Some(name) {
                self.editor_delete_secret(name, cx);
                return;
            }
            editor.pending_key_delete = Some(name.to_string());
        }
        cx.notify();
    }

    /// 用编辑器当前内容跑第一条接收消息，得到实时预览
    pub fn refresh_editor_preview(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let tab_id = editor.tab_id.clone();
        let steps_input = editor.steps_input.clone();
        let text = steps_input.read(cx).value().to_string();
        let steps: Vec<String> = text.lines().map(|line| line.to_string()).collect();
        let id = editor
            .selected_id
            .clone()
            .unwrap_or_else(|| "preview".to_string());
        // 全是空行/注释：还算“还没写”，不报「管道没有任何步骤」
        let blank = steps.iter().all(|line| {
            let trimmed = line.trim();
            trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//")
        });
        if blank {
            if let Some(editor) = self.pipeline_editor.as_mut() {
                editor.preview = None;
                editor.error = None;
                editor.missing_keys.clear();
            }
            self.sync_editor_diagnostics(cx);
            cx.notify();
            return;
        }
        let pipeline = DisplayPipeline {
            id,
            name: "preview".to_string(),
            steps,
        };
        let compiled = pipeline::store::compile(&pipeline, &self.secrets);
        let error = compiled.as_ref().err().cloned();
        // 引用但未录入的密钥：密钥页签置顶提示，避免用户猜「为什么这一步失败」
        let missing_keys = compiled
            .as_ref()
            .map(|compiled| compiled.missing_keys.clone())
            .unwrap_or_default();
        let preview = match compiled {
            Err(error) => format!("✗ {}", error.describe()),
            Ok(compiled) => {
                let sample = self.connection_tabs.get(&tab_id).and_then(|tab| {
                    tab.message_list
                        .messages
                        .iter()
                        .rev()
                        .find(|message| message.direction == MessageDirection::Received)
                        .cloned()
                });
                match sample {
                    None => t!("pipeline_editor.preview_no_message").to_string(),
                    Some(message) => {
                        let input = EvalInput {
                            rx: &message.raw_data,
                            at: message.at(),
                            main: None,
                            keys: &compiled.keys,
                        };
                        match eval::run(&compiled.program, &input) {
                            Ok(out) => {
                                let mut text = String::new();
                                for step in &out.trace {
                                    text.push_str(&format!(
                                        "{} {} → [{}] {}\n",
                                        step.step, step.label, step.type_name, step.text
                                    ));
                                }
                                text.push_str(&t!("pipeline_editor.preview_result"));
                                text.push('\n');
                                text.push_str(&out.value.to_text());
                                text
                            }
                            Err(failure) => format!("✗ {}", failure.describe()),
                        }
                    }
                }
            }
        };
        if let Some(editor) = self.pipeline_editor.as_mut() {
            editor.preview = Some(preview);
            editor.error = error;
            editor.missing_keys = missing_keys;
        }
        self.sync_editor_diagnostics(cx);
        cx.notify();
    }

    /// 把 `editor.error` 画成编辑器里的波浪线（无错误则清空）
    fn sync_editor_diagnostics(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.pipeline_editor.as_ref() else {
            return;
        };
        let steps_input = editor.steps_input.clone();
        let error = editor.error.clone();
        let text = steps_input.read(cx).value().to_string();
        let mark = error
            .as_ref()
            .and_then(|error| editor_error_mark(&text, error));
        let message = error.as_ref().map(|error| error.message.clone());
        steps_input.update(cx, |state, cx| {
            let Some(diagnostics) = state.diagnostics_mut() else {
                return;
            };
            diagnostics.clear();
            if let (Some((line, start, end)), Some(message)) = (mark, message) {
                diagnostics.push(
                    gpui_kit::base::input::Diagnostic::new(
                        gpui_kit::base::input::Position::new(line, start)
                            ..gpui_kit::base::input::Position::new(line, end),
                        message,
                    )
                    .with_severity(gpui_kit::base::input::DiagnosticSeverity::Error),
                );
            }
            cx.notify();
        });
    }

    pub fn close_pipeline_editor(&mut self, cx: &mut Context<Self>) {
        self.pipeline_editor = None;
        cx.notify();
    }

    /// 打开图表对话框
    pub fn open_chart_dialog(
        &mut self,
        tab_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = self.storage.chart_view(&tab_id);
        let display = view.display_points();
        let x_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(t!("chart_view.x_placeholder")));
        let y_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(t!("chart_view.y_placeholder")));
        x_input.update(cx, |input, cx| input.set_value(view.x, window, cx));
        y_input.update(cx, |input, cx| input.set_value(view.y, window, cx));
        // 输入即校验 + 试算：两个框共用一个回调，改动后立刻能看到错在哪、算出了什么
        let subscriptions = [x_input.clone(), y_input.clone()]
            .into_iter()
            .map(|input| {
                cx.subscribe(&input, |app, _input, event, cx| {
                    if matches!(event, InputEvent::Change) {
                        app.chart_dialog_refresh(cx);
                    }
                })
            })
            .collect();
        self.chart_dialog = Some(ChartDialogState {
            tab_id,
            x_input,
            y_input,
            display,
            status: None,
            picker: None,
            x_bounds: None,
            y_bounds: None,
            x_error: None,
            y_error: None,
            probe: None,
            subscriptions,
        });
        self.chart_dialog_refresh(cx);
        open_chart_dialog(cx.entity().downgrade(), window, cx);
        cx.notify();
    }

    /// 图表对话框：实时校验两轴 + 用最近一条接收消息试算纵轴
    ///
    /// 口径与保存一致：空表达式按默认值（x = 接收时间、y = `float(self)`）参与编译。
    pub fn chart_dialog_refresh(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.chart_dialog.as_ref() else {
            return;
        };
        let tab_id = dialog.tab_id.clone();
        let x_source = dialog.x_input.read(cx).value().trim().to_string();
        let y_source = dialog.y_input.read(cx).value().trim().to_string();
        let x_defaulted = x_source.is_empty();
        let y_defaulted = y_source.is_empty();

        let x_result = pipeline::store::compile_chart_expr(if x_defaulted {
            "rx.received_at"
        } else {
            &x_source
        });
        let y_result = pipeline::store::compile_chart_expr(if y_defaulted {
            "float(self)"
        } else {
            &y_source
        });

        let x_error = x_result
            .as_ref()
            .err()
            .map(|error| error.describe_in(pipeline::ChartAxis::X));
        let y_error = y_result
            .as_ref()
            .err()
            .map(|error| error.describe_in(pipeline::ChartAxis::Y));

        // 试算只在纵轴可编译时进行：横轴坏掉不影响"这个字段取到了什么"
        let probe = match (y_result, self.chart_context(&tab_id)) {
            (Ok(expr), Some(context)) => {
                Some(context.probe(&expr, &t!("chart_view.probe_pipeline_failed")))
            }
            _ => None,
        };

        if let Some(dialog) = self.chart_dialog.as_mut() {
            dialog.x_error = x_error;
            dialog.y_error = y_error;
            dialog.probe = probe;
        }
        cx.notify();
    }

    /// 图表对话框：切换「取字段」浮层（同一轴再点一次收起）
    pub fn chart_dialog_toggle_picker(
        &mut self,
        axis: pipeline::ChartAxis,
        cx: &mut Context<Self>,
    ) {
        if let Some(dialog) = self.chart_dialog.as_mut() {
            dialog.picker = if dialog.picker == Some(axis) {
                None
            } else {
                Some(axis)
            };
        }
        cx.notify();
    }

    pub fn chart_dialog_close_picker(&mut self, cx: &mut Context<Self>) {
        if let Some(dialog) = self.chart_dialog.as_mut() {
            dialog.picker = None;
        }
        cx.notify();
    }

    /// 把「取字段」里选中项的表达式插到对应轴的光标处
    pub fn chart_dialog_insert_field(
        &mut self,
        axis: pipeline::ChartAxis,
        item: &crate::ui::dialog::chart_fields::ChartFieldItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(dialog) = self.chart_dialog.as_mut() else {
            return;
        };
        let input = match axis {
            pipeline::ChartAxis::X => dialog.x_input.clone(),
            pipeline::ChartAxis::Y => dialog.y_input.clone(),
        };
        dialog.picker = None;
        let insert = item.insert.clone();
        let cursor_back = item.cursor_back;
        input.update(cx, |state, cx| {
            state.insert(insert, window, cx);
            // 带偏移参数的访问器：光标停进括号，直接改数字即可
            if cursor_back > 0 {
                let position = state.cursor_position();
                state.set_cursor_position(
                    gpui_kit::base::input::Position::new(
                        position.line,
                        position.character.saturating_sub(cursor_back as u32),
                    ),
                    window,
                    cx,
                );
            }
            state.focus(window, cx);
        });
        self.chart_dialog_refresh(cx);
    }

    /// 套用一条预置模板（两栏一起填）
    pub fn chart_dialog_apply_template(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(template) = crate::ui::dialog::chart_fields::CHART_TEMPLATES.get(index) else {
            return;
        };
        let Some(dialog) = self.chart_dialog.as_ref() else {
            return;
        };
        let (x_source, y_source) = (template.x, template.y);
        dialog
            .x_input
            .update(cx, |state, cx| state.set_value(x_source, window, cx));
        dialog
            .y_input
            .update(cx, |state, cx| state.set_value(y_source, window, cx));
        self.chart_dialog_refresh(cx);
    }

    /// 复制两栏表达式（发给同事/贴文档，走同一套写法）
    pub fn chart_dialog_copy(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.chart_dialog.as_ref() else {
            return;
        };
        let x = dialog.x_input.read(cx).value().to_string();
        let y = dialog.y_input.read(cx).value().to_string();
        let text = if x.trim().is_empty() {
            format!("x: rx.received_at\ny: {}", y)
        } else {
            format!("x: {}\ny: {}", x, y)
        };
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
    }

    /// 右键「设为图表纵轴」：直接写配置并展开停靠条
    pub fn set_chart_y_from_expression(
        &mut self,
        tab_id: String,
        y: String,
        cx: &mut Context<Self>,
    ) {
        let base = self.storage.chart_view(&tab_id);
        let view = ChartView {
            kind: "line".to_string(),
            x: base.x,
            y,
            window: base.window,
            display: base.display,
        };
        self.save_chart_view(tab_id, view, cx);
    }

    /// 最近一条接收消息 + 它的主值（有管道时是管道输出）
    fn chart_context(&self, tab_id: &str) -> Option<ChartContext> {
        let tab = self.connection_tabs.get(tab_id)?;
        let message = tab
            .message_list
            .messages
            .iter()
            .rev()
            .find(|message| message.direction == MessageDirection::Received)?;
        let compiled = self
            .pipeline_views
            .get(tab_id)
            .and_then(|view| view.compiled.as_ref());
        let pipeline_main = compiled.and_then(|pipeline| {
            let input = EvalInput {
                rx: &message.raw_data,
                at: message.at(),
                main: None,
                keys: &pipeline.keys,
            };
            eval::run(&pipeline.program, &input)
                .ok()
                .map(|out| out.value)
        });
        let (keys, source) = match compiled {
            Some(pipeline) => (
                pipeline.keys.clone(),
                t!(
                    "chart_view.probe_source_pipeline",
                    name = pipeline.name.as_str()
                )
                .to_string(),
            ),
            None => (
                HashMap::new(),
                t!("chart_view.probe_source_raw").to_string(),
            ),
        };
        Some(ChartContext {
            pipeline_failed: compiled.is_some() && pipeline_main.is_none(),
            rx: message.raw_data.clone(),
            at: message.at(),
            main: pipeline_main,
            keys,
            source,
        })
    }

    /// 图表字段列表的数据源：最近一条接收消息的主值（JSON 才可用）
    pub fn chart_field_json(&self, tab_id: &str) -> Option<serde_json::Value> {
        let context = self.chart_context(tab_id)?;
        if context.pipeline_failed {
            return None;
        }
        let value = context
            .main
            .unwrap_or_else(|| pipeline::value::Value::Bytes(context.rx.clone()));
        Some(value.to_json())
    }

    /// 保存图表表达式
    pub fn save_chart_dialog(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(dialog) = self.chart_dialog.as_ref() else {
            return true;
        };
        let tab_id = dialog.tab_id.clone();
        let base = self.storage.chart_view(&tab_id);
        let view = ChartView {
            kind: "line".to_string(),
            x: dialog.x_input.read(cx).value().trim().to_string(),
            y: dialog.y_input.read(cx).value().trim().to_string(),
            window: base.window,
            display: dialog.display,
        };
        // 保存期校验：表达式必须可解析
        if let Err(error) = pipeline::store::compile_chart(&view) {
            if let Some(dialog) = self.chart_dialog.as_mut() {
                dialog.status = Some(error.describe());
            }
            cx.notify();
            return false;
        }
        self.save_chart_view(tab_id, view, cx);
        true
    }

    pub fn close_chart_dialog(&mut self, cx: &mut Context<Self>) {
        self.chart_dialog = None;
        cx.notify();
    }

    /// 对话框里切换「显示最近 N 点」（保存时一起落盘）
    pub fn set_chart_dialog_display(&mut self, display: usize, cx: &mut Context<Self>) {
        if let Some(dialog) = self.chart_dialog.as_mut() {
            dialog.display = display;
        }
        cx.notify();
    }

    /// 折叠竖条开关（日志 / 自动回复）的点击反馈：写入气泡并安排到期清除。
    ///
    /// `positive` 只决定气泡前小圆点的颜色（开启=成功色 / 关闭=中性色）：关闭日志
    /// 并不算故障，用红色会和真正的连接错误混淆。连点时旧任务因 `shown_at` 不匹配
    /// 而失效，只有最新一条会清除。
    pub fn show_rail_hint(
        &mut self,
        tab_id: String,
        anchor: Bounds<Pixels>,
        text: String,
        detail: String,
        positive: bool,
        cx: &mut Context<Self>,
    ) {
        let shown_at = Instant::now();
        let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) else {
            return;
        };
        tab_state.rail_hint = Some(RailHint {
            anchor,
            text,
            detail,
            positive,
            shown_at,
        });
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                async_cx.background_executor().timer(RAIL_HINT_TTL).await;
                let _ = this.update(async_cx, |app, cx| {
                    let Some(tab) = app.connection_tabs.get_mut(&tab_id) else {
                        return;
                    };
                    if tab
                        .rail_hint
                        .as_ref()
                        .is_some_and(|h| h.shown_at == shown_at)
                    {
                        tab.rail_hint = None;
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }

    /// 切换日志记录开关
    pub fn toggle_log(&mut self, tab_id: String, cx: &mut Context<Self>) {
        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            if tab_state.log_enabled {
                // 关闭日志记录
                if let Some(log_writer) = tab_state.log_writer.take() {
                    tokio::spawn(async move {
                        let mut writer = log_writer.lock().await;
                        writer.close().await;
                    });
                }
                tab_state.log_enabled = false;
                tab_state.log_file_path = None;
                debug!("[日志记录] 已关闭: {}", tab_id);
            } else {
                // 开启日志记录：优先使用自定义路径
                let log_path = tab_state
                    .custom_log_path
                    .as_ref()
                    .map(|p| std::path::PathBuf::from(p))
                    .unwrap_or_else(|| {
                        LogWriter::default_log_path(&tab_state.connection_config.address_label())
                    });

                // 确保日志目录存在（同步创建，很快）
                if let Some(parent) = log_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }

                let log_path_display = log_path.display().to_string();
                let log_path_for_writer = log_path.clone();

                // 使用 cx.spawn 异步打开文件并更新状态
                let tab_id_clone = tab_id.clone();
                cx.spawn(
                    async move |this, cx| match LogWriter::open(log_path_for_writer).await {
                        Ok(log_writer) => {
                            let writer_arc =
                                std::sync::Arc::new(tokio::sync::Mutex::new(log_writer));
                            let _ = this.update(cx, |app, cx| {
                                if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id_clone)
                                {
                                    tab_state.log_writer = Some(writer_arc);
                                    tab_state.log_enabled = true;
                                    cx.notify();
                                }
                            });
                            debug!("[日志记录] 已开启: {:?}", log_path);
                        }
                        Err(e) => {
                            error!("[日志记录] 打开日志文件失败: {:?}", e);
                        }
                    },
                )
                .detach();

                // 先设置路径显示（文件在后台异步打开）
                tab_state.log_file_path = Some(log_path_display);
                debug!("[日志记录] 正在开启: {}", tab_id);
            }
            cx.notify();
        }
    }

    /// 打开日志文件所在目录
    pub fn open_log_directory(&self, tab_id: String) {
        if let Some(tab_state) = self.connection_tabs.get(&tab_id) {
            if let Some(path) = &tab_state.log_file_path {
                let path = std::path::Path::new(path);
                let dir = if path.is_file() || !path.exists() {
                    path.parent().unwrap_or(path)
                } else {
                    path
                };

                #[cfg(target_os = "windows")]
                {
                    let _ = std::process::Command::new("explorer").arg(dir).spawn();
                }
                #[cfg(target_os = "macos")]
                {
                    let _ = std::process::Command::new("open").arg(dir).spawn();
                }
                #[cfg(target_os = "linux")]
                {
                    let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
                }
            }
        }
    }

    /// 修改日志保存路径
    pub fn change_log_path(&mut self, tab_id: String, cx: &mut Context<Self>) {
        // 先关闭当前日志
        let was_enabled = self
            .connection_tabs
            .get(&tab_id)
            .map(|t| t.log_enabled)
            .unwrap_or(false);

        if was_enabled {
            self.toggle_log(tab_id.clone(), cx);
        }

        let address_label = self
            .connection_tabs
            .get(&tab_id)
            .map(|t| t.connection_config.address_label())
            .unwrap_or_else(|| "log".to_string());

        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();
        let default_filename = format!("{}_{}.log", address_label, timestamp);

        let tab_id_clone = tab_id.clone();
        cx.spawn(async move |this, cx| {
            let file_path = rfd::AsyncFileDialog::new()
                .set_file_name(&default_filename)
                .add_filter(t!("app_ui.filter_log").to_string(), &["log"])
                .add_filter(t!("app_ui.filter_all").to_string(), &["*"])
                .save_file()
                .await;

            if let Some(file_path) = file_path {
                let path = file_path.path().display().to_string();
                let _ = this.update(cx, |app, cx| {
                    if let Some(tab_state) = app.connection_tabs.get_mut(&tab_id_clone) {
                        tab_state.custom_log_path = Some(path);
                        // 自动以新路径开启日志记录
                        app.toggle_log(tab_id_clone.clone(), cx);
                    }
                });
            }
        })
        .detach();
    }

    // 侧边栏调整大小相关方法
    pub fn start_sidebar_resize(&mut self, cx: &mut Context<Self>) {
        self.sidebar_resizing = true;
        // 如果侧边栏已折叠，则先展开它
        if self.sidebar_collapsed {
            self.sidebar_collapsed = false;
            // 设置一个默认宽度作为展开后的初始宽度
            if self.sidebar_width.is_none() {
                self.sidebar_width = Some(px(200.0));
            }
        }
        cx.notify();
    }

    pub fn resize_sidebar(&mut self, new_width: Pixels, cx: &mut Context<Self>) {
        // 只有在调整大小状态下才允许改变宽度
        if self.sidebar_resizing {
            // 检查是否需要更新（限制更新频率约60fps）
            let now = Instant::now();
            if now.duration_since(self.last_update_time) < Duration::from_millis(16) {
                return; // 跳过此次更新
            }

            // 设置侧边栏宽度的最小和最大值限制
            let min_width = px(150.0);
            let max_width = px(300.0);
            let collapse_threshold = px(150.0);

            // 如果新宽度小于折叠阈值，自动折叠侧边栏
            if new_width < collapse_threshold {
                self.sidebar_collapsed = true;
            } else {
                // 限制新宽度在合理范围内
                let clamped_width = new_width.max(min_width).min(max_width);
                self.sidebar_width = Some(clamped_width);
                self.sidebar_collapsed = false;
            }

            // 更新最后更新时间
            self.last_update_time = now;
            cx.notify();
        }
    }

    pub fn end_sidebar_resize(&mut self, cx: &mut Context<Self>) {
        self.sidebar_resizing = false;
        // 保存当前侧边栏宽度和折叠状态到配置
        if let Some(width) = self.sidebar_width {
            let width_f32 = width / gpui_kit::px(1.0);
            self.storage.save_sidebar_width(width_f32 as f64);
        }
        self.storage.save_sidebar_collapsed(self.sidebar_collapsed);
        cx.notify();
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        // 保存折叠状态到配置
        self.storage.save_sidebar_collapsed(self.sidebar_collapsed);
        cx.notify();
    }

    /// 开始拖拽连接信息栏宽度
    pub fn start_info_panel_resize(&mut self, mouse_x: Pixels, cx: &mut Context<Self>) {
        self.info_panel_resizing = true;
        self.info_resize_anchor = mouse_x;
        // 折叠态下以竖条实际宽度为起点，向右拖才展开，避免一按下就弹开
        self.info_resize_start_width = if self.info_panel_collapsed {
            px(28.0)
        } else {
            self.info_panel_width.unwrap_or_else(|| px(225.0))
        };
        cx.notify();
    }

    /// 拖拽中：按鼠标位移换算宽度，夹在 160–360px；
    /// 拖到 140px 以下吸附折叠，折叠后向右拖回 160px 以上自动展开。
    pub fn resize_info_panel(&mut self, mouse_x: Pixels, cx: &mut Context<Self>) {
        if !self.info_panel_resizing {
            return;
        }
        // 折叠阈值 140 < 展开阈值 160，留 20px 滞回，避免在边界上反复抖动
        let target = self.info_resize_start_width + (mouse_x - self.info_resize_anchor);
        if target < px(140.0) {
            if !self.info_panel_collapsed {
                self.info_panel_collapsed = true;
                cx.notify();
            }
        } else if target >= px(160.0) {
            let clamped = target.min(px(360.0));
            if self.info_panel_collapsed || self.info_panel_width != Some(clamped) {
                self.info_panel_collapsed = false;
                self.info_panel_width = Some(clamped);
                cx.notify();
            }
        }
    }

    pub fn end_info_panel_resize(&mut self, cx: &mut Context<Self>) {
        self.info_panel_resizing = false;
        cx.notify();
    }

    /// 展开 / 收起连接错误详情（横条点击切换；不自动收起）
    pub fn toggle_error_popover(&mut self, cx: &mut Context<Self>) {
        let tab_id = self.active_tab.clone();
        if let Some(tab) = self.connection_tabs.get_mut(&tab_id) {
            tab.error_popover_open = !tab.error_popover_open;
            cx.notify();
        }
    }

    /// 折叠 / 展开连接信息栏
    ///
    /// 折叠会让信息栏内的按钮不再渲染，依赖 `on_prepaint` 坐标的浮层会停留在旧位置，
    /// 因此折叠前必须把这类浮层统一关掉（目前只有 MQTT 发布 topic 历史）。
    pub fn toggle_info_panel(&mut self, cx: &mut Context<Self>) {
        let will_collapse = !self.info_panel_collapsed;
        if will_collapse {
            for tab in self.connection_tabs.values_mut() {
                tab.mqtt_history_open = false;
                tab.mqtt_history_button_bounds = None;
            }
        }
        self.info_panel_collapsed = will_collapse;
        cx.notify();
    }

    /// 用户点击「给个 Star」按钮：跳转 repo 页面 + 关闭提示并持久化（用户已点 Star，不再骚扰）
    pub fn accept_star_prompt(&mut self, cx: &mut Context<Self>) {
        cx.open_url("https://github.com/SunJary/NetAssistant");
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        self.stats.dismiss_star_prompt(&today);
        self.show_star_prompt = false;
        cx.notify();
    }

    /// 用户点击「近期不再提示」：触发 snooze（递增关闭次数 + 记录日期）
    pub fn dismiss_star_prompt(&mut self, cx: &mut Context<Self>) {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        self.stats.dismiss_star_prompt(&today);
        self.show_star_prompt = false;
        cx.notify();
    }

    /// 切换界面语言：设置运行时 locale、同步组件库内置文案，并持久化到配置
    /// 切换后 cx.notify() 触发整棵视图树重渲染，t! 宏取词即生效
    /// 注意: placeholder 在 InputState 创建时固化，不随重渲染更新，需在此逐个刷新
    /// 刷新全部常驻输入框的 placeholder
    ///
    /// placeholder 在 Input/Editor 创建时固化，语言切换后不随重渲染更新，
    /// 需显式重新设置；打开新建/编辑连接对话框时也会调用一次以对齐当前语言
    fn refresh_placeholders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        macro_rules! set_ph {
            ($input:expr, $key:literal) => {
                $input.update(cx, |i, cx| {
                    i.set_placeholder(t!($key).to_string(), window, cx)
                });
            };
        }

        // 连接对话框
        set_ph!(
            self.connection_name_input,
            "new_connection.name_placeholder"
        );
        set_ph!(
            self.rename_connection_input,
            "rename_connection.placeholder"
        );
        set_ph!(
            self.local_address_input,
            "new_connection.local_address_placeholder"
        );
        set_ph!(
            self.local_port_input,
            "new_connection.local_port_placeholder"
        );
        set_ph!(
            self.mqtt_username_input,
            "new_connection.mqtt_optional_placeholder"
        );
        set_ph!(
            self.mqtt_password_input,
            "new_connection.mqtt_optional_placeholder"
        );
        set_ph!(
            self.mqtt_session_expiry_input,
            "new_connection.mqtt_optional_placeholder"
        );
        set_ph!(
            self.mqtt_receive_max_input,
            "new_connection.mqtt_optional_placeholder"
        );
        set_ph!(
            self.mqtt_tls_ca_input,
            "new_connection.mqtt_tls_ca_placeholder"
        );
        set_ph!(
            self.mqtt_tls_cert_input,
            "new_connection.mqtt_optional_placeholder"
        );
        set_ph!(
            self.mqtt_tls_key_input,
            "new_connection.mqtt_optional_placeholder"
        );
        set_ph!(
            self.mqtt_tls_alpn_input,
            "new_connection.mqtt_optional_placeholder"
        );

        // 工具箱各组输入
        set_ph!(
            self.toolbox_convert_text_input,
            "toolbox.convert_text_placeholder"
        );
        set_ph!(
            self.toolbox_convert_hex_input,
            "toolbox.convert_hex_placeholder"
        );
        set_ph!(self.toolbox_checksum_input, "toolbox.checksum_placeholder");
        set_ph!(self.toolbox_hash_input, "toolbox.hash_placeholder");
        set_ph!(
            self.toolbox_hash_compare_input,
            "toolbox.hash_compare_placeholder"
        );
        set_ph!(self.toolbox_ts_input, "toolbox.time_ts_placeholder");
        set_ph!(self.toolbox_date_input, "toolbox.time_date_placeholder");
        set_ph!(self.toolbox_json_input, "toolbox.json_placeholder");
        set_ph!(self.toolbox_base64_input, "toolbox.b64_placeholder");
        set_ph!(self.toolbox_url_input, "toolbox.url_placeholder");
    }

    pub fn set_language(&mut self, language: &str, window: &mut Window, cx: &mut Context<Self>) {
        rust_i18n::set_locale(language);
        gpui_kit::component::set_locale(language);
        self.storage.save_language(language);
        self.show_language_menu = false;
        info!("界面语言已切换为: {}", language);

        // 刷新常驻输入框（连接对话框 / 工具箱）的 placeholder
        self.refresh_placeholders(window, cx);

        // 刷新侧栏连接列表搜索框的 placeholder（它不属于任何 tab，需单独刷新）
        self.connection_search_input.update(cx, |input, cx| {
            input.set_placeholder(
                t!("connection_panel.search_placeholder").to_string(),
                window,
                cx,
            )
        });

        // 刷新各 tab 常驻输入框的 placeholder（搜索框 / 消息输入框 / MQTT 发布主题）
        for tab in self.connection_tabs.values_mut() {
            tab.search_input.update(cx, |input, cx| {
                input.set_placeholder(
                    t!("connection_tab.search_placeholder").to_string(),
                    window,
                    cx,
                )
            });
            if let Some(message_input) = &tab.message_input {
                message_input.update(cx, |input, cx| {
                    input.set_placeholder(
                        t!("connection_tab.message_input_placeholder").to_string(),
                        window,
                        cx,
                    )
                });
            }
            tab.mqtt_publish_topic_input.update(cx, |input, cx| {
                input.set_placeholder(
                    t!("connection_tab.mqtt_publish_topic_placeholder").to_string(),
                    window,
                    cx,
                )
            });
        }

        cx.notify();
    }

    /// 批量处理连接事件: 聚合同 tab 的 MessageReceived 一次添加,其他事件走单条处理。
    /// 整批仅触发一次 cx.notify(),大幅降低高并发消息洪泛下的 UI 开销。
    pub fn handle_connection_events_batch(
        &mut self,
        events: Vec<ConnectionEvent>,
        cx: &mut Context<Self>,
    ) {
        let mut need_notify = false;
        // 聚合同 tab 的消息,延迟批量添加
        let mut message_batch: Vec<Message> = Vec::new();
        let mut batch_tab_id: Option<String> = None;

        for event in events {
            match event {
                ConnectionEvent::MessageReceived(tab_id, mut message) => {
                    // tab 切换时先 flush 已收集的消息
                    if batch_tab_id.as_ref() != Some(&tab_id) {
                        self.flush_message_batch(
                            batch_tab_id.take(),
                            std::mem::take(&mut message_batch),
                            &mut need_notify,
                        );
                    }
                    batch_tab_id = Some(tab_id.clone());

                    if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                        // 设置消息类型
                        message.set_message_type(if tab_state.message_input_mode == "text" {
                            MessageType::Text
                        } else {
                            MessageType::Hex
                        });
                        message_batch.push(message);
                    }
                }
                ConnectionEvent::MessagesReceived(tab_id, mut batch) => {
                    // 与单条消息同处理: tab 切换时先 flush 已收集的单条消息批
                    if batch_tab_id.as_ref() != Some(&tab_id) {
                        self.flush_message_batch(
                            batch_tab_id.take(),
                            std::mem::take(&mut message_batch),
                            &mut need_notify,
                        );
                    }
                    batch_tab_id = Some(tab_id.clone());

                    if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                        // 按 tab 输入模式统一标注消息类型(与单条 MessageReceived 路径一致)
                        let mode = if tab_state.message_input_mode == "text" {
                            MessageType::Text
                        } else {
                            MessageType::Hex
                        };
                        for m in batch.messages.iter_mut() {
                            m.set_message_type(mode);
                        }
                        // 自动回复的 Sent 明细聚合在同一批, 合并进列表展示
                        for m in batch.sent_messages.iter_mut() {
                            m.set_message_type(mode);
                        }
                        // batch 里的 Vec 通过 extend 移入 message_batch, 无额外拷贝
                        message_batch.extend(batch.messages);
                        message_batch.extend(batch.sent_messages);
                    }
                }
                // 其他事件: 先 flush 待处理消息批, 再走单条处理
                other => {
                    self.flush_message_batch(
                        batch_tab_id.take(),
                        std::mem::take(&mut message_batch),
                        &mut need_notify,
                    );
                    self.handle_single_connection_event(other, cx);
                    need_notify = true;
                }
            }
        }

        // flush 末尾消息批
        self.flush_message_batch(
            batch_tab_id.take(),
            std::mem::take(&mut message_batch),
            &mut need_notify,
        );

        if need_notify {
            cx.notify();
        }
    }

    /// 是否存在已建立的连接（决定事件泵的快慢节拍）
    fn has_live_connection(&self) -> bool {
        self.connection_tabs
            .values()
            .any(|tab| tab.connected_at.is_some())
    }

    /// 是否有运行中的压测引擎（决定压测事件泵的快慢节拍）
    fn has_running_stress(&self) -> bool {
        self.connection_tabs.values().any(|tab| {
            tab.stress_engine
                .as_ref()
                .and_then(|engine| engine.lock().ok().map(|guard| guard.is_some()))
                .unwrap_or(false)
        })
    }

    /// 每拍将网络层精确计数器快照同步到各 tab 的显示计数。
    ///
    /// 返回是否有任一 tab 计数发生变化(由调用方决定是否触发重绘)。
    fn sync_net_counters_to_ui(&mut self) -> bool {
        let mut changed = false;
        for (tab_id, counters) in &self.net_counters {
            if let Some(tab_state) = self.connection_tabs.get_mut(tab_id) {
                let (received, sent, _rb, _sb) = counters.snapshot();
                if tab_state.message_list.total_received != received as usize
                    || tab_state.message_list.total_sent != sent as usize
                {
                    tab_state.message_list.sync_totals(received, sent);
                    changed = true;
                }
            }
        }
        changed
    }

    /// 事件泵节拍上对齐「自动滚动」派生状态：勾选框显示值不再是用户手动开关，
    /// 而是引擎跟随态 `ListState::is_following_tail()` 的反相镜像。
    ///
    /// 覆盖所有会改变跟随态的路径（滚轮上滚 / 滚轮回底 / 拖拽滚动条到底 /
    /// layout 阶段的自动重新吸附），无需在渲染路径或 ListState 借用期内做任何事。
    ///
    /// 返回是否有 tab 的跟随状态发生变化。
    pub fn sync_tab_follow_states(&mut self, cx: &mut Context<Self>) -> bool {
        let due: Vec<(String, bool)> = self
            .connection_tabs
            .iter()
            .filter(|(_, tab)| {
                tab.auto_scroll_enabled != tab.message_list_state.is_following_tail()
            })
            .map(|(tab_id, tab)| (tab_id.clone(), tab.message_list_state.is_following_tail()))
            .collect();
        let mut changed = false;
        for (tab_id, following) in due {
            changed |= self.sync_tab_follow_state(&tab_id, following, None, cx);
        }
        changed
    }

    /// 将单个 tab 的对齐到目标跟随状态；`following = true` 表示跟随末尾。
    ///
    /// 关闭（上滚）：沿用既有不变式 —— `keep_last` 置 0，不淘汰历史。
    /// 开启（回底恢复）：还原备份值。此处**不做立即裁剪**，避免在 ListState 可能被
    /// 借用的时机调用 splice；越限部分由下一次追加的滞后淘汰路径自然收敛
    /// （`evict_with_hysteresis` + 调用方的 splice）。
    ///
    /// `window` 为 None 时（事件泵节拍）回填输入框走 `active_window()` 的 defer 路径。
    pub fn sync_tab_follow_state(
        &mut self,
        tab_id: &str,
        following: bool,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) -> bool {
        let (input, value) = {
            let Some(tab) = self.connection_tabs.get_mut(tab_id) else {
                return false;
            };
            if tab.auto_scroll_enabled == following {
                return false;
            }
            if following {
                tab.auto_scroll_enabled = true;
                tab.message_list.keep_last = tab.keep_last_backup;
                (
                    tab.keep_last_input.clone(),
                    tab.keep_last_backup.to_string(),
                )
            } else {
                tab.auto_scroll_enabled = false;
                tab.keep_last_backup = tab.message_list.keep_last;
                // 0 不删任何消息，无需 splice
                tab.message_list.set_keep_last(0);
                (tab.keep_last_input.clone(), "0".to_string())
            }
        };
        Self::set_input_value_synced(input, value, window, cx);
        cx.notify();
        true
    }

    /// 同步输入框显示值：有窗口时直接写；否则借 `active_window()` defer 到本拍结束后写。
    fn set_input_value_synced(
        input: Entity<InputState>,
        value: String,
        mut window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        if let Some(window) = window.as_deref_mut() {
            input.update(cx, |i, cx| i.set_value(value, window, cx));
            return;
        }
        let Some(handle) = cx.active_window() else {
            return;
        };
        cx.defer(move |cx: &mut App| {
            let _ = handle.update(cx, |_view, window, cx| {
                let _ = input.update(cx, |i, cx| i.set_value(value, window, cx));
            });
        });
    }

    /// 事件泵节拍上清理各 tab 的「新到达」记录：按时间窗过期 + 条数上限截断。
    ///
    /// 清理只影响入场动画的触发，不需要重绘（渲染路径只做只读查表）。
    pub fn sweep_recent_message_ids(&mut self) {
        let now = Instant::now();
        for tab in self.connection_tabs.values_mut() {
            if tab.recent_message_ids.is_empty() {
                continue;
            }
            while let Some((_, at)) = tab.recent_message_ids.front() {
                if now.duration_since(*at) > ROW_RECENT_WINDOW {
                    tab.recent_message_ids.pop_front();
                } else {
                    break;
                }
            }
            while tab.recent_message_ids.len() > ROW_RECENT_CAP {
                tab.recent_message_ids.pop_front();
            }
        }
    }

    /// 清理过期的非错误提示（重连后已重新发起订阅等）。
    ///
    /// 返回是否有提示被移除：调用方据此重绘，让文案从界面上真正消失。
    /// 挂在事件泵同一节拍上，无需额外的定时器。
    pub fn sweep_status_hints(&mut self) -> bool {
        let now = Instant::now();
        let mut removed = false;
        for tab in self.connection_tabs.values_mut() {
            if let Some((_, at)) = tab.status_hint.as_ref()
                && now.duration_since(*at) > STATUS_HINT_TTL
            {
                tab.status_hint = None;
                removed = true;
            }
        }
        removed
    }

    /// 清空消息时调用: 网络层计数一并归零, 避免下一拍同步把显示计数覆盖回原值。
    pub fn reset_net_counters(&mut self, tab_id: &str) {
        if let Some(counters) = self.net_counters.get(tab_id) {
            counters.reset();
        }
    }

    /// flush 一批待处理消息到对应 tab
    fn flush_message_batch(
        &mut self,
        tab_id: Option<String>,
        mut messages: Vec<Message>,
        need_notify: &mut bool,
    ) {
        if messages.is_empty() {
            return;
        }
        let Some(tab_id) = tab_id else {
            return;
        };
        // 规划 D1/D3：计算放在批量入队处（不在网络线程、不在渲染闭包）
        let skip_all = messages.len() > PIPELINE_BATCH_LIMIT;
        if let Some(view) = self.pipeline_views.get_mut(&tab_id) {
            let fp = view.chart_fp();
            let TabViewState {
                compiled,
                chart,
                series,
                ..
            } = view;
            let cap = chart.as_ref().map(|chart| chart.window).unwrap_or(500);
            series.ensure(fp, cap);
            let compiled_fp = compiled.as_ref().map(|pipeline| pipeline.fp).unwrap_or(0);
            for message in messages.iter_mut() {
                if message.direction != MessageDirection::Received {
                    continue;
                }
                if skip_all {
                    // 洪泛：整批跳过，既不阻塞 UI 也不假装成功
                    message.set_derived(Derived {
                        view_fp: compiled_fp,
                        text: None,
                        status: PipeStatus::Skipped,
                    });
                    continue;
                }
                let main_value = compiled
                    .as_ref()
                    .and_then(|compiled| apply_pipeline_to_message(compiled, message));
                let Some(chart) = chart.as_ref() else {
                    continue;
                };
                if compiled.is_some() && main_value.is_none() {
                    // 管道失败：图表不拿原始密文当数据源（失败条数由视图计数承担）
                    continue;
                }
                let keys = match compiled.as_ref() {
                    Some(pipeline) => &pipeline.keys,
                    None => empty_keys(),
                };
                let input = EvalInput {
                    rx: &message.raw_data,
                    at: message.at(),
                    main: main_value,
                    keys,
                };
                let x = eval::eval_standalone(&chart.x, &input);
                let y = eval::eval_standalone(&chart.y, &input);
                if let (Ok(x), Ok(y)) = (x, y)
                    && let (Some(x), Some(y)) = (chart_number(&x), chart_number(&y))
                {
                    series.push(x, y);
                }
            }
        }
        if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
            tab_state.add_messages_batch(messages);
            // 仅活动 tab 触发重绘：非活动 tab 的消息列表未挂载，notify 无意义；
            // 列表状态已通过 splice 同步，切回时自然渲染最新数据。
            // 压测场景下被压测 tab 常处于后台，此举可显著减少无效重绘。
            if tab_id == self.active_tab {
                *need_notify = true;
            }
        }
    }

    // ===== 回复规则（按连接分组的规则集，见 docs/plan-reply-rules-scope.md）=====

    /// 当前生效的回复规则集（UI 真源 = `ConfigStorage`）
    pub fn reply_rules_config(&self) -> ReplyRulesConfig {
        self.storage.reply_rules().clone()
    }

    /// 把规则集下发给**所有**网络层读入口。
    ///
    /// 两个入口（这是本轮"客户端侧也可用"的关键）：
    /// 1. `reply_rules_store` —— 进程级 store，TCP/UDP **客户端**连接在构造时就持有它，
    ///    因此 UI 改规则对已连客户端立即生效；
    /// 2. `server_reply_rules_stores` —— 每个服务端 tab 的 store（事件下发获得），
    ///    多客户端共享同一份，同样立即生效。
    ///
    /// 之所以两边都要下发：客户端与服务端的 store 实例不同（服务端先于 UI 就绪，
    /// 走 `ReplyRulesStoreReady` 事件往返），但内容必须始终一致。
    pub fn sync_reply_rules_to_network(&mut self, cx: &mut Context<Self>) {
        let config = self.reply_rules_config();
        let gates = self.storage.reply_connection_enabled_map();
        self.reply_rules_store.replace(&config);
        self.reply_rules_store.set_connection_gates(gates.clone());
        for store in self.server_reply_rules_stores.values() {
            store.replace(&config);
            store.set_connection_gates(gates.clone());
        }
        debug!(
            "[reply] 规则集已下发: {} 条规则(启用 {}), 启用连接数={}",
            config.connections.values().map(|v| v.len()).sum::<usize>(),
            config
                .connections
                .values()
                .flat_map(|v| v.iter())
                .filter(|r| r.enabled)
                .count(),
            gates.values().filter(|v| **v).count()
        );
        cx.notify();
    }

    /// 指定连接是否启用「自动回复」总闸（缺省 false；转发 `ConfigStorage`）
    pub fn reply_connection_enabled(&self, connection_id: &str) -> bool {
        self.storage.reply_connection_enabled(connection_id)
    }

    /// 指定连接是否已有启用中的规则（该连接总闸开启且至少一条规则启用）
    pub fn reply_rules_active(&self, connection_id: &str) -> bool {
        self.reply_rules_store.enabled_rule_count_for(connection_id) > 0
    }

    /// 规则命中计数快照（**跨 store 聚合**）
    ///
    /// 必须聚合的原因：客户端命中累加在进程级 `reply_rules_store`，
    /// 而每个服务端 tab 在 `TcpServer::new` / `UdpServer::new` 里各自建了一个
    /// store（见 `ReplyRulesStoreReady` 事件），两者是**不同实例**。
    /// 只读进程级 store 会让服务端模式下命中数恒为 0。
    pub fn reply_rule_hits(&self) -> HashMap<String, u64> {
        let mut hits = self.reply_rules_store.hits_snapshot();
        for store in self.server_reply_rules_stores.values() {
            for (rule_id, count) in store.hits_snapshot() {
                *hits.entry(rule_id).or_insert(0) += count;
            }
        }
        hits
    }

    /// 连接的可读标识（导出文件名 / 状态文案）；找不到配置时回退 connection_id
    fn reply_connection_label(&self, connection_id: &str) -> String {
        self.storage
            .client_connections()
            .into_iter()
            .chain(self.storage.server_connections())
            .find(|config| config.id() == connection_id)
            .map(|config| config.address_label())
            .unwrap_or_else(|| connection_id.to_string())
    }

    /// 仅在对应连接的规则弹窗仍打开时回写操作反馈，避免旧任务污染新弹窗
    fn set_reply_transfer_status(
        &mut self,
        tab_id: &str,
        kind: TransferStatusKind,
        text: impl Into<String>,
    ) {
        if let Some(dialog) = self.reply_rules_dialog.as_mut()
            && dialog.tab_id == tab_id
        {
            dialog.set_status(kind, text);
        }
    }

    /// 导出选中规则为 JSON 规则包（异步文件对话框 + 异步写盘）
    pub fn export_reply_rules(
        &mut self,
        tab_id: String,
        rule_ids: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let rules: Vec<ReplyRule> = self
            .storage
            .rules_for_connection(&tab_id)
            .iter()
            .filter(|rule| rule_ids.contains(&rule.id))
            .cloned()
            .collect();
        if rules.is_empty() {
            return;
        }
        let count = rules.len();
        let label = self.reply_connection_label(&tab_id);
        let bundle = RuleBundle::from_rules(&rules, Some(label.clone()));
        let json = match bundle.to_json() {
            Ok(json) => json,
            Err(err) => {
                self.set_reply_transfer_status(
                    &tab_id,
                    TransferStatusKind::Error,
                    t!("reply_rules.export_failed", reason = err.to_string()).to_string(),
                );
                cx.notify();
                return;
            }
        };
        let default_name = format!(
            "{}_reply_rules_{}.json",
            sanitize_file_stem(&label),
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        );

        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .set_file_name(&default_name)
                    .add_filter("JSON", &["json"])
                    .save_file()
                    .await
                else {
                    // 用户取消保存：不打扰
                    return;
                };
                let path = file.path().to_path_buf();
                let display = path.display().to_string();
                let result = smol::unblock(move || std::fs::write(&path, json.as_bytes())).await;
                let _ = this.update(async_cx, |app, cx| {
                    let (kind, text) = match result {
                        Ok(()) => (
                            TransferStatusKind::Success,
                            t!("reply_rules.export_ok", n = count, path = display.clone())
                                .to_string(),
                        ),
                        Err(err) => (
                            TransferStatusKind::Error,
                            t!("reply_rules.export_failed", reason = err.to_string()).to_string(),
                        ),
                    };
                    app.set_reply_transfer_status(&tab_id, kind, text);
                    cx.notify();
                });
            },
        )
        .detach();
    }

    /// 从 JSON 规则包导入并追加到当前连接（重新生成 UUID，不覆盖已有规则）
    pub fn import_reply_rules(&mut self, tab_id: String, cx: &mut Context<Self>) {
        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("JSON", &["json"])
                    .pick_file()
                    .await
                else {
                    return;
                };
                let path = file.path().to_path_buf();
                let result = smol::unblock(move || {
                    let meta = std::fs::metadata(&path)
                        .map_err(|err| ReplyBundleReadError::Io(err.to_string()))?;
                    if meta.len() > MAX_BUNDLE_BYTES {
                        return Err(ReplyBundleReadError::TooLarge(meta.len()));
                    }
                    let json = std::fs::read_to_string(&path)
                        .map_err(|err| ReplyBundleReadError::Io(err.to_string()))?;
                    RuleBundle::parse(&json)
                        .map(|bundle| bundle.into_rules())
                        .map_err(ReplyBundleReadError::Bundle)
                })
                .await;

                let _ = this.update(async_cx, |app, cx| {
                    match result {
                        Ok(imported) => {
                            let count = app.storage.append_reply_rules(&tab_id, imported.rules);
                            app.sync_reply_rules_to_network(cx);
                            let gate_on = app.storage.reply_connection_enabled(&tab_id);
                            let mut kind = TransferStatusKind::Success;
                            let mut text = if imported.invalid > 0 {
                                kind = TransferStatusKind::Warning;
                                t!(
                                    "reply_rules.import_ok_invalid",
                                    n = count,
                                    invalid = imported.invalid
                                )
                                .to_string()
                            } else {
                                t!("reply_rules.import_ok", n = count).to_string()
                            };
                            if !gate_on {
                                kind = TransferStatusKind::Warning;
                                text.push_str(t!("reply_rules.gate_off_suffix").as_ref());
                            }
                            app.set_reply_transfer_status(&tab_id, kind, text);
                        }
                        Err(ReplyBundleReadError::TooLarge(size)) => {
                            app.set_reply_transfer_status(
                                &tab_id,
                                TransferStatusKind::Error,
                                t!(
                                    "reply_rules.import_too_large",
                                    size = size,
                                    max = MAX_BUNDLE_BYTES
                                )
                                .to_string(),
                            );
                        }
                        Err(ReplyBundleReadError::Io(reason)) => {
                            app.set_reply_transfer_status(
                                &tab_id,
                                TransferStatusKind::Error,
                                t!("reply_rules.import_read_failed", reason = reason).to_string(),
                            );
                        }
                        Err(ReplyBundleReadError::Bundle(err)) => {
                            app.set_reply_transfer_status(
                                &tab_id,
                                TransferStatusKind::Error,
                                describe_bundle_error(&err),
                            );
                        }
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }

    /// 把来源连接选中的规则追加到目标连接（应用内复制，不覆盖目标规则）
    pub fn copy_reply_rules_to(
        &mut self,
        source_id: &str,
        target_id: &str,
        rule_ids: &[String],
        cx: &mut Context<Self>,
    ) {
        let rules: Vec<ReplyRule> = self
            .storage
            .rules_for_connection(source_id)
            .iter()
            .filter(|rule| rule_ids.contains(&rule.id))
            .cloned()
            .collect();
        if rules.is_empty() {
            return;
        }
        let bundle = RuleBundle::from_rules(&rules, Some(self.reply_connection_label(source_id)));
        let imported = bundle.into_rules();
        let count = self.storage.append_reply_rules(target_id, imported.rules);
        self.sync_reply_rules_to_network(cx);

        let target = self.reply_connection_label(target_id);
        let (kind, text) = if self.storage.reply_connection_enabled(target_id) {
            (
                if imported.invalid > 0 {
                    TransferStatusKind::Warning
                } else {
                    TransferStatusKind::Success
                },
                t!("reply_rules.copy_ok", n = count, target = target.clone()).to_string(),
            )
        } else {
            (
                TransferStatusKind::Warning,
                t!(
                    "reply_rules.copy_ok_gate_off",
                    n = count,
                    target = target.clone()
                )
                .to_string(),
            )
        };
        let text = if imported.invalid > 0 {
            format!(
                "{} {}",
                text,
                t!("reply_rules.invalid_suffix", invalid = imported.invalid)
            )
        } else {
            text
        };
        self.set_reply_transfer_status(source_id, kind, text);
        cx.notify();
    }

    /// 运行时下发解码器配置到在线连接(客户端或服务端所有已连接客户端)，无需重连。
    /// 仅对 TCP 生效(UDP 为数据报，无分帧解码器)。
    pub fn apply_decoder_config_to_connection(&mut self, tab_id: &str, config: &DecoderConfig) {
        // 客户端: 下发给单条读任务
        if let Some(sender) = self.decoder_control_senders.get(tab_id) {
            debug!(
                "[apply_decoder_config] 下发解码器配置到客户端 {}: {:?}",
                tab_id, config
            );
            if let Err(e) = sender.try_send(config.clone()) {
                error!(
                    "[apply_decoder_config] 下发解码器配置失败(客户端 {}): {:?}",
                    tab_id, e
                );
            }
        }
        // 服务端: 下发给该 tab 下所有已连接客户端的读任务
        if let Some(map) = self.server_decoder_controls.get(tab_id) {
            for sender in map.values() {
                let _ = sender.try_send(config.clone());
            }
            debug!(
                "[apply_decoder_config] 下发解码器配置到服务端 {} 的 {} 个客户端",
                tab_id,
                map.len()
            );
        }
    }

    pub fn handle_single_connection_event(
        &mut self,
        event: ConnectionEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            // 批量接收事件仅在 handle_connection_events_batch 处理, 不应到达单条路径
            ConnectionEvent::MessagesReceived(_, _) => {}
            ConnectionEvent::Connected(tab_id, local_addr) => {
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    tab_state.is_connected = true;
                    tab_state.connection_status = ConnectionStatus::Connected;
                    // 连接时刻与重连计数：首次成功不计入重连
                    if tab_state.has_connected_once {
                        tab_state.reconnect_count = tab_state.reconnect_count.saturating_add(1);
                    }
                    tab_state.has_connected_once = true;
                    let connected_at = std::time::Instant::now();
                    tab_state.connected_at = Some(connected_at);
                    // 时长标签是独立实体：只重绘自己，不惊动整棵界面树
                    tab_state.uptime_label.update(cx, |label, cx| {
                        label.set_connected_at(Some(connected_at), cx)
                    });
                    // 记录实际生效的本地端点(UDP 自动分配的端口只有这里能拿到)
                    tab_state.local_endpoint = Some(local_addr.to_string());
                    tab_state.error_message = None;
                    // 连接成功：错误已不再是当前状态，整队清空（含浮层开合）
                    tab_state.error_queue.clear();
                    tab_state.error_popover_open = false;
                    // 新连接建立后，上一轮重连的提示已过时
                    tab_state.status_hint = None;
                    cx.notify();
                }
                // 连接建立: 若有持久化的定时任务(心跳)则创建(启用态立即开始)
                self.ensure_timed_task(&tab_id, cx);
                // MQTT：控制通道先于本事件就绪，且此刻会话已建立，重发启用项可避免
                // 「首连多次重试时 SUBSCRIBE 请求被 rumqttc 丢弃」造成界面与 broker 漂移。
                self.resend_mqtt_subscriptions(&tab_id);
            }
            ConnectionEvent::Disconnected(tab_id) => {
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    tab_state.is_connected = false;
                    // 断开后不再显示连接时刻（重连次数保留，用于判断是否反复掉线）
                    tab_state.connected_at = None;
                    tab_state
                        .uptime_label
                        .update(cx, |label, cx| label.set_connected_at(None, cx));
                    // 终态错误(MQTT 首连失败 / broker 主动断开)已由 Error 给出更准确的状态与原因,
                    // 且不会自动重连; 若被紧随其后的 Disconnected 覆盖成普通"已断开", 二者将无法区分
                    if tab_state.connection_status != ConnectionStatus::Error {
                        tab_state.connection_status = ConnectionStatus::Disconnected;
                    }
                    tab_state.local_endpoint = None;
                    tab_state.status_hint = None;
                    // 断线后所有等待 SUBACK 的条目归零：重连会重新下发启用项
                    for sub in &mut tab_state.mqtt_subscriptions {
                        sub.pending = false;
                    }
                    cx.notify();
                }
                self.client_write_senders.remove(&tab_id);
                self.server_clients.remove(&tab_id);
                self.decoder_control_senders.remove(&tab_id);
                self.server_decoder_controls.remove(&tab_id);
                // MQTT 订阅控制通道同样清理(重连后由 MqttControlSenderReady 重新回填)
                self.mqtt_control_senders.remove(&tab_id);
                // 断开时暂停该 tab 的全部发送任务(保留任务, 重连后刷新目标再继续)
                self.pause_tab_send_tasks(
                    &tab_id,
                    Some(t!("send_task.reason_disconnected").to_string()),
                );
            }
            ConnectionEvent::Listening(tab_id) => {
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    tab_state.is_connected = true;
                    tab_state.connection_status = ConnectionStatus::Listening;
                    tab_state.error_message = None;
                    tab_state.status_hint = None;
                    cx.notify();
                }
                // 开始监听: 若有持久化的定时任务(心跳)则创建
                self.ensure_timed_task(&tab_id, cx);
            }
            ConnectionEvent::StatusHint(tab_id, hint) => {
                // 非错误提示: 成功色 + 到期自动消失。顺手清掉重连期间的旧告警
                // (如"自动重连中"), 避免过时红字与正常提示并存。
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    tab_state.error_message = None;
                    tab_state.status_hint = Some((hint, Instant::now()));
                    cx.notify();
                }
            }
            ConnectionEvent::Warning(tab_id, warning) => {
                // 非终态: 只显示提示文案, 不动连接状态/发送通道(区别于 Error)
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    tab_state.error_message = Some(warning);
                    cx.notify();
                }
            }
            ConnectionEvent::Error(tab_id, error) => {
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    tab_state.is_connected = false;
                    tab_state.connection_status = ConnectionStatus::Error;
                    tab_state.connected_at = None;
                    tab_state
                        .uptime_label
                        .update(cx, |label, cx| label.set_connected_at(None, cx));
                    tab_state.record_error(error);
                    tab_state.local_endpoint = None;
                    tab_state.status_hint = None;
                    cx.notify();
                }
                // 清理连接信息，确保下次发送时直接失败。
                // 注意: 解码器控制通道(decoder_control_senders/server_decoder_controls)不在此清理——
                // 发送方向出错不代表读方向已结束, 读任务仍需持有其控制通道; 丢弃 sender 会让该连接
                // 从此收不到运行时解码器下发(历史上还会因该分支恒就绪而让读任务忙转独占运行时)。
                // 这些条目由重连覆盖或 close_tab 统一清理。
                self.client_write_senders.remove(&tab_id);
                self.server_clients.remove(&tab_id);
            }
            ConnectionEvent::ClientWriteSenderReady(tab_id, write_sender) => {
                // 标签页已关闭: 丢弃孤儿连接的回填事件, 避免已清理的 map 被重新填满
                if !self.connection_tabs.contains_key(&tab_id) {
                    debug!(
                        "[handle_connection_events] 忽略已关闭标签页的事件: tab_id={}",
                        tab_id
                    );
                    return;
                }
                debug!(
                    "[handle_connection_events] 客户端写入发送器就绪: {}",
                    tab_id
                );
                self.client_write_senders
                    .insert(tab_id.clone(), write_sender);
                // 写通道因重连而更新: 刷新该 tab 全部发送任务的目标
                self.refresh_send_task_targets(&tab_id);
                // 重连恢复: 周期发送(hidden)与「已启用」的定时任务
                self.resume_auto_send_tasks(&tab_id, cx);
            }
            ConnectionEvent::DecoderControlSenderReady(tab_id, control_sender) => {
                // 标签页已关闭: 丢弃孤儿连接的回填事件, 避免已清理的 map 被重新填满
                if !self.connection_tabs.contains_key(&tab_id) {
                    debug!(
                        "[handle_connection_events] 忽略已关闭标签页的事件: tab_id={}",
                        tab_id
                    );
                    return;
                }
                debug!(
                    "[handle_connection_events] 客户端解码器控制发送器就绪: {}",
                    tab_id
                );
                self.decoder_control_senders.insert(tab_id, control_sender);
            }
            ConnectionEvent::ServerDecoderControlSenderReady(tab_id, addr, control_sender) => {
                // 标签页已关闭: 丢弃孤儿连接的回填事件, 避免已清理的 map 被重新填满
                if !self.connection_tabs.contains_key(&tab_id) {
                    debug!(
                        "[handle_connection_events] 忽略已关闭标签页的事件: tab_id={}",
                        tab_id
                    );
                    return;
                }
                debug!(
                    "[handle_connection_events] 服务端解码器控制发送器就绪: tab_id={}, addr={}",
                    tab_id, addr
                );
                if !self.server_decoder_controls.contains_key(&tab_id) {
                    self.server_decoder_controls
                        .insert(tab_id.clone(), HashMap::new());
                }
                if let Some(map) = self.server_decoder_controls.get_mut(&tab_id) {
                    map.insert(addr, control_sender);
                }
            }
            ConnectionEvent::MqttControlSenderReady(tab_id, control_sender) => {
                // 标签页已关闭: 丢弃孤儿连接的回填事件, 避免已清理的 map 被重新填满
                if !self.connection_tabs.contains_key(&tab_id) {
                    debug!(
                        "[handle_connection_events] 忽略已关闭标签页的事件: tab_id={}",
                        tab_id
                    );
                    return;
                }
                debug!(
                    "[handle_connection_events] MQTT 订阅控制发送器就绪: {}",
                    tab_id
                );
                self.mqtt_control_senders
                    .insert(tab_id.clone(), control_sender);
                // 注意：这里只保存通道，不立即下发订阅。控制通道在 CONNACK 之前就绪，
                // 此时投递的 SUBSCRIBE 可能在首连重试中被 rumqttc 丢弃（clean session
                // 会清空 pending）；统一在 Connected / Reconnected 时重发启用项。
            }
            ConnectionEvent::Reconnected(tab_id) => {
                // 自动重连成功：与 MqttControlSenderReady 共用同一份「重发启用项」逻辑。
                // 非终态提示走 `status_hint`（成功色 + 自动消失），文案不承诺"订阅成功"。
                let count = self.resend_mqtt_subscriptions(&tab_id);
                debug!(
                    "[handle_connection_events] MQTT 重连后已重新发起 {} 个订阅: {}",
                    count, tab_id
                );
                if count > 0
                    && let Some(tab_state) = self.connection_tabs.get_mut(&tab_id)
                {
                    tab_state.status_hint = Some((
                        t!("connection_tab.mqtt_subscriptions_restored", count => count)
                            .to_string(),
                        Instant::now(),
                    ));
                    cx.notify();
                }
            }
            ConnectionEvent::MqttSubAck(tab_id, items) => {
                let mut failures: Vec<String> = Vec::new();
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    for item in &items {
                        let Some(sub) = tab_state
                            .mqtt_subscriptions
                            .iter_mut()
                            .find(|s| s.topic == item.topic)
                        else {
                            // pending 期间被删除：迟到 ack 直接忽略
                            continue;
                        };
                        sub.pending = false;
                        if item.ok {
                            sub.error = None;
                        } else {
                            // 用户确认：所有失败（含超时）都自动关闭并保留条目供手动重试。
                            // reason 已自带 topic（网络层逐 topic 生成），通知直接展示，避免重复。
                            sub.enabled = false;
                            let reason = item.reason.clone().unwrap_or_else(|| {
                                t!("connection_tab.mqtt_subscribe_failed").to_string()
                            });
                            sub.error = Some(reason.clone());
                            failures.push(reason);
                        }
                    }
                    cx.notify();
                }
                // 落盘：成功保持开启（覆盖旧值），失败持久化为关闭，重启后不再自动订阅
                for item in &items {
                    self.storage
                        .set_mqtt_subscription_enabled(&tab_id, &item.topic, item.ok);
                }
                if !failures.is_empty() {
                    // 行内图标之外再推右上角通知，保证列表滚动时也能看到；
                    // `defer` 避免在实体更新期间同步借窗口导致重入（不长期持有 Window）。
                    cx.defer(move |cx| {
                        let Some(window_handle) = cx.active_window() else {
                            return;
                        };
                        let _ = window_handle.update(cx, |_view, window, cx| {
                            for message in &failures {
                                window.push_notification(Notification::error(message.clone()), cx);
                            }
                        });
                    });
                }
            }
            ConnectionEvent::MqttPublishFailed(tab_id, failure) => {
                // 标签页已关闭：丢弃孤儿连接的迟到确认，避免对已关闭连接弹提示
                if !self.connection_tabs.contains_key(&tab_id) {
                    debug!(
                        "[handle_connection_events] 忽略已关闭标签页的发布失败: tab={}",
                        tab_id
                    );
                } else if self
                    .mqtt_publish_toast_at
                    .get(&failure.message)
                    .is_some_and(|at| at.elapsed() < PUBLISH_TOAST_COOLDOWN)
                {
                    // 同一文案（含主题与原因）冷却期内只弹一次，日志仍逐条记录
                    debug!(
                        "[handle_connection_events] 发布失败通知去重: tab={}, {}",
                        tab_id, failure.message
                    );
                } else {
                    let now = Instant::now();
                    // 顺带清理过期项，避免长期运行时 map 累积
                    self.mqtt_publish_toast_at
                        .retain(|_, at| now.duration_since(*at) < PUBLISH_TOAST_COOLDOWN);
                    self.mqtt_publish_toast_at
                        .insert(failure.message.clone(), now);
                    debug!(
                        "[handle_connection_events] MQTT 发布失败: tab={}, topic='{}', qos={:?}, {}",
                        tab_id, failure.topic, failure.qos, failure.message
                    );
                    let message = failure.message;
                    // `defer` 避免在实体更新期间同步借窗口导致重入（与订阅失败通知一致）。
                    cx.defer(move |cx| {
                        let Some(window_handle) = cx.active_window() else {
                            return;
                        };
                        let _ = window_handle.update(cx, |_view, window, cx| {
                            window.push_notification(Notification::error(message.clone()), cx);
                        });
                    });
                }
            }
            ConnectionEvent::ServerClientConnected(tab_id, addr, write_sender) => {
                // 标签页已关闭: 丢弃孤儿连接的回填事件, 避免已清理的 map 被重新填满
                if !self.connection_tabs.contains_key(&tab_id) {
                    debug!(
                        "[handle_connection_events] 忽略已关闭标签页的事件: tab_id={}",
                        tab_id
                    );
                    return;
                }
                debug!(
                    "[handle_connection_events] 服务端客户端连接: tab_id={}, addr={}",
                    tab_id, addr
                );
                if !self.server_clients.contains_key(&tab_id) {
                    self.server_clients.insert(tab_id.clone(), HashMap::new());
                }
                if let Some(clients) = self.server_clients.get_mut(&tab_id) {
                    clients.insert(addr, write_sender);
                }
                // 更新 ConnectionTabState 中的客户端连接列表
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    if !tab_state.client_connections.contains(&addr) {
                        let old_len = tab_state.client_connections.len();
                        tab_state.client_connections.push(addr);
                        tab_state.client_list_state.splice(old_len..old_len, 1);
                        cx.notify();
                    }
                }
                // 服务端目标集合变化: 刷新该 tab 全部发送任务的目标
                self.refresh_send_task_targets(&tab_id);
                // 重连恢复: 周期发送(hidden)与「已启用」的定时任务
                self.resume_auto_send_tasks(&tab_id, cx);
            }
            ConnectionEvent::ServerClientDisconnected(tab_id, addr) => {
                debug!(
                    "[handle_connection_events] 服务端客户端断开: tab_id={}, addr={}",
                    tab_id, addr
                );
                if let Some(clients) = self.server_clients.get_mut(&tab_id) {
                    clients.remove(&addr);
                }
                if let Some(map) = self.server_decoder_controls.get_mut(&tab_id) {
                    map.remove(&addr);
                }
                // 更新 ConnectionTabState 中的客户端连接列表
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    if let Some(idx) = tab_state.client_connections.iter().position(|&c| c == addr)
                    {
                        tab_state.client_connections.remove(idx);
                        tab_state.client_list_state.splice(idx..idx + 1, 0);
                    }
                    if tab_state.selected_client.as_ref() == Some(&addr) {
                        tab_state.selected_client = None;
                    }
                    cx.notify();
                }
                // 服务端目标集合变化: 刷新该 tab 全部发送任务的目标
                self.refresh_send_task_targets(&tab_id);
            }
            ConnectionEvent::ReplyRulesStoreReady(tab_id, store) => {
                // 服务端规则集共享状态就绪: 保存句柄, 并把 UI 当前规则集推进去
                //
                // 服务端为什么走事件下发而不是构造注入：server 先于 UI 就绪，
                // 且多客户端共享同一 store（决策 D-12 的对照说明）。
                self.server_reply_rules_stores
                    .insert(tab_id.clone(), store.clone());
                // 用进程级 store 的内容初始化服务端 store —— 二者内容始终一致，
                // 但服务端 store 是网络层的读入口，必须拿到同一份数据
                let config = self.reply_rules_config();
                store.replace(&config);
                store.set_connection_gates(self.storage.reply_connection_enabled_map());
                let total_rules: usize = config.connections.values().map(|v| v.len()).sum();
                debug!(
                    "[reply] 服务端 tab {} 规则集就绪: {} 条规则 / {} 个连接",
                    tab_id,
                    total_rules,
                    config.connections.len()
                );
                cx.notify();
            }
            ConnectionEvent::MessageReceived(tab_id, message) => {
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    let mut message = message.clone();
                    // 设置消息类型（对接收和发送的消息都设置）
                    message.set_message_type(if tab_state.message_input_mode == "text" {
                        MessageType::Text
                    } else {
                        MessageType::Hex
                    });
                    // 使用 GPUI list 自动测量高度，无需手动计算宽度
                    tab_state.add_message(message);
                    // 消息接收是关键事件，立即触发UI更新
                    cx.notify();
                }
            }
            ConnectionEvent::TaskProgress {
                tab_id,
                task_id,
                sent_items,
                total_items,
                round,
                status,
                pause_reason,
            } => {
                // 进度为节流上报, 只刷新展示, 不触碰消息列表
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    if let Some(entry) = tab_state.send_tasks.get_mut(&task_id) {
                        entry.state.sent_items = sent_items;
                        entry.state.total_items = total_items;
                        entry.state.round = round;
                        entry.state.status = status;
                        entry.state.pause_reason = pause_reason;
                        cx.notify();
                    }
                }
            }
            ConnectionEvent::TaskFinished {
                tab_id,
                task_id,
                reason,
            } => {
                if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                    if let Some(entry) = tab_state.send_tasks.get_mut(&task_id) {
                        entry.state.status = match reason {
                            TaskEndReason::Completed => TaskStatus::Finished,
                            TaskEndReason::Stopped => TaskStatus::Stopped,
                            TaskEndReason::Failed(msg) => TaskStatus::Failed(msg),
                        };
                        entry.state.pause_reason = None;
                        cx.notify();
                    }
                }
            }
        }
    }
}

impl Drop for NetAssistantApp {
    fn drop(&mut self) {
        debug!("[应用关闭] 开始关闭所有连接");

        let tab_ids: Vec<String> = self.connection_tabs.keys().cloned().collect();
        for tab_id in tab_ids {
            // 在drop中无法使用cx.notify()，但close_tab的主要功能是断开连接，即使没有UI更新也没关系
            // 重新定义一个内部方法来处理关闭连接但不更新UI的逻辑
            if let Some(tab_state) = self.connection_tabs.get_mut(&tab_id) {
                tab_state.disconnect();
            }

            if self.connection_tabs.shift_remove(&tab_id).is_some() {
                debug!("[关闭标签页] 移除标签页状态: {}", tab_id);
            }

            self.message_input_enter_subscriptions.remove(&tab_id);
            self.keep_last_subscriptions.remove(&tab_id);
            self.search_subscriptions.remove(&tab_id);
            self.periodic_sync_subscriptions.remove(&tab_id);

            // 清理客户端连接发送器
            if self.client_write_senders.remove(&tab_id).is_some() {
                debug!("[关闭标签页] 移除客户端连接发送器: {}", tab_id);
            }

            // 清理服务端客户端连接
            if self.server_clients.remove(&tab_id).is_some() {
                debug!("[关闭标签页] 移除服务端客户端连接: {}", tab_id);
            }
        }

        debug!("[应用关闭] 所有连接已关闭");
    }
}

impl Render for NetAssistantApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 上次更新结果提示：等到这里 Root 已经挂载，push_notification 才安全
        if let Some((success, version)) = self.update.applied_notice.take() {
            let notification = if success {
                Notification::success(t!("update.applied_success", version => version).to_string())
            } else {
                Notification::warning(t!("update.applied_failed", version => version).to_string())
            };
            window.push_notification(notification, cx);
        }
        MainWindow::new(self, cx).render(window, cx)
    }
}

/// 计算多行 Input 按下 Ctrl+Enter 时自动插入的「换行 + 下一行缩进」片段
/// 在文本中的字节范围。
///
/// gpui-component 的 `enter()` 对 `secondary-enter` 与普通回车走同一分支, 会先插入
/// `"\n" + 缩进` 再 emit `InputEvent::PressEnter`, 故订阅回调里文本必然多出该片段。
/// 片段以 `\n` 开头、其后只有缩进空白(不含换行)、且紧邻光标左侧, 因此从光标向前
/// 跳过空白后遇到的第一个换行符即为它。
///
/// `caret` 为按键后的光标字节偏移; 定位失败返回 `None`。
fn inserted_newline_span(raw: &str, caret: usize) -> Option<std::ops::Range<usize>> {
    let caret = caret.min(raw.len());
    if !raw.is_char_boundary(caret) {
        return None;
    }
    let head = raw[..caret].trim_end_matches(|c: char| c.is_whitespace() && c != '\n' && c != '\r');
    if head.ends_with('\n') {
        Some(head.len() - 1..caret)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::inserted_newline_span;

    /// 断言插入片段范围, 并顺带校验剔除后的文本与光标落点
    fn assert_span(raw: &str, caret: usize, expect: Option<(usize, usize)>, cleaned: &str) {
        let got = inserted_newline_span(raw, caret).map(|r| (r.start, r.end));
        assert_eq!(got, expect, "raw={raw:?} caret={caret}");
        if let Some((start, end)) = expect {
            assert_eq!(format!("{}{}", &raw[..start], &raw[end..]), cleaned);
        }
    }

    #[test]
    fn span_at_end_of_text() {
        assert_span("hello\n", 6, Some((5, 6)), "hello");
    }

    #[test]
    fn span_at_start_of_text() {
        assert_span("\nhello", 1, Some((0, 1)), "hello");
    }

    #[test]
    fn span_in_middle_of_text() {
        assert_span("ab\ncd", 3, Some((2, 3)), "abcd");
    }

    #[test]
    fn span_with_indent() {
        assert_span("{\n  \"a\": 1\n    ", 15, Some((10, 15)), "{\n  \"a\": 1");
    }

    #[test]
    fn span_on_empty_input() {
        assert_span("\n", 1, Some((0, 1)), "");
    }

    #[test]
    fn span_keeps_user_trailing_spaces() {
        assert_span("abc   \n", 7, Some((6, 7)), "abc   ");
    }

    #[test]
    fn span_none_without_inserted_newline() {
        assert_span("abc", 3, None, "abc");
    }
}
