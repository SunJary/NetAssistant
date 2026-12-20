---
title: Features - TCP/UDP Debugging & Stress Testing
description: "NetAssistant features: TCP/UDP client & server, MQTT 3.1.1 / 5.0, message display pipeline with decryption and charts, IPv4/IPv6, four TCP decoders, built-in toolbox and TCP/UDP stress testing on Windows, Linux and macOS."
---

# Features

NetAssistant is a high-performance, modern **cross-platform** network debugging tool built with Rust, designed for developers and available on Windows, Linux and macOS, with native builds for both x64 and ARM64.

By platform: [Windows network debugging tool](/windows-network-debug-tool) · [Mac network debugging tool](/mac-network-debug-tool) · [Linux network debugging tool](/linux-network-debug-tool).

## Core Features

- **Multi-protocol support**: full support for TCP/UDP client and server modes, plus an MQTT 3.1.1 / 5.0 client; see the [TCP debug tool](/tcp-debug-tool), [UDP debug tool](/udp-debug-tool) and [Socket debug tool](/socket-debug-tool)
- **Built-in toolbox**: open it from the wrench icon at the right of the tab bar; switch between Convert / Checksum / Hash / Time / JSON / Encoding / Random groups, results appear as you type and every row has a copy button
- **IPv4/IPv6 dual stack**: supports both IPv4 and IPv6, adapting to any network environment
- **Multiple TCP decoders**: raw data, line-delimited, length-prefix and JSON decoders for different protocol formats, effectively solving TCP sticky packet issues
- **JSON formatting**: the send box offers "Prettify/Minify" buttons in text mode to format the outgoing payload; the receive area can switch between Raw/Prettified/Minified display formats globally, with non-JSON content shown as-is
- **Chat-style message log**: intuitive display of packet exchanges for easier debugging and analysis
- **Persistent configuration**: connection configs are saved automatically and restored on the next launch
- **In-app updates**: a new release is checked at startup, downloaded in the background and verified by SHA-256, then installed on quit or via Restart and update; covers Windows x64, macOS universal and Linux x86_64 AppImage
- **Seven UI languages**: 中文 / English / 日本語 / Deutsch / Русский / Português (Brasil) / Español, switchable from the menu and persisted
- **Connection names and copies**: new/edit dialogs accept an optional name; the connection list shows `name @ host:port [PROTOCOL]` and the tab title shows the name, with ellipsis plus a full-name tooltip; the context menu offers "Rename Connection" (clear it to show the address only) and "Duplicate Connection" (prefills the source config and saves a new connection, with a fresh Client ID for MQTT so two clients never kick each other off the same broker)
- **Searchable connection list**: a search box filters connections by name, address or port, protocol chips (All plus each protocol with its count) narrow the list to one type, and an explicit "no matching connections" state replaces an empty panel when nothing matches
- **File data source**: read a local file into the send box as a payload, with UTF-8 / GBK / ANSI encoding selection and content preview, human-readable file size, and a 1 MiB limit
- **ASCII ↔ Hex conversion**: switching between text and hex mode converts the content as UTF-8; the context menu's "Convert to Hex / Convert to Text" shows the result in a window you can copy from; non-printable bytes are escaped as `\xNN`, round-tripping is byte-for-byte, and [hex send](/hex-send) covers the workflow

For the causes, four framing solutions and debugging steps, see [TCP sticky packets](/tcp-sticky-packet).

![TCP decoder screenshot](../assets/screenshots/en/screenshot_tcp_decoder.png)

![Hex send and receive screenshot](../assets/screenshots/en/screenshot_hex.png)

## Message Management

