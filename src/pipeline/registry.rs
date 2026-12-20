// 闭合函数注册表（能力契约）
//
// 规划 §「表达式与函数」：函数表、算法表、分层承诺三者一一对应。
// 这里登记**已实现**的函数（P0/P1），P2 只登记名字用于文档"预留"标注；
// `docs/pipeline-language.md` 由这张表驱动测试，防止文档漂移。

pub use super::codec::algo::Tier;

/// 函数签名
#[derive(Debug, Clone, Copy)]
pub struct FunctionSpec {
    pub name: &'static str,
    /// 最少参数个数（含命名参数）
    pub min_args: usize,
    /// 最多参数个数
    pub max_args: usize,
    /// 分层承诺（P0/P1）；P2 只登记在 `RESERVED`
    ///
    /// 仅用于文档生成与后续 UI 展示，运行期不参与判断。
    #[allow(dead_code)]
    pub tier: Tier,
    /// 一句话说明（供 docs/pipeline-language.md 与 UI 提示使用）
    #[allow(dead_code)]
    pub doc: &'static str,
}

const fn spec(
    name: &'static str,
    min_args: usize,
    max_args: usize,
    tier: Tier,
    doc: &'static str,
) -> FunctionSpec {
    FunctionSpec {
        name,
        min_args,
        max_args,
        tier,
        doc,
    }
}

impl FunctionSpec {
    /// 当前界面语言下的函数说明：中文界面用 `doc`，其余界面回退英文（`DOC_EN`）。
    ///
    /// 与应用内管道帮助的语言策略一致（中文真源 + 英文版），
    /// 114 条说明不重复维护 7 份译文。
    pub fn localized_doc(&self) -> &'static str {
        if rust_i18n::locale().starts_with("zh") {
            self.doc
        } else {
            doc_en(self.name).unwrap_or(self.doc)
        }
    }

    /// 供 UI 提示使用的函数签名，例如 `sm4_decrypt(key?, mode?, padding?, iv?, …)`。
    ///
    /// 有命名参数表时用参数名（最多 4 个，多余用 …），否则用 `argN` 占位、
    /// 可选参数带 `?`。签名只表达参数个数与必填性，语义以 `doc` 与文档为准。
    pub fn signature(&self) -> String {
        if self.max_args == 0 {
            return format!("{}()", self.name);
        }
        let mut parts: Vec<String> = Vec::new();
        if let Some(names) = codec_param_names(self.name) {
            for name in names.iter().take(4) {
                parts.push(format!("{}?", name));
            }
            if names.len() > 4 {
                parts.push("…".to_string());
            }
        } else {
            for index in 0..self.max_args.min(4) {
                let optional = index >= self.min_args;
                parts.push(format!(
                    "arg{}{}",
                    index + 1,
                    if optional { "?" } else { "" }
                ));
            }
            if self.max_args > 4 {
                parts.push("…".to_string());
            }
        }
        format!("{}({})", self.name, parts.join(", "))
    }
}

use Tier::{P0, P1};

/// 函数标签：**受控词表 + 多值**，一个函数可以同时属于多个标签。
///
/// 词表写死在枚举里，UI 的 chip 只从 `Tag::ALL` 生成，
/// 避免出现「文档里叫解密、面板里叫 decrypt」这类漂移。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    /// 解密
    Decrypt,
    /// 加密
    Encrypt,
    /// 压缩 / 解压
    Compress,
    /// 校验和
    Checksum,
    /// JSON
    Json,
    /// 正则
    Regex,
    /// 时间
    Time,
    /// 二进制取值
    Binary,
}

impl Tag {
    /// 顺序即函数面板里的 chip 顺序（解密排在最前：管道里最常用）
    pub const ALL: &'static [Tag] = &[
        Tag::Decrypt,
        Tag::Encrypt,
        Tag::Compress,
        Tag::Checksum,
        Tag::Json,
        Tag::Regex,
        Tag::Time,
        Tag::Binary,
    ];

    /// 词条键（`locales/panels.yml` 的 `pipeline_editor.tag_*`）
    pub fn i18n_key(self) -> &'static str {
        match self {
            Tag::Decrypt => "pipeline_editor.tag_decrypt",
            Tag::Encrypt => "pipeline_editor.tag_encrypt",
            Tag::Compress => "pipeline_editor.tag_compress",
            Tag::Checksum => "pipeline_editor.tag_checksum",
            Tag::Json => "pipeline_editor.tag_json",
            Tag::Regex => "pipeline_editor.tag_regex",
            Tag::Time => "pipeline_editor.tag_time",
            Tag::Binary => "pipeline_editor.tag_binary",
        }
    }

    /// 当前界面语言下的标签文案
    pub fn label(self) -> String {
        rust_i18n::t!(self.i18n_key()).to_string()
    }
}

use Tag::*;

