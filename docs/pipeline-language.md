# 消息展示管线语言参考

本文是**管道语言的能力契约**，与 `src/pipeline/registry.rs` 一一对应：
注册表里登记的函数必须在本文件中出现（有 `doc_covers_all_functions` 测试守卫），
文档里列出的函数也必须在注册表里实现（否则保存期校验会报「未知函数」）。

第一次使用？建议先看[上手与配方](pipeline-cookbook.md)，从一条真实报文做出第一个图表。

**适用版本**：v1.6.0 起。文中每个函数与接收帧访问器都标注了起始版本
`（vX.Y.Z 起）`，表示该能力从哪个版本开始可用；新增函数时必须同步补条目，
并写上对应的发布版本号（详见 `skills/seo-docs/SKILL.md`）。

**在线版本**：<https://netassistant.trydo.top/zh/pipeline-language>（应用内「语法帮助」
展示的就是本文件，随安装包一起发布，离线可用）。

适用位置：

- 消息列表的「数据视图」（解密 / 解析 / 取值 / 排版）
- 图表对话框的横轴、纵轴表达式

原始报文永远是唯一真源；管道输出只是派生视图，可随时丢弃重算。
日志、导出、搜索、收藏、回复规则全部基于原始字节，不受管道影响。

## 1. 步骤与语法

一行一步，`steps` 是字符串数组。空行与 `#`、`//` 开头的行被忽略。

```
let 名称 = 表达式        绑定变量，主值不变
set("/a/b", 表达式)      写回主值（主值必须是 JSON，文本会先尝试解析）
表达式                   求值结果成为新的主值
```

表达式支持：

- 字面量：整数（含 `0x1F`、`0b1010`）、小数、字符串（单/双引号，支持 `\n`、`\x41`）、`true`、`false`、`null`
- 变量：`self`（当前主值）、`let` 绑定的名称、`secret.名字`（密钥）、`rx.received_at`、`rx.len`、`rx.data`
- 函数调用：位置参数与命名参数，例如 `aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc")`
- 下标：`split(self, ",")[1]`，JSON 数组/对象、文本、字节都支持
- 管道：`值 |> 函数(参数)`，左侧值自动成为第一个参数；`get` / `set` / `del` / `has`
  的首参是 JSON 路径，管道写法里左侧值作为「被查询对象」：`json_parse |> get("/a")`
- 运算：`+ - * / %`、比较、`&& || !`、三元 `? :`、括号；`+` 对**文本**做拼接、
  对**字节**做首尾相接（`hex_decode(secret.mk) + hex_decode(factor)` = `MK‖factor`）

示例（设备上报：Base64 包里是单层 AES-CBC 密文，解出来是 JSON，再补一列入库延迟）：

```
# 以 # 或 // 开头的整行是注释
base64_decode
aes_decrypt(key: hex_decode(secret.device_key), mode: "cbc", iv_hex: "000102030405060708090a0b0c0d0e0f", padding: "pkcs7")
json_parse
let t = get("/ts")
let delay = seconds_between(rx.received_at, parse_time(t, "%Y-%m-%d %H:%M:%S"))
set("/delay_s", delay)
```

## 2. 值类型

主值类型随步骤变化，不强制 JSON：

| 类型 | 说明 | 典型来源 |
|---|---|---|
| `bytes` | 原始字节 | 管道起点、解密/解码结果 |
| `secret` | 密钥原文（敏感） | `secret.名字`，用 `hex_decode` 转字节 |
| `text` | UTF-8 文本 | `base64_decode`、`decode_charset`、`time_format` |
| `json` | 结构化 JSON | `json_parse`、`get`、`set`、`jwt_decode` |
| `number` | 数值（f64） | 二进制取值、算术、时间差 |

转换函数（双向）：`json_parse`、`json_stringify`、`text_of`、`bytes_of`、`json_wrap`、`typeof`。

## 3. 接收帧访问器

