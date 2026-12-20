// 管道语言回归用例（与 plans/test-cases-pipeline.md 一一对应）
//
// 期望值全部来自实现实际输出，并尽量与公开标准向量（GB/T 32907、FIPS-197、
// RFC 4231 等）对齐；改动求值/编解码/加解密后这里会立刻报警。

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Local, TimeZone, Utc};

use crate::pipeline::{eval, parse};

/// 固定接收时刻：2025-01-01 00:00:00 UTC
const RX_AT: i64 = 1_735_689_600;

fn unhex(text: &str) -> Vec<u8> {
    let cleaned: String = text.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    cleaned
        .as_bytes()
        .chunks(2)
        .filter_map(|pair| {
            let s = std::str::from_utf8(pair).ok()?;
            u8::from_str_radix(s, 16).ok()
        })
        .collect()
}

/// 跑一组步骤：语法/校验失败返回「编译失败/校验失败」，运行失败返回「运行失败」
fn run(rx: &[u8], steps: &[&str]) -> String {
    let steps: Vec<String> = steps.iter().map(|s| s.to_string()).collect();
    let program = match parse::parse_program(&steps) {
        Ok(program) => program,
        Err(error) => {
            return format!(
                "编译失败(第{}步第{}列): {}",
                error.step, error.column, error.message
            );
        }
    };
    if let Err(error) = parse::validate(&program) {
        return format!(
            "校验失败(第{}步第{}列): {}",
            error.step, error.column, error.message
        );
    }
    let keys: HashMap<String, Arc<str>> = HashMap::new();
    let at: DateTime<Utc> = DateTime::from_timestamp(RX_AT, 0).expect("固定时间");
    let input = eval::EvalInput {
        rx,
        at,
        main: None,
        keys: &keys,
    };
    match eval::run(&program, &input) {
        Ok(output) => output.value.to_text(),
        Err(failure) => format!("运行失败: {}", failure.describe()),
    }
}

#[track_caller]
fn assert_case(label: &str, rx: &[u8], steps: &[&str], expected: &str) {
    let actual = run(rx, steps);
    assert_eq!(actual, expected, "用例 {} 输出不符", label);
}

#[track_caller]
fn assert_error(label: &str, rx: &[u8], steps: &[&str], needle: &str) {
    let actual = run(rx, steps);
    assert!(
        actual.contains("失败") && actual.contains(needle),
        "用例 {} 期望包含「{}」的失败，实际: {}",
        label,
        needle,
        actual
    );
}

const SM4_KEY: &str = "0123456789abcdeffedcba9876543210";
const SM4_IV: &str = "000102030405060708090a0b0c0d0e0f";
const AES128_KEY: &str = "000102030405060708090a0b0c0d0e0f";
const AES192_KEY: &str = "000102030405060708090a0b0c0d0e0f1011121314151617";
const AES256_KEY: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
const AES_IV: &str = "0f0e0d0c0b0a09080706050403020100";
const DES3_KEY: &str = "0123456789abcdeffedcba98765432100123456789abcdef";
const DES3_IV: &str = "1234567890abcdef";
const CHACHA_KEY: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
const CHACHA_NONCE: &str = "000000000000004a00000000";