/// 函数 → 标签（多值，仅用于函数面板筛选）
///
/// 只描述「怎么找到这个函数」，不参与求值；覆盖性由 `tags_cover_all_functions` 测试守卫。
pub const FUNCTION_TAGS: &[(&str, &[Tag])] = &[
    // ===== 类型转换 =====
    ("json_parse", &[Json]),
    ("json_stringify", &[Json]),
    ("text_of", &[]),
    ("bytes_of", &[]),
    ("json_wrap", &[Json]),
    ("typeof", &[]),
    // ===== 编解码 =====
    ("base64_encode", &[]),
    ("base64_decode", &[]),
    ("hex_encode", &[]),
    ("hex_decode", &[]),
    ("decode_charset", &[]),
    ("encode_charset", &[]),
    ("url_encode", &[]),
    ("url_decode", &[]),
    ("bcd_decode", &[]),
    ("bcd_encode", &[]),
    ("gzip_decode", &[Compress]),
    ("zlib_decode", &[Compress]),
    ("deflate_decode", &[Compress]),
    ("gzip_encode", &[Compress]),
    ("unescape_c", &[]),
    ("jwt_decode", &[Json]),
    // ===== 加解密 =====
    ("sm4_encrypt", &[Encrypt]),
    ("sm4_decrypt", &[Decrypt]),
    ("aes_encrypt", &[Encrypt]),
    ("aes_decrypt", &[Decrypt]),
    ("des3_encrypt", &[Encrypt]),
    ("des3_decrypt", &[Decrypt]),
    ("chacha20_encrypt", &[Encrypt]),
    ("chacha20_decrypt", &[Decrypt]),
    ("chacha20_poly1305_encrypt", &[Encrypt]),
    ("chacha20_poly1305_decrypt", &[Decrypt]),
    ("derive_key", &[]),
    // ===== 摘要与校验 =====
    ("md5", &[]),
    ("sha1", &[]),
    ("sha256", &[]),
    ("sha512", &[]),
    ("sm3", &[]),
    ("hmac_sha256", &[]),
    ("hmac_sha1", &[]),
    ("hmac_sm3", &[]),
    ("crc32", &[Checksum]),
    ("crc16_modbus", &[Checksum]),
    ("crc16_ccitt", &[Checksum]),
    ("xor_sum", &[Checksum]),
    ("sum8", &[Checksum]),
    ("lrc", &[Checksum]),
    // ===== 字符串 =====
    ("trim", &[]),
    ("ltrim", &[]),
    ("rtrim", &[]),
    ("upper", &[]),
    ("lower", &[]),
    ("split", &[]),
    ("join", &[]),
    ("substr", &[]),
    ("replace", &[]),
    ("contains", &[]),
    ("starts_with", &[]),
    ("ends_with", &[]),
    ("regex_match", &[Regex]),
    ("regex_capture", &[Regex]),
    ("regex_replace", &[Regex]),
    ("format", &[]),
    ("pad", &[]),
    // ===== 数值 =====
    ("int", &[]),
    ("float", &[]),
    ("to_hex", &[]),
    ("round", &[]),
    ("floor", &[]),
    ("ceil", &[]),
    ("abs", &[]),
    ("min", &[]),
    ("max", &[]),
    ("clamp", &[]),
    ("scale", &[]),
    // ===== 二进制 =====
    ("len", &[Binary]),
    ("at", &[Binary]),
    ("slice", &[Binary]),
    ("u8", &[Binary]),
    ("i8", &[Binary]),
    ("u16be", &[Binary]),
    ("u16le", &[Binary]),
    ("i16be", &[Binary]),
    ("i16le", &[Binary]),
    ("u32be", &[Binary]),
    ("u32le", &[Binary]),
    ("i32be", &[Binary]),
    ("i32le", &[Binary]),
    ("u64be", &[Binary]),
    ("u64le", &[Binary]),
    ("i64be", &[Binary]),
    ("i64le", &[Binary]),
    ("f32be", &[Binary]),
    ("f32le", &[Binary]),
    ("f64be", &[Binary]),
    ("f64le", &[Binary]),
    ("bit", &[Binary]),
    ("bits", &[Binary]),
    // ===== JSON =====
    ("get", &[Json]),
    ("set", &[Json]),
    ("del", &[Json]),
    ("has", &[Json]),
    ("keys", &[Json]),
    ("merge", &[Json]),
    // ===== 时间 =====
    ("now", &[Time]),
    ("parse_time", &[Time]),
    ("time_format", &[Time]),
    ("minutes_between", &[Time]),
    ("seconds_between", &[Time]),
    ("epoch_ms", &[Time]),
    ("fmt_delta", &[Time]),
    ("today_at", &[Time]),
    // ===== 逻辑 =====
    ("if", &[]),
    ("coalesce", &[]),
];

/// 查一个函数的标签；未登记返回 `None`（守卫测试会拦住这种遗漏）
pub fn tags_of(name: &str) -> Option<&'static [Tag]> {
    FUNCTION_TAGS
        .iter()
        .find(|entry| entry.0 == name)
        .map(|entry| entry.1)
}

/// 函数面板的标签筛选：多选**取并集**；不选标签时全部通过。
pub fn matches_filter(name: &str, tags: &[Tag]) -> bool {
    tags.is_empty()
        || tags_of(name).is_some_and(|spec_tags| tags.iter().any(|tag| spec_tags.contains(tag)))
}

