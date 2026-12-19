# 消息处理上手与配方

这篇文档面向第一次写管道的人：从一条报文开始，逐步做出图表，再按场景查现成配方。
每个示例的输入、步骤、输出都跑过回归测试（`src/pipeline/tests_vectors.rs` 的
`cookbook_cases` / `cookbook_errors`），可以直接复制到管道编辑器里复现。

完整的语法与函数表见[语言参考](pipeline-language.md)。

## 先理解一件事：主值 `self`

管道是**一条数据流水线**：每一步接收上一步的结果（叫「主值」，写 `self`），
处理后再交给下一步。任何不带参数的函数调用，默认就是在处理 `self`：

```
base64_decode      ← 也就是 base64_decode(self)
```

所以短管道可以一行一步、不写参数；需要保留中间结果时用 `let` 起名字。
编辑器预览里的 trace 会显示每一步的主值类型和内容，卡住时先看它。

## 五分钟上手：Base64 报文取温度值

**输入**（接收帧内容）：

```
eyJkZXZpY2VJZCI6IlNOLTAwMDEiLCJkYXRhIjp7InRlbXAiOjI1LjV9fQ==
```

**管道**：

```
base64_decode
json_parse
get("/data/temp")
float(self)
```

**输出**：`25.5`

主值变化过程：

| 步骤 | 主值类型 | 内容 |
|---|---|---|
| 起点 | bytes | Base64 文本 |
| `base64_decode` | bytes | `{"deviceId":"SN-0001","data":{"temp":25.5}}` |
| `json_parse` | json | 同上的 JSON 对象 |
| `get("/data/temp")` | json | `25.5`（数值） |
| `float(self)` | number | `25.5` |

到这里已经可以在「图表」里把这一步设为纵轴了。

## 给 JSON 报文字段画曲线

**输入**：`{"a":67}`（每帧一个数字，比如设备上报的温度）

在「图表」对话框里点纵轴的「取字段」→「JSON 字段」→ `a`，两栏会变成：

| 栏位 | 表达式 | 含义 |
|---|---|---|
| 横轴 | `rx.received_at` | 接收时刻（epoch 秒） |
| 纵轴 | `float(json_parse["a"])` | 把主值解析成 JSON，取出 `a` 再转数值 |

手写也一样：`json_parse` 不带括号就是"处理当前主值"，`["a"]` 是下标取字段。
嵌套字段逐层写：`float(json_parse["data"]["temp"])`。

注意两点：

- 图表 x / y 是**单个表达式**，不能写 `let`、不能多行（报错也只给列号，没有"第 N 步"）。
- 语言没有成员访问，`self.a` 会报「未定义标识符」。

需要先解密 / Base64 解码时，在「数据视图」里选一条管道，让管道负责解码解析，
纵轴仍然只写 `float(json_parse["a"])`——此时 `self` 就是管道的输出。

写完看一行「试算」：它用最近一条接收消息算一次，显示命中的值、时刻与数据来源
（原始帧 / 管道名），失败会直接给出原因。也可以直接在消息气泡上右键 →
「设为图表纵轴」，从这条报文的字段里挑。

## 配方

### 1. 二进制帧：读长度再切字段

**输入**（十六进制）：`00 05 48 65 6C 6C 6F`

```
let frame = self
let len = int(u16be(frame, 0))
text_of(slice(frame, 2, 2 + len))
```

**输出**：`Hello`

要点：`u16be(frame, 0)` 从偏移 0 读大端 16 位；`slice(数据, 起, 止)` 用左闭右开区间。
先把原始帧 `let frame = self` 存下来，否则主值被覆盖后就取不回原始字节了。

### 2. CRC16/MODBUS 校验

**输入**（十六进制）：`31 32 33 34 35 36 37 38 39`（ASCII `123456789`）

```
crc16_modbus
```

**输出**：`4b37`

这是 CRC16/MODBUS 的标准检查值 `0x4B37`。`crc16_modbus` 返回的是十六进制文本，
要和帧里的校验字段比较时，先把同一段数据切出来分别计算，再用 `==` 比较文本。

### 3. AES-128-CBC 解密

**输入**（Base64 密文）：`DYWqPAMQHEk7O2nSn7yGTQ==`

```
base64_decode
aes_decrypt(key: hex_decode("000102030405060708090a0b0c0d0e0f"), mode: "cbc", iv_hex: "101112131415161718191a1b1c1d1e1f", padding: "pkcs7")
```

**输出**：`hello pipeline!`

要点：`iv_hex` 收十六进制文本；`key:` 收字节，所以密钥先用 `hex_decode` 解码。
实际使用时把 `hex_decode("…")` 换成 `hex_decode(secret.名字)`，密钥就不用写在管道里。

### 4. 毫秒时间戳归一化为秒

**输入**：

```json
{"timestamp":1797504000000}
```

```
json_parse
get("/timestamp")
self / 1000
```

**输出**：`1797504000`

图表横轴要的是 epoch 秒，这类毫秒时间戳先除 1000 再入图。

### 5. 正则提取日志字段

**输入**（文本）：`temp=25.5 hum=61.2`

```
regex_capture(self, "temp=([0-9.]+)")
float(self)
```

**输出**：`25.5`

`regex_capture(文本, 正则, 组号?)` 默认取第 1 个捕获组；正则写错会直接报
「正则未匹配」而不是静默返回空。

### 6. 字段缺失时兜底

**输入**：

