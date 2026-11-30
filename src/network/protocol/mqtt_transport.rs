//! MQTT 传输层选择（TCP / TLS / WebSocket / WSS）与 broker 地址拼装。
//!
//! WebSocket 的关键约束：rumqttc 的 Ws/Wss 分支从 `MqttOptions.broker_addr`
//! （即构造函数第二个参数）解析 `scheme://host:port/path`，而 `broker_addr`
//! 没有公开 setter。因此 WebSocket 场景必须把完整 URL 作为 host 传入；
//! 配置层仍只保存 host / port / path 三段，避免污染列表展示与规则引擎解析。
//!
//! v3.1.1 与 v5 的 `MqttOptions` 类型不同，但共用同一套 `Transport`，
//! 这里返回传输层由两个协议实现分别 `set_transport`，避免逻辑漂移。

use crate::config::connection::{MqttSettings, MqttTransport, normalize_mqtt_ws_path};
use rumqttc::Transport;

use super::mqtt_tls::{build_transport as build_tls_transport, build_wss_transport};

/// 默认 WebSocket 路径（与 MQTTX / EMQX 一致）。
pub(crate) const DEFAULT_WS_PATH: &str = "/mqtt";

/// 拼装传入 `MqttOptions::new` 的 broker 地址。
///
/// 非 WebSocket 时返回纯主机名（与历史行为完全一致）。
pub(crate) fn broker_addr(host: &str, port: u16, settings: &MqttSettings) -> String {
    if settings.transport != MqttTransport::WebSocket {
        return host.to_string();
    }
    // IPv6 字面量在 URL 中必须加方括号；域名/IPv4（含误填 `host:port` 的情况）保持原样
    let host = if host.parse::<std::net::Ipv6Addr>().is_ok() {
        format!("[{host}]")
    } else {
        host.to_string()
    };
    let secure = settings.tls.as_ref().map(|t| t.enabled).unwrap_or(false);
    let scheme = if secure { "wss" } else { "ws" };
    let path = settings
        .ws_path
        .as_deref()
        .and_then(normalize_mqtt_ws_path)
        .unwrap_or_else(|| DEFAULT_WS_PATH.to_string());
    format!("{scheme}://{host}:{port}{path}")
}

/// 选择传输层：`None` = 保持 rumqttc 默认 TCP。
pub(crate) fn select_transport(settings: &MqttSettings) -> Result<Option<Transport>, String> {
    let tls = settings.tls.as_ref().filter(|t| t.enabled);
    match (settings.transport, tls) {
        (MqttTransport::Tcp, None) => Ok(None),
        (MqttTransport::Tcp, Some(tls)) => Ok(Some(build_tls_transport(tls)?)),
        (MqttTransport::WebSocket, None) => Ok(Some(Transport::Ws)),
        (MqttTransport::WebSocket, Some(tls)) => Ok(Some(build_wss_transport(tls)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::connection::{TlsSettings, TlsVerifyMode};

    fn settings(transport: MqttTransport, tls_enabled: bool) -> MqttSettings {
        MqttSettings {
            transport,
            tls: tls_enabled.then(|| TlsSettings {
                enabled: true,
                verify: TlsVerifyMode::Insecure,
                ..TlsSettings::default()
            }),
            ..MqttSettings::default()
        }
    }

    #[test]
    fn tcp_keeps_plain_host() {
        assert_eq!(
            broker_addr("broker.example", 1883, &settings(MqttTransport::Tcp, false)),
            "broker.example"
        );
    }

    #[test]
    fn ws_uses_default_path_and_explicit_port() {
        assert_eq!(
            broker_addr(
                "broker.example",
                8083,
                &settings(MqttTransport::WebSocket, false)
            ),
            "ws://broker.example:8083/mqtt"
        );
    }

    #[test]
    fn wss_uses_tls_scheme_and_custom_path() {
        let mut s = settings(MqttTransport::WebSocket, true);
        s.ws_path = Some("custom".to_string());
        assert_eq!(
            broker_addr("broker.example", 8084, &s),
            "wss://broker.example:8084/custom"
        );
    }

    #[test]
    fn ws_wraps_ipv6_literal() {
        assert_eq!(
            broker_addr("::1", 8083, &settings(MqttTransport::WebSocket, false)),
            "ws://[::1]:8083/mqtt"
        );
    }

    #[test]
    fn select_transport_matches_four_combinations() {
        assert!(
            select_transport(&settings(MqttTransport::Tcp, false))
                .unwrap()
                .is_none()
        );
        assert!(matches!(
            select_transport(&settings(MqttTransport::Tcp, true)).unwrap(),
            Some(Transport::Tls(_))
        ));
        assert!(matches!(
            select_transport(&settings(MqttTransport::WebSocket, false)).unwrap(),
            Some(Transport::Ws)
        ));
        assert!(matches!(
            select_transport(&settings(MqttTransport::WebSocket, true)).unwrap(),
            Some(Transport::Wss(_))
        ));
    }
}