/// 已实现的函数（顺序即文档顺序）
pub const FUNCTIONS: &[FunctionSpec] = &[
    // ===== 类型转换 =====
    spec(
        "json_parse",
        0,
        1,
        P0,
        "把文本/字节解析为 JSON，主值随之变为 JSON",
    ),
    spec(
        "json_stringify",
        0,
        2,
        P0,
        "把主值序列化为 JSON 文本（第二参数 true 为美化）",
    ),
    spec(
        "text_of",
        0,
        2,
        P0,
        "取文本：text_of() 为当前主值文本，text_of(path) 取 JSON 字段文本",
    ),
    spec(
        "bytes_of",
        0,
        1,
        P0,
        "把主值转为字节，供加密/校验/十六进制输出使用",
    ),
    spec(
        "json_wrap",
        2,
        2,
        P0,
        "把任意值包成 JSON 对象：json_wrap(\"data\", self)",
    ),
    spec("typeof", 0, 1, P0, "返回值的类型名：bytes/text/json/number"),
    // ===== 编解码 =====
    spec(
        "base64_encode",
        0,
        2,
        P0,
        "Base64 编码（第二参数 standard/url/nopad）",
    ),
    spec(
        "base64_decode",
        0,
        2,
        P0,
        "Base64 解码（容忍换行与缺省填充）",
    ),
    spec(
        "hex_encode",
        0,
        2,
        P0,
        "十六进制编码（第二参数 false 输出小写）",
    ),
    spec(
        "hex_decode",
        0,
        1,
        P0,
        "十六进制解码，容忍空格/0x/冒号/横线分隔",
    ),
    spec(
        "decode_charset",
        1,
        2,
        P0,
        "按字符集解码：decode_charset(data, \"gbk\")",
    ),
    spec(
        "encode_charset",
        1,
        2,
        P0,
        "按字符集编码：encode_charset(text, \"gbk\")",
    ),
    spec("url_encode", 0, 1, P1, "URL 百分号编码"),
    spec("url_decode", 0, 1, P1, "URL 百分号解码"),
    spec(
        "bcd_decode",
        0,
        2,
        P1,
        "BCD 解码（第二参数 high 表示高半字节在前）",
    ),
    spec(
        "bcd_encode",
        0,
        2,
        P1,
        "BCD 编码（第二参数 true 表示高半字节在前）",
    ),
    spec("gzip_decode", 0, 1, P1, "gzip 解压"),
    spec("zlib_decode", 0, 1, P1, "zlib 解压"),
    spec("deflate_decode", 0, 1, P1, "deflate 解压"),
    spec("gzip_encode", 0, 1, P1, "gzip 压缩"),
    spec("unescape_c", 0, 1, P1, "还原 C 风格转义（\\x41、\\r\\n）"),
    spec(
        "jwt_decode",
        1,
        1,
        P1,
        "JWT 解码为 {header, payload}（只解码不验签）",
    ),
    // ===== 加解密 =====
    spec(
        "sm4_encrypt",
        0,
        8,
        P0,
        "SM4 加密（命名参数 key/mode/padding/iv）",
    ),
    spec(
        "sm4_decrypt",
        0,
        8,
        P0,
        "SM4 解密（命名参数 key/mode/padding/iv）",
    ),
    spec("aes_encrypt", 0, 8, P0, "AES 加密（密钥长度 16/24/32）"),
    spec("aes_decrypt", 0, 8, P0, "AES 解密"),
    spec("des3_encrypt", 0, 8, P1, "3DES 加密（ECB/CBC）"),
    spec("des3_decrypt", 0, 8, P1, "3DES 解密"),
    spec(
        "chacha20_encrypt",
        0,
        4,
        P1,
        "ChaCha20 加密（12 字节 nonce）",
    ),
    spec("chacha20_decrypt", 0, 4, P1, "ChaCha20 解密"),
    spec(
        "chacha20_poly1305_encrypt",
        0,
        6,
        P1,
        "ChaCha20-Poly1305 认证加密（密文后附 16 字节标签）",
    ),
    spec(
        "chacha20_poly1305_decrypt",
        0,
        6,
        P1,
        "ChaCha20-Poly1305 认证解密",
    ),
    spec(
        "derive_key",
        2,
        3,
        P1,
        "密钥派生：derive_key(\"sha256\", 口令, 16)",
    ),
    // ===== 摘要与校验 =====
    spec("md5", 0, 1, P0, "MD5 摘要（十六进制小写）"),
    spec("sha1", 0, 1, P0, "SHA1 摘要（十六进制小写）"),
    spec("sha256", 0, 1, P0, "SHA256 摘要（十六进制小写）"),
    spec("sha512", 0, 1, P1, "SHA512 摘要（十六进制小写）"),
    spec("sm3", 0, 1, P0, "SM3 摘要（十六进制小写）"),
    spec("hmac_sha256", 2, 2, P0, "HMAC-SHA256(key, data)"),
    spec("hmac_sha1", 2, 2, P1, "HMAC-SHA1(key, data)"),
    spec("hmac_sm3", 2, 2, P1, "HMAC-SM3(key, data)"),
    spec("crc32", 0, 1, P0, "CRC32/ISO-HDLC（十六进制小写）"),
    spec("crc16_modbus", 0, 1, P0, "CRC16/MODBUS（十六进制小写）"),
    spec("crc16_ccitt", 0, 1, P1, "CRC16/CCITT-FALSE（十六进制小写）"),
    spec("xor_sum", 0, 1, P0, "异或校验（BCC，十六进制小写）"),
    spec("sum8", 0, 1, P0, "累加和校验（十六进制小写）"),
    spec("lrc", 0, 1, P1, "Modbus LRC（十六进制小写）"),
    // ===== 字符串 =====
    spec("trim", 0, 1, P0, "去掉首尾空白"),
    spec("ltrim", 0, 1, P0, "去掉左侧空白"),
    spec("rtrim", 0, 1, P0, "去掉右侧空白"),
    spec("upper", 0, 1, P0, "转大写"),
    spec("lower", 0, 1, P0, "转小写"),
    spec(
        "split",
        1,
        2,
        P0,
        "按分隔符切分为 JSON 数组：split(self, \",\")",
    ),
    spec("join", 2, 2, P0, "把 JSON 数组拼成文本：join(arr, \",\")"),
    spec("substr", 2, 3, P0, "substr(s, start, len?)"),
    spec("replace", 3, 3, P0, "replace(s, 原文, 新文)"),
    spec("contains", 2, 2, P0, "包含判断（返回 0/1）"),
    spec("starts_with", 2, 2, P0, "前缀判断（返回 0/1）"),
    spec("ends_with", 2, 2, P0, "后缀判断（返回 0/1）"),
    spec("regex_match", 2, 2, P0, "正则是否匹配（返回 0/1）"),
    spec("regex_capture", 2, 3, P0, "取正则第 N 个捕获组（默认 1）"),
    spec("regex_replace", 3, 3, P1, "正则替换"),
    spec(
        "format",
        1,
        8,
        P1,
        "按 {} 占位符格式化：format(\"t={}\", x)",
    ),
    spec("pad", 3, 3, P1, "pad(s, 宽度, 填充字符)"),
    // ===== 数值 =====
    spec("int", 1, 2, P0, "转整数：int(v) 或 int(v, 16)"),
    spec("float", 0, 1, P0, "转数值"),
    spec("to_hex", 1, 1, P0, "数值转十六进制文本（大写）"),
    spec("round", 1, 1, P0, "四舍五入"),
    spec("floor", 1, 1, P0, "向下取整"),
    spec("ceil", 1, 1, P0, "向上取整"),
    spec("abs", 1, 1, P0, "绝对值"),
    spec("min", 2, 2, P0, "较小值"),
    spec("max", 2, 2, P0, "较大值"),
    spec("clamp", 3, 3, P0, "clamp(x, 下限, 上限)"),
    spec("scale", 3, 3, P0, "线性换算：scale(x, k, b) = x*k + b"),
    // ===== 二进制 =====
    spec("len", 0, 1, P0, "字节数 / 字符数 / 数组长度"),
    spec("at", 1, 2, P0, "取第 i 个字节：at(i) 或 at(data, i)"),
    spec(
        "slice",
        2,
        3,
        P0,
        "截取字节：slice(start, end) 或 slice(data, start, end)",
    ),
    spec("u8", 1, 2, P0, "偏移处取无符号 8 位"),
    spec("i8", 1, 2, P0, "偏移处取有符号 8 位"),
    spec("u16be", 1, 2, P0, "大端无符号 16 位"),
    spec("u16le", 1, 2, P0, "小端无符号 16 位"),
    spec("i16be", 1, 2, P0, "大端有符号 16 位"),
    spec("i16le", 1, 2, P0, "小端有符号 16 位"),
    spec("u32be", 1, 2, P0, "大端无符号 32 位"),
    spec("u32le", 1, 2, P0, "小端无符号 32 位"),
    spec("i32be", 1, 2, P0, "大端有符号 32 位"),
    spec("i32le", 1, 2, P0, "小端有符号 32 位"),
    spec("u64be", 1, 2, P0, "大端无符号 64 位"),
    spec("u64le", 1, 2, P0, "小端无符号 64 位"),
    spec("i64be", 1, 2, P0, "大端有符号 64 位"),
    spec("i64le", 1, 2, P0, "小端有符号 64 位"),
    spec("f32be", 1, 2, P0, "大端 32 位浮点"),
    spec("f32le", 1, 2, P0, "小端 32 位浮点"),
    spec("f64be", 1, 2, P0, "大端 64 位浮点"),
    spec("f64le", 1, 2, P0, "小端 64 位浮点"),
    spec("bit", 1, 2, P0, "取某一位（bit(3) 或 bit(data, 3)）"),
    spec("bits", 3, 3, P0, "取位域（bits(value, start, width)）"),
    // ===== JSON =====
    spec("get", 1, 2, P0, "按 RFC 6901 路径取值：get(\"/data/temp\")"),
    spec("set", 2, 2, P0, "写回 JSON：set(\"/data/x\", 1)"),
    spec("del", 1, 1, P0, "删除 JSON 字段"),
    spec("has", 1, 1, P0, "路径是否存在（返回 0/1）"),
    spec("keys", 0, 1, P0, "对象键名数组"),
    spec("merge", 2, 2, P0, "浅合并两个 JSON 对象"),
    // ===== 时间 =====
    spec("now", 0, 0, P0, "当前时间（epoch 秒）"),
    spec(
        "parse_time",
        2,
        2,
        P0,
        "按格式解析时间：parse_time(text, \"%Y-%m-%d %H:%M:%S\")",
    ),
    spec("time_format", 2, 2, P0, "按格式输出本地时间文本"),
    spec("minutes_between", 2, 2, P0, "时间差（分钟，a - b）"),
    spec("seconds_between", 2, 2, P0, "时间差（秒，a - b）"),
    spec("epoch_ms", 1, 1, P0, "转 epoch 毫秒"),
    spec("fmt_delta", 2, 2, P0, "时间差文本（如 1m 5s）"),
    spec("today_at", 2, 2, P0, "今天本地 h:m 的时刻（epoch 秒）"),
    // ===== 逻辑 =====
    spec("if", 3, 3, P0, "if(条件, 真值, 假值)"),
    spec("coalesce", 1, 8, P0, "返回第一个可求值且非空的值"),
];

