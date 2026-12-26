---
title: Changelog
description: "NetAssistant changelog: TCP decoders, UDP broadcast device discovery, stress testing, multi-language UI and hex editor, on Windows, Linux and macOS."
---

# Changelog

All official release notes are published on the [GitHub Releases](https://github.com/sunjary/netassistant/releases) page.

## v1.6.2 <Badge type="tip" text="2026-12-26" />

Fixes and improvements:

- Fixed the message list scrollbar covering right-aligned sent message bubbles; the list now reserves its own gutter for the scrollbar and the right-side spacing is balanced

## v1.6.1 <Badge type="tip" text="2026-12-25" />

Fixes and improvements:

- Fixed the field picker and variable picker popups inside dialogs being covered by the dialog layer and ignoring clicks; they now render above the dialog

## v1.6.0 <Badge type="tip" text="2026-12-21" />

- **Message display pipeline**: every receive connection can run a small pipeline that turns the raw frame into readable text
  - Line-based steps with an implicit main value, `let` bindings, named arguments and `|>` piping; the pipeline is display-only — the bytes on the wire and the Hex view are never modified
  - 114 built-in functions: Base64 / Hex / URL / GBK / UTF-8 codecs; SM4 / AES / DES3 / ChaCha20 / RC4 in ECB / CBC / CTR / CFB / OFB / GCM with PKCS#7, zero and no padding; SM3 / SHA-1 / SHA-256 / SHA-512 / MD5 / HMAC / CRC16 / CRC32; zlib compress and decompress; JSON path get / set / merge; time parsing and formatting; regex capture; conditionals and type checks
  - Compile-time validation reports unknown functions, wrong argument names or counts, undefined variables and unset keys with the failing step and column; the editor previews each step's value and type before saving
- **Pipeline editor**: two-pane editor with a searchable function panel (tag filters, double-click insert, inline documentation), a keys tab, a per-step preview trace against the selected message and a built-in language help window
- **Key management**: named keys referenced as `secret.name`
  - Keys are stored as raw text and never written into the pipeline; Windows Credential Manager and macOS Keychain are used when available, otherwise a local file with an unprotected warning
  - Previews show `***` and a pipeline cannot output a bare key
- **Display modes and pipeline status**: switch the message list between the raw frame and the pipeline result; every message carries a success or failure badge, and a failure names the step and the reason
- **Charts**: turn pipeline values into a live time series
  - **Chart dialog**: choose x and y from pipeline expressions and probe them against the latest received message before saving; a mistake is reported against the axis and column instead of a pipeline step
  - **Field picker and templates**: the fields of the latest received message are listed (JSON leaves up to three levels deep, at most 20 per axis) and inserted as `float(json_parse["a"]["b"])` in one click; four templates and a live probe mean neither axis has to be typed by hand
  - **Plot from a message**: the bubble context menu sets any field of that message as the y axis
  - **Chart dock**: stays pinned under the message list (240px by default), resizes by dragging its top edge, resets on double-click and collapses to a 36px row that keeps a sparkline, the traffic stats and a failure badge; the x axis shows the trailing 50 (default), 100, 500 or 2000 points
- **Connection sidebar**: rebuilt around a searchable list and a collapsible info rail
  - **Search**: filter connections by name, address or port, with protocol chips (All plus each protocol with its count) and an explicit "no matching connections" state
  - **Collapsed rail**: the info panel folds into a 28px icon rail that keeps the protocol badge, a three-state status dot, the log and auto-reply toggles, edit, the client list and subscriptions; hovering an icon explains its state and the collapsed state is remembered
  - **Info panel**: properties, traffic and features are split into labelled rows; sent / received / total are large figures, a live connection also shows uptime and reconnect count, and the last three errors stay visible
- **Changelog link**: the new-version prompt opens the release notes in the current UI language before you install
- **Complete seven-language coverage**: pipeline validation and runtime errors, network bind and send/receive errors, TXT/CSV export labels, stress report CSV summary and headers, and reply rule summaries and inline status text now all follow the UI language
  - Switching the UI language also refreshes the sidebar connection search placeholder instead of keeping the old language
  - The pipeline help window uses the English documentation on non-Chinese UIs, and function panel descriptions and search accept English
- **Docs**: [pipeline language reference](/pipeline-language) and a [cookbook](/pipeline-cookbook) with 8 recipes and a five-minute walkthrough, all guarded by tests
  - English editions of the [pipeline language reference](/pipeline-language) and [cookbook](/pipeline-cookbook) are also included; the in-app help uses them on non-Chinese UIs

Fixes and improvements:

- The changelog button in the update dialog no longer disappears while a manual download is in progress
- Fixed the MQTT topic filter button and pipeline view chips being clipped in narrow windows or with long names: the header wraps, chips truncate with an ellipsis and show the full name on hover
- Rendering is upgraded to gpui-kit 1.1 with the gpui-fast backend restored, fixing Windows frame drops

## v1.5.2 <Badge type="tip" text="2026-12-05" />

- **MQTT over WebSocket and a connection scheme selector**: MQTT connections can now run over WebSocket, chosen from a new scheme selector in the connection dialog
  - **Four schemes**: `mqtt://` (1883), `mqtts://` (8883), `ws://` (8083) and `wss://` (8084); switching a scheme fills in its default port
  - **WebSocket path**: `ws://` and `wss://` show a path field (default `/mqtt`); a missing leading `/` is added automatically and query strings are kept as typed
  - **TLS unchanged**: `wss://` reuses the same system roots / custom CA / skip verification modes and mutual TLS as `mqtts://`
  - Existing saved connections keep using TCP and need no migration
- **MQTT topic tree and filtering**: the MQTT side panel now switches between Subscriptions and Topics, with a count next to each
  - Topics seen in the current session are grouped by `/` hierarchy, with the message count on every node
  - With 20 or fewer topics the tree opens fully; beyond that only root nodes expand and the arrow toggles one level at a time
  - Click a leaf to filter the stream to that exact topic, or a branch to filter everything under that prefix (`path/#`); clicking the same node again or All topics clears it, and the filter resets automatically when the selected topic ages out of the message cap
  - The tree reflects what the current session has received and published, not a full retained-topic scan of the broker
- **Search hits highlighted inside bubbles**: matching text inside each message is highlighted in addition to the current row highlight, up to 200 hits per message
- **In-app automatic updates**
  - The update manifest is checked at startup (development builds skip the check) and the package downloads in the background with progress
  - Downloads are verified against the SHA-256 in the manifest and only accepted from https URLs under github.com, objects.githubusercontent.com, release-assets.githubusercontent.com and codeload.github.com
  - The update installs when you quit, or immediately via Restart and update
  - Covers Windows x64, macOS universal and Linux x86_64 AppImage; other platforms fall back to a manual download
  - A receipt written before installing reports "Updated to vX" or "the last update did not complete" on the next launch
- **Seven UI languages**: 日本語, Deutsch, Русский, Português (Brasil) and Español join Chinese and English; switch from the language menu and the choice is persisted

## v1.5.1 <Badge type="tip" text="2026-11-23" />

- **Random data generation**: the toolbox gains a Random group for UUIDs, random strings and Chinese national crypto keys
  - **UUID / strings**: UUID v4 in the standard 36-character form or a 32-character dash-free form; hex strings (uppercase optional) and decimal digits from 1 to 1024 characters; a custom charset picked by checkboxes (digits / lowercase / uppercase / symbols) with ambiguous-character exclusion and Random password / Letters + digits presets
  - **SM2 / SM4 keys**: SM2 produces a private key (64 hex chars) and a SEC1 uncompressed public key (130 hex chars, starting with 04); SM4 produces a 16-byte key and IV (32 hex chars each)
  - **Batch and copy**: generate 1-100 values at once, then copy rows individually or all at once; results are snapshotted and refresh only when you click Generate, while changing any parameter clears the previous result
  - Everything uses the OS CSPRNG with rejection sampling to avoid modulo bias; generation is fully offline and never writes to disk
- **Connection names, rename and duplicate**: new/edit dialogs accept an optional name; the connection list and tab title show the name (the list renders `name @ host:port [PROTOCOL]` with ellipsis plus a full-name tooltip); the context menu adds "Rename Connection" (clear it to show the address only) and "Duplicate Connection" (prefills the source config into a new connection, with a fresh Client ID for MQTT so two clients never kick each other off the same broker); the info panel now shows the username
- **Per-subscription switch for MQTT**: every subscription can be toggled individually; it lights up only after the broker confirms it (SUBACK), and a failure or a 10-second timeout disables that entry with the topic in the message; the off state is persisted and only enabled entries are restored after reconnect; for a persistent session, an offline unsubscribe prompts you to connect first
- **MQTT publish failure hints**: when a QoS 1/2 publish is rejected by the broker under MQTT 5, or a local send fails under any protocol version, a top-right notification names the target topic and reason code (MQTT 5 distinguishes cases such as "not authorized"); identical notifications are shown once per 3 seconds while the message log still records every entry
- **New connections default to MQTT 5.0**: the protocol version now defaults to 5.0 for new connections, while existing configs keep their saved version
- Hovering a QoS chip shows its semantics (at most once / at least once / exactly once), and connection list rows show the full label on hover

Fixes and improvements:

- Config writes are now atomic (temp file + `sync_all` + `rename`) and window geometry moved to its own file, so a crash can no longer leave a half-written config or let two in-memory snapshots overwrite each other
- Subscription and publish failure notifications now include the topic and are deduplicated, so send tasks or ACL rejections no longer flood the notification area

## v1.5.0 <Badge type="tip" text="2026-11-15" />

- **MQTT over TLS**: MQTT connections can now use TLS (available for both 3.1.1 and 5.0), configured in the MQTT section of the new / edit connection dialog
  - **Three verification modes**: system roots (default), custom CA (PEM file path, with a file picker) or skip verification (insecure, for self-signed debugging only - traffic is still encrypted)
  - **Mutual TLS**: optional client certificate and private key (PEM, PKCS#8 / PKCS#1 / SEC1), provided as a pair
  - **ALPN**: optional and comma separated, omitted when empty; most brokers do not need it, only specific gateways or load balancers
  - **Readable handshake failures**: expired certificates, hostname mismatches and untrusted chains report the concrete cause and a suggested fix instead of a raw error code
  - Only certificate file paths are stored, never PEM contents, so configs stay safe to export or share; TLS applies to both 3.1.1 and 5.0
- **MQTT 5.0**: a new MQTT 5.0 client (powered by rumqttc v5) alongside the 3.1.1 client, selectable per connection
  - **Protocol version**: a new selector offers 3.1.1 or 5.0; existing configs stay on 3.1.1 with unchanged behaviour
  - **5.0 connect properties**: Session Expiry (seconds; leave empty to omit, 0 expires on disconnect) and Receive Maximum (1-65535; leave empty to omit)
  - **Clean Start**: follows the Clean Session toggle, and is forced when the Client ID is empty so brokers do not reject an empty ID with a persistent session
  - **Human readable reason codes**: CONNACK refusals, SUBACK failures and broker-initiated DISCONNECTs show the reason code plus the broker's reason string
  - Subscription management, publish (QoS / retain), last will, message log, auto-reply and subscription restore after reconnect all behave the same as with 3.1.1

Fixes and improvements:

- The MQTT receive path skips one full-frame copy, lowering CPU and memory cost for large payloads
- The installer now requires Windows 10 version 1709 (Build 16299) or later and shows a clear message on unsupported systems such as Windows Server 2016, instead of installing an app that cannot start

## v1.4.2 <Badge type="tip" text="2026-11-10" />

- **Reply rule import / export**: export a connection's reply rules as a rule bundle file, or import a bundle into the current connection; import supports merge or overwrite, making it easy to move rules between machines
- **Copy reply rules to another connection**: copy the current connection's rules to other connections in one click instead of rebuilding them one by one; useful when multiple connections share the same response logic

## v1.4.1 <Badge type="tip" text="2026-10-31" />

- **Scrollbar reaches the latest message**: fixed an issue where dragging the scrollbar to the bottom still stopped mid-history when bubble heights exceeded the estimated row height (multi-line JSON, long payloads), leaving the newest messages unreachable — the thumb now anchors the latest message at the bottom of the track without changing the auto-scroll toggle
- **MQTT subscription list**: the subscription overview now fills the remaining side-panel height (like the server's "client connections" list) and scrolls inside the box instead of growing the panel; hovering opens a card above the row with the full topic (long topics are ellipsized inline and the tip is no longer clipped by the scroll container), and double-clicking copies the topic
- **Wider message bubbles**: bubbles now take up to 75% of the message area instead of a fixed width, so long payloads and multi-line JSON wrap less
- **Copy feedback**: double-clicking a source address `ip:port` or an MQTT topic now shows a "copied to clipboard" toast in the top-right corner
- **Context menus stay in view**: the context menus of connection rows and subscription rows now use the shared menu component and stay within the window; the favorites panel is clamped to the window bounds so it is no longer clipped at the edges
- Reconnect and "resubscribed after reconnect" hints now render in a success colour and disappear after 5 seconds instead of lingering in red; stale hints are also cleared when a connection is established, closed, starts listening or errors

## v1.4.0 <Badge type="tip" text="2026-10-24" />

- **MQTT client**: a new MQTT 3.1.1 client (powered by rumqttc) that fully reuses the existing debugging workflow
  - **Connection settings**: create/edit connections with the MQTT protocol, configuring the broker address and port (default 1883), Client ID, username/password, KeepAlive, Clean Session and a last-will message (topic / payload / QoS / retain)
  - **Subscription management**: add / edit / unsubscribe at runtime without reconnecting; subscriptions are scoped per connection and restored automatically after an automatic reconnect
  - **Publishing**: the send area supports topic, QoS 0/1/2 and retain while the payload keeps using text / hex mode; the dropdown at the right of the topic input reuses recent topics for this connection (with QoS / retain), persisted per connection with up to 20 entries
  - **Messages and auto reply**: messages show a topic pill (retain is marked separately), and double-clicking it copies the raw topic; auto replies are published back to the topic the message arrived on; periodic send uses the current publish topic
  - **Protocol constraints**: decoders and the suffix selector are hidden for MQTT, and stress testing, line-send tasks and timed tasks are not offered; the first version does not support TLS, MQTT 5.0 or MQTT over WebSocket
- **Built-in toolbox**: open it from the wrench icon at the right of the tab bar — a permanent toolbox tab with Convert / Checksum / Hash / Time / JSON / Encoding groups; each group keeps its own input, results appear as you type, and every result row has a copy button
  - **Convert**: separate text → Hex and Hex → text blocks
  - **Checksum**: XOR, Sum8, LRC, CRC16-Modbus, CRC16-CCITT-FALSE and CRC32
  - **Hash**: MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512; bcrypt / Argon2id / PBKDF2-SHA256 password hashes (random salt); file digests (multiple algorithms, single read pass) and hash comparison (auto-detects the algorithm by length and marks a match)
  - **Time**: bidirectional timestamp ⇄ date conversion (seconds / milliseconds, local / UTC, ISO 8601, weekday and relative time)
  - **JSON**: beautify / minify with a JSON5 fallback when strict JSON parsing fails
  - **Encoding**: Base64 and URL encode/decode
- **Selectable message text with context tools**: drag-select, double-click a word or triple-click a line in a bubble and copy with `Ctrl/Cmd+C`; the context menu copies the selection or the full message and runs text ⇄ Hex conversion or six checksum algorithms on the selection (or the whole message); the selection highlight follows the mouse live and reads clearly on light themes
- **JSON field conditions in reply rules**: a new JSON field predicate supports paths such as `data.items[0].temp` with `== / != / > / >= / < / <= / contains / exists`; message variables gain `${rx.json:path}`
- **Message list interaction**: message bubbles animate in, the list follows the tail more smoothly and the scrollbar thumb is more stable; double-clicking a source address copies `ip:port` (on MQTT, double-clicking the topic pill copies the topic)
- **Performance**: `TCP_NODELAY` is enabled for TCP clients, servers and stress connections; the half-frame fallback flush drops from 50ms to 10ms, reducing RTT spikes in round-trip stress tests; gpui-kit upgraded to 0.8 with gpui-fast enabled

Fixes and improvements:

- Unreadable config files no longer panic, and unrecognized connection configs are preserved to avoid data loss
- New/edit connection forms give instant validation feedback, and UDP address parsing is fixed
- The UDP receive buffer is raised to 64 KiB, fixing datagrams larger than 1024 bytes being truncated or killing the read loop; datagrams over 65507 bytes are rejected with a clear message before sending, and send failures now surface explicit feedback
- Fixed stale writes of toolbox hash results and password hashing (KDF) blocking the main thread

## v1.3.0 <Badge type="tip" text="2026-10-09" />

- **Custom reply rules**: the old fixed "auto-reply" is now a rule engine — each rule is a match condition plus a reply action, matching incoming frames and answering automatically
  - **Match conditions**: arbitrary nesting of "all of / any of / not", plus a range of atomic predicates — contains bytes, fixed exact, fixed masked, prefix + length range (with optional positional constraints), frame length range, byte at offset, integer at offset, suffix, regex, source address (CIDR allowed), field value, and checksum validation
  - **Reply action**: content may use received-frame variables `${rx.*}` and general variables; each rule can set its own encoding (Raw / append LF / append CRLF / inherit from the connection) — pick "Raw" for binary protocols so no line ending is appended and the checksum stays valid
  - **Scoped per connection**: a rule only applies to its own connection, and the connection page's "Auto Reply" switch is that connection's single master gate; supports enable/disable, duplicate, drag-to-reorder (top to bottom, first hit wins), trigger counts and reset
  - **Inline test run**: enter a test frame in the editor to immediately see whether it hits, the first unmet condition, the rendered reply, and the received-frame variables it uses
  - Legacy fixed auto-reply content can be migrated into an equivalent rule in one click
- **Message variables**: the send box, timed tasks and reply rules all support variables — beyond the existing `${seq}` / `${timestamp}` / `${uuid}` / `${random:min:max}`, new received-frame variables `${rx.*}` (`raw` / `hex` / `ascii` / `base64` and integer accessors such as `u8` / `u16be` / `i32le`), checksums generated at send time (`${crc16modbus:off:len}` and others), and `${= expression }`; in Hex mode numeric variables are converted to hexadecimal automatically
- **Send tasks (line-by-line)**: import a file or paste multiple lines to send them one per line, with a per-line interval, looping and a maximum round count; the task panel shows live progress and supports pause / resume / stop / delete
- **Timed tasks (heartbeat)**: each connection supports one timed task that loops a single message at a fixed interval, optionally auto-starting with the connection; visible in the task panel, with an interval you can edit and apply immediately
- **Trailing character (LF / CRLF)**: a new "Suffix" selector in the send area (None / LF / CRLF) applies to every outgoing message, and also to line-send tasks and auto reply; the stress test config has its own "Trailer" option (Inherit / None / LF / CRLF) appended to each packet on send, where "Inherit" follows the message panel's suffix setting
- **Hex input context menu**: added cut / copy / paste / select all, plus checksum tools that compute XOR, Sum8, Modbus LRC, CRC16-Modbus, CRC16-CCITT-FALSE and CRC32 directly on the input
- **Linux deb package**: new deb packaging for x86_64 and ARM64 — Debian/Ubuntu and derivatives can install with `sudo apt install ./netassistant-*.deb`, which resolves dependencies automatically

Fixes and improvements:

- Dependencies migrated to gpui-kit

## v1.2.0 <Badge type="tip" text="2026-09-23" />

- **Keyboard shortcuts**: new application-level shortcuts — `Ctrl+Enter` to send, `Ctrl+Tab` / `Ctrl+Shift+Tab` and `Ctrl+PageDown/PageUp` to cycle tabs, `Ctrl+1..9` to jump to a tab, `Ctrl+W` to close a tab, `Ctrl+N` for a new connection, `Ctrl+K` to focus the message input, `Ctrl+F` for message search; they work whether the focus is in an input or on empty space
- **Message search**: open a non-modal search overlay from the toolbar magnifier or `Ctrl+F`, with a live `i/n` match counter; jump ring-wise with `Enter` / `Shift+Enter` or the up/down buttons, with the matching row highlighted and scrolled into view; `Esc` closes it, and jumping turns auto-scroll off to keep the position stable
- **ASCII ↔ Hex conversion**: switching between text and hex mode converts the content as UTF-8; the context menu's "Convert to Hex / Convert to Text" shows the result in a read-only window with a copy button without rewriting the input; non-printable bytes are escaped as `\n` `\r` `\t` `\\` and `\xNN`, so `Hex → Text → Hex` round-trips byte-for-byte; hex output is consistently uppercase
- **File data source**: the toolbar's "Open File" button reads a local file into the send box, with UTF-8 / GBK / ANSI encoding selection and content preview, human-readable file size, and a 1 MiB limit; hex mode imports raw bytes, and oversized content falls back to text editing
- **Message count cap (keep last N)**: a new count input next to auto-scroll (default 10000, `0` = unlimited) drops the oldest messages once exceeded to bound memory usage; it is linked to auto-scroll — turning auto-scroll off sets it to `0` and stops dropping, and turning it back on restores the previous value. With dropping disabled (`0` or auto-scroll off) messages keep accumulating, so memory grows under heavy or long-running traffic; clearing the messages or lowering the cap discards the excess immediately and brings memory down

Fixes and improvements:

- Network resources and subscriptions are now cleaned up when a tab is closed, avoiding leaks
- Fixed the caret being reset and a stray newline left behind after sending with `Ctrl+Enter` in the multi-line input
- Tabs are now ordered by open time; dependency upgrades (reqwest 0.13 and others, TLS root certificates now come from the system store)

## v1.1.2 <Badge type="tip" text="2026-09-17" />

- **Windows installer**: new official Inno Setup installer (`netassistant-windows-x86_64-setup.exe`) that creates Start Menu and desktop shortcuts automatically, and supports winget install & auto-upgrade
- **Stress-test performance**: separated network events from UI events and process them in batches, keeping the server message list in sync during heavy floods while lowering memory usage and UI stutter
- **TCP/UDP path optimization**: reworked send/receive and decode flow for improved throughput and stability

## v1.1.1 <Badge type="tip" text="2026-09-13" />

- **Client local address/port binding**: specify the local IP and local port under "More Settings" when creating/editing a connection, for multi-NIC setups or peers filtering by source address; the effective local endpoint is shown in the info panel once connected
- **TCP listen refactor**: reworked the TCP listen implementation and fixed TCP message receiving issues
- Performance improvements: batched log flushing, lazy message display recompute, faster stress latency histogram and HEX editor
- Fixed UDP socket leak on stop and port bind error reporting

## v1.1.0 <Badge type="tip" text="2026-08-31" />

- **Multilingual interface (i18n)**: multi-language support built on rust-i18n, with full internationalization of UI texts, dialogs and panels
- **HEX editor**: new hex editor with dual hex/text views for editing payloads
- **Stress panel**: scrollable panel and improved dialog interactions

## v1.0.1 <Badge type="tip" text="2026-08-25" />

- **Variable templates in stress configs**: insert dynamic variables into message payloads
- Fixed a stress test UI lag issue
- **Linux AppImage build**: fixed AppRun / GTK dependency issues, AppImage distribution for Linux

## v1.0.0 <Badge type="tip" text="2026-08-13" />

First stable release. Core capabilities:

- TCP/UDP client & server with IPv4/IPv6 dual stack
- Four TCP decoders (raw / line-delimited / length-prefix / JSON) solving sticky packet issues
- Chat-style message log with favorites, remarks and keyword search
- Message export (TXT/JSON/CSV) and real-time logging
- Auto-reply and periodic send
- Smart UDP broadcast reply display for IoT device discovery debugging
- Built-in TCP/UDP high-concurrency stress engine (QPS, latency percentiles, failure breakdown, CSV reports)
- Dark mode, multi-tab, multilingual interface
- HEX editor

Highlights within this release:

- **TCP/UDP stress testing**: new stress engine, config dialog and stress panel
- TCP decoder and JSON decoder optimizations
- Optimized message list rendering with lower memory usage
- Fixed issues such as abnormal app exit

## v0.9.1 <Badge type="tip" text="2026-08-07" />

- Overall UI polish: theme color adjustments and log level changes

## v0.9.0 <Badge type="tip" text="2026-08-02" />

- **Connection editing**: edit existing saved connection configs
- **JSON formatting**: JSON pretty display for message content
- Monospace font for the message area, easier to read
- Upgraded the GPUI framework version

## v0.8.0 <Badge type="tip" text="2026-07-22" />

- **Unexpected source highlighting**: when the UDP server receives replies, unexpected source addresses are highlighted to spot abnormal senders
- **Manual client addition**: manually add client addresses in UDP server mode

## v0.7.1 <Badge type="tip" text="2026-07-21" />

- Fixed the UDP client source address filtering issue so broadcast replies are received correctly

## v0.7.0 <Badge type="tip" text="2026-07-15" />

- **Message export**: export message history (TXT/JSON/CSV) with real-time logging to file

## v0.6.1 <Badge type="tip" text="2026-06-05" />

- Fixed window dragging on GNOME (switched to the TitleBar component)

## v0.6.0 <Badge type="tip" text="2026-05-20" />

- **Message favorites**: favorite frequently used messages with remarks for quick reuse

## v0.5.1 <Badge type="tip" text="2026-05-11" />

- Fixed connections not being closed properly on disconnect

## v0.5.0 <Badge type="tip" text="2026-03-15" />

- **Message list rewrite**: rebuilt the message list and scrollbar on GPUI List for smoother long-list scrolling
- Ubuntu 22 build support

## v0.4.5 <Badge type="tip" text="2026-03-10" />

- **IPv6 support**: TCP/UDP connections now support IPv6
- **Server message sending**: TCP/UDP servers can proactively send messages to clients
- **Auto-scroll option**: the message list auto-scroll is now configurable
- Current version shown in the UI

## v0.4.4 <Badge type="tip" text="2026-03-01" />

- Fixed message sending issues and improved adaptive UI layout
- Switched to `smol::channel` to avoid UI lag under heavy message load

## v0.4.3 <Badge type="tip" text="2026-02-16" />

- **Enhanced TCP decoder system**: new decoder selection dialog with multiple decoding options
- Fixed real-time message refresh and theme issues

## v0.4.2 <Badge type="tip" text="2026-02-12" />

- **Copy / clear messages**: copy a single message or clear the whole list at once
- **Hex auto-reply**: auto-reply now supports hex content
- Added a scrollbar to the message list; refactored connection networking UI and message sender
- Theme and color updates

## v0.4.1 <Badge type="tip" text="2026-01-31" />

- Fixed TCP receiver splitting a single message into multiple messages
- Fixed dark mode issues; release workflow now includes commit logs

## v0.4.0 <Badge type="tip" text="2026-01-27" />

- **Dark mode**: light/dark theme switching
- Fixed the macOS build

## v0.3.0 <Badge type="tip" text="2026-01-20" />

- Fixed connection/tab mismatch by introducing connection IDs; multi-line tabs supported

## v0.2.0 <Badge type="tip" text="2026-01-20" />

- Fixed connections not being closed when closing a tab

## v0.1.0 <Badge type="tip" text="2026-01-20" />

- First public release: TCP/UDP client & server, multi-tab, persistent connection configs, auto-reply

## Roadmap

- [x] Multilingual interface (v1.1.0)
- [x] File data source (v1.2.0)
- [ ] SSE debugging
- [ ] More data format codecs
- [x] MQTT over WebSocket (v1.5.2)
- [x] Message display pipeline and charts (v1.6.0)
- [ ] Standalone WebSocket protocol client
