//! MQTT 客户端（MQTT 3.1.1，基于 rumqttc）。
//!
//! 采用**双任务模型**（规划 §6.2）：
//! - 任务 A：纯事件循环，`loop { eventloop.poll() }`，**绝不调用** `AsyncClient` 方法；
//! - 任务 B：唯一持有 `AsyncClient`，消费写入通道（发布）、订阅控制通道（订阅/取消）
//!   与任务 A 的重连信号，并调用 `publish/subscribe/unsubscribe`。
//!
//! 之所以必须拆成两个任务：rumqttc 的 `publish/subscribe/...` 是向一个 cap 受限的
//! 内部通道投递请求并 await 容量，而该通道只由 `eventloop.poll()` 排空；同一任务既
//! 投递又排空，容量满时会自我阻塞、poll 停摆、连接僵死。
//!
//! MQTT 无服务端角色（规划 D-5），`MqttServer::start` 直接返回错误。

use crate::config::connection::{ClientConfig, Qos, ServerConfig};
use crate::core::message_processor::{DefaultMessageProcessor, MessageProcessor};
use crate::i18n::tr;
use crate::message::MessageType;
use crate::network::events::{
    ConnectionEvent, MqttCommand, MqttPublishFailure, MqttPublishMeta, MqttSubAckItem, NetCounters,
    ReceivedBatch, WireMessage,
};
use crate::network::interfaces::{NetworkConnection, NetworkServer};
use crate::network::protocol::frame::{flush_batch, process_frame_shared};
use crate::network::protocol::mqtt_transport;
use crate::network::protocol::subscription_tracker::{
    ACK_TIMEOUT, CHUNK_SIZE, SubscriptionTracker,
};
use crate::reply::ReplyRulesStore;
use crate::reply::exec::RuleWireMode;
use log::{debug, error, info, warn};
use rumqttc::{
    AsyncClient, Event, LastWill, MqttOptions, Outgoing, Packet, SubscribeFilter,
    SubscribeReasonCode,
};
use rust_i18n::t;
use smol::channel::{Sender, bounded as smol_bounded, unbounded as smol_unbounded};
use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

/// rumqttc 内部请求通道容量（发布速率由 broker 确认节奏天然背压；规划 §6.2）
pub(crate) const REQUEST_CHANNEL_CAP: usize = 10;

/// 发布写通道容量（F-4）。
///
/// 有界队列给「断线期间持续发送」一个明确的内存上界：任务 B 阻塞在
/// `client.publish().await`（rumqttc 内部通道满）时，生产端 `try_send` 失败即
/// 丢弃并告警，不会无界堆积，也不会阻塞 UI 或规则应答（F-5）。
pub(crate) const WRITE_CHANNEL_CAP: usize = 1024;

/// 单批聚合上限：达到即立即推送 `MessagesReceived`，避免洪泛订阅下批次无界增长（规划 §11）
pub(crate) const BATCH_MAX: usize = 64;

/// 取消后等待 DISCONNECT 报文写出的上限（规划 §6.2）。
///
/// 正常情况下任务 B 入队的 Disconnect 请求会在毫秒级被 poll 消费；该超时只用于
/// 兜底异常路径（broker 不回包、请求分支因 inflight 满/碰撞被禁用），避免退出挂死。
pub(crate) const DISCONNECT_DRAIN_TIMEOUT: Duration = Duration::from_secs(2);

/// `disconnect()` 等待任务 A（事件循环）退出的上限（规划 D-A/F1）。
///
/// 取 `DISCONNECT_DRAIN_TIMEOUT`（2s 排空上限）+ 余量：`manager` 在建新连接前会
/// `await` 旧实例的 `disconnect()`，任务 A 退出后其 `Disconnected` 必然先于新连接的
/// `ClientWriteSenderReady` 入队，从而避免旧连接的事件误删新连接的写通道。
pub(crate) const DISCONNECT_WAIT_TASK_TIMEOUT: Duration = Duration::from_secs(3);

/// broker 端点解析失败时的哨兵地址（规划 §6.3①：规则引擎 `source` 用哨兵兜底）
fn broker_endpoint_sentinel() -> SocketAddr {
    SocketAddr::from(([0, 0, 0, 0], 0))
}

/// 由配置构造 rumqttc `MqttOptions`（规划 §5.1 / §6.2）。
///
/// `client_id` 为空时强制 clean session：rumqttc 在「空 client_id + clean_session=false」
/// 时会 panic（`set_clean_session` 断言），此处提前规避。
fn build_options(config: &ClientConfig) -> Result<MqttOptions, String> {
    let settings = config.mqtt.clone().unwrap_or_default();
    // WebSocket 需完整 URL；TCP/TLS 仍传纯主机名
    let addr = mqtt_transport::broker_addr(&config.server_address, config.server_port, &settings);
    let mut options = MqttOptions::new(settings.client_id.clone(), addr, config.server_port);
    // KeepAlive 由 rumqttc 内建（自动 PINGREQ），无需自建心跳
    options.set_keep_alive(Duration::from_secs(settings.keep_alive_secs as u64));
    options.set_clean_session(settings.clean_session || settings.client_id.is_empty());
    if let Some(username) = &settings.username {
        options.set_credentials(
            username.clone(),
            settings.password.clone().unwrap_or_default(),
        );
    }
    if let Some(will) = &settings.will {
        options.set_last_will(LastWill::new(
            will.topic.clone(),
            will.payload.clone().into_bytes(),
            will.qos.to_rumqttc(),
            will.retain,
        ));
    }
    // 传输层：TCP（默认）/ TLS / WebSocket / WSS
    if let Some(transport) = mqtt_transport::select_transport(&settings)? {
        options.set_transport(transport);
    }
    Ok(options)
}

/// 把 broker `host:port` 解析为 `SocketAddr`（供 `Connected` 事件与规则引擎 `source` 使用）。
///
/// `lookup_host` 同时支持 IP 字面量与主机名；失败时返回哨兵地址（规划 §6.3①）。
pub(crate) async fn resolve_broker_endpoint(host: &str, port: u16) -> SocketAddr {
    let target = if host.contains(':') && !host.contains('[') {
        format!("[{}]:{}", host, port)
    } else {
        format!("{}:{}", host, port)
    };
    match tokio::net::lookup_host(&target).await {
        Ok(mut addrs) => addrs.next().unwrap_or_else(broker_endpoint_sentinel),
        Err(e) => {
            warn!(
                "MQTT broker 地址 '{}' 解析失败: {}（规则引擎 source 使用哨兵地址）",
                target, e
            );
            broker_endpoint_sentinel()
        }
    }
}

/// 把连接失败映射为可读文案：TLS 握手失败给出具体处置建议，其余保持原始错误。
fn describe_connect_error(err: &rumqttc::ConnectionError) -> String {
    match err {
        rumqttc::ConnectionError::Tls(rumqttc::TlsError::TLS(
            rustls::Error::InvalidCertificate(cert_err),
        )) => match cert_err {
            // rumqttc 用 broker 地址作为证书校验主机名，IP 连接 + 域名证书必失败
            rustls::CertificateError::NotValidForName
            | rustls::CertificateError::NotValidForNameContext { .. } => {
                t!("mqtt_net.tls_error_hostname").to_string()
            }
            rustls::CertificateError::UnknownIssuer => {
                t!("mqtt_net.tls_error_unknown_issuer").to_string()
            }
            _ => t!("mqtt_net.tls_error_generic", reason => err.to_string()).to_string(),
        },
        _ => err.to_string(),
    }
}