/// 函数说明的英文版本（非中文界面使用），顺序与 `FUNCTIONS` 一致。
///
/// 中文说明以 `FunctionSpec::doc` 为准；这里只额外维护英文一句说明，
/// 供英文/日文/德文等界面展示与搜索（见 `localized_doc`）。
pub const DOC_EN: &[(&str, &str)] = &[
    (
        "json_parse",
        "Parse text/bytes as JSON; the main value becomes JSON",
    ),
    (
        "json_stringify",
        "Serialize the main value to JSON text (second arg true for pretty-printing)",
    ),
    (
        "text_of",
        "Get text: text_of() returns the main value as text, text_of(path) reads a JSON field as text",
    ),
    (
        "bytes_of",
        "Convert the main value to bytes for encryption, checksums or hex output",
    ),
    (
        "json_wrap",
        "Wrap any value in a JSON object: json_wrap(\"data\", self)",
    ),
    (
        "typeof",
        "Return the value type name: bytes/text/json/number",
    ),
    (
        "base64_encode",
        "Base64 encode (second arg standard/url/nopad)",
    ),
    (
        "base64_decode",
        "Base64 decode (tolerates line breaks and missing padding)",
    ),
    (
        "hex_encode",
        "Hex encode (second arg false outputs lowercase)",
    ),
    (
        "hex_decode",
        "Hex decode; tolerates spaces/0x/colons/dashes",
    ),
    (
        "decode_charset",
        "Decode using a charset: decode_charset(data, \"gbk\")",
    ),
    (
        "encode_charset",
        "Encode using a charset: encode_charset(text, \"gbk\")",
    ),
    ("url_encode", "URL percent-encoding"),
    ("url_decode", "URL percent-decoding"),
    (
        "bcd_decode",
        "BCD decode (second arg high means high nibble first)",
    ),
    (
        "bcd_encode",
        "BCD encode (second arg true means high nibble first)",
    ),
    ("gzip_decode", "gzip decompress"),
    ("zlib_decode", "zlib decompress"),
    ("deflate_decode", "deflate decompress"),
    ("gzip_encode", "gzip compress"),
    ("unescape_c", "Unescape C-style escapes (\\x41, \\r\\n)"),
    (
        "jwt_decode",
        "Decode JWT into {header, payload} (decode only, no signature verification)",
    ),
    (
        "sm4_encrypt",
        "SM4 encrypt (named args key/mode/padding/iv)",
    ),
    (
        "sm4_decrypt",
        "SM4 decrypt (named args key/mode/padding/iv)",
    ),
    ("aes_encrypt", "AES encrypt (key length 16/24/32)"),
    ("aes_decrypt", "AES decrypt"),
    ("des3_encrypt", "3DES encrypt (ECB/CBC)"),
    ("des3_decrypt", "3DES decrypt"),
    ("chacha20_encrypt", "ChaCha20 encrypt (12-byte nonce)"),
    ("chacha20_decrypt", "ChaCha20 decrypt"),
    (
        "chacha20_poly1305_encrypt",
        "ChaCha20-Poly1305 AEAD encrypt (16-byte tag appended)",
    ),
    (
        "chacha20_poly1305_decrypt",
        "ChaCha20-Poly1305 AEAD decrypt",
    ),
    (
        "derive_key",
        "Derive a key: derive_key(\"sha256\", passphrase, 16)",
    ),
    ("md5", "MD5 digest (lowercase hex)"),
    ("sha1", "SHA1 digest (lowercase hex)"),
    ("sha256", "SHA256 digest (lowercase hex)"),
    ("sha512", "SHA512 digest (lowercase hex)"),
    ("sm3", "SM3 digest (lowercase hex)"),
    ("hmac_sha256", "HMAC-SHA256(key, data)"),
    ("hmac_sha1", "HMAC-SHA1(key, data)"),
    ("hmac_sm3", "HMAC-SM3(key, data)"),
    ("crc32", "CRC32/ISO-HDLC (lowercase hex)"),
    ("crc16_modbus", "CRC16/MODBUS (lowercase hex)"),
    ("crc16_ccitt", "CRC16/CCITT-FALSE (lowercase hex)"),
    ("xor_sum", "XOR checksum (BCC, lowercase hex)"),
    ("sum8", "8-bit sum checksum (lowercase hex)"),
    ("lrc", "Modbus LRC (lowercase hex)"),
    ("trim", "Trim leading and trailing whitespace"),
    ("ltrim", "Trim leading whitespace"),
    ("rtrim", "Trim trailing whitespace"),
    ("upper", "Convert to uppercase"),
    ("lower", "Convert to lowercase"),
    (
        "split",
        "Split by a separator into a JSON array: split(self, \",\")",
    ),
    ("join", "Join a JSON array into text: join(arr, \",\")"),
    ("substr", "substr(s, start, len?)"),
    ("replace", "replace(s, old, new)"),
    ("contains", "Substring test (returns 0/1)"),
    ("starts_with", "Prefix test (returns 0/1)"),
    ("ends_with", "Suffix test (returns 0/1)"),
    ("regex_match", "Regex match test (returns 0/1)"),
    (
        "regex_capture",
        "Extract the Nth regex capture group (default 1)",
    ),
    ("regex_replace", "Regex replace"),
    ("format", "Format with {} placeholders: format(\"t={}\", x)"),
    ("pad", "pad(s, width, padding character)"),
    ("int", "Convert to integer: int(v) or int(v, 16)"),
    ("float", "Convert to a number"),
    ("to_hex", "Convert a number to hex text (uppercase)"),
    ("round", "Round to the nearest integer"),
    ("floor", "Round down"),
    ("ceil", "Round up"),
    ("abs", "Absolute value"),
    ("min", "Smaller value"),
    ("max", "Larger value"),
    ("clamp", "clamp(x, min, max)"),
    ("scale", "Linear scale: scale(x, k, b) = x*k + b"),
    ("len", "Byte count / character count / array length"),
    ("at", "Get byte at index i: at(i) or at(data, i)"),
    (
        "slice",
        "Slice bytes: slice(start, end) or slice(data, start, end)",
    ),
    ("u8", "Read unsigned 8-bit value at offset"),
    ("i8", "Read signed 8-bit value at offset"),
    ("u16be", "Unsigned 16-bit, big endian"),
    ("u16le", "Unsigned 16-bit, little endian"),
    ("i16be", "Signed 16-bit, big endian"),
    ("i16le", "Signed 16-bit, little endian"),
    ("u32be", "Unsigned 32-bit, big endian"),
    ("u32le", "Unsigned 32-bit, little endian"),
    ("i32be", "Signed 32-bit, big endian"),
    ("i32le", "Signed 32-bit, little endian"),
    ("u64be", "Unsigned 64-bit, big endian"),
    ("u64le", "Unsigned 64-bit, little endian"),
    ("i64be", "Signed 64-bit, big endian"),
    ("i64le", "Signed 64-bit, little endian"),
    ("f32be", "32-bit float, big endian"),
    ("f32le", "32-bit float, little endian"),
    ("f64be", "64-bit float, big endian"),
    ("f64le", "64-bit float, little endian"),
    ("bit", "Read one bit (bit(3) or bit(data, 3))"),
    ("bits", "Read a bit field (bits(value, start, width))"),
    ("get", "Read by RFC 6901 path: get(\"/data/temp\")"),
    ("set", "Write back to JSON: set(\"/data/x\", 1)"),
    ("del", "Delete a JSON field"),
    ("has", "Path existence test (returns 0/1)"),
    ("keys", "Array of object keys"),
    ("merge", "Shallow-merge two JSON objects"),
    ("now", "Current time (epoch seconds)"),
    (
        "parse_time",
        "Parse time by format: parse_time(text, \"%Y-%m-%d %H:%M:%S\")",
    ),
    ("time_format", "Format a local time as text"),
    ("minutes_between", "Time difference in minutes (a - b)"),
    ("seconds_between", "Time difference in seconds (a - b)"),
    ("epoch_ms", "Convert to epoch milliseconds"),
    ("fmt_delta", "Human-readable time delta (e.g. 1m 5s)"),
    ("today_at", "Today's local time at h:m (epoch seconds)"),
    ("if", "if(condition, true value, false value)"),
    ("coalesce", "Return the first evaluable, non-empty value"),
];