- **Copy message**: quickly copy a single message to the clipboard, in either text or hex format
- **Selectable message text**: drag-select, double-click a word or triple-click a line in a bubble and copy with `Ctrl/Cmd+C`; the context menu copies the selection or the full message and runs text ⇄ Hex conversion or six checksum algorithms on it, with the highlight following the mouse live
- **Double-click to copy source**: double-click a message's source address to copy `ip:port`; on MQTT connections, double-click the topic pill to copy the raw topic
- **Favorite messages**: add important messages to favorites with optional remarks, and locate them quickly via keyword search
- **Real-time logging**: once enabled manually, all sent and received messages are written asynchronously to a log file in real time (flushed to disk per message), with a customizable save path; the log is flushed and closed automatically on disconnect
- **Manual export anytime**: export the current message history to TXT/JSON/CSV files at any time for archiving, sharing and further analysis
- **Smart UDP broadcast reply display**: optimized for host workstation / IoT device discovery scenarios — send a command to a broadcast address and receive replies from all devices; replies from unexpected addresses are highlighted in red so no important response is lost, see [UDP broadcast device discovery](/udp-broadcast-device-discovery)
- **Connection config editing**: saved connection configs can be edited directly, no need to delete and recreate
- **Message search**: `Ctrl+F` or the toolbar magnifier opens a non-modal search overlay with a live `i/n` match counter; jump ring-wise with `Enter` / `Shift+Enter` or the up/down buttons, and the matching row is highlighted and scrolled into view, with the hit text highlighted inside each bubble (up to 200 hits per message)
- **Message count cap**: configure "Keep last N" messages (default 10000, `0` = unlimited); once exceeded the oldest messages are dropped to bound memory usage. It is linked to auto-scroll, so nothing is dropped while auto-scroll is off

![Message search screenshot](../assets/screenshots/en/screenshot_search.png)

## Message Display Pipeline & Charts

- **Per-connection pipeline**: each receive connection can run a small pipeline that turns the raw frame into readable text — decode Base64, decrypt SM4/AES, parse JSON, pull fields or verify checksums; the bytes on the wire and the Hex view are untouched, only the displayed text changes
- **Pipeline language**: line-based steps with an implicit main value, `let` bindings, named arguments and `|>` piping; 114 built-in functions cover codecs (Base64 / Hex / URL / GBK), ciphers (SM4 / AES / DES3 / ChaCha20 / RC4 in ECB / CBC / CTR / CFB / OFB / GCM), digests (SM3 / SHA / MD5 / HMAC / CRC16 / CRC32), zlib, JSON, time and regex
- **Editor with live preview**: two panes, a searchable function panel with tag filters and inline docs, a keys tab and a per-step preview of value and type against the selected message; before saving, validation reports unknown functions, wrong parameters and unset keys with the failing step and column
- **Key management**: named keys referenced as `secret.name` are stored in the OS keychain (Windows Credential Manager / macOS Keychain) with a local fallback warning; they never appear in the pipeline text, and previews are masked
- **Display modes and failure badges**: switch the message list between the raw frame and the pipeline output; each message shows a success or failure badge, and a failure names the failing step and reason
- **Charts**: pick x and y from pipeline expressions and plot the derived values as a time series in the chart dialog — a field picker, four templates and a live probe against the latest received message mean neither axis has to be typed by hand, and a message bubble's context menu can plot any of its fields directly

- **Chart dock**: the chart lives under the message list instead of only in a dialog — 240px by default, drag the top edge to resize, double-click to reset, or collapse it to a 36px row that keeps the title, a sparkline, the traffic stats and a failure badge; the series window is 50 (default) / 100 / 500 / 2000 points

![Pipeline editor screenshot](../assets/screenshots/en/screenshot_pipeline_editor.png)

![Data view menu screenshot](../assets/screenshots/en/screenshot_view_menu.png)

![Chart dialog screenshot](../assets/screenshots/en/screenshot_chart_dialog.png)

Start with the [pipeline cookbook](/pipeline-cookbook), check the [language reference](/pipeline-language), or follow the [editor guide](/guide/pipeline).

## Automated Testing

- **Reply rules**: a per-connection rule engine that matches incoming frames by byte-level conditions (contains bytes, fixed exact/masked, prefix + length range, byte/integer at offset, suffix, regex, source address with CIDR, JSON fields, checksum validation, and more, arbitrarily nested with all/any/not) and replies automatically; JSON field conditions accept paths such as `data.items[0].temp` with `== / != / > / >= / < / <= / contains / exists`; replies support received-frame and dynamic variables and can set their own encoding; rules are scoped per connection with enable/disable, drag-to-reorder, trigger counts and an inline test run; rules can be imported/exported as a rule bundle file (merge or overwrite) and copied to other connections in one click
- **Message variables**: the send box, timed tasks and reply rules all share general variables such as `${seq}`, time, `${uuid}` and `${random:min:max}`, plus received-frame variables `${rx.*}`, `${rx.json:path}` JSON field access, checksums generated at send time and `${= expression }`
- **Send tasks and timed tasks**: send imported files or pasted lines one per line (with interval, looping and round limits); each connection can add a timed task to send a heartbeat at a fixed interval — both show progress in the task panel with pause/resume/stop
- **Periodic send**: repeat the current send-box content at a set interval for long-run stability testing or device heartbeat simulation
- **Stress testing**: built-in TCP/UDP high-concurrency stress test engine, see [TCP/UDP stress testing](/tcp-stress-test) and the [Stress Testing Guide](/guide/stress)