```json
{"a":1}
```

```
json_parse
if(has("/b"), get("/b"), 0)
```

**输出**：`0`

`has` 返回 0/1，`if` 只求值命中的分支，因此 `get("/b")` 不会因为字段不存在而报错。
注意 `coalesce(get("/b"), 0)` **不能**用来做这件事：`0` 被视为空值，最终会报
「coalesce 没有任何可用值」。

### 7. JSON 重排成新字段

**输入**：

```json
{"temp":25.5}
```

```
json_parse
set("/value", get("/temp"))
json_stringify
```

**输出**：`{"temp":25.5,"value":25.5}`

`set` 只能写已存在的父节点；要新建顶层字段时直接用 `json_wrap` 包一层。

### 8. 双层信封：SM3 派生 Kout，再解两层 SM4-CBC

**输入**（接收帧里的信封 JSON）：

```json
{"cipher":"k6a9QWMeD+vaUy2gVD+3ejZaBxo2nA8gT5bPzsElyMHifQJLJjlBlVxmO+SwGWHmTv2n881gZBEbMCwdvzoky7leR9wSbIMk+g36SX5YIDuT+tJR/edD0Ec55zpb4fsL6IlxFeZbmlD+mckTj/MrecwfUt2GOffH3j4/uX3BvwEdaSESJ2/Irn0UVZ3XRSabpXSBDgFiYlseBaEVtbrdH0UrR3b1/adU1Z8IyHsbqv9PMt2LcImtKTq8LiTS4Wt0o/HYhdZWHi6Q3S3AW9KSyqJ0GthYldZwTJQDenYk4TbKbbM6QsGMtjlzAgDF/rRDTzNx09Ihk6J33u8/N0eZ/FhaJokmKPlC85l1eKDOHvSe4ywDCe+cFyLvpnfvJdLXVeRWSvGqDwQS7lbH3gwIaQ==","factor":"b5b442d744a2a2ce8262637b0389b244"}
```

```
json_parse
let c2 = base64_decode(get("/cipher"))
let f = text_of(get("/factor"))
let kout = slice(hex_decode(sm3(hex_decode("85c85f483cdade5394da2cdb756241ec") + hex_decode(f))), 0, 16)
let c1 = sm4_decrypt(c2, key: kout, mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
sm4_decrypt(c1, key: hex_decode("b0142795d3e7f2f58d54ed2bd1ea4e93"), mode: "cbc", iv_hex: "00000000000000000000000000000000", padding: "pkcs7")
```

**输出**：

```json
{"timestamp":1797504000000,"messageId":"1fb34f59-aa37-4546-8c74-c8d2c77fac76","deviceId":"370000","data":[{"orderId":"ORD202612170001","droneId":"DRONE-370000-0001","longitude":117.000923,"latitude":36.675807,"height":120.5,"ifRegistration":"未知","registrationId":""}]}
```

要点：

- `sm3(...)` 返回的是**十六进制文本**，要先 `hex_decode` 再 `slice` 取前 16 字节；
- 两层都是 CBC + 全零 IV + PKCS7；
- `MK`、`PK` 写成了字面量仅为方便复现，生产里换成 `hex_decode(secret.mk)`、
  `hex_decode(secret.pk)`，密钥名对应编辑器右栏「密钥」页签里录入的名字。

## 密钥怎么用

- 钥匙串只保存**原文**：录入 `85c85f…41ec`，`secret.mk` 取到的就是这串字符；
- 十六进制密钥要显式解码：`key: hex_decode(secret.pk)`；
- 文本口令直接用：`key: secret.passphrase`（按 UTF-8 字节）；
- 密钥不能作为管道的最终输出，预览里显示 `***`；`len(secret.x)` 是字符数。

## 常见报错

| 报错 | 原因 | 改法 |
|---|---|---|
| `PKCS#7 填充非法（末字节 185）` | 密钥、IV 或模式不对，解出来是随机字节 | 核对算法参数；同一份密文先用已知工具验证 |
| `SM4 密钥长度不符：需要 16 字节，实际 24 字节` | 密钥不是算法要求的长度 | SM4/AES 用 16/24/32 字节；口令类先 `derive_key` |
| `JSON 路径不存在: /nope` | 路径写错，或上一步不是 JSON | 先 `json_parse`；用 `has("/nope")` 判断后再取 |
| `密钥 'missing' 未设置（请在管道编辑器中录入该密钥）` | 管道引用了钥匙串里没有的名字 | 在右栏「密钥」页签录入，或改名与管道一致 |
| `正则未匹配: temp=...` | 正则与输入不匹配 | 先用 `regex_match` 验证，再取捕获组 |

排错顺序：先看预览 trace 里**主值在哪一步变成了什么类型**，再看错误停在第几步——
填充/密钥类错误一定发生在加解密那一步，而不是后面的 JSON 处理。

## 语法速查

| 写法 | 含义 |
|---|---|
| `base64_decode` | 处理主值的零参调用，等价 `base64_decode(self)` |
| `let x = expr` | 记录中间值，主值不变 |
| `f(a, b)` | 位置参数 |
| `f(key: ..., mode: ...)` | 命名参数 |
| `a \|> f` | 把 `a` 作为 `f` 的输入 |
| `+` | 文本拼接 / 字节拼接（同类型），数值相加 |
| `hex_decode` / `bytes_of` / `text_of` | 显式转换：十六进制→字节、任意值→字节、任意值→文本 |