/// 「复制即用」用例：输入是**加密后的 Base64 文本**，步骤里内联 base64_decode，
/// 与 plans/test-cases-pipeline.md 的粘贴表一一对应。
#[test]
fn text_decrypt_cases() {
    assert_case(
        "paste_sm4_ecb",
        b"K1r5fLnT9GIXyVnbHbzYGQ==",
        &[&format!(
            "sm4_decrypt(base64_decode(self), key: hex_decode(\"{}\"), mode: \"ecb\", padding: \"pkcs7\")",
            SM4_KEY
        )],
        "Hello SM4!",
    );
    assert_case(
        "paste_sm4_cbc",
        b"69nV/6zcf7ywm5F8JciI8Q==",
        &[&format!(
            "sm4_decrypt(base64_decode(self), key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
            SM4_KEY, SM4_IV
        )],
        "Hello SM4 CBC",
    );
    assert_case(
        "paste_sm4_ctr",
        b"Tv3wDVKGO+AerbTWsw==",
        &[&format!(
            "sm4_decrypt(base64_decode(self), key: hex_decode(\"{}\"), mode: \"ctr\", iv_hex: \"{}\")",
            SM4_KEY, SM4_IV
        )],
        "Hello SM4 CTR",
    );
    assert_case(
        "paste_sm4_gcm",
        b"4mGklzhLcJs0FuwqJiGq5fnkR2+MsYxHDWhpsFY=",
        &[&format!(
            "sm4_decrypt(base64_decode(self), key: hex_decode(\"{}\"), mode: \"gcm\", iv_hex: \"{}\", aad_hex: \"aabbcc\")",
            SM4_KEY, SM4_IV
        )],
        "Hello SM4 GCM",
    );
    assert_case(
        "paste_aes128_cbc",
        b"q8Wb5cknPL1R6w+5TxGlQQ==",
        &[&format!(
            "aes_decrypt(base64_decode(self), key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
            AES128_KEY, AES_IV
        )],
        "Hello AES CBC",
    );
    assert_case(
        "paste_aes256_gcm",
        b"87X+bWIvFH6PSMaN952w3t1zunLB7MSIjC1QZqlKnXIx",
        &[&format!(
            "aes_decrypt(base64_decode(self), key: hex_decode(\"{}\"), mode: \"gcm\", iv_hex: \"{}\", aad_hex: \"aabbcc\")",
            AES256_KEY, AES_IV
        )],
        "Hello AES-256 GCM",
    );
    assert_case(
        "paste_des3_cbc",
        b"+ftiY1AzvoapkFKsc9hiAQ==",
        &[&format!(
            "des3_decrypt(base64_decode(self), key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
            DES3_KEY, DES3_IV
        )],
        "Hello 3DES",
    );
    assert_case(
        "paste_chacha20",
        b"52ByLNSAdiHgcfLhWCQ=",
        &[&format!(
            "chacha20_decrypt(base64_decode(self), key: hex_decode(\"{}\"), nonce_hex: \"{}\")",
            CHACHA_KEY, CHACHA_NONCE
        )],
        "Hello ChaCha20",
    );
    assert_case(
        "paste_chacha20_poly1305",
        b"aio9ny87iY5DpxZciFbS00XoZgXjSgsPBeGUA6p4",
        &[&format!(
            "chacha20_poly1305_decrypt(base64_decode(self), key: hex_decode(\"{}\"), nonce_hex: \"{}\", aad_hex: \"aabbcc\")",
            CHACHA_KEY, CHACHA_NONCE
        )],
        "Hello Poly1305",
    );
}

#[test]
fn codec_cases() {
    assert_case("hex_encode", b"Hello", &["hex_encode(self)"], "48656C6C6F");
    assert_case(
        "hex_encode_lower",
        b"Hello",
        &["hex_encode(self, false)"],
        "48656c6c6f",
    );
    assert_case(
        "hex_decode",
        b"48 65 6c 6c 6f",
        &["hex_decode(self)"],
        "Hello",
    );
    assert_case(
        "base64_encode",
        b"Hello",
        &["base64_encode(self)"],
        "SGVsbG8=",
    );
    assert_case(
        "base64_encode_url",
        b"\xfb\xff",
        &["base64_encode(self, \"url\")"],
        "-_8=",
    );
    assert_case(
        "base64_decode",
        b"SGVsbG8=",
        &["base64_decode(self)"],
        "Hello",
    );
    assert_case(
        "url_encode",
        "a b+c/中".as_bytes(),
        &["url_encode(self)"],
        "a%20b%2Bc%2F%E4%B8%AD",
    );
    assert_case(
        "url_decode",
        b"a%20b%2Bc%2F%E4%B8%AD",
        &["url_decode(self)"],
        "a b+c/中",
    );
    assert_case(
        "bcd_encode_low_first",
        b"20250101",
        &["bcd_encode(self, true)", "hex_encode(self, false)"],
        "02521010",
    );
    assert_case(
        "bcd_decode_low_first",
        &[0x20, 0x25, 0x01, 0x01],
        &["bcd_decode(self, true)"],
        "02521010",
    );
    assert_case(
        "gzip_roundtrip",
        b"hello gzip",
        &["gzip_encode(self)", "gzip_decode(self)"],
        "hello gzip",
    );
    assert_case(
        "unescape_c",
        b"\\x41\\x42\\r\\n",
        &["unescape_c(self)"],
        "AB\r\n",
    );
    assert_case(
        "decode_charset_gbk",
        &[0xD6, 0xD0],
        &["decode_charset(self, \"gbk\")"],
        "中",
    );
    assert_case(
        "encode_charset_gbk",
        "中".as_bytes(),
        &["encode_charset(self, \"gbk\")", "hex_encode(self, false)"],
        "d6d0",
    );
    let jwt = run(
        b"eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4ifQ.sig",
        &["jwt_decode(self)"],
    );
    for needle in ["HS256", "JWT", "1234567890", "John"] {
        assert!(jwt.contains(needle), "jwt_decode 缺少 {}: {}", needle, jwt);
    }
}

