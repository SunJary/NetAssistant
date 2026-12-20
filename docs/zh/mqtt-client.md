---
title: MQTT 客户端 - 轻量级 MQTT 调试工具
description: NetAssistant 内置轻量级 MQTT 客户端，协议版本可选 3.1.1 与 5.0，支持 TLS、订阅管理、QoS 0/1/2、retain、遗嘱与自动回复；Rust 原生构建，内存约 20MB。
head:
  - - script
    - type: application/ld+json
    - |
      {
        "@context": "https://schema.org",
        "@graph": [
          {
            "@type": "SoftwareApplication",
            "name": "NetAssistant",
            "applicationCategory": "DeveloperApplication",
            "operatingSystem": "Windows 10+, macOS 10.15+, Linux",
            "description": "内置 MQTT 客户端（3.1.1 / 5.0）的轻量级网络调试工具，支持 TLS、订阅管理、QoS 0/1/2、retain、遗嘱消息与自动回复。",
            "url": "https://netassistant.trydo.top/zh/mqtt-client",
            "downloadUrl": "https://github.com/SunJary/NetAssistant/releases",
            "license": "https://www.apache.org/licenses/LICENSE-2.0",
            "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" }
          },
          {
            "@type": "FAQPage",
            "mainEntity": [
              {
                "@type": "Question",
                "name": "NetAssistant 支持 MQTT 5.0 吗？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "支持。NetAssistant 提供 MQTT 3.1.1 与 5.0 两种协议版本，可在连接配置中切换；5.0 覆盖版本选择、会话过期、接收最大值与原因码等基础能力，用户属性、订阅标识符等高级特性暂未提供。"
                }
              },
              {
                "@type": "Question",
                "name": "支持 MQTT over TLS 或 WebSocket 吗？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "两者都支持。TLS 适用于 mqtts://（8883）与 wss://（8084）；MQTT over WebSocket 支持 ws://（8083）与 wss://（8084），路径可配置，默认 /mqtt。证书校验可选系统根证书、自定义 CA 或跳过校验，并支持客户端证书与私钥做双向认证，3.1.1 与 5.0 均生效。"
                }
              },
              {
                "@type": "Question",
                "name": "NetAssistant 能替代 MQTTX 吗？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "在轻量调试场景可以替代：日常订阅、发布、TLS 联调，以及低内存环境、Windows 现场或需要和 TCP/UDP 一起调试时都很合适；如果你需要脚本自动化、数值曲线或更完整的 5.0 特性，MQTTX 仍是更合适的选择。"
                }
              },
              {
                "@type": "Question",
                "name": "支持 QoS 2 和 retain 吗？",
                "acceptedAnswer": {
                  "@type": "Answer",
                  "text": "支持。发布时可选择 QoS 0/1/2 与 retain；订阅在运行时添加、编辑或取消，每条订阅带独立开关，断线重连后只恢复开启中的订阅。"
                }
              }
            ]
          }
        ]
      }
---

# MQTT 客户端：轻量级订阅、发布与调试

如果你只是偶尔连一下 Broker，验证设备有没有发消息、topic 对不对、QoS 有没有生效，专门装一个 Electron 客户端并不划算。NetAssistant 内置 **MQTT 客户端**（MQTT 3.1.1 / 5.0），和 TCP/UDP 调试在同一个应用里，Rust 原生构建，内存约 20MB。

**定位**：MQTTX 等专用客户端的轻量场景替代——日常订阅、发布、TLS 联调足够用，低内存环境、Windows 现场、需要和 TCP/UDP 混合调试时更顺手。它不追求功能全集替代：脚本自动化与数值曲线暂不支持，MQTT 5.0 只覆盖基础特性，这些场景仍建议用 MQTTX。

> [下载 NetAssistant](/zh/download) · [和 MQTTX 的详细对比](/zh/comparison-mqttx) · [全部功能](/zh/features)

## 适合谁

- **物联网/嵌入式开发者**：验证设备上报、平台下发和 topic 设计
- **后端开发者**：快速连 Broker 发一条消息，确认订阅链路是否正常
- **需要少装一个客户端的人**：TCP/UDP 联调和 MQTT 调试用同一个工具
- **低内存环境**：不想为偶尔的 MQTT 调试常驻几百 MB 内存

**不适合**：需要用户属性等完整 5.0 特性、脚本自动化、大量连接管理，或独立 WebSocket 协议调试的场景，建议使用 MQTTX、EMQX 或其他专业客户端。

## 核心功能

### 连接配置

新建连接选择 MQTT，填写 Broker 地址与端口（默认 1883）、Client ID、用户名/密码与 KeepAlive；协议版本可选 5.0（默认）与 3.1.1。「连接方式」提供四选一：`mqtt://`（默认端口 1883）、`mqtts://`（8883）、`ws://`（8083）与 `wss://`（8084）；选择 ws/wss 时会出现「WebSocket 路径」输入框，默认 `/mqtt`，例如 `ws://broker.emqx.io:8083/mqtt`。旧版本保存的连接配置保持兼容，无需迁移。「更多设置」可配置 Clean Session 与遗嘱消息（topic / payload / QoS / retain）。