![Stress test screenshot](../assets/screenshots/en/screenshot_stress.png)

## MQTT Debugging

- **MQTT client**: choose MQTT 5.0 (default for new connections) or 3.1.1 as the protocol version, integrated into the client connection system — choose MQTT when creating a connection and fill in the broker address and port (default 1883), Client ID, optional username/password and KeepAlive; "More Settings" holds Clean Session and last-will settings (topic / payload / QoS / retain); the transport offers `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) and `wss://` (8084), and ws/wss add a WebSocket path field (default `/mqtt`); existing saved connections remain compatible without migration
- **MQTT over TLS**: choosing `mqtts://` or `wss://` encrypts the connection under both 3.1.1 and 5.0; certificate verification has three modes: system roots (default), custom CA (PEM file path, with a file picker) and verification skipped (insecure, for self-signed testing only, traffic is still encrypted); an optional client certificate and private key (PEM, provided as a pair) enable mutual TLS; ALPN is optional, comma-separated and omitted when empty; handshake failures report a readable cause and suggested fix
- **MQTT 5.0**: connect properties include session expiry (seconds, omitted when empty, 0 expires on disconnect) and receive maximum (1-65535, omitted when empty); Clean Start reuses the Clean Session switch and is forced when the Client ID is empty; rejected CONNACK, failed SUBACK and broker-initiated DISCONNECT show the reason code and the broker reason string
- **Subscription management**: add / edit / unsubscribe at runtime without reconnecting; subscriptions are scoped per connection and only enabled entries are restored after an automatic reconnect; each subscription has its own switch that lights up only after the broker confirms it (SUBACK) and is auto-disabled with a reason on failure or a 10-second timeout (MQTT 5 tells "not authorized" apart), with the off state persisted; the list fills the side panel and scrolls inside it, shows the full topic on hover and copies the topic on double-click
- **Topic tree and filtering**: the MQTT side panel has a "Topics" view that groups topics seen in the current session by `/` hierarchy and shows message counts; with 20 or fewer topics the tree opens fully, otherwise only root nodes expand; clicking a leaf filters the message stream to that exact topic and clicking a branch filters by prefix (equivalent to `path/#`), clicking again or choosing "All topics" clears it, and the filter clears automatically when the selected topic ages out of the message cap
- **Publishing**: set topic, QoS (0/1/2) and retain in the send area while the payload keeps using text / hex mode; the dropdown at the right of the topic input reuses recent topics for this connection (with QoS and retain), persisted per connection with up to 20 entries; publish failures (QoS 1/2 rejected by the broker under MQTT 5, or a local send error) raise a top-right notification with the target topic and reason code, deduplicated to one per 3 seconds while the log still records every entry; hover a QoS chip for its semantics (at most once / at least once / exactly once)
- **Message display**: every message carries a topic pill (retain is marked), and double-clicking the pill copies the raw topic; the existing log, search, export, JSON formatting and reply rules all work as before
- **Auto reply**: replies are published back to the topic the message arrived on; periodic send also uses the current publish topic
- **Protocol constraints**: decoders and the suffix selector are hidden for MQTT, and stress testing, line-send tasks and timed tasks are not offered; MQTT over WebSocket is supported over ws:// and wss://, but a standalone WebSocket protocol client is not, and advanced 5.0 features (user properties, Will Delay, subscription identifiers, shared subscriptions, etc.) are not provided

For full connection parameters, subscription management and the feature boundary, see the [MQTT client](/mqtt-client).

## Built-in Toolbox

Click the wrench icon at the right of the tab bar to open the toolbox. It is a permanent tab that cannot be closed; groups switch on the left, each keeps its own input, and results appear as you type:

