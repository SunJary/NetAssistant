// 算法能力表（单一事实源）
//
// 规划 §「算法能力表」：算法 × 模式 × 填充是笛卡尔积，不能把 84 种组合穷举进
// 解析器与 UI。这里用一张静态表收口：解析期按表校验、UI 按表渲染、文档按表生成。
// 加算法 = 加一行能力表 + 一个实现。

use crate::i18n::tr;

/// 对称/摘要算法
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algo {
    Sm4,
    Aes,
    Des3,
    ChaCha20,
    ChaCha20Poly1305,
}

/// 分组模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Ecb,
    Cbc,
    Ctr,
    Cfb,
    Ofb,
    Gcm,
}

/// 填充方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pad {
    Pkcs7,
    Zero,
    None,
}

/// 能力档位（规划「分层承诺」）
#[allow(dead_code)] // P2 仅用于文档标注，不参与运行期
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    P0,
    P1,
    P2,
}

/// 一种算法的合法组合与密钥长度约束
///
/// `tier/key_lens/modes/pads` 供文档生成与 UI 表单渲染使用，运行期只查表校验。
#[allow(dead_code)]
pub struct AlgoCaps {
    pub algo: Algo,
    pub tier: Tier,
    /// 允许的密钥字节长度
    pub key_lens: &'static [usize],
    /// 允许的分组模式；流密码为空
    pub modes: &'static [Mode],
    /// 允许的填充；AEAD/流密码为空
    pub pads: &'static [Pad],
}

const SM4_CAPS: AlgoCaps = AlgoCaps {
    algo: Algo::Sm4,
    tier: Tier::P0,
    key_lens: &[16],
    modes: &[
        Mode::Ecb,
        Mode::Cbc,
        Mode::Ctr,
        Mode::Cfb,
        Mode::Ofb,
        Mode::Gcm,
    ],
    pads: &[Pad::Pkcs7, Pad::Zero, Pad::None],
};

const AES_CAPS: AlgoCaps = AlgoCaps {
    algo: Algo::Aes,
    tier: Tier::P0,
    key_lens: &[16, 24, 32],
    modes: &[
        Mode::Ecb,
        Mode::Cbc,
        Mode::Ctr,
        Mode::Cfb,
        Mode::Ofb,
        Mode::Gcm,
    ],
    pads: &[Pad::Pkcs7, Pad::Zero, Pad::None],
};

const DES3_CAPS: AlgoCaps = AlgoCaps {
    algo: Algo::Des3,
    tier: Tier::P1,
    key_lens: &[24],
    modes: &[Mode::Ecb, Mode::Cbc],
    pads: &[Pad::Pkcs7, Pad::Zero, Pad::None],
};

const CHACHA20_CAPS: AlgoCaps = AlgoCaps {
    algo: Algo::ChaCha20,
    tier: Tier::P1,
    key_lens: &[32],
    modes: &[],
    pads: &[],
};

const CHACHA20_POLY1305_CAPS: AlgoCaps = AlgoCaps {
    algo: Algo::ChaCha20Poly1305,
    tier: Tier::P1,
    key_lens: &[32],
    modes: &[],
    pads: &[],
};

/// 算法 → 能力表
pub fn capabilities(algo: Algo) -> &'static AlgoCaps {
    match algo {
        Algo::Sm4 => &SM4_CAPS,
        Algo::Aes => &AES_CAPS,
        Algo::Des3 => &DES3_CAPS,
        Algo::ChaCha20 => &CHACHA20_CAPS,
        Algo::ChaCha20Poly1305 => &CHACHA20_POLY1305_CAPS,
    }
}

/// 算法名（小写，写在管道步骤里）
pub fn algo_name(algo: Algo) -> &'static str {
    match algo {
        Algo::Sm4 => "sm4",
        Algo::Aes => "aes",
        Algo::Des3 => "des3",
        Algo::ChaCha20 => "chacha20",
        Algo::ChaCha20Poly1305 => "chacha20_poly1305",
    }
}

pub fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Ecb => "ecb",
        Mode::Cbc => "cbc",
        Mode::Ctr => "ctr",
        Mode::Cfb => "cfb",
        Mode::Ofb => "ofb",
        Mode::Gcm => "gcm",
    }
}

pub fn parse_mode(name: &str) -> Option<Mode> {
    match name.trim().to_ascii_lowercase().as_str() {
        "ecb" => Some(Mode::Ecb),
        "cbc" => Some(Mode::Cbc),
        "ctr" => Some(Mode::Ctr),
        "cfb" => Some(Mode::Cfb),
        "ofb" => Some(Mode::Ofb),
        "gcm" => Some(Mode::Gcm),
        _ => None,
    }
}

pub fn pad_name(pad: Pad) -> &'static str {
    match pad {
        Pad::Pkcs7 => "pkcs7",
        Pad::Zero => "zero",
        Pad::None => "none",
    }
}

pub fn parse_pad(name: &str) -> Option<Pad> {
    match name.trim().to_ascii_lowercase().as_str() {
        "pkcs7" | "pkcs5" => Some(Pad::Pkcs7),
        "zero" => Some(Pad::Zero),
        "none" | "" => Some(Pad::None),
        _ => None,
    }
}