/// 查函数说明的英文版本；未登记返回 None（守卫测试保证 114 个全覆盖）
pub fn doc_en(name: &str) -> Option<&'static str> {
    DOC_EN
        .iter()
        .find(|entry| entry.0 == name)
        .map(|entry| entry.1)
}

/// P2 预留（只登记名字，不实现；UI 不暴露）
pub const RESERVED: &[(&str, &str)] = &[
    ("sm2_decrypt", "SM2 解密（需要 PKCS#8 私钥解析，v1.1）"),
    ("sm2_sign", "SM2 签名（v1.1）"),
    ("zuc_encrypt", "ZUC 流密码（v1.1）"),
    ("rc4", "RC4（v1.1）"),
    ("rsa_decrypt", "RSA 解密（v1.1）"),
    ("hkdf", "HKDF-SHA256（v1.1）"),
    ("pbkdf2", "PBKDF2（v1.1）"),
    ("base32_decode", "Base32 解码（v1.1）"),
    ("base58_decode", "Base58 解码（v1.1）"),
    ("cbor_decode", "CBOR 解码（v1.1）"),
    ("msgpack_decode", "MessagePack 解码（v1.1）"),
    ("der_fields", "ASN.1/DER 浅解析（v1.1）"),
    ("to_tz", "时区转换（v1.1）"),
    ("map", "数组映射（v1.1）"),
    ("filter", "数组过滤（v1.1）"),
    ("pluck", "数组取字段（v1.1）"),
    ("sort", "数组排序（v1.1）"),
];