/// 同类告警去重：仅当文案与上次不同才发送（P4）。
///
/// 断网期间 rumqttc 按 backoff 周期反复失败，若每轮都发 `Warning`，底部提示会
/// 反复刷新。连接恢复（CONNACK）或进入终态时调用方需把 `last` 清空，
/// 否则「断开 → 重连 → 再断开」的第二次提示会被错误抑制。
pub(crate) fn should_emit_warning(last: &mut Option<String>, message: &str) -> bool {
    if last.as_deref() == Some(message) {
        return false;
    }
    *last = Some(message.to_string());
    true
}

/// 等着订阅在途批次腾出名额（有界等待，避免断线时永久阻塞任务 B）。
pub(crate) async fn wait_for_subscribe_slot(tracker: &Arc<StdMutex<SubscriptionTracker>>) {
    let mut waited = Duration::ZERO;
    let step = Duration::from_millis(20);
    while tracker.lock().map(|guard| guard.is_full()).unwrap_or(false) && waited < ACK_TIMEOUT {
        tokio::time::sleep(step).await;
        waited += step;
    }
}

/// 1s tick：把已超时的订阅批次作为失败逐 topic 回报（UI 据此自动关闭开关）。
pub(crate) async fn emit_expired_subscriptions(
    tracker: &Arc<StdMutex<SubscriptionTracker>>,
    event_sender: &Option<Sender<ConnectionEvent>>,
    config_id: &str,
) {
    let expired = match tracker.lock() {
        Ok(mut guard) => guard.expire(Instant::now()),
        Err(_) => return,
    };
    for items in expired {
        warn!("MQTT 订阅等待 SUBACK 超时（{} 个 topic）", items.len());
        if let Some(sender) = event_sender {
            let _ = sender
                .send(ConnectionEvent::MqttSubAck(config_id.to_string(), items))
                .await;
        }
    }
}

/// 按 `CHUNK_SIZE` 切块下发订阅，逐块登记 tracker；同步下发失败则回滚并回报失败。
async fn dispatch_subscribe(
    client: &AsyncClient,
    tracker: &Arc<StdMutex<SubscriptionTracker>>,
    event_sender: &Option<Sender<ConnectionEvent>>,
    config_id: &str,
    topics: Vec<(String, Qos)>,
) {
    for chunk in topics.chunks(CHUNK_SIZE) {
        wait_for_subscribe_slot(tracker).await;
        let names: Vec<String> = chunk.iter().map(|(topic, _)| topic.clone()).collect();
        if let Ok(mut guard) = tracker.lock() {
            guard.queue(names);
        }
        let filters: Vec<SubscribeFilter> = chunk
            .iter()
            .map(|(topic, qos)| SubscribeFilter::new(topic.clone(), qos.to_rumqttc()))
            .collect();
        if let Err(e) = client.subscribe_many(filters).await {
            warn!("MQTT 批量订阅失败（{} 个 topic）: {:?}", chunk.len(), e);
            if let Ok(mut guard) = tracker.lock() {
                guard.rollback_last();
            }
            if let Some(sender) = event_sender {
                let items: Vec<MqttSubAckItem> = chunk
                    .iter()
                    .map(|(topic, _)| MqttSubAckItem {
                        topic: topic.clone(),
                        ok: false,
                        reason: Some(
                            t!("mqtt_net.subscribe_failed", topic => topic.clone()).to_string(),
                        ),
                    })
                    .collect();
                let _ = sender
                    .send(ConnectionEvent::MqttSubAck(config_id.to_string(), items))
                    .await;
            }
        }
    }
}

/// MQTT 帧处理：应答按 D-3 语义回发到**收到该消息的 topic**。
///
/// 复用共享骨架 `process_frame_shared`：规则引擎调用 / 计数 / `ReceivedBatch` 组装
/// 与其他协议逐字一致，仅应答投递闭包不同（携带 topic/QoS）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn process_frame_mqtt(
    payload: &[u8],
    topic: &str,
    retain: bool,
    processor: &Arc<dyn MessageProcessor>,
    batch: &mut ReceivedBatch,
    counters: &Option<NetCounters>,
    rules: &Arc<ReplyRulesStore>,
    sender: &Sender<WireMessage>,
    connection_id: &str,
    source: SocketAddr,
) {
    let deliver = |bytes: Arc<[u8]>, _mode: RuleWireMode| -> bool {
        // D-3：应答回发到原 topic；QoS 首版固定 0；retain=false；
        // MQTT 载荷不追加 trailer（配置层已强制 TrailerKind::None，D-7），故忽略 mode。
        let meta = MqttPublishMeta {
            topic: topic.to_string(),
            qos: Qos::AtMostOnce,
            retain: false,
        };
        sender
            .try_send(WireMessage::inherit_mqtt(bytes.to_vec(), meta))
            .is_ok()
    };
    process_frame_shared(
        // P1：`Bytes` → `Arc<[u8]>` 只做这一次拷贝（改造前是
        // `BytesMut::from` 再 `Arc::from` 的两次），规则引擎与明细共享同一份
        Arc::from(payload),
        processor,
        batch,
        counters,
        MessageType::Text,
        rules,
        connection_id,
        source,
        Some(topic.to_string()),
        retain,
        &deliver,
    );
}

/// MQTT 客户端（双任务模型）。
pub struct MqttClient {
    config: ClientConfig,
    event_sender: Option<Sender<ConnectionEvent>>,
    message_processor: Arc<dyn MessageProcessor>,
    net_counters: Option<NetCounters>,
    /// 回复规则共享状态（客户端 1:1 构造注入，决策 D-12）
    reply_rules: Arc<ReplyRulesStore>,
    cancel_token: CancellationToken,
    /// 任务 A（事件循环）的句柄：`disconnect()` 等待其退出，确保它发出的
    /// `Disconnected` 先于新连接的 `ClientWriteSenderReady` 入队（F1）。
    /// 用 `Arc<Mutex>` 以便 `connect()` 的 `'static` future 回填句柄。
    read_task: Arc<StdMutex<Option<tokio::task::JoinHandle<()>>>>,
}

impl MqttClient {
    /// 构造 MQTT 客户端（签名与 `TcpClient::new` 一致；trailer 对 MQTT 无意义，忽略）
    pub fn new(
        config: ClientConfig,
        event_sender: Option<Sender<ConnectionEvent>>,
        net_counters: Option<NetCounters>,
        _trailer: crate::config::connection::TrailerSetting,
        reply_rules: Arc<ReplyRulesStore>,
    ) -> Self {
        Self {
            config,
            event_sender,
            message_processor: Arc::new(DefaultMessageProcessor),
            net_counters,
            reply_rules,
            cancel_token: CancellationToken::new(),
            read_task: Arc::new(StdMutex::new(None)),
        }
    }
}