/// 保存期校验：算法/模式/填充是否是可执行组合；返回中文错误。
pub fn validate(algo: Algo, mode: Option<Mode>, pad: Option<Pad>) -> Result<(), String> {
    let caps = capabilities(algo);
    if caps.modes.is_empty() {
        if mode.is_some() {
            return Err(tr(
                "pipeline_error.algo_stream_auth_no_mode",
                &[("name", (algo_name(algo)).to_string())],
            ));
        }
        if pad.is_some() {
            return Err(tr(
                "pipeline_error.algo_no_padding",
                &[("name", (algo_name(algo)).to_string())],
            ));
        }
        return Ok(());
    }
    let mode = mode.ok_or_else(|| {
        tr(
            "pipeline_error.algo_needs_mode",
            &[("name", (algo_name(algo)).to_string())],
        )
    })?;
    if !caps.modes.contains(&mode) {
        return Err(tr(
            "pipeline_error.algo_mode_unsupported",
            &[
                ("algo", (algo_name(algo).to_uppercase()).to_string()),
                ("mode", (mode_name(mode).to_uppercase()).to_string()),
                (
                    "modes",
                    (caps
                        .modes
                        .iter()
                        .map(|m| mode_name(*m))
                        .collect::<Vec<_>>()
                        .join("/"))
                    .to_string(),
                ),
            ],
        ));
    }
    // GCM 是带认证的模式：不允许块填充
    if mode == Mode::Gcm {
        if let Some(pad) = pad {
            if pad != Pad::None {
                return Err(tr(
                    "pipeline_error.algo_gcm_no_padding",
                    &[
                        ("algo", (algo_name(algo).to_uppercase()).to_string()),
                        ("padding", (pad_name(pad)).to_string()),
                    ],
                ));
            }
        }
        return Ok(());
    }
    // 流式模式（CTR/CFB/OFB）按字节异或，不经过分组填充：写了 padding 只会被
    // 静默忽略，这里直接报错，避免"设了填充却没生效"的误判
    if matches!(mode, Mode::Ctr | Mode::Cfb | Mode::Ofb) {
        if let Some(pad) = pad
            && pad != Pad::None
        {
            return Err(tr(
                "pipeline_error.algo_stream_no_padding",
                &[
                    ("algo", (algo_name(algo).to_uppercase()).to_string()),
                    ("mode", (mode_name(mode).to_uppercase()).to_string()),
                ],
            ));
        }
        return Ok(());
    }
    if let Some(pad) = pad {
        if !caps.pads.contains(&pad) {
            return Err(tr(
                "pipeline_error.algo_padding_unsupported",
                &[
                    ("algo", (algo_name(algo).to_uppercase()).to_string()),
                    ("mode", (mode_name(mode).to_uppercase()).to_string()),
                    ("padding", (pad_name(pad)).to_string()),
                ],
            ));
        }
    }
    Ok(())
}

/// 默认模式（用户在步骤里省略 mode 时）：ECB。
pub fn default_mode() -> Mode {
    Mode::Ecb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sm4_capabilities() {
        assert!(validate(Algo::Sm4, Some(Mode::Cbc), Some(Pad::Pkcs7)).is_ok());
        assert!(validate(Algo::Sm4, Some(Mode::Gcm), Some(Pad::Pkcs7)).is_err());
        assert!(validate(Algo::Sm4, Some(Mode::Gcm), None).is_ok());
        assert!(validate(Algo::Sm4, None, None).is_err());
        assert!(validate(Algo::Sm4, Some(Mode::Cbc), Some(Pad::None)).is_ok());
    }

    #[test]
    fn test_stream_cipher_rejects_mode() {
        assert!(validate(Algo::ChaCha20, None, None).is_ok());
        assert!(validate(Algo::ChaCha20, Some(Mode::Cbc), None).is_err());
        assert!(validate(Algo::ChaCha20Poly1305, None, None).is_ok());
    }

    /// CTR/CFB/OFB 不按分组填充，写了 padding 只会被静默忽略，因此必须报错
    #[test]
    fn test_stream_modes_reject_padding() {
        assert!(validate(Algo::Sm4, Some(Mode::Ctr), Some(Pad::Pkcs7)).is_err());
        assert!(validate(Algo::Sm4, Some(Mode::Cfb), Some(Pad::Zero)).is_err());
        assert!(validate(Algo::Aes, Some(Mode::Ofb), Some(Pad::Pkcs7)).is_err());
        assert!(validate(Algo::Sm4, Some(Mode::Ctr), None).is_ok());
        assert!(validate(Algo::Aes, Some(Mode::Ofb), Some(Pad::None)).is_ok());
    }

    #[test]
    fn test_name_roundtrip() {
        assert_eq!(mode_name(Mode::Ofb), "ofb");
        assert_eq!(parse_mode("OFB"), Some(Mode::Ofb));
        assert_eq!(pad_name(Pad::Zero), "zero");
        assert_eq!(parse_pad(""), Some(Pad::None));
    }
}