/// 接收帧访问器（`rx.xxx`）
pub const RX_ACCESSORS: &[&str] = &[
    "rx.u8", "rx.i8", "rx.u16be", "rx.u16le", "rx.i16be", "rx.i16le", "rx.u32be", "rx.u32le",
    "rx.i32be", "rx.i32le", "rx.u64be", "rx.u64le", "rx.i64be", "rx.i64le", "rx.f32be", "rx.f32le",
    "rx.f64be", "rx.f64le", "rx.bit", "rx.bits", "rx.len",
];

pub fn function_spec(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|spec| spec.name == name)
}

pub fn is_reserved(name: &str) -> bool {
    RESERVED.iter().any(|(reserved, _)| *reserved == name)
}

/// 加解密函数接受的中文/英文命名参数
pub fn codec_param_names(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "sm4_encrypt"
        | "sm4_decrypt"
        | "aes_encrypt"
        | "aes_decrypt"
        | "des3_encrypt"
        | "des3_decrypt"
        | "chacha20_encrypt"
        | "chacha20_decrypt"
        | "chacha20_poly1305_encrypt"
        | "chacha20_poly1305_decrypt" => Some(&[
            "key",
            "mode",
            "padding",
            "iv",
            "pad",
            "iv_hex",
            "nonce",
            "nonce_hex",
            "aad",
            "aad_hex",
            "tag",
            "tag_len",
            "data",
        ]),
        "json_stringify" => Some(&["value", "pretty"]),
        _ => None,
    }
}