impl NetworkConnection for MqttClient {
    fn connect(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<(), Box<dyn std::error::Error>>> + Send>> {
        let config = self.config.clone();
        let event_sender = self.event_sender.clone();
        let message_processor = self.message_processor.clone();
        let net_counters = self.net_counters.clone();
        let reply_rules = self.reply_rules.clone();
        let cancel = self.cancel_token.clone();
        // 任务 A 句柄槽位：spawn 后回填，供 disconnect() 有界等待（F1）
        let read_task_slot = self.read_task.clone();

        Pin::from(Box::new(async move {
            let broker_endpoint =
                resolve_broker_endpoint(&config.server_address, config.server_port).await;
            let client_id = config
                .mqtt
                .as_ref()
                .map(|s| s.client_id.clone())
                .unwrap_or_default();
            info!(
                "MQTT 客户端连接 broker: {}:{} (client_id={})",
                config.server_address, config.server_port, client_id
            );

            let options = match build_options(&config) {
                Ok(options) => options,
                Err(reason) => {
                    // TLS 配置在建立网络连接前即失败：直接上报终态错误，不 spawn 任何任务
                    error!("MQTT TLS 配置无效: {}", reason);
                    if let Some(sender) = &event_sender {
                        let _ = sender
                            .send(ConnectionEvent::Error(
                                config.id.clone(),
                                t!("mqtt_net.tls_config_failed", reason => reason).to_string(),
                            ))
                            .await;
                    }
                    return Ok(());
                }
            };
            let (client, mut eventloop) = AsyncClient::new(options, REQUEST_CHANNEL_CAP);

            // 写通道（发布，与既有发送点共用 WireMessage）/ 订阅控制通道
            // 发布通道有界（F-4）；控制信号频率极低，保持无界不影响内存
            let (write_tx, write_rx) = smol_bounded::<WireMessage>(WRITE_CHANNEL_CAP);
            let (control_tx, control_rx) = smol_unbounded::<MqttCommand>();
            // 订阅确认追踪（任务 A 绑定 pkid / 解析 SUBACK，任务 B 下发前登记）
            let subscription_tracker = Arc::new(StdMutex::new(SubscriptionTracker::default()));

            if let Some(sender) = &event_sender {
                if let Err(e) = sender
                    .send(ConnectionEvent::ClientWriteSenderReady(
                        config.id.clone(),
                        write_tx.clone(),
                    ))
                    .await
                {
                    error!("[MQTT客户端] 发送 ClientWriteSenderReady 事件失败: {:?}", e);
                }
                if let Err(e) = sender
                    .send(ConnectionEvent::MqttControlSenderReady(
                        config.id.clone(),
                        control_tx,
                    ))
                    .await
                {
                    error!("[MQTT客户端] 发送 MqttControlSenderReady 事件失败: {:?}", e);
                }
            } else {
                error!("[MQTT客户端] event_sender 为空，无法下发写入/订阅控制通道");
            }

            // ---- 任务 A：事件循环（只 poll，绝不调用 client 方法）----
            let read_cancel = cancel.clone();
            let read_event_sender = event_sender.clone();
            let read_config_id = config.id.clone();
            let read_processor = message_processor.clone();
            let read_counters = net_counters.clone();
            let read_rules = reply_rules.clone();
            let read_tracker = subscription_tracker.clone();
            // 读路径专用应答发送器：自动回复投递回写通道（D-3）
            let reply_sender = write_tx.clone();
            let read_handle = tokio::spawn(async move {
                let mut batch = ReceivedBatch::with_capacity(BATCH_MAX);
                let mut connected_once = false;
                // 终态错误路径标记（F2/D-B）：已发 `Error` 的路径退出时**不再补发**
                // `Disconnected`，避免把 `ConnectionStatus::Error` 覆盖成「已断开」
                let mut terminal_error = false;
                // 上一次已发送的告警文案（P4：同类告警只在变化时发一次）
                let mut last_warning: Option<String> = None;
                // 取消后**不立即退出**，而是进入「排空」态继续 poll，直到观察到
                // `Outgoing::Disconnect`（该事件返回时报文已 write+flush 到网络）或超时。
                //
                // 若取消时直接 break，任务 B 入队的 Disconnect 请求会因 poll 不再被调用
                // 而永远写不出去 → 只剩 TCP 裸关闭，broker 会按非优雅断开发布遗嘱消息
                // （MQTT-3.1.2.8）。而任务 A 与任务 B 同时被同一 cancel 唤醒，
                // 谁先跑取决于调度顺序——不排空就意味着"遗嘱是否误发"不确定。
                let mut drain_deadline: Option<tokio::time::Instant> = None;
                // SUBACK 超时检查必须是**独立任务**：不能与 `eventloop.poll()` 放在同一个
                // `select!` 里——tick 就绪会丢弃尚未完成的 poll future，取消掉半途的读写，
                // 直接破坏连接（表现为每秒一次的异常断开）。
                let tick_tracker = read_tracker.clone();
                let tick_sender = read_event_sender.clone();
                let tick_config_id = read_config_id.clone();
                let tick_cancel = read_cancel.clone();
                let tick_handle = tokio::spawn(async move {
                    let mut tick = tokio::time::interval(Duration::from_secs(1));
                    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                    loop {
                        tokio::select! {
                            _ = tick_cancel.cancelled() => break,
                            _ = tick.tick() => {
                                emit_expired_subscriptions(
                                    &tick_tracker,
                                    &tick_sender,
                                    &tick_config_id,
                                )
                                .await;
                            }
                        }
                    }
                });
                loop {
                    if read_cancel.is_cancelled() && drain_deadline.is_none() {
                        info!("MQTT 收到取消信号，排空等待 DISCONNECT 报文写出");
                        drain_deadline =
                            Some(tokio::time::Instant::now() + DISCONNECT_DRAIN_TIMEOUT);
                    }
                    // 排空态用带超时的 poll，避免 broker 不回包时退出挂死
                    let polled = match drain_deadline {
                        Some(deadline) if tokio::time::Instant::now() >= deadline => {
                            warn!("MQTT 排空等待 DISCONNECT 超时，直接关闭连接");
                            break;
                        }
                        Some(deadline) => {
                            let remaining =
                                deadline.saturating_duration_since(tokio::time::Instant::now());
                            match tokio::time::timeout(remaining, eventloop.poll()).await {
                                Ok(result) => result,
                                Err(_) => {
                                    warn!("MQTT 排空等待 DISCONNECT 超时，直接关闭连接");
                                    break;
                                }
                            }
                        }
                        None => eventloop.poll().await,
                    };
                    match polled {
                        Ok(Event::Incoming(Packet::ConnAck(_))) => {
                            // 连接已恢复：清空告警去重状态，使下次断线仍能提示（P4）
                            last_warning = None;
                            if connected_once {
                                // 重连：旧会话的 pkid 不会再收到 SUBACK，清空追踪状态。
                                // 首次连接**不能** reset：MqttControlSenderReady 已让 app 提前
                                // 登记批次，此时清空会导致 SUBACK 无法关联、开关永久 pending。
                                if let Ok(mut guard) = read_tracker.lock() {
                                    guard.reset();
                                }
                                info!("MQTT 已重连");
                                if let Some(s) = &read_event_sender {
                                    // 重连成功是正常状态变化: 走 StatusHint(成功色 + 自动消失),
                                    // 不走 Warning(红色常驻), 避免重连后底部一直挂着红字。
                                    let _ = s
                                        .send(ConnectionEvent::StatusHint(
                                            read_config_id.clone(),
                                            t!("mqtt_net.reconnected").to_string(),
                                        ))
                                        .await;
                                    // 订阅权威在 app：由 app 按当前 enabled 列表重发批次
                                    let _ = s
                                        .send(ConnectionEvent::Reconnected(read_config_id.clone()))
                                        .await;
                                }
                            } else {
                                connected_once = true;
                                info!("MQTT 连接成功（CONNACK 已确认）: {}", broker_endpoint);
                                if let Some(s) = &read_event_sender {
                                    let _ = s
                                        .send(ConnectionEvent::Connected(
                                            read_config_id.clone(),
                                            broker_endpoint,
                                        ))
                                        .await;
                                }
                            }
                        }
                        Ok(Event::Incoming(Packet::Publish(p))) => {
                            process_frame_mqtt(
                                &p.payload,
                                &p.topic,
                                p.retain,
                                &read_processor,
                                &mut batch,
                                &read_counters,
                                &read_rules,
                                &reply_sender,
                                &read_config_id,
                                broker_endpoint,
                            );
                        }
                        Ok(Event::Incoming(Packet::SubAck(ack))) => {
                            // SUBACK 只带 pkid + 返回码；用 Outgoing::Subscribe 绑定过的
                            // pkid → topics 还原成逐 topic 结果（3.1.1 无法区分失败原因）
                            let codes: Vec<Option<String>> = ack
                                .return_codes
                                .iter()
                                .map(|code| match code {
                                    SubscribeReasonCode::Success(_) => None,
                                    SubscribeReasonCode::Failure => {
                                        Some(t!("mqtt_net.suback_reason_failure").to_string())
                                    }
                                })
                                .collect();
                            let resolved = read_tracker
                                .lock()
                                .ok()
                                .and_then(|mut guard| guard.resolve(ack.pkid, &codes));
                            match resolved {
                                Some(mut items) => {
                                    // 3.1.1 只有 0x80 FAILURE、无法区分原因：统一成
                                    // 「主题「xx」的订阅被 broker 拒绝」；数量不一致时保留
                                    // tracker 给出的逐 topic 协议错误文案。
                                    if items.len() == ack.return_codes.len() {
                                        for item in items.iter_mut().filter(|item| !item.ok) {
                                            item.reason = Some(
                                                t!(
                                                    "mqtt_net.suback_rejected_topic",
                                                    topic => item.topic.clone()
                                                )
                                                .to_string(),
                                            );
                                        }
                                    }
                                    if items.iter().any(|item| !item.ok) {
                                        warn!(
                                            "MQTT SUBACK 含失败返回码: pkid={}, {:?}",
                                            ack.pkid, ack.return_codes
                                        );
                                    } else {
                                        debug!(
                                            "MQTT SUBACK: pkid={}, codes={:?}",
                                            ack.pkid, ack.return_codes
                                        );
                                    }
                                    if let Some(s) = &read_event_sender {
                                        let _ = s
                                            .send(ConnectionEvent::MqttSubAck(
                                                read_config_id.clone(),
                                                items,
                                            ))
                                            .await;
                                    }
                                }
                                None => debug!("MQTT 忽略未知/已超时的 SUBACK: pkid={}", ack.pkid),
                            }
                        }
                        Ok(Event::Incoming(Packet::Disconnect)) => {
                            error!("MQTT Broker 主动断开连接");
                            if let Some(s) = &read_event_sender {
                                let _ = s
                                    .send(ConnectionEvent::Error(
                                        read_config_id.clone(),
                                        t!("mqtt_net.broker_disconnected").to_string(),
                                    ))
                                    .await;
                            }
                            // 终态: broker 主动断开会话, 状态停在 Error, 退出时不再补发 Disconnected
                            terminal_error = true;
                            read_cancel.cancel();
                            break;
                        }
                        Ok(Event::Incoming(other)) => {
                            // PubAck/PubRec/PubComp/PubRel/PingResp/UnsubAck 等握手报文
                            debug!("MQTT 收到报文: {:?}", other);
                        }
                        Ok(Event::Outgoing(Outgoing::Subscribe(pkid))) => {
                            // SUBSCRIBE 已写出：把 pkid 与任务 B 预登记的最早批次绑定
                            let bound = read_tracker
                                .lock()
                                .map(|mut guard| guard.bind(pkid))
                                .unwrap_or(false);
                            if bound {
                                debug!("MQTT SUBSCRIBE 已写出，绑定 pkid={}", pkid);
                            } else {
                                debug!(
                                    "MQTT Outgoing::Subscribe(pkid={}) 无待绑定批次（重连残留）",
                                    pkid
                                );
                            }
                        }
                        Ok(Event::Outgoing(out)) => {
                            debug!("MQTT 发出报文: {:?}", out);
                            // 排空完成的唯一可靠信号：该事件返回前报文已 write+flush 到网络
                            if matches!(out, Outgoing::Disconnect) {
                                info!("MQTT DISCONNECT 报文已写出，事件循环退出");
                                break;
                            }
                        }
                        Err(e) => {
                            // 连接异常：旧会话的 SUBACK 不会再到达，清空追踪状态
                            if let Ok(mut guard) = read_tracker.lock() {
                                guard.reset();
                            }
                            if read_cancel.is_cancelled() {
                                break;
                            }
                            if !connected_once {
                                // 首次连接失败 → 终态
                                let reason = describe_connect_error(&e);
                                error!("MQTT 首次连接失败: {}", reason);
                                if let Some(s) = &read_event_sender {
                                    let _ = s
                                        .send(ConnectionEvent::Error(
                                            read_config_id.clone(),
                                            t!("mqtt_net.connect_failed", reason => reason)
                                                .to_string(),
                                        ))
                                        .await;
                                }
                                // 终态: 首连失败, 状态停在 Error, 退出时不再补发 Disconnected
                                terminal_error = true;
                                read_cancel.cancel();
                                break;
                            }
                            // 运行中被动断开：rumqttc 内建自动重连，仅提示（非终态）。
                            // P4：同一文案只提示一次，避免 backoff 期间刷屏
                            warn!("MQTT 连接断开，自动重连中: {}", e);
                            let message = t!("mqtt_net.reconnecting").to_string();
                            if should_emit_warning(&mut last_warning, &message)
                                && let Some(s) = &read_event_sender
                            {
                                let _ = s
                                    .send(ConnectionEvent::Warning(read_config_id.clone(), message))
                                    .await;
                            }
                        }
                    }
                    // 洪泛聚合：缓冲队列已排空或达到上限即推送本批（事件数与消息条数解耦）
                    if batch.count >= BATCH_MAX as u64 || eventloop.state.events.is_empty() {
                        flush_batch(&read_event_sender, &read_config_id, &mut batch);
                    }
                }
                // 停止超时检查，避免在 Disconnected 之后仍推 MqttSubAck
                tick_handle.abort();
                flush_batch(&read_event_sender, &read_config_id, &mut batch);
                // 终态错误路径已发 Error(状态停在 Error), 不再补发 Disconnected 覆盖它(F2/D-B)
                if !terminal_error {
                    if let Some(s) = &read_event_sender {
                        let _ = s
                            .send(ConnectionEvent::Disconnected(read_config_id.clone()))
                            .await;
                    }
                }
                info!("MQTT 事件循环任务退出");
            });
            // 回填任务 A 句柄: disconnect() 据此有界等待其退出, 保证事件 FIFO 顺序（F1）
            if let Ok(mut slot) = read_task_slot.lock() {
                *slot = Some(read_handle);
            }

            // ---- 任务 B：客户端操作（唯一持有 AsyncClient；与 poll 任务分离避免自死锁）----
            let write_cancel = cancel.clone();
            let write_event_sender = event_sender.clone();
            let write_config_id = config.id.clone();
            let write_counters = net_counters.clone();
            let write_tracker = subscription_tracker.clone();
            tokio::spawn(async move {
                // 接收端用 Option 包装：通道关闭后置 None 让分支退化为 pending，避免 select! 忙转
                let mut write_rx = Some(write_rx);
                let mut control_rx = Some(control_rx);
                loop {
                    tokio::select! {
                        biased;

                        _ = write_cancel.cancelled() => {
                            info!("MQTT 客户端操作任务收到取消信号，发送 DISCONNECT 后退出");
                            let _ = client.disconnect().await;
                            break;
                        }

                        // 订阅 / 取消订阅（运行时下发，无需重连）
                        // 控制分支置于发布之前（配合 select! biased）: 持续高频发布时不饿死订阅命令
                        cmd = async {
                            match control_rx.as_ref() {
                                Some(rx) => rx.recv().await,
                                None => std::future::pending::<
                                    Result<MqttCommand, smol::channel::RecvError>,
                                >()
                                .await,
                            }
                        } => {
                            match cmd {
                                Ok(MqttCommand::Subscribe { topic, qos }) => {
                                    dispatch_subscribe(
                                        &client,
                                        &write_tracker,
                                        &write_event_sender,
                                        &write_config_id,
                                        vec![(topic, qos)],
                                    )
                                    .await;
                                }
                                Ok(MqttCommand::SubscribeBatch(topics)) => {
                                    dispatch_subscribe(
                                        &client,
                                        &write_tracker,
                                        &write_event_sender,
                                        &write_config_id,
                                        topics,
                                    )
                                    .await;
                                }
                                Ok(MqttCommand::Unsubscribe { topic }) => {
                                    match client.unsubscribe(topic.clone()).await {
                                        Ok(()) => {}
                                        Err(e) => {
                                            warn!("MQTT 取消订阅 '{}' 失败: {:?}", topic, e);
                                            if let Some(s) = &write_event_sender {
                                                let _ = s
                                                    .send(ConnectionEvent::Warning(
                                                        write_config_id.clone(),
                                                        t!("mqtt_net.unsubscribe_failed", topic => topic.clone()).to_string(),
                                                    ))
                                                    .await;
                                            }
                                        }
                                    }
                                }
                                Err(_) => {
                                    debug!("MQTT 订阅控制通道已关闭, 不再接收订阅下发");
                                    control_rx = None;
                                }
                            }
                        }

                        // 发布：payload 原样，topic/QoS 取自 mqtt_meta（D-2）
                        msg = async {
                            match write_rx.as_ref() {
                                Some(rx) => rx.recv().await,
                                None => std::future::pending::<
                                    Result<WireMessage, smol::channel::RecvError>,
                                >()
                                .await,
                            }
                        } => {
                            match msg {
                                Ok(wire) => {
                                    let len = wire.len() as u64;
                                    // P2：消费式解构，payload 与 meta 全部 move，
                                    // 不再 `mqtt_meta().cloned()` + `topic.clone()` 两次克隆
                                    let (payload, meta) = wire.into_parts();
                                    match meta {
                                        Some(MqttPublishMeta {
                                            topic,
                                            qos,
                                            retain,
                                        }) => {
                                            match client
                                                .publish(
                                                    topic.as_str(),
                                                    qos.to_rumqttc(),
                                                    retain,
                                                    payload,
                                                )
                                                .await
                                            {
                                                Ok(()) => {
                                                    // 计数口径：`publish()` 成功仅代表请求已进入
                                                    // rumqttc 内部通道（QoS1/2 的 broker 确认是后续
                                                    // 事件），因此断线期间仍会累加。与 TCP/UDP 在
                                                    // write 成功后计数略有差异，此处按"已产出"口径。
                                                    if let Some(c) = &write_counters {
                                                        c.add_sent(1);
                                                        c.add_sent_bytes(len);
                                                    }
                                                }
                                                Err(e) => {
                                                    warn!(
                                                        "MQTT 发布到 '{}' 失败: {:?}",
                                                        topic, e
                                                    );
                                                    // 3.1.1 的 PUBACK 没有 reason code，broker 拒收
                                                    // 无法检测；这里只上报可确定的本地投递失败。
                                                    if let Some(s) = &write_event_sender {
                                                        let message = t!(
                                                            "mqtt_net.publish_failed_local",
                                                            topic => topic.clone(),
                                                            reason => format!("{e:?}")
                                                        )
                                                        .to_string();
                                                        let _ = s
                                                            .send(ConnectionEvent::MqttPublishFailed(
                                                                write_config_id.clone(),
                                                                MqttPublishFailure {
                                                                    topic: topic.clone(),
                                                                    qos,
                                                                    message,
                                                                },
                                                            ))
                                                            .await;
                                                    }
                                                }
                                            }
                                        }
                                        // 兜底（F3）：正常情况下引擎/手动发送都会带 meta，理论不再命中；
                                        // 若命中则回一条 Warning 便于观测（避免静默丢弃）
                                        None => {
                                            warn!(
                                                "MQTT 写通道收到缺少 topic/QoS 元数据的数据，已忽略"
                                            );
                                            if let Some(s) = &write_event_sender {
                                                let _ = s
                                                    .send(ConnectionEvent::Warning(
                                                        write_config_id.clone(),
                                                        t!("mqtt_net.missing_topic_meta").to_string(),
                                                    ))
                                                    .await;
                                            }
                                        }
                                    }
                                }
                                Err(_) => {
                                    debug!("MQTT 写入通道已关闭");
                                    write_rx = None;
                                }
                            }
                        }
                    }
                }
            });

            Ok(())
        }))
    }

    fn disconnect(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<(), Box<dyn std::error::Error>>> + Send>> {
        // cancel 驱动退出闭环：任务 B 发 DISCONNECT 后退出 → 任务 A 的 poll 返回错误后退出
        self.cancel_token.cancel();
        // 取走任务 A 句柄并**有界等待其退出**（F1/D-A）：任务 A 退出后才返回，
        // 确保它发出的 `Disconnected` 先于新连接的 `ClientWriteSenderReady` 入队，
        // 避免旧连接的事件误删新连接的写通道。
        let handle = self.read_task.lock().ok().and_then(|mut slot| slot.take());
        Pin::from(Box::new(async move {
            if let Some(handle) = handle {
                match tokio::time::timeout(DISCONNECT_WAIT_TASK_TIMEOUT, handle).await {
                    Ok(_) => {}
                    Err(_) => warn!(
                        "MQTT 等待事件循环任务退出超时（{}s），继续断开",
                        DISCONNECT_WAIT_TASK_TIMEOUT.as_secs()
                    ),
                }
            }
            Ok(())
        }))
    }
}

/// MQTT 无服务端角色（规划 D-5）。
///
/// 仅保证工厂 `match` 穷尽；手改配置为 server+mqtt 时启动即返回明确错误，不会 panic。
pub struct MqttServer {
    #[allow(dead_code)]
    config: ServerConfig,
}

impl MqttServer {
    pub fn new(
        config: ServerConfig,
        _event_sender: Option<Sender<ConnectionEvent>>,
        _net_counters: Option<NetCounters>,
        _trailer: crate::config::connection::TrailerSetting,
    ) -> Self {
        Self { config }
    }
}

impl NetworkServer for MqttServer {
    fn start(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<(), Box<dyn std::error::Error>>> + Send + '_>> {
        Box::pin(async { Err(tr("network_error.mqtt_server_unsupported", &[]).into()) })
    }

    fn stop(
        &mut self,
    ) -> Pin<Box<dyn Future<Output = Result<(), Box<dyn std::error::Error>>> + Send>> {
        Box::pin(async { Ok(()) })
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::connection::{
        ConnectionType, MqttSettings, MqttTransport, TlsSettings, TlsVerifyMode, WillSettings,
    };
    use crate::core::message_processor::DefaultMessageProcessor;
    use crate::reply::model::{MatchNode, ReplyPayload, ReplyRule, ReplyRulesConfig, RuleCodec};

    fn source() -> SocketAddr {
        "127.0.0.1:5000".parse().unwrap()
    }

    fn processor() -> Arc<dyn MessageProcessor> {
        Arc::new(DefaultMessageProcessor)
    }

    fn rule_on_len(text: &str) -> ReplyRule {
        ReplyRule {
            matcher: MatchNode::Length { min: 1, max: 64 },
            payload: ReplyPayload {
                text: text.to_string(),
                hex_mode: false,
                codec: RuleCodec::Raw,
            },
            ..ReplyRule::new("测试规则", 10)
        }
    }

    /// 构造挂到 "tab" 连接下的规则集（并开启该连接总闸）
    fn store_with_rule(rule: ReplyRule) -> Arc<ReplyRulesStore> {
        let store = ReplyRulesStore::new();
        let mut cfg = ReplyRulesConfig::default();
        cfg.connections.insert("tab".to_string(), vec![rule]);
        store.replace(&cfg);
        store.set_connection_gates([("tab".to_string(), true)].into_iter().collect());
        store
    }

    fn mqtt_config(settings: MqttSettings) -> ClientConfig {
        ClientConfig {
            protocol: ConnectionType::Mqtt,
            server_address: "broker.example".to_string(),
            server_port: 1883,
            mqtt: Some(settings),
            ..Default::default()
        }
    }

    /// 配置映射：KeepAlive / 用户名密码 / 遗嘱 / 非 clean session 逐项落到 MqttOptions。
    #[test]
    fn test_build_options_reflects_mqtt_settings() {
        let config = mqtt_config(MqttSettings {
            client_id: "cid".to_string(),
            username: Some("u".to_string()),
            password: Some("p".to_string()),
            keep_alive_secs: 30,
            clean_session: false,
            will: Some(WillSettings {
                topic: "will/t".to_string(),
                payload: "bye".to_string(),
                qos: Qos::AtLeastOnce,
                retain: true,
            }),
            ..MqttSettings::default()
        });

        let options = build_options(&config).expect("明文配置应可构造");
        assert_eq!(
            options.broker_address(),
            ("broker.example".to_string(), 1883)
        );
        assert_eq!(options.client_id(), "cid");
        assert_eq!(options.keep_alive(), Duration::from_secs(30));
        assert!(!options.clean_session());

        let creds = options.credentials().expect("应携带用户名密码");
        assert_eq!(creds.username, "u");
        assert_eq!(creds.password, "p");

        let will = options.last_will().expect("应携带遗嘱消息");
        assert_eq!(will.topic, "will/t");
        assert_eq!(&will.message[..], b"bye");
        assert_eq!(will.qos, rumqttc::QoS::AtLeastOnce);
        assert!(will.retain);
    }

    /// 空 client_id + clean_session=false 会让 rumqttc panic，必须强制 clean session。
    #[test]
    fn test_build_options_forces_clean_session_when_client_id_empty() {
        let config = mqtt_config(MqttSettings {
            client_id: String::new(),
            clean_session: false,
            ..MqttSettings::default()
        });
        let options = build_options(&config).expect("空 client_id 配置应可构造");
        assert!(
            options.clean_session(),
            "空 client_id 时必须强制 clean session"
        );
    }

    /// 启用 TLS 时 transport 必须是 Tls；未启用时保持默认 Tcp（行为不变）。
    #[test]
    fn test_build_options_applies_tls_transport_only_when_enabled() {
        let with_tls = mqtt_config(MqttSettings {
            client_id: "cid".to_string(),
            tls: Some(TlsSettings {
                enabled: true,
                verify: TlsVerifyMode::Insecure,
                ..TlsSettings::default()
            }),
            ..MqttSettings::default()
        });
        let options = build_options(&with_tls).expect("跳过校验配置应可构造");
        assert!(matches!(options.transport(), rumqttc::Transport::Tls(_)));

        let plain = mqtt_config(MqttSettings {
            client_id: "cid".to_string(),
            ..MqttSettings::default()
        });
        let options = build_options(&plain).expect("明文配置应可构造");
        assert!(matches!(options.transport(), rumqttc::Transport::Tcp));

        // enabled=false 等价于未配置 TLS
        let disabled = mqtt_config(MqttSettings {
            client_id: "cid".to_string(),
            tls: Some(TlsSettings {
                enabled: false,
                verify: TlsVerifyMode::CustomCa,
                ca_path: None,
                ..TlsSettings::default()
            }),
            ..MqttSettings::default()
        });
        let options = build_options(&disabled).expect("未启用的 TLS 配置不应参与构造");
        assert!(matches!(options.transport(), rumqttc::Transport::Tcp));
    }

    /// WebSocket：broker 地址必须是完整 URL，transport 为 Ws。
    #[test]
    fn test_build_options_uses_ws_url_and_transport() {
        let mut config = mqtt_config(MqttSettings {
            transport: MqttTransport::WebSocket,
            ws_path: None,
            ..MqttSettings::default()
        });
        config.server_port = 8083;
        let options = build_options(&config).expect("WebSocket 配置应可构造");
        assert_eq!(
            options.broker_address(),
            ("ws://broker.example:8083/mqtt".to_string(), 8083)
        );
        assert!(matches!(options.transport(), rumqttc::Transport::Ws));
    }

    /// WSS：scheme 为 wss、transport 为 Wss，路径缺少前导斜杠时自动补齐。
    #[test]
    fn test_build_options_uses_wss_url_and_transport() {
        let mut config = mqtt_config(MqttSettings {
            transport: MqttTransport::WebSocket,
            ws_path: Some("mqtt/custom".to_string()),
            tls: Some(TlsSettings {
                enabled: true,
                verify: TlsVerifyMode::Insecure,
                ..TlsSettings::default()
            }),
            ..MqttSettings::default()
        });
        config.server_port = 8084;
        let options = build_options(&config).expect("WSS 配置应可构造");
        assert_eq!(
            options.broker_address(),
            ("wss://broker.example:8084/mqtt/custom".to_string(), 8084)
        );
        assert!(matches!(options.transport(), rumqttc::Transport::Wss(_)));
    }

    /// P4：同一文案只发一次；文案变化重新发送；清空后同样的文案可再次发送。
    #[test]
    fn warning_dedup_emits_only_on_change() {
        let mut last = None;
        assert!(should_emit_warning(&mut last, "重连中"));
        assert!(!should_emit_warning(&mut last, "重连中"));
        assert!(should_emit_warning(&mut last, "订阅失败"));
        assert!(should_emit_warning(&mut last, "重连中"));

        // CONNACK 后清空 → 下一次同样的告警必须能发出
        last = None;
        assert!(should_emit_warning(&mut last, "重连中"));
    }

    /// IP 字面量 broker 直接解析为 SocketAddr（不依赖 DNS）。
    #[tokio::test]
    async fn test_resolve_broker_endpoint_ip_literal() {
        assert_eq!(
            resolve_broker_endpoint("127.0.0.1", 1883).await,
            "127.0.0.1:1883".parse().unwrap()
        );
    }

    /// D-3：规则应答必须回发到收到消息的 topic，且载荷不追加 trailer。
    #[test]
    fn test_process_frame_mqtt_reply_carries_topic_and_no_trailer() {
        let rules = store_with_rule(rule_on_len("RULE"));
        let (tx, rx) = smol_unbounded::<WireMessage>();
        let mut batch = ReceivedBatch::default();

        process_frame_mqtt(
            b"req",
            "sensor/1/temp",
            true,
            &processor(),
            &mut batch,
            &Some(NetCounters::default()),
            &rules,
            &tx,
            "tab",
            source(),
        );

        assert_eq!(batch.count, 1, "帧照常进明细");
        assert_eq!(batch.sent_messages.len(), 1, "应答进入本批 Sent 明细");
        // 步骤 5：接收明细必须携带 PUBLISH 的 topic/retain
        assert_eq!(
            batch.messages[0].topic.as_deref(),
            Some("sensor/1/temp"),
            "接收消息携带 topic"
        );
        assert!(batch.messages[0].retain, "接收消息携带 retain 标记");

        let wire = rx.try_recv().expect("应答必须投递到写通道");
        assert!(wire.bypasses_trailer(), "MQTT 载荷不得追加连接 trailer");
        let (payload, meta) = wire.into_parts();
        assert_eq!(payload, b"RULE", "应答载荷原样");
        let meta = meta.expect("应答必须携带 topic 元数据");
        assert_eq!(meta.topic, "sensor/1/temp", "应答回发到原 topic");
        assert_eq!(meta.qos, Qos::AtMostOnce, "应答 QoS 首版固定 0");
        assert!(!meta.retain);
    }

    /// 未启用规则时不产生应答（快速路径），帧仍进明细。
    #[test]
    fn test_process_frame_mqtt_no_reply_when_rules_disabled() {
        let mut disabled = rule_on_len("RULE");
        disabled.enabled = false;
        let rules = store_with_rule(disabled);
        assert!(!rules.is_enabled());

        let (tx, rx) = smol_unbounded::<WireMessage>();
        let mut batch = ReceivedBatch::default();
        process_frame_mqtt(
            b"req",
            "a/b",
            false,
            &processor(),
            &mut batch,
            &None,
            &rules,
            &tx,
            "tab",
            source(),
        );
        assert_eq!(batch.count, 1);
        assert!(batch.sent_messages.is_empty());
        assert_eq!(batch.messages[0].topic.as_deref(), Some("a/b"));
        assert!(!batch.messages[0].retain);
        assert!(rx.try_recv().is_err(), "无启用规则时不得投递应答");
    }

    // ===================== 假 broker 端到端（双任务模型验证） =====================

    /// 读取一个 MQTT 报文：返回（首字节, 报文体）。仅覆盖测试所需的短报文。
    ///
    /// 返回 `Err` 表示对端在读完一个完整报文前关闭了连接——对本测试而言，
    /// 这正是"未发出 DISCONNECT 就裸关连接"的证据。
    async fn read_mqtt_packet(sock: &mut tokio::net::TcpStream) -> std::io::Result<(u8, Vec<u8>)> {
        use tokio::io::AsyncReadExt;
        let mut b1 = [0u8; 1];
        sock.read_exact(&mut b1).await?;
        let mut len = 0usize;
        let mut mult = 1usize;
        loop {
            let mut b = [0u8; 1];
            sock.read_exact(&mut b).await?;
            len += ((b[0] & 0x7F) as usize) * mult;
            if b[0] & 0x80 == 0 {
                break;
            }
            mult *= 128;
        }
        let mut body = vec![0u8; len];
        sock.read_exact(&mut body).await?;
        Ok((b1[0], body))
    }

    /// 编码一个 QoS0 PUBLISH 报文（话题与载荷均为短字符串）。
    fn encode_mqtt_publish(topic: &str, payload: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&(topic.len() as u16).to_be_bytes());
        body.extend_from_slice(topic.as_bytes());
        body.extend_from_slice(payload);
        let mut pkt = vec![0x30u8];
        // 短报文：剩余长度单字节
        assert!(body.len() < 128, "测试报文需为单字节剩余长度");
        pkt.push(body.len() as u8);
        pkt.extend_from_slice(&body);
        pkt
    }

    /// broker 侧观测事件，用于把假 broker 处理结果回报给测试主体。
    #[derive(Debug)]
    enum BrokerObs {
        Subscribed(String),
        Published { topic: String, payload: Vec<u8> },
    }

    /// 端到端：连接 → 订阅 → 收消息 → 发布，全程验证双任务模型不自我死锁。
    ///
    /// 若 poll 任务与客户端操作任务合并，`subscribe()`（cap=10 的内部通道）会在容量
    /// 满时自我阻塞 → 本测试会在等待 SUBACK/SUBSCRIBE 观测时超时。
    #[tokio::test]
    async fn test_mqtt_connect_subscribe_publish_receive_roundtrip() {
        use crate::network::events::ConnectionEvent as Ev;
        use std::time::Duration;
        use tokio::io::AsyncWriteExt;
        use tokio::net::TcpListener;
        use tokio::sync::mpsc;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let broker_addr = listener.local_addr().unwrap();

        let (obs_tx, mut obs_rx) = mpsc::unbounded_channel::<BrokerObs>();

        // 假 broker：按报文类型应答；SUBSCRIBE 后立即推送一条 PUBLISH 给客户端。
        //
        // 返回值为结束原因：只有收到 DISCONNECT（0xE0）才是 "ok"；若对端在报文
        // 中途关闭连接（read 失败），说明客户端未发 DISCONNECT 就裸关 —— 这是
        // MQTT 语义下的非优雅断开，broker 会发布遗嘱消息。
        let broker: tokio::task::JoinHandle<&'static str> = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            loop {
                let (header, body) = match read_mqtt_packet(&mut sock).await {
                    Ok(packet) => packet,
                    Err(_) => return "连接在收到 DISCONNECT 前被关闭（非优雅断开）",
                };
                match header {
                    0x10 => {
                        // CONNECT → CONNACK(success, session_present=false)
                        sock.write_all(&[0x20, 0x02, 0x00, 0x00]).await.unwrap();
                    }
                    0x82 => {
                        // SUBSCRIBE → 解析 pkid 与首个过滤器 → SUBACK(success)
                        let pkid = [body[0], body[1]];
                        let topic_len = u16::from_be_bytes([body[2], body[3]]) as usize;
                        let topic = String::from_utf8(body[4..4 + topic_len].to_vec()).unwrap();
                        sock.write_all(&[0x90, 0x03, pkid[0], pkid[1], 0x00])
                            .await
                            .unwrap();
                        obs_tx.send(BrokerObs::Subscribed(topic)).ok();
                        // 推送一条消息，验证读路径 → MessagesReceived
                        sock.write_all(&encode_mqtt_publish("sensor/1", b"hello"))
                            .await
                            .unwrap();
                    }
                    0x30 => {
                        let topic_len = u16::from_be_bytes([body[0], body[1]]) as usize;
                        let topic = String::from_utf8(body[2..2 + topic_len].to_vec()).unwrap();
                        obs_tx
                            .send(BrokerObs::Published {
                                topic,
                                payload: body[2 + topic_len..].to_vec(),
                            })
                            .ok();
                    }
                    0xE0 => return "ok", // DISCONNECT：优雅断开
                    _ => {}
                }
            }
        });

