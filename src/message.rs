use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// 消息方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageDirection {
    Sent,
    Received,
}

impl fmt::Display for MessageDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageDirection::Sent => write!(f, "{}", t!("message.direction_sent")),
            MessageDirection::Received => write!(f, "{}", t!("message.direction_received")),
        }
    }
}

/// 消息类型（用于标识发送时的模式）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageType {
    Text,
    Hex,
}

/// 消息显示模式（用于消息列表内容格式化切换）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageDisplayMode {
    /// 原始内容
    #[default]
    Normal,
    /// JSON 美化格式（2空格缩进、换行）
    JsonPretty,
    /// JSON 压缩格式（无空格无换行）
    JsonMinified,
}

impl MessageDisplayMode {
    /// 显示标签
    pub fn label(self) -> Cow<'static, str> {
        match self {
            Self::Normal => t!("display_mode.normal"),
            Self::JsonPretty => t!("display_mode.json_pretty"),
            Self::JsonMinified => t!("display_mode.json_minified"),
        }
    }
}

impl fmt::Display for MessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageType::Text => write!(f, "{}", t!("message.type_text")),
            MessageType::Hex => write!(f, "{}", t!("message.type_hex")),
        }
    }
}

/// 单条消息记录
///
/// Clone 为手动实现(view_cache 不可派生克隆,且克隆时重置缓存)
#[derive(Debug)]
pub struct Message {
    /// 进程内单调递增 id（替代 UUID：省一次随机数生成与 36 字节 String 分配）。
    /// 仅用于 UI key/搜索定位，不参与导出与日志。
    pub id: u64,
    /// 发送/接收时刻（UTC）。时间是**唯一真源**，展示文本由 `timestamp_text()` 派生，
    /// 记录里不再保存格式化后的字符串（省一次分配，且可参与时间运算）。
    at: chrono::DateTime<chrono::Utc>,
    pub direction: MessageDirection,
    pub message_type: MessageType,
    /// 原始字节。用 `Arc<[u8]>` 而非 `Vec<u8>`：网络层收到的帧需要**同时**喂给
    /// 规则引擎（`RxFrame`）与本消息记录（P-6），共享同一份缓冲可省掉一次拷贝；
    /// 日志/导出时的 `Message::clone()` 也退化为引用计数递增。
    pub raw_data: Arc<[u8]>,
    pub source: Option<String>,
    /// 源地址是否为非预期地址（如UDP广播场景下，回复来自非目标地址）
    pub source_unexpected: bool,
    /// MQTT 主题标签（PUBLISH 的 topic）；非 MQTT 连接恒为 None（规划 §5.4）。
    pub topic: Option<String>,
    /// MQTT PUBLISH 的 retain 标记（消息列表 topic pill 旁小标记）；非 MQTT 恒 false
    pub retain: bool,
    /// 双槽视图缓存（Raw 常驻 + 一个 Rendered）。
    ///
    /// 真源只有 `raw_data` + `message_type`；文本/十六进制、JSON 美化、管道输出都是
    /// **派生**结果。Clone 时重置为 None（日志/导出克隆无需携带缓存）。
    view_cache: Mutex<ViewCache>,
    /// 管道计算结果（派生视图；指纹不符即视为无效）
    derived: Mutex<Option<Derived>>,
}

/// 视图缓存键：同一条消息可能被要求呈现成不同形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewKey {
    /// 原始内容的格式化投影（JSON 美化 / 压缩）
    RawFormatted(MessageDisplayMode),
    /// 管道视图：由管道指纹 + 输出格式共同决定
    Pipeline {
        view_fp: u64,
        mode: MessageDisplayMode,
    },
}

/// 双槽视图缓存：Raw 常驻 + 一个 Rendered。
///
/// 规划 A1：渲染闭包会同时取 `raw_text()`（收藏/搜索键）与格式化后的展示文本，
/// 单槽会让两者互相踢槽、每帧重算。Raw 与 Rendered 分开存即可消除抖动。
#[derive(Debug, Default)]
struct ViewCache {
    raw: Option<Arc<str>>,
    rendered: Option<(ViewKey, Arc<str>)>,
}

/// 管道对单条消息的计算状态（三态）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PipeStatus {
    /// 成功
    Ok,
    /// 第 N 步失败（从 1 计）
    Failed { step: u8 },
    /// 未处理（管道未启用 / 洪泛跳过 / 发送方向）
    #[default]
    Skipped,
}

impl PipeStatus {
    /// 列表角标文案；`None` 表示不需要提示
    #[allow(dead_code)]
    pub fn badge(self) -> Option<String> {
        match self {
            PipeStatus::Ok => None,
            PipeStatus::Failed { step } => {
                Some(t!("message.pipe_failed_badge", step = step).to_string())
            }
            PipeStatus::Skipped => None,
        }
    }
}

/// 单条消息的管道结果（单槽：指纹不符即视为无效）
#[derive(Debug, Clone)]
pub struct Derived {
    /// 管道指纹（步骤 + 密钥材料）
    pub view_fp: u64,
    /// 展示文本；主值是 JSON 时为其序列化文本。超 64 KB 时为 None（显示时按需重算）
    pub text: Option<Arc<str>>,
    pub status: PipeStatus,
}

/// 全局消息 id 计数器：进程内单调递增（Relaxed 足够，仅需唯一性）。
static NEXT_MESSAGE_ID: AtomicU64 = AtomicU64::new(1);

fn next_message_id() -> u64 {
    NEXT_MESSAGE_ID.fetch_add(1, Ordering::Relaxed)
}