| 名称 | 说明 |
|---|---|
| `rx.received_at` | 接收时刻（epoch 秒，可用于时间差与图表横轴） （v1.6.0 起） |
| `rx.len` | 原始帧字节数 （v1.6.0 起） |
| `rx.data` | 原始帧字节 （v1.6.0 起） |
| `rx.u8(offset)` / `rx.i8(offset)` | 偏移处 8 位 （v1.6.0 起） |
| `rx.u16be(offset)` / `rx.u16le(offset)` | 16 位（大端/小端） （v1.6.0 起） |
| `rx.i16be(offset)` / `rx.i16le(offset)` | 有符号 16 位 （v1.6.0 起） |
| `rx.u32be(offset)` / `rx.u32le(offset)` | 32 位 （v1.6.0 起） |
| `rx.i32be(offset)` / `rx.i32le(offset)` | 有符号 32 位 （v1.6.0 起） |
| `rx.u64be(offset)` / `rx.u64le(offset)` | 64 位 （v1.6.0 起） |
| `rx.i64be(offset)` / `rx.i64le(offset)` | 有符号 64 位 （v1.6.0 起） |
| `rx.f32be(offset)` / `rx.f32le(offset)` | 32 位浮点 （v1.6.0 起） |
| `rx.f64be(offset)` / `rx.f64le(offset)` | 64 位浮点 （v1.6.0 起） |
| `rx.bit(index)` | 某一位（0/1） （v1.6.0 起） |
| `rx.bits(start, width)` | 位域 （v1.6.0 起） |

二进制取值一律读原始字节 `rx`，不解析十六进制显示串（显示投影是派生的）。

## 4. 函数表

### 类型转换

- `json_parse` — 把文本/字节解析为 JSON，主值随之变为 JSON （v1.6.0 起）
- `json_stringify` — 把主值序列化为 JSON 文本（第二参数 true 为美化） （v1.6.0 起）
- `text_of` — 取文本：`text_of()` 为当前主值文本，`text_of(path)` 取 JSON 字段文本 （v1.6.0 起）
- `bytes_of` — 把主值转为字节，供加密/校验/十六进制输出使用 （v1.6.0 起）
- `json_wrap` — 把任意值包成 JSON 对象：`json_wrap("data", self)` （v1.6.0 起）
- `typeof` — 返回值的类型名：bytes/text/json/number （v1.6.0 起）

### 编解码

- `base64_encode` — Base64 编码（第二参数 standard/url/nopad） （v1.6.0 起）
- `base64_decode` — Base64 解码（容忍换行与缺省填充） （v1.6.0 起）
- `hex_encode` — 十六进制编码（第二参数 false 输出小写） （v1.6.0 起）
- `hex_decode` — 十六进制解码，容忍空格/0x/冒号/横线分隔 （v1.6.0 起）
- `decode_charset` — 按字符集解码：`decode_charset(data, "gbk")` （v1.6.0 起）
- `encode_charset` — 按字符集编码：`encode_charset(text, "gbk")` （v1.6.0 起）
- `url_encode` — URL 百分号编码 （v1.6.0 起）
- `url_decode` — URL 百分号解码 （v1.6.0 起）
- `bcd_decode` — BCD 解码（第二参数为 `high` / `high_first` / `ab` 时高半字节在前，其余按低半字节在前） （v1.6.0 起）
- `bcd_encode` — BCD 编码（第二参数 `true` 表示低半字节在前，省略或 `false` 为高半字节在前） （v1.6.0 起）
- `gzip_decode` — gzip 解压 （v1.6.0 起）
- `zlib_decode` — zlib 解压 （v1.6.0 起）
- `deflate_decode` — deflate 解压 （v1.6.0 起）
- `gzip_encode` — gzip 压缩 （v1.6.0 起）
- `unescape_c` — 还原 C 风格转义（`\x41`、`\r\n`）；`\xNN` 是原始字节，
  结果不是合法 UTF-8 时保持 `bytes`（可继续 `decode_charset` / `hex_encode`）（v1.6.0 起）
- `jwt_decode` — JWT 解码为 `{header, payload}`（只解码不验签） （v1.6.0 起）

### 对称加解密

### 密钥引用（`secret.名字`）

密钥保存在系统钥匙串，管道里用 `secret.名字` 取到的是**密钥原文文本**，
怎么解释由管道里的显式写法决定（不做格式猜测、没有前缀）：

