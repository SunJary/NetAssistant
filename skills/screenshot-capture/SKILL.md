---
name: "screenshot-capture"
description: "在 Windows 上为 NetAssistant 官网文档重拍全部产品截图（zh + en 两套、720P 整窗、16 张/语言、每语言文档引用 32 处），含 release 构建、配置隔离、模拟服务、客户区对齐截图与输入注入。Invoke when 用户要求「重新截图 / 更新官网截图 / 截图换代 / 发版补图」或需要给 docs 补产品图。"
---

# NetAssistant 官网截图重拍

本技能把「发版后重拍官网截图」这件事固化成可重复执行的流程，**读本文件 + 跑 `scripts/` 里三个脚本即可完成**，不需要再摸索坐标与坑。

## 何时使用

- 用户说「重新截图」「更新官网截图」「新版截图」「把图换一下」
- 新增功能需要在 `docs/`（7 语言）里补配图
- 计划文档：`plans/plan-screenshots-refresh.md`（清单）、`plans/screenshots-shooting-script.md`（逐张操作单）

## 一、硬性约定（不要自行放宽）

| 项 | 约定 |
| --- | --- |
| 尺寸 | **应用内容 1280×720；成品 1344×784 PNG（四周 32px 放圆角边框与阴影，背景透明）** |
| 裁剪 | **一律禁止局部特写/裁剪**。对话框图也是整窗（对话框居中，背后保留主界面上下文）；侧栏类图同样整窗 |
| 语言 | 只做 zh + en 两套（16×2=32 张），文件名完全相同；ja/de/ru/pt-BR/es 文档一律引用 `en/` 图。两套的演示数据统一用全英文名称（见第五节），只切界面语言 |
| 命名 | `screenshot_<主题>.png`，全小写下划线；`zh/`、`en/` 各 16 张 |
| 引用密度 | 每语言文档引用 **32 处**（分配见 `plans/plan-screenshots-refresh.md` 第五节）；一图最多 2 页，`tcp_decoder` 最多 4 页 |
| 主题 | **全部浅色**，不再出深色图（`udp_client_dark` 已删） |
| 隐私 | 本地与广播用 `127.0.0.1` / `192.168.1.x`；MQTT 用内网 EMQX `10.0.0.61`；不出现证书内容与账号 |
| 干净度 | 清空历史消息只留示例报文；关掉未读红点；**验收前把光标移出可 hover 区域**，避免 tooltip 入镜 |
| 示例数据 | 同一主题所有图共用一套示例报文（见第五节），不要一张图一套数据；连接名/管道名/规则名/备注中英两套都用同一组英文名 |

> 上述「整窗、不裁特写」是用户明确要求的口径。早期版本曾裁侧栏/对话框，**已废弃，不要再那样做**。
> 16 张清单里的合并项（`mqtt_advanced`、`toolbox`）与升级项（`client` 含图表停靠条、`mqtt_client` 含主题树）已定稿，不要退回 24 张方案。

## 二、环境准备

### 1. release 构建 + 版本号

```powershell
$env:BUILD_VERSION = "1.6.0"
cargo build --release          # 约 5–6 分钟，建议 run_in_background
```

标题栏版本号来自 `BUILD_VERSION`（见 `src/ui/main_window.rs`），未设置时显示日期。构建产物 `target/release/netassistant.exe`。

### 2. 备份并隔离用户配置