- **Convert**: separate text → Hex and Hex → text blocks
- **Checksum**: type hex bytes and get XOR / Sum8 / LRC / CRC16-Modbus / CRC16-CCITT-FALSE / CRC32 instantly; see [Modbus TCP debugging](/modbus-tcp) for the CRC16 use case
- **Hash**: MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512 digests; bcrypt / Argon2id / PBKDF2-SHA256 password hashes (random salt); file digests (select multiple algorithms, single read pass) and hash comparison (paste a hash to auto-detect the algorithm by length and mark a match)
- **Time**: timestamp → date (local / UTC, auto-detecting seconds and milliseconds), date → timestamp (seconds / milliseconds, with weekday and relative time), ISO 8601 support and "Fill now"
- **JSON**: beautify / minify with a JSON5 fallback (unquoted keys, single quotes, trailing commas, comments) when strict JSON parsing fails
- **Encoding**: Base64 encode / decode and URL encode / decode
- **Random**: UUID v4 (with or without dashes), hex strings of any length (uppercase optional), decimal digits, custom-charset passwords (pick digits / lowercase / uppercase / symbols, exclude ambiguous characters, Random password / Letters + digits presets), plus SM2 key pairs and SM4 key + IV; generate 1-100 values, copy rows individually or all at once, and results are snapshotted until you click Generate

![Toolbox screenshot: file hash with multiple algorithms and compare](../assets/screenshots/en/screenshot_toolbox.png)

## Modern Interface

- **Dark mode**: adapts to the system theme automatically for a comfortable night-time experience
- **Multi-tab management**: manage multiple connections at once, easy to switch and compare
- **Per-client message view**: in server mode, view messages of a specific client
- **Manual client addition for UDP**: in UDP server mode, add client addresses manually to proactively send data to a specific address
- **Collapsible info rail**: the info panel folds into a 28px icon rail that keeps the protocol badge, a three-state status dot, the log and auto-reply toggles, edit, the client list and subscriptions; hovering an icon explains its state, the collapsed state is remembered, and errors surface in an overlay instead of being lost
- **Grouped info panel**: connection properties, traffic and features are separated into labelled rows, sent / received / total are shown as large figures, a live connection also reports uptime and reconnect count, and the last three errors stay in view
- **Keyboard shortcuts**: `Ctrl+Enter` to send, `Ctrl+Tab` / `Ctrl+1..9` / `Ctrl+W` to manage tabs, `Ctrl+F` to search messages, `Ctrl+N` for a new connection and `Ctrl+K` to focus the message input — all working regardless of the current focus

## Technical Highlights

### ⚡ Blazing Performance

- **Powered by Rust**: zero-cost abstractions, memory safety, no garbage collection
- **Tokio async runtime**: high-performance event loop based on epoll/kqueue, supporting million-level concurrent connections

### 🎨 Modern Interface

- **GPUI framework**: GPU-accelerated rendering and text rendering, smooth 60fps experience
- **Adaptive theme**: automatically follows the system light/dark mode
- **Responsive design**: adaptive layout that fits different screen sizes

### 🔧 Architecture

- **Standalone stress engine**: pure logic layer with zero GPUI dependency, easy to reuse and test; token-bucket-based rate limiting for precise send-rate control
- **Decoupled core logic and UI**: message handlers are independent of the UI layer; the network protocol layer and the UI layer are cleanly separated

## Benchmarks

During development, NetAssistant was stress-tested against itself using the built-in stress engine, which helped discover and optimize several performance bottlenecks (batched message updates, batched log writes, etc.):

| Metric | Result |
| ------ | ------ |
| Startup time | < 100ms |
| Memory footprint | < 20MB |
| UI responsiveness | 60fps rendering |

## Use Cases

- **Developer communication verification**: backend developers simulate hardware sending data before integrating with it; test communication logic and data formats between client and server to verify server correctness and robustness
- **Hardware device testing**: hardware engineers test sensors, controllers and other devices; embedded developers verify the network protocol stack implementation and transmission efficiency of resource-constrained systems
- **Service performance stress testing**: evaluate concurrency throughput, latency distribution and stability of your own server, and locate performance bottlenecks quickly

## Related Pages

- [Download NetAssistant](/download)
- [Getting started guide](/guide/)
- [FAQ](/faq)
- [Changelog](/changelog)