/// 管道左侧值是否占用函数的第一个位置参数。
///
/// 绝大多数函数的首参就是数据（`self |> trim`、`self |> sm4_decrypt`），前缀直接占位；
/// 但 `get/set/del/has` 的首参是 JSON 路径，`self |> get("/a")` 里前缀是"被查询的
/// 对象"而不是路径，因此校验参数个数时不能把前缀再算成一个参数。
pub fn pipe_prefix_is_data(name: &str) -> bool {
    !matches!(name, "get" | "set" | "del" | "has")
}

/// 该函数是否是加解密类（用于错误提示里的"密钥"语义）
pub fn is_crypto(name: &str) -> bool {
    matches!(
        name,
        "sm4_encrypt"
            | "sm4_decrypt"
            | "aes_encrypt"
            | "aes_decrypt"
            | "des3_encrypt"
            | "des3_decrypt"
            | "chacha20_encrypt"
            | "chacha20_decrypt"
            | "chacha20_poly1305_encrypt"
            | "chacha20_poly1305_decrypt"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_registry_names_unique() {
        let mut seen = HashSet::new();
        for spec in FUNCTIONS {
            assert!(seen.insert(spec.name), "重复登记的函数: {}", spec.name);
            assert!(spec.min_args <= spec.max_args, "{} 参数区间非法", spec.name);
        }
        for (name, _) in RESERVED {
            assert!(!seen.contains(*name), "P2 预留函数不应已实现: {}", name);
        }
    }

    #[test]
    fn test_codec_named_params_known() {
        let allowed = codec_param_names("sm4_decrypt").unwrap();
        assert!(allowed.contains(&"key"));
        assert!(allowed.contains(&"mode"));
        assert!(!allowed.contains(&"key_ref"));
    }

    /// 标签守卫：每个已实现函数恰好登记一次，标签只来自受控词表，
    /// 且每个标签都至少被用到（否则 UI 会出现点了没结果的空 chip）。
    #[test]
    fn tags_cover_all_functions() {
        let mut seen = HashSet::new();
        for (name, ..) in FUNCTION_TAGS {
            assert!(seen.insert(*name), "重复登记标签: {}", name);
            assert!(
                FUNCTIONS.iter().any(|spec| spec.name == *name),
                "标签表里有未实现的函数: {}",
                name
            );
        }
        for spec in FUNCTIONS {
            assert!(seen.contains(spec.name), "缺少标签登记: {}", spec.name);
        }

        for tag in Tag::ALL {
            let used = FUNCTIONS
                .iter()
                .any(|spec| tags_of(spec.name).is_some_and(|tags| tags.contains(tag)));
            assert!(used, "标签没有任何函数使用: {}", tag.label());
        }

        // 解密类必须都能被「解密」chip 找到：这是函数面板最常用的入口
        for spec in FUNCTIONS {
            if is_crypto(spec.name) && spec.name.ends_with("_decrypt") {
                let tags = tags_of(spec.name).expect("加解密函数必须有标签");
                assert!(tags.contains(&Tag::Decrypt), "{} 缺少解密标签", spec.name);
            }
        }
    }

    /// 文档漂移守卫：注册表里的每个函数、每个 rx 访问器都必须出现在语言参考里，
    /// P2 预留能力也必须列出，否则用户/模型按文档写出来的代码会与实现不一致。
    #[test]
    fn doc_covers_all_functions() {
        let doc = include_str!("../../docs/pipeline-language.md");
        for spec in FUNCTIONS {
            assert!(
                doc.contains(&format!("`{}`", spec.name)),
                "docs/pipeline-language.md 缺少函数: {}",
                spec.name
            );
        }
        for (name, _) in RESERVED {
            assert!(
                doc.contains(name),
                "docs/pipeline-language.md 缺少 P2 预留: {}",
                name
            );
        }
        for accessor in RX_ACCESSORS {
            assert!(
                doc.contains(accessor),
                "docs/pipeline-language.md 缺少接收帧访问器: {}",
                accessor
            );
        }
    }

    /// 英文版语言参考同样不得漂移：非中文界面内嵌与官网英文站都使用这份文档。
    #[test]
    fn doc_file_en_covers_all_functions() {
        let doc = include_str!("../../docs/pipeline-language.en.md");
        for spec in FUNCTIONS {
            assert!(
                doc.contains(&format!("`{}`", spec.name)),
                "docs/pipeline-language.en.md 缺少函数: {}",
                spec.name
            );
        }
        for (name, _) in RESERVED {
            assert!(
                doc.contains(name),
                "docs/pipeline-language.en.md 缺少 P2 预留: {}",
                name
            );
        }
        for accessor in RX_ACCESSORS {
            assert!(
                doc.contains(accessor),
                "docs/pipeline-language.en.md 缺少接收帧访问器: {}",
                accessor
            );
        }
    }

    /// 版本标注守卫：每个已实现函数的文档条目必须带「（vX.Y.Z 起）」，
    /// 否则用户无法判断该能力从哪个版本开始可用。
    #[test]
    fn doc_entries_declare_since_version() {
        let doc = include_str!("../../docs/pipeline-language.md");
        let lines: Vec<&str> = doc.lines().collect();
        for spec in FUNCTIONS {
            let bullet = format!("- `{}`", spec.name);
            let table_row = format!("| `{}` |", spec.name);
            let Some(index) = lines
                .iter()
                .position(|line| line.contains(&bullet) || line.contains(&table_row))
            else {
                panic!("docs/pipeline-language.md 缺少函数条目: {}", spec.name);
            };
            // 条目说明可能跨行（续行缩进），一起看
            let mut block = String::from(lines[index]);
            for next in &lines[index + 1..] {
                if next.starts_with("  ") && !next.trim_start().starts_with("- ") {
                    block.push_str(next);
                } else {
                    break;
                }
            }
            assert!(
                block.contains("（v") && block.contains(" 起）"),
                "函数 {} 的文档条目缺少起始版本标注（形如「（v1.6.0 起）」）",
                spec.name
            );
        }
    }

    /// 站点守卫：中文站页必须存在并引用主文档。
    ///
    /// 应用内「在官网查看」对中文直接打开 `/zh/pipeline-language`，
    /// 缺这一页就是 404；用 include 而不是复制正文，避免两份内容漂移。
    #[test]
    fn zh_site_page_links_master_doc() {
        let zh = include_str!("../../docs/zh/pipeline-language.md");
        assert!(
            zh.contains("@include: ../pipeline-language.md"),
            "docs/zh/pipeline-language.md 应当引用主文档"
        );
    }

    /// 筛选语义：分类单选、标签并集、二者与搜索词取交集。
    #[test]
    fn filter_uses_tag_union() {
        // 单个标签
        assert!(matches_filter("sm4_decrypt", &[Tag::Decrypt]));
        assert!(!matches_filter("sm4_encrypt", &[Tag::Decrypt]));
        // 多标签取并集
        let union = [Tag::Decrypt, Tag::Checksum];
        assert!(matches_filter("crc32", &union));
        assert!(matches_filter("aes_decrypt", &union));
        assert!(!matches_filter("trim", &union));
        // 不选标签时全部通过
        assert!(matches_filter("trim", &[]));
    }

    /// UI 提示用的签名：无参函数不带占位，可选参数以 `?` 结尾，
    /// 加密类净化参数名（取前 4 个 + …）。
    #[test]
    fn signature_reflects_arity() {
        let find = |name: &str| {
            FUNCTIONS
                .iter()
                .find(|spec| spec.name == name)
                .unwrap_or_else(|| panic!("缺少函数: {}", name))
        };
        assert_eq!(find("now").signature(), "now()");
        assert_eq!(find("trim").signature(), "trim(arg1?)");
        assert_eq!(find("md5").signature(), "md5(arg1?)");
        assert_eq!(find("substr").signature(), "substr(arg1, arg2, arg3?)");
        assert_eq!(find("hmac_sha256").signature(), "hmac_sha256(arg1, arg2)");
        assert_eq!(
            find("sm4_decrypt").signature(),
            "sm4_decrypt(key?, mode?, padding?, iv?, …)"
        );
    }

    /// 英文说明守卫：每个已实现函数都有一条非空英文说明
    #[test]
    fn doc_en_covers_all_functions() {
        for spec in FUNCTIONS {
            let en = doc_en(spec.name);
            assert!(en.is_some(), "缺少英文说明: {}", spec.name);
            assert!(
                !en.unwrap().trim().is_empty(),
                "英文说明为空: {}",
                spec.name
            );
        }
    }
}