```
sm4_decrypt(c1, key: hex_decode(secret.device_kp), mode: "cbc", iv_hex: "0000…", padding: "pkcs7")
let kout = slice(hex_decode(sm3(hex_decode(secret.mk) + hex_decode(f))), 0, 16)
```

带文本口令时直接传：`sm4_decrypt(…, key: secret.passphrase, …)`（text 按 UTF-8 字节）。

- 钥匙串只负责保存字符串：输入框里是什么，`secret.名字` 就是什么
- 密钥值只用于计算：中间预览显示 `***`，**不能作为管道的最终输出**（会报错）；
  一旦参与运算（`hex_decode`、`bytes_of`、拼接等）就按普通值处理，等于显式解引用
- `len(secret.x)` 是**字符数**；要字节数写 `len(hex_decode(secret.x))`
- 引用但未录入的密钥会出现在编辑器右栏「密钥」页签的置顶提示里，运行时提示
  `密钥 'x' 未设置`

加解密函数都接受命名参数：

- `key`：密钥（字节，或文本按 UTF-8；十六进制写 `hex_decode(...)`）
- `mode`：`ecb` / `cbc` / `ctr` / `cfb` / `ofb` / `gcm`
- `padding`：`pkcs7` / `zero` / `none`（ECB/CBC 默认 pkcs7，其余默认 none；
  `ctr` / `cfb` / `ofb` / `gcm` 不接受非 `none` 的填充，写了会报错）
- `iv` / `iv_hex` / `nonce` / `nonce_hex`：CBC/CTR/CFB/OFB 的 IV、GCM 的 nonce
- `aad` / `aad_hex`：GCM 附加认证数据
- `tag` / `tag_len`：GCM 认证标签（默认 16 字节，密文尾部；`tag` 一律按十六进制
  解释，长度必须与 `tag_len` 一致）
- `data`：第一个位置参数（缺省为主值）

| 函数 | 说明 |
|---|---|
| `sm4_encrypt` | SM4 加密（密钥 16 字节） （v1.6.0 起） |
| `sm4_decrypt` | SM4 解密 （v1.6.0 起） |
| `aes_encrypt` | AES 加密（密钥 16/24/32 字节） （v1.6.0 起） |
| `aes_decrypt` | AES 解密 （v1.6.0 起） |
| `des3_encrypt` | 3DES 加密（ECB/CBC） （v1.6.0 起） |
| `des3_decrypt` | 3DES 解密 （v1.6.0 起） |
| `chacha20_encrypt` | ChaCha20 加密（12 字节 nonce） （v1.6.0 起） |
| `chacha20_decrypt` | ChaCha20 解密 （v1.6.0 起） |
| `chacha20_poly1305_encrypt` | ChaCha20-Poly1305 认证加密（密文后附 16 字节标签） （v1.6.0 起） |
| `chacha20_poly1305_decrypt` | ChaCha20-Poly1305 认证解密 （v1.6.0 起） |
| `derive_key` | 密钥派生：`derive_key("sha256", 口令, 16)` （v1.6.0 起） |

### 摘要与校验

- `md5` — MD5 摘要（十六进制小写） （v1.6.0 起）
- `sha1` — SHA1 摘要（十六进制小写） （v1.6.0 起）
- `sha256` — SHA256 摘要（十六进制小写） （v1.6.0 起）
- `sha512` — SHA512 摘要（十六进制小写） （v1.6.0 起）
- `sm3` — SM3 摘要（十六进制小写） （v1.6.0 起）
- `hmac_sha256` — HMAC-SHA256(key, data) （v1.6.0 起）
- `hmac_sha1` — HMAC-SHA1(key, data) （v1.6.0 起）
- `hmac_sm3` — HMAC-SM3(key, data) （v1.6.0 起）
- `crc32` — CRC32/ISO-HDLC（十六进制小写） （v1.6.0 起）
- `crc16_modbus` — CRC16/MODBUS（十六进制小写） （v1.6.0 起）
- `crc16_ccitt` — CRC16/CCITT-FALSE（十六进制小写） （v1.6.0 起）
- `xor_sum` — 异或校验（BCC，十六进制小写） （v1.6.0 起）
- `sum8` — 累加和校验（十六进制小写） （v1.6.0 起）
- `lrc` — Modbus LRC（十六进制小写） （v1.6.0 起）