#[test]
fn digest_cases() {
    assert_case(
        "md5",
        b"abc",
        &["md5(self)"],
        "900150983cd24fb0d6963f7d28e17f72",
    );
    assert_case(
        "sha1",
        b"abc",
        &["sha1(self)"],
        "a9993e364706816aba3e25717850c26c9cd0d89d",
    );
    assert_case(
        "sha256",
        b"abc",
        &["sha256(self)"],
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    );
    assert_case(
        "sha512",
        b"abc",
        &["sha512(self)"],
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
    );
    assert_case(
        "sm3",
        b"abc",
        &["sm3(self)"],
        "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0",
    );
    assert_case("crc32", b"123456789", &["crc32(self)"], "cbf43926");
    assert_case(
        "crc16_modbus",
        b"123456789",
        &["crc16_modbus(self)"],
        "4b37",
    );
    assert_case("crc16_ccitt", b"123456789", &["crc16_ccitt(self)"], "29b1");
    assert_case("xor_sum", b"123456789", &["xor_sum(self)"], "31");
    assert_case("sum8", b"123456789", &["sum8(self)"], "dd");
    assert_case(
        "lrc_modbus",
        &[0x01, 0x03, 0x00, 0x00, 0x00, 0x0A],
        &["lrc(self)"],
        "f2",
    );
    assert_case(
        "hmac_sha256",
        b"data",
        &["hmac_sha256(\"key\", self)"],
        "5031fe3d989c6d1537a013fa6e739da23463fdaec3b70137d828e36ace221bd0",
    );
}