配置目录 `%APPDATA%\NetAssistant\`。**动手前先备份，收工后恢复**：

```powershell
Copy-Item "$env:APPDATA\NetAssistant\netassistant_config.json" "$env:APPDATA\NetAssistant\netassistant_config.bak.json"
Copy-Item "$env:APPDATA\NetAssistant\window_state.json" "$env:APPDATA\NetAssistant\window_state.bak.json"
```

然后投放演示配置（4 条连接：TCP 客户端 127.0.0.1:9000 长度前缀解码、UDP 广播发现、TCP 服务端 0.0.0.0:9100 换行符、MQTT broker.emqx.io:1883）。

### 3. 启动应用（必须脱离进程树）

用普通 `Start-Process` 起的 GUI 进程会随命令结束被杀；沙箱内起会无窗口直接退出。用 WMI 脱离 + 关沙箱：

```powershell
Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
  CommandLine = "d:\code\NetAssistant\target\release\netassistant.exe"
}
```

所有 GUI / 网络命令都要 `dangerouslyDisableSandbox: true`。

### 4. 起模拟服务

```powershell
pwsh -File scripts/na-mock-services.ps1 -Mode all
```

- `echo`：127.0.0.1:9000 TCP 回显（压测目标）。**必须多连接并发**：单线程 echo 在 100 并发下成批接收超时；实测用 Node `net.createServer(sock => { sock.setNoDelay(true); sock.pipe(sock); })` 即可做到 100 并发失败 0
- `frame`：127.0.0.1:9000 按连接推送长度前缀 JSON 帧（解码器/管道/图表数据源）
- `udp`：UDP 9000，从 127.0.0.1/2/3 三个源回复广播（UDP 图用）

服务必须常驻：用后台 shell（run_in_background）启动，不要用 `-WindowStyle Hidden` 的独立窗口——会浮在应用上方挡住点击。

## 三、两个脚本（全部操作都靠它们）

### 截整窗

```powershell
pwsh -File scripts/capture-screenshot.ps1 -Out assets/screenshots/zh/screenshot_client.png
```

内部按「客户区 = 1280×720」反推外框尺寸并 `SetWindowPos(40,40)`，再用 `ClientToScreen` + `GetClientRect` 只截客户区内容；随后按实测 DWM 外观（圆角 10px、1px 边框 `#AEAEAE`、柔和阴影）合成到 32px 留白的透明画布，输出 1344×784。
`GetWindowRect` 含不可见阴影且会带进桌面壁纸/背后的其他窗口，**不要直接按屏幕窗口矩形截**。
应用内容始终保持原生 1280×720，不缩放、不裁剪。

### 注入输入（坐标按客户区算）

```powershell
# 单击 / 双击 / 右键
pwsh -File scripts/na-input.ps1 -CX 40 -CY 172
pwsh -File scripts/na-input.ps1 -CX 40 -CY 172 -Double
pwsh -File scripts/na-input.ps1 -CX 600 -CY 300 -Right

# hover（截 tooltip 用），之后记得把光标移回内容区空处
pwsh -File scripts/na-input.ps1 -MoveX 1272 -MoveY 300

# 滚轮（正数向上，负数向下），先点进目标滚动区
pwsh -File scripts/na-input.ps1 -CX 520 -CY 400 -Wheel -3

# 填输入框 + 发送（走剪贴板，避免 SendKeys 转义/串位）
pwsh -File scripts/na-input.ps1 -CX 700 -CY 560 -Paste '{"dev":"SN-0001"}' -Send

# 快捷键
pwsh -File scripts/na-input.ps1 -Keys '^f'
```

**坐标必须 1:1 量。** 预览图会缩略（1280→1028，约 0.803），目测全图坐标会系统性偏约 20%。
做法：抓一张后用 `System.Drawing` 从该图裁 1:1 小块放大看（成品四周有 32px 留白，内容从 `(32,32)` 起），或用 `plans/` 里的截图对比，确认像素位置后再点。

## 四、拍摄顺序（16 张状态 × zh/en 连拍 = 32 张）

**同状态双语连拍**：每摆好一个状态 → 截 `zh/` → 点右上角语言按钮切 English（`set_language` 原地生效，不重启、不重置连接/对话框状态）→ 截 `en/` → 切回中文。演示数据全程用英文名，不需要为两种语言重搭状态。
带消息的图，先确认示例数据已就位再截。
若切语言后某个复杂对话框（管道编辑器 / 图表对话框等）状态异常，先拿一张实测确认。
语言按钮在标题栏右侧（自右向左：关闭、最大化、最小化、主题、语言、GitHub），语言按钮约在客户区 `(1122, 15)`，误点主题会切成深色。

单张节奏固定为：**准备状态 → 抓 check 图读图确认 → 截 zh → 切 English 截 en → 再读图验收尺寸与内容**。不确认就覆盖正式图，会得到一批需要返工的图。

按状态归组，组内连续拍摄：