        let config = ClientConfig {
            protocol: ConnectionType::Mqtt,
            server_address: "127.0.0.1".to_string(),
            server_port: broker_addr.port(),
            mqtt: Some(MqttSettings {
                client_id: "netassist-test".to_string(),
                ..MqttSettings::default()
            }),
            ..Default::default()
        };

        let (tx_events, rx_events) = smol_unbounded::<ConnectionEvent>();
        let mut manager = crate::network::connection::manager::NetworkConnectionManager::new();
        manager
            .create_and_connect_client_with_counters(
                &config,
                Some(tx_events),
                Some(NetCounters::default()),
                crate::config::connection::TrailerSetting::default(),
            )
            .await
            .expect("MQTT 客户端应启动成功");

        // 收齐: 写发送器 + 订阅控制发送器 + Connected(等待 CONNACK)
        let mut write_sender = None;
        let mut control_sender = None;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        while write_sender.is_none() || control_sender.is_none() {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let ev = tokio::time::timeout(remaining, rx_events.recv())
                .await
                .expect("等待 MQTT 就绪事件超时")
                .expect("事件通道不应关闭");
            match ev {
                Ev::ClientWriteSenderReady(id, s) => {
                    assert_eq!(id, config.id);
                    write_sender = Some(s);
                }
                Ev::MqttControlSenderReady(id, s) => {
                    assert_eq!(id, config.id);
                    control_sender = Some(s);
                }
                Ev::Error(id, msg) => panic!("MQTT 连接不应失败: {id} {msg}"),
                _ => {}
            }
        }