| 字段 | 说明 |
| --- | --- |
| 连接名称 | 可选；填写后连接列表与标签页标题显示名称 |
| 地址 / 端口 | Broker 主机与端口（默认 1883） |
| 协议版本 | MQTT 5.0（默认）或 3.1.1 |
| 连接方式 | `mqtt://` 1883 · `mqtts://` 8883 · `ws://` 8083 · `wss://` 8084；ws/wss 会出现「WebSocket 路径」（默认 `/mqtt`） |
| Client ID | 5.0 下留空会强制 Clean Start |
| 用户名 / 密码 | 可选，Broker 认证凭据 |
| KeepAlive | 心跳间隔（秒） |
| 更多设置 | Clean Session 与遗嘱消息（topic / payload / QoS / retain）；5.0 下还有会话过期与接收最大值 |

连接名称可选：填写后连接列表显示「名称 @ 地址 [协议]」、标签页标题显示名称，详情页仍有独立的「地址:」行；留空则列表与标题只显示地址。右键连接可「重命名连接」或「复制连接」，复制会预填源配置并另存为新连接，MQTT 自动生成新的 Client ID，避免同 Broker 上两个连接互踢。

### MQTT over TLS

选择 `mqtts://` 或 `wss://` 时，连接经加密传输，对 3.1.1 与 5.0 同时生效。证书校验分三档：

- **系统根证书**（默认）：按系统信任链校验证书
- **自定义 CA**：填 PEM 文件路径，「选择文件」可直接回填，适合自建 CA 签发的 Broker 证书
- **跳过校验**：不校验证书，仅用于自签证书联调，传输仍然加密

双向认证可选填客户端证书与私钥（PEM，支持 PKCS#8 / PKCS#1 / SEC1），需成对填写；ALPN 可选、逗号分隔，留空不下发。连接配置只保存证书文件路径、不保存 PEM 内容。证书过期、主机名不匹配、证书链不受信任等握手失败会给出可读原因与处置建议。

### MQTT 5.0（可选）

连接表单的「协议版本」可切换 **5.0**（新建默认）与 **3.1.1**。选 5.0 后，「更多设置」会多出两个连接属性：

- **会话过期（秒）**：留空不下发；填 0 表示断开即过期，大于 0 时 broker 在过期前保留会话。
- **接收最大值**：1-65535，留空不下发，用于限定 broker 可同时在途的 QoS 1/2 报文数。

5.0 下 CONNACK 连接被拒、SUBACK 订阅失败与 broker 主动 DISCONNECT 都会显示具体原因码与 broker 说明；Clean Start 沿用 Clean Session 开关，Client ID 为空时强制 clean start。当前版本不提供用户属性、Will Delay、订阅标识符、共享订阅等高级特性，QoS、retain、遗嘱与 3.1.1 行为一致。

### 订阅管理

运行时添加、编辑或取消订阅，不需要重连。订阅严格按连接隔离；断线自动重连后只恢复处于开启状态的订阅。每条订阅都有独立开关：打开时等待 broker 确认（SUBACK）后才点亮，失败或 10 秒无响应会自动关闭该条并提示原因（MQTT 5 可精确区分「没有权限」，3.1.1 只能提示被拒绝）；关闭状态会持久化，重启或重连后保持关闭。离线时，clean session 连接允许直接关闭；持久会话（3.1.1 的 Clean Session 关闭，或 5.0 的 Clean Start 关闭且会话过期大于 0）下 broker 仍保留订阅，会提示连接后再取消。订阅列表占满侧栏高度，超出时在框内滚动，悬停可看完整 topic，双击复制 topic。

### 发布消息

发送区设置 topic、QoS（0/1/2）与 retain，payload 沿用文本/Hex 模式。topic 输入框右侧下拉可复用当前连接最近发送过的 topic，连同 QoS 与 retain 一起回填，每个连接最多保留 20 条。

发布失败会在右上角弹出通知，文案带上目标 topic 与原因：QoS 1/2 由 broker 拒收时显示原因码（MQTT 5 可区分「没有权限」等具体原因，3.1.1 的 PUBACK 不带原因码，只能提示本地发送失败）；QoS 0 没有 broker 回执，仅在本地投递失败时提示。发送任务或周期发送高频发布同一 topic 时，相同提示 3 秒内只弹一次，消息日志仍逐条记录。QoS 芯片悬停可查看「至多一次 / 至少一次 / 仅一次」语义。

![MQTT 客户端界面](../../assets/screenshots/zh/screenshot_mqtt_client.png)

### 主题树与过滤