| # | 文件名 | 操作要点 |
| --- | --- | --- |
| 1 | screenshot_client | 主界面全貌 + **图表停靠条展开（50 点档）** + 右侧信息栏统计；A 组接收帧 + **一条 JSON 发送**（不要发 Hello） |
| 2 | screenshot_tcp_decoder | 同 tab，长度前缀解码器选中 + 两帧被切开；**再点「解码器」行尾铅笔，截「选择解码器」弹窗**（弹窗打开时模态会挡住标题栏，切语言必须先关弹窗）；图表收起 |
| 3 | screenshot_search | 同 tab，`Ctrl+F` 搜 `temp`，`i/n` 计数 + 命中高亮 |
| 4 | screenshot_hex | 同 tab，切 Hex 模式；**没有键盘时**：展开编辑器 →「导入文件」导入内容为 `Hello` 的 `hello.txt`（文件选择框里 `Alt+N` 聚焦文件名再 Ctrl+V 贴路径）→ 关闭「自动清空」→ 清空消息 → 发送；用回显服务把同样字节写回，得到收发各一条十六进制消息；编辑器行尾只有 ASCII 预览，**没有可打印列** |
| 5 | screenshot_reply_rule | 同 tab，回复规则：`data.temp > 30` → 回复 `ALARM`，命中 1 次 |
| 6 | screenshot_pipeline_editor | 管道编辑器三栏，管道 `Temp`，四步；预览区可视高度只放 2–3 行，`-Wheel -3` 下滚到 `── 结果 ── / 25.5` |
| 7 | screenshot_view_menu | 数据视图浮层：`原始视图` / `Temp ✓` + 输出格式三档 + `成功 2 · 失败 0 · 未处理 0` + 管理管道/编辑图表；连两条好帧（`24.8`/`25.5`）后点视图 chip，鼠标移开后截，底部图表停靠条收起 |
| 8 | screenshot_chart_dialog | 图表对话框：x=`rx.received_at`、y=`float(self)`、试算 `25.5`、模板 chips、11 点曲线；**主值是数字时不要开取字段浮层**（JSON 分组为空态） |
| 9 | screenshot_new_client | `Ctrl+N` 开新建连接对话框，TCP + `Sensor Demo` / `127.0.0.1` / `9000` + 展开「更多设置」（本地地址/本地端口），**不保存**；切语言需先 `Esc` 关弹窗 |
| 10 | screenshot_server | TCP 服务端监听 `0.0.0.0:9100` + 2 个客户端连入（各发 `Hello server`）+ 发送 `Hi client` |
| 11 | screenshot_udp_broadcast | UDP 三源广播回复（`DEV-001/002/003`，后两条地址标红）；不含 tooltip；也**不含添加客户端按钮**（那是服务端才有） |
| 12 | screenshot_udp_add_client | UDP **服务端** `UDP Listener` 监听 `0.0.0.0:9200` → `+` → 添加 `192.168.1.100:8080` 成功 → 再开对话框输入 `192.168.1.101:8080` 不确认；`+` 只在 UDP 服务端且已连接时出现；切语言先 `Esc` 关弹窗 |
| 13 | screenshot_mqtt_client | MQTT 主界面，**左侧切到「主题」标签显示主题树** + topic pill + retain + 发布区；broker `10.0.0.61:1883` |
| 14 | screenshot_mqtt_advanced | 编辑连接 → **连接方式 `mqtts://`**（TLS 段只在该 scheme 下渲染，端口联动 8883）→ 协议版本 5.0 →「跳过校验（不安全）」橙色选中 → 滚到 `Certificate Verification` 标题完整、底部露出 Clean Session；**实测与 5.0 属性不能同框**（差约 20px），`mqtt-5` 不配图改正文；细调滚动用 `wheel-fine.ps1 -Delta` |
| 15 | screenshot_stress | 当前 tab `Sensor Demo`（`127.0.0.1:9000`，压测目标取自 tab 不可改）→ 压测 tab →「配置并开始」：往返(测RTT) / 长连接 / 并发 100 / 发包间隔 0 / 报文 `${seq}` / 更多设置-限时 60 →「开始压测」跑 ~30s 截 zh，切 English 截 en →「停止」；需多连接回显；画面为运行中 + QPS ≈ 4 万、成功百万级、失败 0、活跃 100/100、p50–p99 几 ms、断连/重连 0 |
| 16 | screenshot_toolbox | tab 栏右端扳手（客户区约 (1216,55)）进工具箱 →「哈希」→ 块头切「文件」→ 选 `firmware-demo.bin`（2.0 MB 随机字节）→ 勾 MD5/SHA-1/SHA-256 → 比对框粘贴该文件 SHA-1 → SHA-1 行绿色「匹配 / Match」；文件选择是原生对话框（粘贴绝对路径 + Enter）；时间组由正文描述 |