impl Message {
    pub fn new(
        direction: MessageDirection,
        raw_data: impl Into<Arc<[u8]>>,
        message_type: MessageType,
    ) -> Self {
        let raw_data: Arc<[u8]> = raw_data.into();
        Self {
            id: next_message_id(),
            at: chrono::Utc::now(),
            direction,
            message_type,
            raw_data,
            source: None,
            source_unexpected: false,
            topic: None,
            retain: false,
            view_cache: Mutex::new(ViewCache::default()),
            derived: Mutex::new(None),
        }
    }

    /// 注入 MQTT 传输元数据（topic/retain）。`Message::new` 默认 topic=None、retain=false，
    /// 既有构造点零改动；仅 MQTT 读路径经此 builder 填充（规划 §5.4）。
    pub fn with_transport(mut self, topic: Option<String>, retain: bool) -> Self {
        self.topic = topic;
        self.retain = retain;
        self
    }

    pub fn with_source(mut self, source: String) -> Self {
        self.source = Some(source);
        self
    }

    /// 设置来源并标记是否为非预期地址（IP部分与 expected_host 不匹配时为 true）
    pub fn with_unexpected_source(mut self, source: String, expected_host: &str) -> Self {
        let is_unexpected = match source.split(':').next() {
            Some(source_ip) => source_ip != expected_host,
            None => false,
        };
        self.source = Some(source);
        self.source_unexpected = is_unexpected;
        self
    }

    /// 发送/接收时刻（UTC）。
    ///
    /// 时间只有这一份值：UI、导出、日志的文本都由 [`format_timestamp`] 派生，
    /// 因此任何需要"算时间"的地方（`rx.received_at`、时间差、图表横轴）直接用这个值，
    /// 不必反解析字符串。
    pub fn at(&self) -> chrono::DateTime<chrono::Utc> {
        self.at
    }

    /// 展示/导出用时间文本。输出格式与旧 `timestamp` 字段**逐字节一致**，
    /// 兼容性由 `test_timestamp_text_format_contract` 守住。
    pub fn timestamp_text(&self) -> String {
        format_timestamp(self.at)
    }

    fn compute_content(raw_data: &[u8], message_type: MessageType) -> String {
        match message_type {
            MessageType::Text => match std::str::from_utf8(raw_data) {
                Ok(text) => text.to_string(),
                Err(_) => t!("message.non_utf8").to_string(),
            },
            MessageType::Hex => raw_data
                .iter()
                .map(|b| format!("{:02X}", b))
                .collect::<Vec<String>>()
                .join(" "),
        }
    }

    /// 原始内容的文本投影（Text 原样 / Hex 十六进制），惰性计算并写入 Raw 槽。
    ///
    /// 这是**不经过任何展示管线**的基准文本：搜索、导出、日志、收藏都基于它，
    /// 保证它们与显示格式解耦。全量扫描路径请改用 [`raw_text_transient`]。
    pub fn raw_text(&self) -> Arc<str> {
        if let Ok(cache) = self.view_cache.lock()
            && let Some(text) = cache.raw.as_ref()
        {
            return text.clone();
        }
        let text: Arc<str> = Arc::from(Self::compute_content(&self.raw_data, self.message_type));
        if let Ok(mut cache) = self.view_cache.lock() {
            cache.raw = Some(text.clone());
        }
        text
    }