        // 订阅: 假 broker 应收到 SUBSCRIBE 并回来（证明双任务不自我死锁）
        control_sender
            .as_ref()
            .unwrap()
            .try_send(MqttCommand::Subscribe {
                topic: "sensor/1".to_string(),
                qos: Qos::AtLeastOnce,
            })
            .expect("投递订阅命令应成功");

        let obs = tokio::time::timeout(Duration::from_secs(10), obs_rx.recv())
            .await
            .expect("等待 broker 收到 SUBSCRIBE 超时（疑似 poll/操作任务自我死锁）")
            .expect("观测通道不应关闭");
        match obs {
            BrokerObs::Subscribed(topic) => assert_eq!(topic, "sensor/1"),
            other => panic!("首个观测应为 Subscribed, 实际: {other:?}"),
        }

        // 等 Connected 事件（CONNACK 已到）
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let ev = tokio::time::timeout(remaining, rx_events.recv())
                .await
                .expect("等待 Connected 超时")
                .expect("事件通道不应关闭");
            if let Ev::Connected(id, _) = ev {
                assert_eq!(id, config.id);
                break;
            }
        }

        // 收消息: broker 推送的 PUBLISH 应经读路径产生 MessagesReceived
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let ev = tokio::time::timeout(remaining, rx_events.recv())
                .await
                .expect("等待 MessagesReceived 超时")
                .expect("事件通道不应关闭");
            if let Ev::MessagesReceived(id, batch) = ev {
                if id != config.id {
                    continue;
                }
                assert_eq!(batch.count, 1, "应恰好聚合 1 条");
                assert_eq!(&*batch.messages[0].raw_data, b"hello");
                // 步骤 5：端到端验证接收消息携带 broker 推送的 topic
                assert_eq!(batch.messages[0].topic.as_deref(), Some("sensor/1"));
                break;
            }
        }

        // 发布: 经写通道投递 inherit_mqtt, 假 broker 应收到对应 PUBLISH
        write_sender
            .as_ref()
            .unwrap()
            .try_send(WireMessage::inherit_mqtt(
                b"payload".to_vec(),
                MqttPublishMeta {
                    topic: "out/1".to_string(),
                    qos: Qos::AtMostOnce,
                    retain: false,
                },
            ))
            .expect("投递发布消息应成功");

        let obs = tokio::time::timeout(Duration::from_secs(10), obs_rx.recv())
            .await
            .expect("等待 broker 收到 PUBLISH 超时")
            .expect("观测通道不应关闭");
        match obs {
            BrokerObs::Published { topic, payload } => {
                assert_eq!(topic, "out/1");
                assert_eq!(payload, b"payload");
            }
            other => panic!("观测应为 Published, 实际: {other:?}"),
        }

        // 收尾: 显式断开, 任务 B 应发 DISCONNECT 且必须真正写到网络(优雅断开)。
        // 这里必须断言 broker 的结束原因: 若客户端未发 DISCONNECT 就关闭 socket,
        // broker 读到 Err 并返回失败原因, 测试即失败(此前用 `let _ =` 丢弃超时结果,
        // 该断言形同虚设)。
        manager.disconnect_client(&config.id).await.unwrap();
        let outcome = tokio::time::timeout(Duration::from_secs(5), broker)
            .await
            .expect("等待 broker 观测到 DISCONNECT 超时: 断开未发出 DISCONNECT 报文")
            .expect("broker 任务不应 panic");
        assert_eq!(
            outcome, "ok",
            "客户端断开必须发出 DISCONNECT 报文, 否则 broker 按非优雅断开会发布遗嘱消息"
        );
    }

    /// F2 / D-B: 首次连接失败属**终态** → 只发一次 `Error`, **不再补发** `Disconnected`,
    /// 以避免把 `ConnectionStatus::Error` 覆盖成「已断开」。
    ///
    /// 无需真实 broker: 取一个"无人监听"的端口(绑定后立即释放)即可让首连被拒。
    #[tokio::test]
    async fn test_first_connect_failure_only_emits_error() {
        use crate::network::events::ConnectionEvent as Ev;
        use std::time::Duration;

        // 取得一个当前无人监听的端口: bind 127.0.0.1:0 拿到端口后立即 drop 释放 → 连接将被拒
        let dead_port = {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            l.local_addr().unwrap().port()
        };

        let config = ClientConfig {
            protocol: ConnectionType::Mqtt,
            server_address: "127.0.0.1".to_string(),
            server_port: dead_port,
            mqtt: Some(MqttSettings {
                client_id: "netassist-test".to_string(),
                ..MqttSettings::default()
            }),
            ..Default::default()
        };

        let (tx_events, rx_events) = smol_unbounded::<ConnectionEvent>();
        let mut manager = crate::network::connection::manager::NetworkConnectionManager::new();
        manager
            .create_and_connect_client_with_counters(
                &config,
                Some(tx_events),
                None,
                crate::config::connection::TrailerSetting::default(),
            )
            .await
            .expect("MQTT 客户端应启动成功(连接成败经事件异步上报)");

        // 阶段一: 等首个 Error(连接被建立前即被拒, 应很快到达)
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        let mut saw_error = false;
        while !saw_error {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            match tokio::time::timeout(remaining, rx_events.recv()).await {
                Ok(Ok(Ev::Error(id, _))) => {
                    assert_eq!(id, config.id);
                    saw_error = true;
                }
                Ok(Ok(_)) => continue,
                Ok(Err(_)) | Err(_) => break, // 通道关闭 / 超时
            }
        }
        assert!(saw_error, "首连失败应上报 Error");

        // 阶段二: 再给一个短窗口, 确认其后没有 Disconnected(终态不补发)
        let grace = tokio::time::Instant::now() + Duration::from_millis(500);
        let mut disconnected = 0usize;
        loop {
            let remaining = grace.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            match tokio::time::timeout(remaining, rx_events.recv()).await {
                Ok(Ok(Ev::Disconnected(id))) => {
                    assert_eq!(id, config.id);
                    disconnected += 1;
                }
                Ok(Ok(_)) => continue,
                Ok(Err(_)) | Err(_) => break,
            }
        }
        assert_eq!(
            disconnected, 0,
            "终态错误不应再补发 Disconnected(状态停在 Error)"
        );
    }
}