## 五、统一示例数据

```
A. TCP 传感器帧（长度前缀 + JSON，2 字节大端长度 = 载荷字节数）
   接收：0005 48656c6c6f / 0021 {"dev":"SN-0001","t":25.5,"h":61}
   发送：{"dev":"SN-0001","t":25.5,"h":61}   ← 主界面图用它，不要发 Hello 文本（会让管道解析失败、图表出红标）

B. 管道输入（Base64 包 JSON）
   好帧：eyJkZXZpY2VJZCI6IlNOLTAwMDEiLCJkYXRhIjp7InRlbXAiOjI1LjV9fQ==
   坏帧：eyJkZXZpY2VJZCI6IlNOLTAwMDEi
   步骤：base64_decode → json_parse → get("/data/temp") → float(self)

C. MQTT
   broker 10.0.0.61:1883（EMQX，10.0.0.61 已验证 1883/8883/8083/8084/18083 全通）
   Client ID na-demo-0001  协议 5.0  Clean Start
   订阅 sensor/+/temp   发布 sensor/room1/temp payload 25.5（QoS1、retain）→ 再发 26.1
   主题树 sensor → room1 → temp，过滤后缀 sensor/#

D. 压测 / 广播
   压测 100 并发 / 限时 60s / 往返(测RTT) / 长连接 / 报文 ${seq}，目标 127.0.0.1:9000（取自当前 tab）
   广播 发送 DISCOVER，回复来自 127.0.0.1:9000 / .2:9000 / .3:9000（后两个标红）

E. 工具箱哈希
   文件 firmware-demo.bin（2.0 MB 随机字节），勾 MD5 / SHA-1 / SHA-256，比对框粘贴 SHA-1 → 命中
```

zh 与 en 两套共用**同一份全英文数据**，中文图里也不出现中文数据名（否则连拍时切语言还得改数据）：

- 连接名：`Sensor Demo`、`UDP Discovery`、`Local Echo Server`、`MQTT Sensor`
- 管道名：`Temp`（说明：视图 chip 已限宽省略，长名不会再把工具栏右端挤出屏幕）；回复规则：`High Temp Alarm`

消息内容、端口、topic 两套完全一致，差异只允许出现在界面文案。

## 六、已知坑（按出现频率排序）