    /// 不写缓存的原始文本投影，供搜索/导出/日志等**全量扫描**路径使用。
    ///
    /// 文本消息在合法 UTF-8 时直接借用原始字节（零分配）。全量扫描若走
    /// [`raw_text`]，会把上万条消息的缓存槽全部占满，并把可见行已算好的
    /// 格式化结果挤出去，造成每拍重算——这里刻意不碰缓存。
    pub fn raw_text_transient(&self) -> Cow<'_, str> {
        match self.message_type {
            MessageType::Text => match std::str::from_utf8(&self.raw_data) {
                Ok(text) => Cow::Borrowed(text),
                Err(_) => Cow::Owned(t!("message.non_utf8").to_string()),
            },
            MessageType::Hex => Cow::Owned(Self::compute_content(&self.raw_data, MessageType::Hex)),
        }
    }

    pub fn set_message_type(&mut self, message_type: MessageType) {
        // 幂等优化: 类型未变时不做任何事。
        // 事件泵批处理对每条消息调用此方法，压测洪泛下避免无谓的缓存失效。
        if self.message_type == message_type {
            return;
        }
        self.message_type = message_type;
        // 基准投影已变化，所有派生视图一并失效
        if let Ok(mut cache) = self.view_cache.lock() {
            cache.raw = None;
            cache.rendered = None;
        }
    }

    /// 写入管道计算结果（覆盖旧结果）
    pub fn set_derived(&self, derived: Derived) {
        if let Ok(mut slot) = self.derived.lock() {
            *slot = Some(derived);
        }
        // 缓存槽按指纹键控，旧指纹的文本不会命中；这里不主动清空以避免与渲染并发争用
    }

    /// 丢弃管道结果（切回原始视图 / 管道禁用时）
    pub fn clear_derived(&self) {
        if let Ok(mut slot) = self.derived.lock() {
            *slot = None;
        }
    }

    /// 当前管道状态（无结果视为未处理）
    pub fn pipe_status(&self) -> PipeStatus {
        self.derived
            .lock()
            .ok()
            .and_then(|slot| slot.as_ref().map(|derived| derived.status))
            .unwrap_or(PipeStatus::Skipped)
    }

    /// 管道结果的展示文本（带缓存）。
    ///
    /// - 指纹匹配且有驻留文本 → 按格式排版后缓存；
    /// - 指纹匹配但文本未驻留（超 64 KB）→ 调用 `compute` 按需重算；
    /// - 指纹不匹配或没有结果 → 回退原始投影（由调用方保证已重算，理论上不触发）。
    pub fn pipeline_text(
        &self,
        view_fp: u64,
        mode: MessageDisplayMode,
        compute: impl FnOnce() -> Option<Arc<str>>,
    ) -> Arc<str> {
        let key = ViewKey::Pipeline { view_fp, mode };
        if let Ok(cache) = self.view_cache.lock()
            && let Some((cached_key, text)) = cache.rendered.as_ref()
            && *cached_key == key
        {
            return text.clone();
        }
        let derived = self.derived.lock().ok().and_then(|slot| slot.clone());
        let text: Arc<str> = match derived {
            Some(derived) if derived.view_fp == view_fp => {
                let base = match derived.text {
                    Some(text) => text,
                    None => match compute() {
                        Some(text) => text,
                        None => return self.status_text(derived.status),
                    },
                };
                // 管道输出格式与原始类型无关：hex 输入解密出 JSON 时同样要能美化
                Arc::from(format_json_text(&base, mode))
            }
            _ => return self.raw_text(),
        };
        if let Ok(mut cache) = self.view_cache.lock() {
            cache.rendered = Some((key, text.clone()));
        }
        text
    }

    /// 失败/未处理时的占位文本（不泄漏原始密文，避免误以为是明文）
    fn status_text(&self, status: PipeStatus) -> Arc<str> {
        match status {
            PipeStatus::Failed { step } => {
                Arc::from(t!("message.pipe_failed_inline", step = step).to_string())
            }
            PipeStatus::Skipped => Arc::from(t!("message.pipe_skipped_inline").to_string()),
            PipeStatus::Ok => self.raw_text(),
        }
    }

    /// 获取原始视图下的内容（惰性计算并写入缓存）。
    ///
    /// `Normal` 即原始投影；JSON 美化/压缩由原始投影派生。仅可见项产生计算开销。
    pub fn display_text(&self, mode: MessageDisplayMode) -> Arc<str> {
        if mode == MessageDisplayMode::Normal {
            return self.raw_text();
        }
        let key = ViewKey::RawFormatted(mode);
        if let Ok(cache) = self.view_cache.lock()
            && let Some((cached_key, text)) = cache.rendered.as_ref()
            && *cached_key == key
        {
            return text.clone();
        }
        let base = self.raw_text();
        // 十六进制视图不做 JSON 格式化（与既有行为一致）
        let formatted: Arc<str> = if self.message_type == MessageType::Text {
            Arc::from(format_json_text(&base, mode))
        } else {
            base
        };
        if let Ok(mut cache) = self.view_cache.lock() {
            cache.rendered = Some((key, formatted.clone()));
        }
        formatted
    }
}

// 手动实现 Clone: view_cache(Mutex)不可派生克隆,且克隆件(日志/导出)无需携带缓存
impl Clone for Message {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            at: self.at,
            direction: self.direction,
            message_type: self.message_type,
            raw_data: self.raw_data.clone(),
            source: self.source.clone(),
            source_unexpected: self.source_unexpected,
            topic: self.topic.clone(),
            retain: self.retain,
            view_cache: Mutex::new(ViewCache::default()),
            derived: Mutex::new(None),
        }
    }
}

/// 消息时间文本格式（UI、TXT/JSON/CSV 导出、日志文件共用的唯一格式来源）。
///
/// 存储层只有 `DateTime<Utc>`，展示时转本地时区。改这里等于同时改变
/// 导出文件与日志文件的格式，属于对外契约变更——已有脚本会因此失效。
pub fn format_timestamp(at: chrono::DateTime<chrono::Utc>) -> String {
    at.with_timezone(&chrono::Local)
        .format("%Y-%m-%d %H:%M:%S.%3f")
        .to_string()
}

/// 对文本进行 JSON 格式化处理。
/// - `JsonPretty`：美化（2空格缩进、换行）
/// - `JsonMinified`：压缩（无空格无换行）
/// - `Normal`：原样返回
/// 解析失败时原样返回。
pub fn format_json_text(text: &str, mode: MessageDisplayMode) -> String {
    match mode {
        MessageDisplayMode::Normal => text.to_string(),
        MessageDisplayMode::JsonPretty => match serde_json::from_str::<serde_json::Value>(text) {
            Ok(value) => serde_json::to_string_pretty(&value).unwrap_or_else(|_| text.to_string()),
            Err(_) => text.to_string(),
        },
        MessageDisplayMode::JsonMinified => match serde_json::from_str::<serde_json::Value>(text) {
            Ok(value) => serde_json::to_string(&value).unwrap_or_else(|_| text.to_string()),
            Err(_) => text.to_string(),
        },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteItem {
    pub id: String,
    pub content: String,
    pub message_type: MessageType,
    pub remark: String,
    pub created_at: String,
}

impl FavoriteItem {
    pub fn new(content: String, message_type: MessageType, remark: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            content,
            message_type,
            remark,
            created_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        }
    }
}

pub type FavoritesMap = HashMap<String, Vec<FavoriteItem>>;

/// 默认「保留最后 N 条」条数（0 = 不限制）。
pub const DEFAULT_KEEP_LAST: usize = 10_000;

/// 「保留最后 N 条」的上限，防止手误输入超大值（10_000_000 条约 2.4 GB）。
pub const MAX_KEEP_LAST: usize = 10_000_000;

/// 触发裁剪的滞后量：积累到 keep_last + slack 才裁回 keep_last，
/// 把一次 O(N) 的 memmove 摊薄到 slack 次追加上。
fn evict_slack(keep_last: usize) -> usize {
    (keep_last / 30).max(1)
}

/// 窗口口径的三态计数（仅接收方向；与图表序列口径不同）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewCounters {
    pub ok: usize,
    pub failed: usize,
    pub skipped: usize,
}