### 字符串

- `trim` — 去掉首尾空白 （v1.6.0 起）
- `ltrim` — 去掉左侧空白 （v1.6.0 起）
- `rtrim` — 去掉右侧空白 （v1.6.0 起）
- `upper` — 转大写 （v1.6.0 起）
- `lower` — 转小写 （v1.6.0 起）
- `split` — 按分隔符切分为 JSON 数组：`split(self, ",")` （v1.6.0 起）
- `join` — 把 JSON 数组拼成文本：`join(arr, ",")` （v1.6.0 起）
- `substr` — `substr(s, start, len?)` （v1.6.0 起）
- `replace` — `replace(s, 原文, 新文)` （v1.6.0 起）
- `contains` — 包含判断（返回 0/1） （v1.6.0 起）
- `starts_with` — 前缀判断（返回 0/1） （v1.6.0 起）
- `ends_with` — 后缀判断（返回 0/1） （v1.6.0 起）
- `regex_match` — 正则是否匹配（返回 0/1） （v1.6.0 起）
- `regex_capture` — 取正则第 N 个捕获组（默认 1） （v1.6.0 起）
- `regex_replace` — 正则替换 （v1.6.0 起）
- `format` — 按 `{}` 占位符格式化：`format("t={}", x)` （v1.6.0 起）
- `pad` — `pad(s, 宽度, 填充字符)` （v1.6.0 起）

### 数值

- `int` — 转整数：`int(v)` 或 `int(v, 16)` （v1.6.0 起）
- `float` — 转数值 （v1.6.0 起）
- `to_hex` — 数值转十六进制文本（大写） （v1.6.0 起）
- `round` — 四舍五入 （v1.6.0 起）
- `floor` — 向下取整 （v1.6.0 起）
- `ceil` — 向上取整 （v1.6.0 起）
- `abs` — 绝对值 （v1.6.0 起）
- `min` — 较小值 （v1.6.0 起）
- `max` — 较大值 （v1.6.0 起）
- `clamp` — `clamp(x, 下限, 上限)` （v1.6.0 起）
- `scale` — 线性换算：`scale(x, k, b) = x*k + b` （v1.6.0 起）

### 二进制

- `len` — 字节数 / 字符数 / 数组长度 （v1.6.0 起）
- `at` — 取第 i 个字节：`at(i)` 或 `at(data, i)` （v1.6.0 起）
- `slice` — 截取字节：`slice(start, end)` 或 `slice(data, start, end)` （v1.6.0 起）
- `u8` — 偏移处取无符号 8 位 （v1.6.0 起）
- `i8` — 偏移处取有符号 8 位 （v1.6.0 起）
- `u16be` — 大端无符号 16 位 （v1.6.0 起）
- `u16le` — 小端无符号 16 位 （v1.6.0 起）
- `i16be` — 大端有符号 16 位 （v1.6.0 起）
- `i16le` — 小端有符号 16 位 （v1.6.0 起）
- `u32be` — 大端无符号 32 位 （v1.6.0 起）
- `u32le` — 小端无符号 32 位 （v1.6.0 起）
- `i32be` — 大端有符号 32 位 （v1.6.0 起）
- `i32le` — 小端有符号 32 位 （v1.6.0 起）
- `u64be` — 大端无符号 64 位 （v1.6.0 起）
- `u64le` — 小端无符号 64 位 （v1.6.0 起）
- `i64be` — 大端有符号 64 位 （v1.6.0 起）
- `i64le` — 小端有符号 64 位 （v1.6.0 起）
- `f32be` — 大端 32 位浮点 （v1.6.0 起）
- `f32le` — 小端 32 位浮点 （v1.6.0 起）
- `f64be` — 大端 64 位浮点 （v1.6.0 起）
- `f64le` — 小端 64 位浮点 （v1.6.0 起）
- `bit` — 取某一位（`bit(3)` 或 `bit(data, 3)`） （v1.6.0 起）
- `bits` — 取位域（`bits(value, start, width)`） （v1.6.0 起）

### JSON