MQTT 侧栏可在「订阅」与「主题」两个视图间切换，标题旁显示各自条数。「主题」视图把当前会话消息记录里出现过的 topic 按 `/` 层级分组，并显示每个节点下的消息条数。主题数不超过 20 个时默认全部展开；超出时只展开根节点，点箭头逐层展开。

点击叶子节点按精确 topic 过滤消息区，点击分支节点按该前缀过滤（过滤栏显示为 `path/#`）；再次点击同一节点或点右上角「全部主题」即可取消。选中的主题因消息条数上限被淘汰后，过滤会自动清除。主题树统计的是当前会话收发的 topic，不是对 Broker retained 主题的全量扫描。

### 消息展示与管理

每条消息显示 topic 标签，retain 消息带标记；双击 topic 标签可复制原始 topic。搜索命中的文本会在气泡内高亮，同时保留当前命中行高亮。消息记录、搜索、导出、JSON 格式化和回复规则等既有能力全部复用。

### 自动回复与周期发送

自动回复会把应答发回收到消息的 topic；周期发送也按当前发布 topic 发送。适合模拟设备心跳或平台下行指令。

## 快速开始

1. 新建连接，协议选择 **MQTT**
2. 填写 Broker 地址、端口、Client ID 与认证信息
3. 连接成功后，在订阅栏添加 topic（如 `device/+/status`）
4. 在发送区填写 topic、QoS、retain 与 payload，点击发布
5. 在消息区查看订阅到的消息，必要时用搜索或导出定位问题

## 和 MQTTX 的区别

| 维度 | NetAssistant | MQTTX |
| ---- | ---- | ---- |
| 技术栈 | Rust + GPUI 原生 | Electron + Vue |
| 内存占用 | 约 20MB | 日常几百 MB |
| MQTT 版本 | MQTT 3.1.1 / 5.0（基础特性） | MQTT 3.1.1 / 5.0（更完整） |
| TLS / WebSocket | TLS 支持（三档校验、双向认证）；MQTT over WebSocket 支持（ws:// / wss://，路径默认 /mqtt） | 均支持 |
| 脚本自动化 | 无 | 支持 |
| 连接管理 | 基础多连接 | 更完善 |
| 与 TCP/UDP 调试集成 | 同一应用 | 独立应用 |
| 价格 | 免费开源 | 免费 |

结论：**基础 MQTT 调试选 NetAssistant，需要脚本自动化、数据可视化或完整 5.0 特性选 MQTTX**。详细差异见 [MQTTX 对比](/zh/comparison-mqttx)。

## 常见问题

### 支持 MQTT 5.0 吗？

支持。协议版本可在 3.1.1 与 5.0 之间切换，5.0 覆盖会话过期、接收最大值、原因码等基础能力；用户属性、订阅标识符、共享订阅等高级特性暂未提供。

### 支持 TLS 或 WebSocket 吗？

两者都支持。TLS 适用于 mqtts://（8883）与 wss://（8084）；MQTT over WebSocket 支持 ws://（8083）与 wss://（8084），路径可配置，默认 /mqtt。证书校验可选系统根证书、自定义 CA 或跳过校验，并支持客户端证书与私钥做双向认证，3.1.1 与 5.0 均生效。

### 能替代 MQTTX 吗？

基础订阅、发布与轻量调试可以覆盖；需要脚本自动化、数值曲线或更完整的 5.0 特性时，MQTTX 更合适。

### 支持 QoS 2 和 retain 吗？

支持。发布时可选 QoS 0/1/2 与 retain；订阅在运行时管理，每条订阅可独立开关，断线重连后只恢复开启中的订阅。

### 免费吗？

免费。NetAssistant 基于 Apache-2.0 许可证开源，全部功能可用。

## 相关页面

- [MQTT 调试教程：连接、订阅与发布](/zh/guide/mqtt)
- [MQTT 排错：连接失败与订阅收不到消息](/zh/mqtt-troubleshooting)
- [MQTT TLS 配置](/zh/mqtt-tls)
- [MQTT 5.0 客户端](/zh/mqtt-5)
- [MQTT 测试场景](/zh/mqtt-testing)
- [MQTTX 对比](/zh/comparison-mqttx)
- [MQTT Explorer 对比](/zh/compare/mqtt-explorer)
- [MQTT.fx 对比](/zh/compare/mqtt-fx)
- [MQTT 常见问题](/zh/mqtt-faq)
- 平台安装：[Windows 版](/zh/mqtt-client-windows)、[macOS 版](/zh/mqtt-client-mac)、[Linux 版](/zh/mqtt-client-linux)
- [MQTT.fx 对比](/zh/compare/mqtt-fx)
- [MQTT 常见问题](/zh/mqtt-faq)
- [TCP/UDP 压力测试](/zh/tcp-stress-test)
- [全部功能](/zh/features)
- [下载 NetAssistant](/zh/download)