impl ViewCounters {
    fn record(&mut self, status: PipeStatus) {
        match status {
            PipeStatus::Ok => self.ok += 1,
            PipeStatus::Failed { .. } => self.failed += 1,
            PipeStatus::Skipped => self.skipped += 1,
        }
    }

    fn unrecord(&mut self, status: PipeStatus) {
        match status {
            PipeStatus::Ok => self.ok = self.ok.saturating_sub(1),
            PipeStatus::Failed { .. } => self.failed = self.failed.saturating_sub(1),
            PipeStatus::Skipped => self.skipped = self.skipped.saturating_sub(1),
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// 消息列表状态
///
/// 尾部追加 + 可选按条数淘汰：`keep_last` 为 0 时不淘汰，否则只保留最后
/// `keep_last` 条。不变式：仅当标签页的「自动滚动」开启时才可能非 0，
/// 这样头部淘汰只会发生在视口跟随尾部、用户不可见的时刻。
#[derive(Debug, Clone)]
pub struct MessageListState {
    /// 使用 Arc 包装，渲染时 clone 仅增加引用计数（O(1)），避免每帧克隆整个 Vec。
    /// 写入时通过 `Arc::make_mut` 获取可变引用，refcount==1 时零拷贝。
    pub messages: Arc<Vec<Message>>,
    pub total_sent: usize,
    pub total_received: usize,
    /// 保留最后 N 条；0 = 不限制（不淘汰）。
    pub keep_last: usize,
    /// 当前保留窗口内的管道三态计数（仅接收方向）
    pub view_counters: ViewCounters,
}

impl Default for MessageListState {
    fn default() -> Self {
        Self {
            messages: Arc::new(Vec::new()),
            total_sent: 0,
            total_received: 0,
            keep_last: DEFAULT_KEEP_LAST,
            view_counters: ViewCounters::default(),
        }
    }
}

impl MessageListState {
    pub fn new() -> Self {
        Self::default()
    }

    /// 精确裁剪到 keep_last；返回被丢弃条数。keep_last == 0 时不动。
    ///
    /// 注意：无需淘汰时必须在 `Arc::make_mut` 之前返回。导出等路径会 clone 这个 Arc
    /// （refcount>1），此时 make_mut 会整体深拷贝整个 Vec，白白付出几十~几百 MB。
    fn evict(&mut self) -> usize {
        let keep_last = self.keep_last;
        let len = self.messages.len();
        if keep_last == 0 || len <= keep_last {
            return 0;
        }
        let dropped = len - keep_last;
        // 边摘边按被摘项的状态递减窗口计数（规划 A3）
        let mut counters = self.view_counters;
        for message in Arc::make_mut(&mut self.messages).drain(0..dropped) {
            if message.direction == MessageDirection::Received {
                counters.unrecord(message.pipe_status());
            }
        }
        self.view_counters = counters;
        dropped
    }

    /// 滞后裁剪，常规追加路径使用。未超过阈值时不产生任何开销。
    fn evict_with_hysteresis(&mut self) -> usize {
        if self.keep_last == 0
            || self.messages.len() <= self.keep_last + evict_slack(self.keep_last)
        {
            return 0;
        }
        self.evict()
    }

    /// 设置保留条数并**立即**精确裁剪（不走滞后），返回被丢弃条数。
    ///
    /// 用户显式改设置时要求立刻看到效果（内存立刻释放、条数立刻收敛）。
    pub fn set_keep_last(&mut self, keep_last: usize) -> usize {
        self.keep_last = keep_last;
        self.evict()
    }

    /// 添加一条消息，返回被淘汰条数。
    pub fn add_message(&mut self, message: Message) -> usize {
        match message.direction {
            MessageDirection::Sent => self.total_sent += 1,
            MessageDirection::Received => {
                self.total_received += 1;
                self.view_counters.record(message.pipe_status());
            }
        }
        Arc::make_mut(&mut self.messages).push(message);
        self.evict_with_hysteresis()
    }

    /// 批量添加消息，返回被淘汰条数。相比逐条 add_message，仅重建一次 Arc 且只做一次
    /// reserve，显著降低高并发消息洪泛下的开销。
    pub fn add_messages_batch(&mut self, new_messages: Vec<Message>) -> usize {
        if new_messages.is_empty() {
            return 0;
        }
        for message in &new_messages {
            match message.direction {
                MessageDirection::Sent => self.total_sent += 1,
                MessageDirection::Received => {
                    self.total_received += 1;
                    self.view_counters.record(message.pipe_status());
                }
            }
        }
        let messages = Arc::make_mut(&mut self.messages);
        messages.reserve(new_messages.len());
        messages.extend(new_messages);
        self.evict_with_hysteresis()
    }

    /// 用网络层精确计数覆盖显示计数(接收/发送 total)。
    ///
    /// 洪泛压测下 UI 侧按批次累加可能漏计(通道限流时), 每拍以网络层原子计数快照为准覆盖,
    /// 使展示计数与网络层真实收发一致。
    pub fn sync_totals(&mut self, total_received: u64, total_sent: u64) {
        self.total_received = total_received as usize;
        self.total_sent = total_sent as usize;
    }

    /// 累计消息总数（含已丢弃的）
    pub fn total_messages(&self) -> usize {
        self.total_sent + self.total_received
    }

    pub fn clear_messages(&mut self) {
        self.messages = Arc::new(Vec::new());
        self.total_sent = 0;
        self.total_received = 0;
        self.view_counters.reset();
    }

    /// 对当前保留窗口重新统计三态（切视图 / 重算后调用）
    pub fn recount_views(&mut self) {
        let mut counters = ViewCounters::default();
        for message in self.messages.iter() {
            if message.direction == MessageDirection::Received {
                counters.record(message.pipe_status());
            }
        }
        self.view_counters = counters;
    }
}

#[cfg(test)]
mod tests {
    use super::{Message, MessageDirection, MessageDisplayMode, MessageListState, MessageType};
    use rust_i18n::t;
    use std::sync::Arc;

    #[test]
    fn test_message_creation() {
        let text_message = Message::new(
            MessageDirection::Sent,
            b"Hello World".to_vec(),
            MessageType::Text,
        );
        assert_eq!(text_message.direction, MessageDirection::Sent);
        assert_eq!(&*text_message.raw_data, &b"Hello World"[..]);
        assert_eq!(text_message.message_type, MessageType::Text);
        assert!(text_message.id > 0);
        assert!(!text_message.timestamp_text().is_empty());
        assert_eq!(text_message.source, None);

        let hex_message = Message::new(
            MessageDirection::Received,
            b"48656c6c6f".to_vec(),
            MessageType::Hex,
        );
        assert_eq!(hex_message.direction, MessageDirection::Received);
        assert_eq!(&*hex_message.raw_data, &b"48656c6c6f"[..]);
        assert_eq!(hex_message.message_type, MessageType::Hex);
        assert!(hex_message.id > 0);
        assert!(!hex_message.timestamp_text().is_empty());
        assert_eq!(hex_message.source, None);
    }

    #[test]
    fn test_message_default_transport_is_none() {
        // Message::new 默认 topic=None、retain=false，既有构造点语义不变
        let message = Message::new(MessageDirection::Received, b"x".to_vec(), MessageType::Text);
        assert_eq!(message.topic, None);
        assert!(!message.retain);
    }

    #[test]
    fn test_message_with_transport_sets_topic_and_retain() {
        let message = Message::new(MessageDirection::Received, b"x".to_vec(), MessageType::Text)
            .with_transport(Some("sensor/1".to_string()), true);
        assert_eq!(message.topic.as_deref(), Some("sensor/1"));
        assert!(message.retain);

        // clone 保留传输元数据（日志/导出路径）
        let clone = message.clone();
        assert_eq!(clone.topic.as_deref(), Some("sensor/1"));
        assert!(clone.retain);
    }

    #[test]
    fn test_message_with_source() {
        let message = Message::new(MessageDirection::Sent, b"Test".to_vec(), MessageType::Text)
            .with_source("127.0.0.1:1234".to_string());

        assert_eq!(message.source, Some("127.0.0.1:1234".to_string()));
    }

    /// 时间文本格式契约：UI、TXT/JSON/CSV 导出、日志文件共用同一格式，
    /// 改动会让用户已有的解析脚本失效，因此钉死在测试里。
    #[test]
    fn test_timestamp_text_format_contract() {
        use chrono::{TimeZone, Utc};

        let at = Utc.with_ymd_and_hms(2026, 12, 16, 1, 3, 12).unwrap()
            + chrono::Duration::milliseconds(345);
        let text = super::format_timestamp(at);

        // "YYYY-MM-DD HH:MM:SS.mmm" = 23 字符
        assert_eq!(text.len(), 23, "时间文本格式变了: {}", text);
        assert!(text.ends_with(".345"), "毫秒精度丢失: {}", text);
        assert_eq!(&text[4..5], "-", "日期分隔符变了: {}", text);
        assert_eq!(&text[10..11], " ", "日期与时间之间应为空格: {}", text);
        assert_eq!(&text[13..14], ":", "时间分隔符变了: {}", text);
    }

    /// 时间真源是 `DateTime<Utc>`：时刻在构造时一次性确定，不随后续展示变化。
    #[test]
    fn test_at_recorded_at_construction_and_monotonic() {
        let first = Message::new(MessageDirection::Received, b"a".to_vec(), MessageType::Text);
        let second = Message::new(MessageDirection::Received, b"b".to_vec(), MessageType::Text);

        assert!(second.at() >= first.at(), "后创建的消息时刻不应早于前一条");
        assert!(first.at() <= chrono::Utc::now(), "时刻不应晚于当前时间");
        assert_eq!(first.timestamp_text(), first.timestamp_text());
    }

    #[test]
    fn test_set_message_type_idempotent() {
        // 同类型重复设置: 幂等跳过，内容保持不变
        let mut message =
            Message::new(MessageDirection::Sent, b"Hello".to_vec(), MessageType::Text);
        message.set_message_type(MessageType::Text);
        assert_eq!(&*message.raw_text(), "Hello");

        // 切换类型: 基准投影随类型变化
        message.set_message_type(MessageType::Hex);
        assert_eq!(&*message.raw_text(), "48 65 6C 6C 6F");

        // 切回原类型: 恢复文本内容
        message.set_message_type(MessageType::Text);
        assert_eq!(&*message.raw_text(), "Hello");
    }

    #[test]
    fn test_display_text_lazy_cache() {
        use super::MessageDisplayMode;

        let json = br#"{"name":"test","value":1}"#.to_vec();
        let message = Message::new(MessageDirection::Received, json, MessageType::Text);

        // Normal 模式: 即原始投影
        assert_eq!(
            &*message.display_text(MessageDisplayMode::Normal),
            r#"{"name":"test","value":1}"#
        );

        // JsonPretty: 惰性计算并缓存(多次调用结果一致)
        let pretty = message.display_text(MessageDisplayMode::JsonPretty);
        assert!(pretty.contains('\n'), "美化后应含换行: {}", pretty);
        assert_eq!(message.display_text(MessageDisplayMode::JsonPretty), pretty);

        // JsonMinified: 与基础内容一致(本就是压缩 JSON)
        assert_eq!(
            &*message.display_text(MessageDisplayMode::JsonMinified),
            r#"{"name":"test","value":1}"#
        );

        // 非 JSON 文本: 格式化失败时原样返回
        let plain = Message::new(MessageDirection::Sent, b"Hello".to_vec(), MessageType::Text);
        assert_eq!(
            &*plain.display_text(MessageDisplayMode::JsonPretty),
            "Hello"
        );
    }

    #[test]
    fn test_view_cache_invalidated_by_set_message_type() {
        use super::MessageDisplayMode;

        let mut message =
            Message::new(MessageDirection::Sent, b"Hello".to_vec(), MessageType::Text);
        assert_eq!(
            &*message.display_text(MessageDisplayMode::JsonPretty),
            "Hello"
        );

        // 切换类型后派生视图应失效,按新的原始投影重新计算
        message.set_message_type(MessageType::Hex);
        assert_eq!(
            &*message.display_text(MessageDisplayMode::JsonPretty),
            "48 65 6C 6C 6F"
        );
    }

    #[test]
    fn test_clone_drops_view_cache() {
        use super::MessageDisplayMode;

        let message = Message::new(MessageDirection::Sent, b"Hello".to_vec(), MessageType::Text);
        let _ = message.display_text(MessageDisplayMode::JsonPretty);

        // 克隆件(日志/导出路径)不携带视图缓存,但显示结果仍可按需重算
        let clone = message.clone();
        assert_eq!(
            &*clone.display_text(MessageDisplayMode::JsonPretty),
            "Hello"
        );
    }

    /// 全量扫描路径不得占用单槽缓存：否则一次搜索/导出会把上万条消息的
    /// 缓存槽全部改成 Raw，把可见行已算好的格式化结果挤掉。
    #[test]
    fn test_raw_text_transient_does_not_touch_cache() {
        let message = Message::new(
            MessageDirection::Received,
            b"hello".to_vec(),
            MessageType::Text,
        );
        assert_eq!(message.raw_text_transient().as_ref(), "hello");
        {
            let cache = message.view_cache.lock().unwrap();
            assert!(cache.raw.is_none(), "transient 投影不应写入缓存");
            assert!(cache.rendered.is_none());
        }

        // 非法 UTF-8 的回退文案与缓存路径保持一致
        let bad = Message::new(
            MessageDirection::Received,
            vec![0xff, 0xfe],
            MessageType::Text,
        );
        assert_eq!(
            bad.raw_text_transient().as_ref(),
            t!("message.non_utf8").to_string()
        );
        assert_eq!(&*bad.raw_text(), t!("message.non_utf8").to_string());
    }

    /// A1：Raw 槽常驻，交替取 raw_text 与格式化文本不再互相踢槽。
    #[test]
    fn test_view_cache_double_slot_no_thrash() {
        let message = Message::new(
            MessageDirection::Received,
            br#"{"a":1}"#.to_vec(),
            MessageType::Text,
        );
        let pretty = message.display_text(MessageDisplayMode::JsonPretty);
        let raw_first = message.raw_text();
        let pretty_again = message.display_text(MessageDisplayMode::JsonPretty);
        let raw_again = message.raw_text();

        // 指针相同 = 没有重算（Arc 复用）
        assert!(Arc::ptr_eq(&raw_first, &raw_again));
        assert!(Arc::ptr_eq(&pretty, &pretty_again));
        assert!(pretty.contains('\n'));
    }

    #[test]
    fn test_pipeline_text_uses_derived_and_status() {
        let message = Message::new(
            MessageDirection::Received,
            br#"{"a":1}"#.to_vec(),
            MessageType::Text,
        );
        message.set_derived(super::Derived {
            view_fp: 42,
            text: Some(Arc::from(r#"{"a":1}"#)),
            status: super::PipeStatus::Ok,
        });
        let text = message.pipeline_text(42, MessageDisplayMode::JsonPretty, || None);
        assert!(text.contains('\n'), "管道输出应按格式美化: {}", text);
        assert_eq!(message.pipe_status(), super::PipeStatus::Ok);

        // 指纹不符：回退原始投影，不误用旧管道结果
        let other = message.pipeline_text(43, MessageDisplayMode::Normal, || None);
        assert_eq!(&*other, r#"{"a":1}"#);
    }

    #[test]
    fn test_pipeline_text_failure_marker() {
        let message = Message::new(
            MessageDirection::Received,
            b"xx".to_vec(),
            MessageType::Text,
        );
        message.set_derived(super::Derived {
            view_fp: 7,
            text: None,
            status: super::PipeStatus::Failed { step: 2 },
        });
        let text = message.pipeline_text(7, MessageDisplayMode::Normal, || None);
        assert_eq!(
            &*text,
            t!("message.pipe_failed_inline", step = 2).to_string()
        );
        assert_eq!(
            super::PipeStatus::Failed { step: 2 }.badge(),
            Some(t!("message.pipe_failed_badge", step = 2).to_string())
        );
    }

    #[test]
    fn test_view_counters_follow_window() {
        let mut state = MessageListState::new();
        state.set_keep_last(2);

        let make = |status: super::PipeStatus| {
            let message =
                Message::new(MessageDirection::Received, b"x".to_vec(), MessageType::Text);
            message.set_derived(super::Derived {
                view_fp: 1,
                text: None,
                status,
            });
            message
        };

        state.add_message(make(super::PipeStatus::Ok));
        state.add_message(make(super::PipeStatus::Failed { step: 1 }));
        assert_eq!(state.view_counters.ok, 1);
        assert_eq!(state.view_counters.failed, 1);

        // 触发淘汰：最早那条 Ok 被摘掉，计数同步递减
        state.add_message(make(super::PipeStatus::Ok));
        state.add_message(make(super::PipeStatus::Skipped));
        state.add_message(make(super::PipeStatus::Ok));
        let total =
            state.view_counters.ok + state.view_counters.failed + state.view_counters.skipped;
        assert_eq!(total, state.messages.len());

        state.clear_messages();
        let total =
            state.view_counters.ok + state.view_counters.failed + state.view_counters.skipped;
        assert_eq!(total, 0);
    }

    /// 发送方向不计入三态（口径：仅接收）
    #[test]
    fn test_view_counters_ignore_sent() {
        let mut state = MessageListState::new();
        state.add_message(Message::new(
            MessageDirection::Sent,
            b"x".to_vec(),
            MessageType::Text,
        ));
        let total =
            state.view_counters.ok + state.view_counters.failed + state.view_counters.skipped;
        assert_eq!(total, 0);
    }

    #[test]
    fn test_message_list_state() {
        let mut state = MessageListState::new();

        assert_eq!(state.messages.len(), 0);
        assert_eq!(state.total_sent, 0);
        assert_eq!(state.total_received, 0);
        assert_eq!(state.total_messages(), 0);

        let sent_message = Message::new(
            MessageDirection::Sent,
            b"Sent message".to_vec(),
            MessageType::Text,
        );
        state.add_message(sent_message);

        assert_eq!(state.messages.len(), 1);
        assert_eq!(state.total_sent, 1);
        assert_eq!(state.total_received, 0);
        assert_eq!(state.total_messages(), 1);

        let received_message = Message::new(
            MessageDirection::Received,
            b"Received message".to_vec(),
            MessageType::Text,
        );
        state.add_message(received_message);

        assert_eq!(state.messages.len(), 2);
        assert_eq!(state.total_sent, 1);
        assert_eq!(state.total_received, 1);
        assert_eq!(state.total_messages(), 2);
    }

    /// 造一条内容为序号 i 的文本消息，便于断言保留窗口。
    fn numbered_message(i: usize) -> Message {
        Message::new(
            MessageDirection::Received,
            i.to_string().into_bytes(),
            MessageType::Text,
        )
    }

    /// 取消息内容中的序号。
    fn message_number(message: &Message) -> usize {
        String::from_utf8(message.raw_data.to_vec())
            .unwrap()
            .parse::<usize>()
            .unwrap()
    }

    #[test]
    fn test_message_list_append_within_cap() {
        let mut state = MessageListState::new();

        // 默认上限 10000，连续添加 100 条：不触发淘汰，最早的消息仍在头部
        for i in 0..100u8 {
            let dropped = state.add_message(Message::new(
                MessageDirection::Received,
                vec![i],
                MessageType::Hex,
            ));
            assert_eq!(dropped, 0);
        }
        assert_eq!(state.messages.len(), 100);
        assert_eq!(state.total_messages(), 100);
        assert_eq!(state.messages[0].raw_data.as_ref(), &[0u8][..]);
        assert_eq!(state.messages[99].raw_data.as_ref(), &[99u8][..]);
    }

    #[test]
    fn test_add_messages_batch_within_cap() {
        let mut state = MessageListState::new();

        let batch: Vec<Message> = (0..3u8)
            .map(|i| Message::new(MessageDirection::Received, vec![i], MessageType::Hex))
            .collect();
        assert_eq!(state.add_messages_batch(batch), 0);
        assert_eq!(state.messages.len(), 3);
        assert_eq!(state.total_received, 3);
        assert_eq!(state.messages[0].raw_data.as_ref(), &[0u8][..]);
        assert_eq!(state.messages[2].raw_data.as_ref(), &[2u8][..]);

        // 第二批：远未到上限，全部追加，头部未被丢弃
        let batch: Vec<Message> = (3..6u8)
            .map(|i| Message::new(MessageDirection::Sent, vec![i], MessageType::Hex))
            .collect();
        assert_eq!(state.add_messages_batch(batch), 0);
        assert_eq!(state.messages.len(), 6);
        assert_eq!(state.messages[0].raw_data.as_ref(), &[0u8][..]);
        assert_eq!(state.messages.last().unwrap().raw_data.as_ref(), &[5u8][..]);
        // 累计：3 接收 + 3 发送 = 6
        assert_eq!(state.total_messages(), 6);
    }

    #[test]
    fn test_add_messages_batch_empty() {
        let mut state = MessageListState::new();
        assert_eq!(state.add_messages_batch(Vec::new()), 0);
        assert_eq!(state.messages.len(), 0);
    }

    #[test]
    fn test_default_keep_last() {
        assert_eq!(
            MessageListState::default().keep_last,
            super::DEFAULT_KEEP_LAST
        );
        assert_eq!(super::DEFAULT_KEEP_LAST, 10_000);
    }

    #[test]
    fn test_keep_last_zero_never_evicts() {
        let mut state = MessageListState::new();
        assert_eq!(state.set_keep_last(0), 0);

        // 0 = 不限制：追加 50000 条也不能丢弃任何消息
        for i in 0..50_000usize {
            assert_eq!(state.add_message(numbered_message(i)), 0);
        }
        assert_eq!(state.messages.len(), 50_000);
        assert_eq!(message_number(&state.messages[0]), 0);
        assert_eq!(message_number(state.messages.last().unwrap()), 49_999);
    }

    #[test]
    fn test_keep_last_evicts_oldest() {
        let mut state = MessageListState::new();
        state.set_keep_last(100);
        let slack = super::evict_slack(100);

        for i in 0..500usize {
            let dropped = state.add_message(numbered_message(i));
            // 滞后裁剪：每次追加后长度不超过 keep_last + slack
            assert!(state.messages.len() <= 100 + slack);
            // 滞后窗口内不淘汰，超阈值时一次裁回 keep_last
            assert!(dropped == 0 || dropped >= slack + 1);
        }

        assert_eq!(state.messages.len(), 100);
        // 保留窗口是从尾部起来的连续区间
        let first = message_number(&state.messages[0]);
        assert_eq!(first + state.messages.len(), 500);
        assert_eq!(message_number(state.messages.last().unwrap()), 499);
    }

    #[test]
    fn test_add_messages_batch_evicts() {
        let mut state = MessageListState::new();
        state.set_keep_last(100);
        let slack = super::evict_slack(100);

        let mut total_dropped = 0;
        for batch_ix in 0..5usize {
            let batch: Vec<Message> = (0..50usize)
                .map(|i| numbered_message(batch_ix * 50 + i))
                .collect();
            total_dropped += state.add_messages_batch(batch);
            assert!(state.messages.len() <= 100 + slack);
        }

        assert!(total_dropped > 0);
        assert_eq!(state.messages.len(), 100);
        // 保留的是最后 100 条
        assert_eq!(message_number(&state.messages[0]), 150);
        assert_eq!(message_number(state.messages.last().unwrap()), 249);
    }

    #[test]
    fn test_no_drop_keeps_arc_shared() {
        // 无需淘汰时不得触发 Arc::make_mut 的深拷贝（导出路径会 clone 该 Arc）
        let mut state = MessageListState::new();
        for i in 0..10usize {
            state.add_message(numbered_message(i));
        }
        // 模拟导出：外部持有一份引用
        let export_ref = state.messages.clone();
        let ptr_before = Arc::as_ptr(&state.messages);

        // 0（不淘汰）与放大上限都不该产生任何拷贝
        assert_eq!(state.set_keep_last(0), 0);
        assert_eq!(state.set_keep_last(100), 0);
        assert_eq!(Arc::as_ptr(&state.messages), ptr_before);
        assert_eq!(export_ref.len(), 10);
    }

    #[test]
    fn test_set_keep_last_trims_immediately() {
        let mut state = MessageListState::new();
        for i in 0..1000usize {
            state.add_message(numbered_message(i));
        }
        assert_eq!(state.messages.len(), 1000);

        // 显式改设置不走滞后，立即精确裁剪
        assert_eq!(state.set_keep_last(100), 900);
        assert_eq!(state.messages.len(), 100);
        assert_eq!(message_number(&state.messages[0]), 900);

        // 放大上限不恢复已丢弃的消息
        assert_eq!(state.set_keep_last(500), 0);
        assert_eq!(state.messages.len(), 100);
    }

    #[test]
    fn test_batch_larger_than_keep_last() {
        let mut state = MessageListState::new();
        state.set_keep_last(10);

        let batch: Vec<Message> = (0..100usize).map(numbered_message).collect();
        let dropped = state.add_messages_batch(batch);

        assert_eq!(dropped, 90);
        assert_eq!(state.messages.len(), 10);
        // 保留本批最后 10 条
        assert_eq!(message_number(&state.messages[0]), 90);
        assert_eq!(message_number(state.messages.last().unwrap()), 99);
        // 累计计数不回退
        assert_eq!(state.total_received, 100);
    }

    #[test]
    fn test_messages_arc_zero_clone_on_render() {
        // 验证 Arc 化后渲染路径的 clone 仅增加引用计数
        let mut state = MessageListState::new();
        state.add_message(Message::new(
            MessageDirection::Received,
            b"test".to_vec(),
            MessageType::Text,
        ));

        // 模拟渲染时的 clone（Arc clone, O(1)）
        let render_ref1 = state.messages.clone();
        let render_ref2 = state.messages.clone();
        assert_eq!(Arc::strong_count(&state.messages), 3);

        // 通过 Arc::make_mut 写入时，由于 refcount>1 会触发克隆
        // 但渲染引用释放后（refcount==1），写入零拷贝
        drop(render_ref1);
        drop(render_ref2);
        assert_eq!(Arc::strong_count(&state.messages), 1);

        // 此时写入应零拷贝
        let ptr_before = Arc::as_ptr(&state.messages);
        state.add_message(Message::new(
            MessageDirection::Received,
            b"test2".to_vec(),
            MessageType::Text,
        ));
        let ptr_after = Arc::as_ptr(&state.messages);
        // refcount==1 时 Arc::make_mut 原地修改，指针不变
        assert_eq!(ptr_before, ptr_after);
    }
}