- `get` — 按 RFC 6901 路径取值：`get("/data/temp")` （v1.6.0 起）
- `set` — 写回 JSON：`set("/data/x", 1)`（父节点必须已存在） （v1.6.0 起）
- `del` — 删除 JSON 字段 （v1.6.0 起）
- `has` — 路径是否存在（返回 0/1） （v1.6.0 起）
- `keys` — 对象键名数组 （v1.6.0 起）
- `merge` — 浅合并两个 JSON 对象 （v1.6.0 起）

RFC 6901 转义：`~1` 表示 `/`，`~0` 表示 `~`。

### 时间

- `now` — 当前时间（epoch 秒） （v1.6.0 起）
- `parse_time` — 按格式解析时间：`parse_time(text, "%Y-%m-%d %H:%M:%S")` （v1.6.0 起）
- `time_format` — 按格式输出本地时间文本 （v1.6.0 起）
- `minutes_between` — 时间差（分钟，a - b） （v1.6.0 起）
- `seconds_between` — 时间差（秒，a - b） （v1.6.0 起）
- `epoch_ms` — 转 epoch 毫秒 （v1.6.0 起）
- `fmt_delta` — 时间差文本（如 1m 5s） （v1.6.0 起）
- `today_at` — 今天本地 h:m 的时刻（epoch 秒） （v1.6.0 起）

时间值可以是 epoch 秒（数值）或可识别的时间文本（RFC3339、`%Y-%m-%d %H:%M:%S` 等）。

### 逻辑

- `if` — `if(条件, 真值, 假值)` （v1.6.0 起）
- `coalesce` — 返回第一个可求值且非空的值 （v1.6.0 起）

### 标签索引

函数面板按标签筛选函数，标签多选取**并集**，再与搜索词取交集；
默认只显示前几个标签（已选的优先），行尾箭头展开全部：

`解密`、`加密`、`压缩`、`校验和`、`JSON`、`正则`、`时间`、`取字节`。

| 标签 | 覆盖的函数 |
|---|---|
| `解密` | `sm4_decrypt`、`aes_decrypt`、`des3_decrypt`、`chacha20_decrypt`、`chacha20_poly1305_decrypt` |
| `加密` | `sm4_encrypt`、`aes_encrypt`、`des3_encrypt`、`chacha20_encrypt`、`chacha20_poly1305_encrypt` |
| `压缩` | `gzip_decode`、`zlib_decode`、`deflate_decode`、`gzip_encode` |
| `校验和` | `crc32`、`crc16_modbus`、`crc16_ccitt`、`xor_sum`、`sum8`、`lrc` |
| `JSON` | `json_parse`、`json_stringify`、`json_wrap`、`jwt_decode`、`get`、`set`、`del`、`has`、`keys`、`merge` |
| `正则` | `regex_match`、`regex_capture`、`regex_replace` |
| `时间` | `now`、`parse_time`、`time_format`、`minutes_between`、`seconds_between`、`epoch_ms`、`fmt_delta`、`today_at` |
| `取字节` | `len`、`at`、`slice`、`u8`…`f64le` 全部定宽取值、`bit`、`bits` |

标签只影响「怎么找到函数」，不改变求值语义；双击函数名会把调用模板插到光标处，
加解密函数还会预填 `key: hex_decode(secret.)` 并把光标停在点号后面。

## 5. 算法能力表

算法 × 模式 × 填充由 `src/pipeline/codec/algo.rs` 的静态表约束，保存期即校验。

| 算法 | 模式 | 填充 | 密钥长度 | 档位 |
|---|---|---|---|---|
| SM4 | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 | P0 |
| AES | ecb / cbc / ctr / cfb / ofb / gcm | pkcs7 / zero / none | 16 / 24 / 32 | P0 |
| 3DES | ecb / cbc | pkcs7 / zero / none | 24 | P1 |
| ChaCha20 | 流密码（12 字节 nonce） | — | 32 | P1 |
| ChaCha20-Poly1305 | AEAD（12 字节 nonce） | — | 32 | P1 |

GCM 不接受块填充，标签默认 16 字节；解密时标签可在密文尾部，也可用 `tag` 单独给出。

## 6. 密钥