| 坑 | 表现 | 解法 |
| --- | --- | --- |
| 坐标目测偏差 | 点了没反应 / 点到隔壁控件 | 一律从 1:1 裁剪块量坐标，别从缩略全图目测 |
| 应用秒退 / 无窗口 | 进程在但没有窗口 | WMI Create 脱离进程树 + 关沙箱 |
| 输入无效 | `SetCursorPos` 返回 False | 前台被游戏/反作弊占用，让用户关掉 |
| 服务窗口挡点击 | 点不到应用 | 服务用后台 shell 常驻，别开独立窗口 |
| SendKeys 串位 | 填出 `SensorSensor Demo`、`Demo000` | 改为 点击 → `Ctrl+A` → `Set-Clipboard` → `Ctrl+V` |
| 模态框吞点击 | 对话框没关就点后台无效 | 先关对话框（Esc 或「取消」）再操作 |
| 对话框内元素在可视区外 | 找不到「动作」输入框 | 先点进对话框，`-Wheel -3` 下滚再找 |
| 历史消息显示模式不跟手 | 切 Hex 后旧消息仍是文本 | 显示类型在**接收时**锁定：先改模式/改配置，再重连收帧 |
| 自动回复污染示例 | 出现 ALARM 导致管道预览取错消息 | 截图前关掉连接级「自动回复」 |
| 回复规则「触发 0 次」 | 规则命中数一直是 0 | 需先开连接级自动回复，再重连 |
| 粘包帧造数据失败 | 全部解析失败 | mock 帧之间必须逐条写完整帧（长度前缀 + 载荷），不要靠换行分隔 |
| tooltip 入镜 | 截图带「发送 (Ctrl+Enter)」 | 截图前把光标移到内容区空白处，等 300–400ms |
| 误判缩放 | 以为 UI 缩放了 1.25 | 用像素边界实测，别目测；侧栏边界 259px 是正常值 |
| 滚动后坐标失效 | 同一组坐标上一秒能点中、下一秒点进输入框 | 每次滚动后重新抓图量坐标；**只滚不点**时用 `-MoveX/-MoveY -Wheel`，不要带 `-CX/-CY` |
| TLS 段找不到 | 编辑连接里看不到证书/校验模式 | TLS 只在连接方式为 `mqtts://` / `wss://` 时渲染（`src/ui/dialog/new_connection.rs` 的 `uses_tls()`） |
| 覆盖正式图前没确认 | 截错状态直接写进 assets | 先落 `C:\Users\<user>\AppData\Local\Temp\na-shot\check-*.png` 读图确认，再截到 `assets/screenshots/` |
| 管道名过长顶掉按钮 | 旧版英文界面视图 chip 一长，消息区工具栏最右的 `Clear` 被裁 | 已修：chip 限宽省略 + 操作按钮 `flex_shrink_0`，tooltip 显示全名；仍建议示例使用短名 `Temp` |
| 标题栏变日期 | 版本号显示 `NetAssistant 20261220` | 重构建时漏了 `$env:BUILD_VERSION="1.6.0"`，必须带上再 build |
| 构建报 `os error 5` | `拒绝访问` 无法覆盖 exe | 先关掉运行中的 `netassistant.exe` 再 build |
| 切语言后侧栏搜索框仍是旧语言 | 搜索框 placeholder 不跟手 | 1.6.0 之后的二进制已修（`set_language` 补刷 `connection_search_input`）；旧二进制只能重启应用 |
| 压测大面积「接收超时」 | 失败/断连成百，活跃 1/100 | 回显服务是单线程（一次只服务一个连接）；换成多连接并发回显（Node `sock.pipe(sock)`），并确认监听端口 = 当前 tab 的地址（压测目标在弹窗内只读，取自 tab） |
| 点不到工具箱扳手 | 点 tab 栏右端没反应 | 工具箱入口是扳手按钮，客户区约 (1216, 55)（显示坐标换算：客户区 = 显示px × 1.3125 − 32）；不是语言按钮 |

## 七、收尾

1. 校验尺寸与数量：

```powershell
pwsh -File scripts/check-screenshots.ps1
```

要求：`zh/` 与 `en/` 各 **16 张**、全部 1344×784（内容 1280×720 + 32px 边框阴影留白）、文件名一致。

2. 删除作废旧图（16 张）：`screenshot_collapsed`、`screenshot_ipv6`、`screenshot_text_hex_convert`、`screenshot_file_source`、`screenshot_udp_server_dark`、`screenshot_udp_stress_dark`、`screenshot_udp_client_dark`、`screenshot_mqtt_new_client`；同时清掉被合并的旧名（`chart_dock`、`info_rail`、`favorite_message`、`connection_search`、`mqtt_topic_tree`、`mqtt_tls`、`mqtt5`、`toolbox_hash`、`toolbox_time`、`pipeline_message`）。
3. 插图到 `docs/`（英文真源）+ `docs/zh/` + ja/de/ru/pt-BR/es，按 `plan-screenshots-refresh.md` 第五节的 32 处分配，非中英语言一律引用 `en/`；所有图拍完后**一次性**改引用，改完 `npm run docs:build`。
4. **恢复用户配置**：`netassistant_config.bak.json` → `netassistant_config.json`，`window_state.bak.json` → `window_state.json`。
5. **发给用户看的预览图每次换新文件名**：`assets/screenshots/_preview/YYYYMMDD-HHMM-<主题>-<lang>.png`。Trae 手机端按文件名缓存，同名文件不会刷新预览；`docs/` 里始终引用原文件名，预览副本只用于对话。
