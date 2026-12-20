// 哈希与校验（P0/P1）
//
// 摘要复用既有 RustCrypto 依赖；校验复用 `core::checksum` 的算法表，
// 保证工具箱、变量语法、展示管线三处的 CRC/LRC 结果完全一致。

use crate::core::checksum::ChecksumAlgorithm;
use crate::i18n::tr;

/// 计算摘要
pub fn digest(name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    match name {
        "md5" => {
            use md5::Digest as _;
            Ok(md5::Md5::digest(data).to_vec())
        }
        "sha1" => {
            use sha1::Digest as _;
            Ok(sha1::Sha1::digest(data).to_vec())
        }
        "sha256" => {
            use sha2::Digest as _;
            Ok(sha2::Sha256::digest(data).to_vec())
        }
        "sha512" => {
            use sha2::Digest as _;
            Ok(sha2::Sha512::digest(data).to_vec())
        }
        "sm3" => {
            use sm3::Digest as _;
            Ok(sm3::Sm3::digest(data).to_vec())
        }
        other => Err(tr(
            "pipeline_error.unknown_digest_algo",
            &[("name", (other).to_string())],
        )),
    }
}

/// HMAC（sha1 / sha256 / sm3）
pub fn hmac(name: &str, key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    use hmac::{Hmac, Mac as _};
    match name {
        "hmac_sha1" => {
            let mut mac = <Hmac<sha1::Sha1> as hmac::KeyInit>::new_from_slice(key)
                .map_err(|_| tr("pipeline_error.hmac_sha1_invalid_key", &[]))?;
            mac.update(data);
            Ok(mac.finalize().into_bytes().to_vec())
        }
        "hmac_sha256" => {
            let mut mac = <Hmac<sha2::Sha256> as hmac::KeyInit>::new_from_slice(key)
                .map_err(|_| tr("pipeline_error.hmac_sha256_invalid_key", &[]))?;
            mac.update(data);
            Ok(mac.finalize().into_bytes().to_vec())
        }
        "hmac_sm3" => {
            let mut mac = <Hmac<sm3::Sm3> as hmac::KeyInit>::new_from_slice(key)
                .map_err(|_| tr("pipeline_error.hmac_sm3_invalid_key", &[]))?;
            mac.update(data);
            Ok(mac.finalize().into_bytes().to_vec())
        }
        other => Err(tr(
            "pipeline_error.unknown_hmac_algo",
            &[("name", (other).to_string())],
        )),
    }
}

/// 校验算法（crc32 / crc16_modbus / crc16_ccitt / xor_sum / sum8 / lrc）
pub fn checksum(name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let algo = match name {
        "crc32" => ChecksumAlgorithm::Crc32,
        "crc16_modbus" => ChecksumAlgorithm::Crc16Modbus,
        "crc16_ccitt" => ChecksumAlgorithm::Crc16Ccitt,
        "xor_sum" => ChecksumAlgorithm::Xor,
        "sum8" => ChecksumAlgorithm::Sum8,
        "lrc" => ChecksumAlgorithm::Lrc,
        other => {
            return Err(tr(
                "pipeline_error.unknown_checksum_algo",
                &[("name", (other).to_string())],
            ));
        }
    };
    Ok(algo.compute(data))
}

/// 密钥派生：把口令按摘要算法展开，再按需截断（现实报文大量使用这种约定）。
pub fn derive_key(algo: &str, secret: &[u8], len: usize) -> Result<Vec<u8>, String> {
    if len == 0 || len > 64 {
        return Err(tr(
            "pipeline_error.derive_key_len_invalid",
            &[("len", (len).to_string())],
        ));
    }
    let mut out = if algo.starts_with("hmac_") {
        hmac(algo, b"NetAssistant", secret)?
    } else {
        digest(algo, secret)?
    };
    if out.len() < len {
        // 长度不够时继续哈希拼接（HKDF 的简化版），保证任意长度可用
        let mut counter: u8 = 1;
        while out.len() < len {
            let mut input = secret.to_vec();
            input.push(counter);
            out.extend_from_slice(&digest(algo.trim_start_matches("hmac_"), &input)?);
            counter = counter.wrapping_add(1);
        }
    }
    out.truncate(len);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_known_digests() {
        assert_eq!(
            hex::encode(digest("md5", b"abc").unwrap()),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            hex::encode(digest("sha1", b"abc").unwrap()),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            hex::encode(digest("sha256", b"abc").unwrap()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // GB/T 32905-2016 示例：SM3("abc")
        assert_eq!(
            hex::encode(digest("sm3", b"abc").unwrap()),
            "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"
        );
    }

    #[test]
    fn test_hmac_sha256_rfc4231() {
        // RFC 4231 Test Case 2
        assert_eq!(
            hex::encode(hmac("hmac_sha256", b"Jefe", b"what do ya want for nothing?").unwrap()),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn test_checksum_matches_toolbox() {
        assert_eq!(
            checksum("xor_sum", &[0x01, 0x03, 0x00]).unwrap(),
            vec![0x02]
        );
        assert_eq!(checksum("sum8", &[0x01, 0x03, 0x00]).unwrap(), vec![0x04]);
        assert_eq!(
            checksum("crc16_modbus", &[0x01, 0x03, 0x00, 0x00, 0x00, 0x02]).unwrap(),
            vec![0x0B, 0xC4]
        );
    }

    #[test]
    fn test_derive_key_truncates() {
        assert_eq!(derive_key("sha256", b"secret", 16).unwrap().len(), 16);
        assert_eq!(derive_key("md5", b"secret", 32).unwrap().len(), 32);
        assert!(derive_key("md5", b"secret", 0).is_err());
    }
}