- 配置文件（`netassistant_config.json`）只保存**密钥名称**（`key_names`），不保存密钥材料。
- 密钥是**全局**的：不绑定连接，同一把密钥可以在任意连接的管道里用 `secret.名称` 引用；
  删除连接也不会删掉密钥。
- 密钥存放在系统钥匙串：Windows 凭据管理器 / macOS Keychain，条目名 `NetAssistant/{密钥名}`。
- 没有钥匙串的环境降级为配置目录下的明文 `secrets.json`，界面与日志会明确告警。
- 密钥内容原样保存：是十六进制就用 `hex_decode(secret.名字)` 解码，是口令就直接传；
  没有 `hex:` / `text:` 之类的前缀
- 密钥名建议只用字母、数字、下划线：`secret.名字` 要能写成一个标识符，
  带空格或中文的名字在管道里无法引用。
- 管道编辑器右栏的「密钥」页签可以录入 / 覆盖 / 删除密钥，并会把「步骤里引用了、
  但还没有录入」的密钥名置顶，点一下即可补齐。
- 引用但未录入的密钥不会阻止保存，执行到该步时才会失败。
- 密钥名称的清单只用于 UI 展示，导出的配置天然不含密钥材料。

## 7. 三态与图表口径

- 状态按**当前保留窗口**统计，且只统计**接收方向**：成功 / 失败（第 N 步）/ 未处理。
- 「未处理」包括：未启用管道、单批消息超过 1000 条的洪泛保护、发送方向。
- 图表序列是独立的环形缓冲，不随消息保留窗口（`keep_last`）淘汰；容量由图表的「最多点数」决定。
- 图表的 `x` / `y` 也是表达式：`self` 为管道主值，`rx` 为原始字节；JSON 路径只是 `get()` 的语法糖。
- 切换管道 / 改密钥 / 编辑步骤后，消息窗口与图表序列都会重算（旧点按指纹丢弃）。

### 7.1 图表表达式与管道的关系

图表和管道是**同一套语言**：同一个解析器、同一张函数表、同样的 `self` / `rx.*` / 下标 / `|>`。
差别只有两点：

| 差异 | 管道 | 图表 x / y |
|---|---|---|
| 结构 | 多步，可 `let` / `set` | **单个表达式**，不能 `let`、不能多行 |
| 错误定位 | `第 N 步第 M 列: …` | `横轴 / 纵轴 第 M 列: …`（没有步骤号） |

因此图表里想"先解析再取字段"，用**管道表达式**而不是多步：

```
float(json_parse["a"])            # 主值是 {"a":67} 这串文本
float(json_parse["data"]["temp"]) # 嵌套字段逐层用 []
float(get("/data/temp"))          # 主值已经是 JSON 时等价
```

`self.a` 这种成员访问**不存在**，会报「未定义标识符（不支持成员访问）」。

### 7.2 零输入配置

图表对话框里不用手写也能配出来：

- **取字段**：横轴 / 纵轴各有一个「取字段」，分组列出时间与索引、主值、原始字节偏移、
  以及**最近一条接收消息**的 JSON 字段；点一下插到光标处（字节访问器插入后光标停在偏移上）。
- **模板**：单值报文 / JSON 字段 / 二进制 16 位 / 报文长度，点一下填满两栏。
- **试算**：用最近一条接收消息即时求值，显示命中的值、时刻与数据来源，或失败原因。
- **语法帮助**：与管道编辑器共用同一份文档（本文件，离线内嵌）。
- **右键**：在消息气泡上右键 →「设为图表纵轴」，从该条报文的字段里直接选。

## 8. P2 预留（v1.1，不可用）

以下函数只登记、不实现；在管道里使用会在保存期报「P2 预留能力」：

`sm2_decrypt`、`sm2_sign`、`zuc_encrypt`、`rc4`、`rsa_decrypt`、`hkdf`、`pbkdf2`、
`base32_decode`、`base58_decode`、`cbor_decode`、`msgpack_decode`、`der_fields`、
`to_tz`、`map`、`filter`、`pluck`、`sort`。

明确不支持：SM1（无公开算法）、SM9（标识密码，无纯 Rust 实现）、Protobuf（需要外部 schema）。