#[test]
fn sm4_cases() {
    // GB/T 32907 标准向量
    assert_case(
        "sm4_ecb_none",
        &[
            0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54,
            0x32, 0x10,
        ],
        &[
            &format!(
                "sm4_encrypt(key: hex_decode(\"{}\"), mode: \"ecb\", padding: \"none\")",
                SM4_KEY
            ),
            "hex_encode(self, false)",
        ],
        "681edf34d206965e86b3e94f536e4246",
    );

    let ecb = run(
        b"Hello SM4!",
        &[
            &format!(
                "sm4_encrypt(key: hex_decode(\"{}\"), mode: \"ecb\", padding: \"pkcs7\")",
                SM4_KEY
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(ecb, "2b5af97cb9d3f46217c959db1dbcd819", "sm4 ecb pkcs7");
    assert_case(
        "sm4_ecb_roundtrip",
        &unhex(&ecb),
        &[&format!(
            "sm4_decrypt(key: hex_decode(\"{}\"), mode: \"ecb\", padding: \"pkcs7\")",
            SM4_KEY
        )],
        "Hello SM4!",
    );

    let cbc = run(
        b"Hello SM4 CBC",
        &[
            &format!(
                "sm4_encrypt(key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
                SM4_KEY, SM4_IV
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(cbc, "ebd9d5ffacdc7fbcb09b917c25c888f1", "sm4 cbc pkcs7");
    assert_case(
        "sm4_cbc_roundtrip",
        &unhex(&cbc),
        &[&format!(
            "sm4_decrypt(key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
            SM4_KEY, SM4_IV
        )],
        "Hello SM4 CBC",
    );

    assert_case(
        "sm4_ctr",
        b"Hello SM4 CTR",
        &[
            &format!(
                "sm4_encrypt(key: hex_decode(\"{}\"), mode: \"ctr\", iv_hex: \"{}\")",
                SM4_KEY, SM4_IV
            ),
            "hex_encode(self, false)",
        ],
        "4efdf00d52863be01eadb4d6b3",
    );

    let gcm = run(
        b"Hello SM4 GCM",
        &[
            &format!(
                "sm4_encrypt(key: hex_decode(\"{}\"), mode: \"gcm\", iv_hex: \"{}\", aad_hex: \"aabbcc\")",
                SM4_KEY, SM4_IV
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(
        gcm, "e261a497384b709b3416ec2a2621aae5f9e4476f8cb18c470d6869b056",
        "sm4 gcm（密文 + 16 字节 tag）"
    );
    assert_case(
        "sm4_gcm_roundtrip",
        &unhex(&gcm),
        &[&format!(
            "sm4_decrypt(key: hex_decode(\"{}\"), mode: \"gcm\", iv_hex: \"{}\", aad_hex: \"aabbcc\")",
            SM4_KEY, SM4_IV
        )],
        "Hello SM4 GCM",
    );
}

#[test]
fn aes_cases() {
    let block = [
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff,
    ];
    // FIPS-197 附录 C 向量
    assert_case(
        "aes128_ecb_none",
        &block,
        &[
            &format!(
                "aes_encrypt(key: hex_decode(\"{}\"), mode: \"ecb\", padding: \"none\")",
                AES128_KEY
            ),
            "hex_encode(self, false)",
        ],
        "69c4e0d86a7b0430d8cdb78070b4c55a",
    );
    assert_case(
        "aes192_ecb_none",
        &block,
        &[
            &format!(
                "aes_encrypt(key: hex_decode(\"{}\"), mode: \"ecb\", padding: \"none\")",
                AES192_KEY
            ),
            "hex_encode(self, false)",
        ],
        "dda97ca4864cdfe06eaf70a0ec0d7191",
    );
    assert_case(
        "aes256_ecb_none",
        &block,
        &[
            &format!(
                "aes_encrypt(key: hex_decode(\"{}\"), mode: \"ecb\", padding: \"none\")",
                AES256_KEY
            ),
            "hex_encode(self, false)",
        ],
        "8ea2b7ca516745bfeafc49904b496089",
    );

    let cbc = run(
        b"Hello AES CBC",
        &[
            &format!(
                "aes_encrypt(key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
                AES128_KEY, AES_IV
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(cbc, "abc59be5c9273cbd51eb0fb94f11a541", "aes128 cbc pkcs7");
    assert_case(
        "aes128_cbc_roundtrip",
        &unhex(&cbc),
        &[&format!(
            "aes_decrypt(key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
            AES128_KEY, AES_IV
        )],
        "Hello AES CBC",
    );

    let gcm = run(
        b"Hello AES-256 GCM",
        &[
            &format!(
                "aes_encrypt(key: hex_decode(\"{}\"), mode: \"gcm\", iv_hex: \"{}\", aad_hex: \"aabbcc\")",
                AES256_KEY, AES_IV
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(
        gcm, "f3b5fe6d622f147e8f48c68df79db0dedd73ba72c1ecc4888c2d5066a94a9d7231",
        "aes256 gcm"
    );
    assert_case(
        "aes256_gcm_roundtrip",
        &unhex(&gcm),
        &[&format!(
            "aes_decrypt(key: hex_decode(\"{}\"), mode: \"gcm\", iv_hex: \"{}\", aad_hex: \"aabbcc\")",
            AES256_KEY, AES_IV
        )],
        "Hello AES-256 GCM",
    );
}

#[test]
fn stream_and_derive_cases() {
    let des3 = run(
        b"Hello 3DES",
        &[
            &format!(
                "des3_encrypt(key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
                DES3_KEY, DES3_IV
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(des3, "f9fb62635033be86a99052ac73d86201", "3des cbc pkcs7");
    assert_case(
        "des3_cbc_roundtrip",
        &unhex(&des3),
        &[&format!(
            "des3_decrypt(key: hex_decode(\"{}\"), mode: \"cbc\", iv_hex: \"{}\")",
            DES3_KEY, DES3_IV
        )],
        "Hello 3DES",
    );

    let chacha = run(
        b"Hello ChaCha20",
        &[
            &format!(
                "chacha20_encrypt(key: hex_decode(\"{}\"), nonce_hex: \"{}\")",
                CHACHA_KEY, CHACHA_NONCE
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(chacha, "e760722cd4807621e071f2e15824", "chacha20");
    assert_case(
        "chacha20_roundtrip",
        &unhex(&chacha),
        &[&format!(
            "chacha20_decrypt(key: hex_decode(\"{}\"), nonce_hex: \"{}\")",
            CHACHA_KEY, CHACHA_NONCE
        )],
        "Hello ChaCha20",
    );

    let poly = run(
        b"Hello Poly1305",
        &[
            &format!(
                "chacha20_poly1305_encrypt(key: hex_decode(\"{}\"), nonce_hex: \"{}\", aad_hex: \"aabbcc\")",
                CHACHA_KEY, CHACHA_NONCE
            ),
            "hex_encode(self, false)",
        ],
    );
    assert_eq!(
        poly, "6a2a3d9f2f3b898e43a7165c8856d2d345e86605e34a0b0f05e19403aa78",
        "chacha20-poly1305"
    );
    assert_case(
        "chacha20_poly1305_roundtrip",
        &unhex(&poly),
        &[&format!(
            "chacha20_poly1305_decrypt(key: hex_decode(\"{}\"), nonce_hex: \"{}\", aad_hex: \"aabbcc\")",
            CHACHA_KEY, CHACHA_NONCE
        )],
        "Hello Poly1305",
    );

    assert_case(
        "derive_key",
        b"",
        &[
            "derive_key(\"sha256\", \"secret\", 16)",
            "hex_encode(self, false)",
        ],
        "2bb80d537b1da3e38bd30361aa855686",
    );
}

#[test]
fn string_numeric_binary_cases() {
    assert_case(
        "split_join",
        b"a,b,c",
        &["split(self, \",\")", "join(self, \"-\")"],
        "a-b-c",
    );
    assert_case("substr", b"abcdef", &["substr(self, 1, 3)"], "bcd");
    assert_case(
        "replace",
        b"hello",
        &["replace(self, \"l\", \"L\")"],
        "heLLo",
    );
    assert_case("trim", b"  hi  ", &["trim(self)"], "hi");
    assert_case(
        "upper_lower",
        b"AbC",
        &["lower(self)", "upper(self)"],
        "ABC",
    );
    assert_case(
        "regex_match",
        b"abc123",
        &["regex_match(self, \"\\\\d+\")"],
        "1",
    );
    assert_case(
        "regex_capture",
        b"v1.2.3",
        &["regex_capture(self, \"v(\\\\d+\\\\.\\\\d+\\\\.\\\\d+)\")"],
        "1.2.3",
    );
    assert_case("format", b"x", &["format(\"t={}\", 12)"], "t=12");
    assert_case("pad", b"7", &["pad(self, 3, \"0\")"], "700");
    assert_case("int_hex", b"ff", &["int(self, 16)"], "255");
    assert_case("to_hex", b"", &["to_hex(255)"], "FF");
    assert_case("round", b"", &["round(3.6)"], "4");
    assert_case("scale", b"", &["scale(10, 0.1, 0)"], "1");
    assert_case(
        "u16be",
        &[0x01, 0x03, 0x00, 0x1F],
        &["u16be(self, 2)"],
        "31",
    );
    assert_case(
        "u32le",
        &[0x78, 0x56, 0x34, 0x12],
        &["u32le(self, 0)"],
        "305419896",
    );
    assert_case("bit", &[0x08], &["bit(self, 3)"], "1");
    assert_case("bits", b"", &["bits(11, 1, 2)"], "1");
    assert_case("rx_u16be", &[0x00, 0x1F], &["rx.u16be(0)"], "31");
}

#[test]
fn json_cases() {
    assert_case(
        "json_get",
        br#"{"data":{"temp":25.5}}"#,
        &["json_parse(self)", "get(\"/data/temp\")"],
        "25.5",
    );
    assert_case(
        "json_set",
        br#"{"data":{"temp":25.5}}"#,
        &["json_parse(self)", "set(\"/gap\", 5)", "json_stringify()"],
        "{\"data\":{\"temp\":25.5},\"gap\":5.0}",
    );
    assert_case(
        "json_has",
        br#"{"data":{"temp":25.5}}"#,
        &["json_parse(self)", "has(\"/data\")"],
        "1",
    );
}

#[test]
fn time_cases() {
    assert_case("fmt_delta", b"", &["fmt_delta(65, 0)"], "1m 5s");

    // parse_time / time_format 按本地时区解析与格式化，期望值用 chrono 现算，
    // 这样在任何时区的机器上都能通过。
    let local = Local
        .with_ymd_and_hms(2025, 1, 1, 0, 0, 0)
        .single()
        .expect("本地时间构造");
    let expected_minutes = (local.timestamp() - RX_AT) / 60;
    assert_case(
        "time_minutes_between",
        b"",
        &[
            "minutes_between(parse_time(\"2025-01-01 00:00:00\", \"%Y-%m-%d %H:%M:%S\"), rx.received_at)",
        ],
        &expected_minutes.to_string(),
    );

    let expected_text = Local
        .timestamp_opt(RX_AT, 0)
        .single()
        .expect("本地时间格式化")
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();
    assert_case(
        "time_format",
        b"",
        &["time_format(1735689600, \"%Y-%m-%d %H:%M:%S\")"],
        &expected_text,
    );
}

#[test]
fn error_cases() {
    crate::i18n::pin_zh();
    assert_error("unknown_function", b"x", &["nope()"], "未知函数");
    assert_error("too_many_args", b"x", &["trim(1, 2)"], "参数个数");
    assert_error(
        "capability",
        b"0123456789abcdef",
        &[&format!(
            "sm4_decrypt(key: hex_decode(\"{}\"), mode: \"ctr\", padding: \"pkcs7\")",
            SM4_KEY
        )],
        "padding",
    );
    assert_error(
        "missing_key",
        b"0123456789abcdef",
        &["sm4_decrypt(key: hex_decode(secret.missing), mode: \"ecb\", padding: \"none\")"],
        "密钥",
    );
    assert_error(
        "json_path",
        br#"{"a":1}"#,
        &["json_parse(self)", "get(\"/nope\")"],
        "JSON 路径",
    );
}

/// 官网「上手与配方」页（docs/pipeline-cookbook.md）里的示例逐条回归。
/// 文档里出现的输入与期望输出必须与这里完全一致，避免示例跑不通。
#[test]
fn cookbook_cases() {
    // 1. Base64 → JSON → 取字段 → 数值
    assert_case(
        "cookbook_base64_json",
        b"eyJkZXZpY2VJZCI6IlNOLTAwMDEiLCJkYXRhIjp7InRlbXAiOjI1LjV9fQ==",
        &[
            "base64_decode",
            "json_parse",
            "get(\"/data/temp\")",
            "float(self)",
        ],
        "25.5",
    );

    // 2. 二进制帧：大端长度 + 切片
    assert_case(
        "cookbook_binary_frame",
        &unhex("000548656c6c6f"),
        &[
            "let frame = self",
            "let len = int(u16be(frame, 0))",
            "text_of(slice(frame, 2, 2 + len))",
        ],
        "Hello",
    );

    // 3. CRC16/MODBUS：标准向量 "123456789" -> 0x4b37
    assert_case(
        "cookbook_crc16",
        &unhex("313233343536373839"),
        &["crc16_modbus"],
        "4b37",
    );

    // 4. AES-128-CBC + PKCS7 解密（密文由 .NET Aes 生成）
    assert_case(
        "cookbook_aes_cbc",
        b"DYWqPAMQHEk7O2nSn7yGTQ==",
        &[
            "base64_decode",
            "aes_decrypt(key: hex_decode(\"000102030405060708090a0b0c0d0e0f\"), mode: \"cbc\", iv_hex: \"101112131415161718191a1b1c1d1e1f\", padding: \"pkcs7\")",
        ],
        "hello pipeline!",
    );

    // 5. 毫秒时间戳归一化为秒
    assert_case(
        "cookbook_timestamp",
        br#"{"timestamp":1797504000000}"#,
        &["json_parse", "get(\"/timestamp\")", "self / 1000"],
        "1797504000",
    );

    // 6. 正则提取字段
    assert_case(
        "cookbook_regex",
        b"temp=25.5 hum=61.2",
        &["regex_capture(self, \"temp=([0-9.]+)\")", "float(self)"],
        "25.5",
    );

    // 7. 缺字段兜底
    assert_case(
        "cookbook_missing_field",
        br#"{"a":1}"#,
        &["json_parse", "if(has(\"/b\"), get(\"/b\"), 0)"],
        "0",
    );

    // 8. JSON 重排
    assert_case(
        "cookbook_json_reshape",
        br#"{"temp":25.5}"#,
        &[
            "json_parse",
            "set(\"/value\", get(\"/temp\"))",
            "json_stringify",
        ],
        r#"{"temp":25.5,"value":25.5}"#,
    );

    // 9. 双层信封：SM3 派生 Kout，再解内外两层 SM4-CBC
    let envelope = r#"{"cipher":"k6a9QWMeD+vaUy2gVD+3ejZaBxo2nA8gT5bPzsElyMHifQJLJjlBlVxmO+SwGWHmTv2n881gZBEbMCwdvzoky7leR9wSbIMk+g36SX5YIDuT+tJR/edD0Ec55zpb4fsL6IlxFeZbmlD+mckTj/MrecwfUt2GOffH3j4/uX3BvwEdaSESJ2/Irn0UVZ3XRSabpXSBDgFiYlseBaEVtbrdH0UrR3b1/adU1Z8IyHsbqv9PMt2LcImtKTq8LiTS4Wt0o/HYhdZWHi6Q3S3AW9KSyqJ0GthYldZwTJQDenYk4TbKbbM6QsGMtjlzAgDF/rRDTzNx09Ihk6J33u8/N0eZ/FhaJokmKPlC85l1eKDOHvSe4ywDCe+cFyLvpnfvJdLXVeRWSvGqDwQS7lbH3gwIaQ==","factor":"b5b442d744a2a2ce8262637b0389b244"}"#;
    assert_case(
        "cookbook_double_envelope",
        envelope.as_bytes(),
        &[
            "json_parse",
            "let c2 = base64_decode(get(\"/cipher\"))",
            "let f = text_of(get(\"/factor\"))",
            "let kout = slice(hex_decode(sm3(hex_decode(\"85c85f483cdade5394da2cdb756241ec\") + hex_decode(f))), 0, 16)",
            "let c1 = sm4_decrypt(c2, key: kout, mode: \"cbc\", iv_hex: \"00000000000000000000000000000000\", padding: \"pkcs7\")",
            "sm4_decrypt(c1, key: hex_decode(\"b0142795d3e7f2f58d54ed2bd1ea4e93\"), mode: \"cbc\", iv_hex: \"00000000000000000000000000000000\", padding: \"pkcs7\")",
        ],
        r#"{"timestamp":1797504000000,"messageId":"1fb34f59-aa37-4546-8c74-c8d2c77fac76","deviceId":"370000","data":[{"orderId":"ORD202612170001","droneId":"DRONE-370000-0001","longitude":117.000923,"latitude":36.675807,"height":120.5,"ifRegistration":"未知","registrationId":""}]}"#,
    );
}

/// 图表纵轴示例（docs/pipeline-cookbook.md「给 JSON 报文字段画曲线」）：
/// `float(json_parse["a"])` 对 `{"a":67}` 取到 67 —— 图表对话框生成的正是这个写法。
#[test]
fn cookbook_chart_json_field() {
    let expr =
        super::store::compile_chart_expr(r#"float(json_parse["a"])"#).expect("图表表达式应可编译");
    let keys: HashMap<String, Arc<str>> = HashMap::new();
    let at: DateTime<Utc> = DateTime::from_timestamp(RX_AT, 0).expect("固定时间");
    let input = eval::EvalInput {
        rx: br#"{"a":67}"#,
        at,
        main: None,
        keys: &keys,
    };
    let value = eval::eval_standalone(&expr, &input).expect("应能取到字段");
    assert_eq!(value.to_number().unwrap(), 67.0);
}

/// 官网上「常见报错」一节的真实报错文案（同样来自实现输出）
#[test]
fn cookbook_errors() {
    crate::i18n::pin_zh();
    assert_error(
        "cookbook_error_padding",
        b"AAAAAAAAAAAAAAAAAAAAAA==",
        &[
            "aes_decrypt(base64_decode(self), key: hex_decode(\"000102030405060708090a0b0c0d0e0f\"), mode: \"cbc\", iv_hex: \"101112131415161718191a1b1c1d1e1f\", padding: \"pkcs7\")",
        ],
        "填充非法",
    );
    assert_error(
        "cookbook_error_key_len",
        b"0123456789abcdef",
        &[
            "sm4_decrypt(key: hex_decode(\"000102030405060708090a0b0c0d0e0f0011223344556677\"), mode: \"ecb\", padding: \"pkcs7\")",
        ],
        "密钥长度不符",
    );
    assert_error(
        "cookbook_error_json_path",
        br#"{"a":1}"#,
        &["json_parse", "get(\"/nope\")"],
        "JSON 路径",
    );
}
