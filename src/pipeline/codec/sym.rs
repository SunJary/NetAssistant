// 对称加解密实现（纯 Rust / RustCrypto）
//
// 覆盖规划里的 P0（SM4、AES 全模式）与 P1（3DES、ChaCha20）：
// - 分组模式 ECB/CBC/CTR/CFB/OFB 统一在 block_mode 里实现，填充由本文件自己做，
//   这样 PKCS#7 / Zero / None 三种口径的行为完全一致，也不依赖各模式 crate 的
//   padding feature 组合。
// - GCM 用 SP 800-38D 的标准流程自行组装（CTR + GHASH），因此 SM4-GCM 与 AES-GCM
//   共用一份实现，无需额外 AEAD 依赖。
// - 密钥长度、模式、填充的合法性由 `algo.rs` 的能力表约束，本文件只做实现。

use super::algo::{Algo, Mode, Pad, capabilities};
use crate::i18n::tr;
use aes::cipher::{
    Block, BlockCipherDecrypt, BlockCipherEncrypt, BlockModeDecrypt, BlockModeEncrypt,
    BlockSizeUser, KeyInit, KeyIvInit, StreamCipher, consts::U16,
};

/// 一次加解密请求
pub struct SymRequest<'a> {
    pub algo: Algo,
    pub encrypt: bool,
    pub mode: Mode,
    pub pad: Pad,
    pub key: &'a [u8],
    pub iv: &'a [u8],
    pub aad: &'a [u8],
    /// 分离的认证标签（GCM 解密时可替代"密文尾部 16 字节"约定）
    pub tag: Option<&'a [u8]>,
    pub tag_len: usize,
}

/// 执行加解密，返回密文（含标签）或明文。
pub fn crypt(req: &SymRequest<'_>, data: &[u8]) -> Result<Vec<u8>, String> {
    let caps = capabilities(req.algo);
    if !caps.key_lens.contains(&req.key.len()) {
        return Err(tr(
            "pipeline_error.key_length_mismatch",
            &[
                (
                    "algo",
                    (super::algo::algo_name(req.algo).to_uppercase()).to_string(),
                ),
                (
                    "need",
                    (caps
                        .key_lens
                        .iter()
                        .map(|n| n.to_string())
                        .collect::<Vec<_>>()
                        .join("/"))
                    .to_string(),
                ),
                ("actual", (req.key.len()).to_string()),
            ],
        ));
    }
    match req.algo {
        Algo::Sm4 => block_mode16::<sm4::Sm4>(req, data),
        Algo::Aes => match req.key.len() {
            16 => block_mode16::<aes::Aes128>(req, data),
            24 => block_mode16::<aes::Aes192>(req, data),
            _ => block_mode16::<aes::Aes256>(req, data),
        },
        Algo::Des3 => match req.mode {
            // 3DES 只有 ECB/CBC（能力表已约束），分组长度 8
            Mode::Ecb | Mode::Cbc => ecb_cbc::<des::TdesEde3>(req, data),
            other => Err(tr(
                "pipeline_error.des3_mode_unsupported",
                &[(
                    "mode",
                    (super::algo::mode_name(other).to_uppercase()).to_string(),
                )],
            )),
        },
        Algo::ChaCha20 => chacha20(req, data),
        Algo::ChaCha20Poly1305 => chacha20_poly1305(req, data),
    }
}

/// 16 字节分组的模式流（SM4 / AES）：ECB/CBC/CTR/CFB/OFB/GCM
fn block_mode16<C>(req: &SymRequest<'_>, data: &[u8]) -> Result<Vec<u8>, String>
where
    C: BlockCipherEncrypt + BlockCipherDecrypt + KeyInit + BlockSizeUser<BlockSize = U16>,
{
    match req.mode {
        Mode::Ecb | Mode::Cbc => ecb_cbc::<C>(req, data),
        Mode::Ctr => {
            check_iv(req.iv, 16)?;
            let mut buf = data.to_vec();
            let mut cipher = ctr::Ctr128BE::<C>::new_from_slices(req.key, req.iv)
                .map_err(|_| tr("pipeline_error.ctr_key_iv_length", &[]))?;
            cipher.apply_keystream(&mut buf);
            Ok(buf)
        }
        Mode::Cfb => {
            check_iv(req.iv, 16)?;
            let mut buf = data.to_vec();
            if req.encrypt {
                let cipher = cfb_mode::Encryptor::<C>::new_from_slices(req.key, req.iv)
                    .map_err(|_| tr("pipeline_error.cfb_key_iv_length", &[]))?;
                cipher.encrypt(&mut buf);
            } else {
                let cipher = cfb_mode::Decryptor::<C>::new_from_slices(req.key, req.iv)
                    .map_err(|_| tr("pipeline_error.cfb_key_iv_length", &[]))?;
                cipher.decrypt(&mut buf);
            }
            Ok(buf)
        }
        Mode::Ofb => {
            check_iv(req.iv, 16)?;
            let mut buf = data.to_vec();
            let mut cipher = ofb::Ofb::<C>::new_from_slices(req.key, req.iv)
                .map_err(|_| tr("pipeline_error.ofb_key_iv_length", &[]))?;
            cipher.apply_keystream(&mut buf);
            Ok(buf)
        }
        Mode::Gcm => gcm::<C>(req, data),
    }
}

/// ECB/CBC（任意分组长度，含 3DES 的 8 字节分组）
fn ecb_cbc<C>(req: &SymRequest<'_>, data: &[u8]) -> Result<Vec<u8>, String>
where
    C: BlockCipherEncrypt + BlockCipherDecrypt + KeyInit + BlockSizeUser,
{
    let block_size = <C as BlockSizeUser>::block_size();
    match req.mode {
        Mode::Ecb => {
            if req.encrypt {
                let buf = pad(req.pad, data, block_size)?;
                Ok(raw_ecb::<C>(&buf, req.key, true))
            } else {
                // 密文必须整分组：不足一块时 raw_to_blocks 会补零，解出来是垃圾明文
                if data.len() % block_size != 0 {
                    return Err(tr(
                        "pipeline_error.ecb_ciphertext_not_aligned",
                        &[
                            ("len", (data.len()).to_string()),
                            ("block", (block_size).to_string()),
                        ],
                    ));
                }
                let buf = raw_ecb::<C>(data, req.key, false);
                unpad(req.pad, buf, block_size)
            }
        }
        Mode::Cbc => {
            check_iv(req.iv, block_size)?;
            if req.encrypt {
                let buf = pad(req.pad, data, block_size)?;
                let mut cipher = cbc::Encryptor::<C>::new_from_slices(req.key, req.iv)
                    .map_err(|_| tr("pipeline_error.cbc_key_iv_length", &[]))?;
                let mut blocks = raw_to_blocks::<C>(&buf);
                cipher.encrypt_blocks(&mut blocks);
                Ok(blocks_to_vec::<C>(&blocks))
            } else {
                if data.len() % block_size != 0 {
                    return Err(tr(
                        "pipeline_error.cbc_ciphertext_not_aligned",
                        &[
                            ("len", (data.len()).to_string()),
                            ("block", (block_size).to_string()),
                        ],
                    ));
                }
                let mut cipher = cbc::Decryptor::<C>::new_from_slices(req.key, req.iv)
                    .map_err(|_| tr("pipeline_error.cbc_key_iv_length", &[]))?;
                let mut blocks = raw_to_blocks::<C>(data);
                cipher.decrypt_blocks(&mut blocks);
                let buf = blocks_to_vec::<C>(&blocks);
                unpad(req.pad, buf, block_size)
            }
        }
        other => Err(tr(
            "pipeline_error.mode_only_ecb_cbc",
            &[(
                "mode",
                (super::algo::mode_name(other).to_uppercase()).to_string(),
            )],
        )),
    }
}

/// ECB 分组运算（无填充）
fn raw_ecb<C>(data: &[u8], key: &[u8], encrypt: bool) -> Vec<u8>
where
    C: BlockCipherEncrypt + BlockCipherDecrypt + KeyInit + BlockSizeUser,
{
    let mut blocks = raw_to_blocks::<C>(data);
    if encrypt {
        let mut cipher =
            ecb::Encryptor::<C>::new_from_slice(key).expect("key length validated by capabilities");
        cipher.encrypt_blocks(&mut blocks);
    } else {
        let mut cipher =
            ecb::Decryptor::<C>::new_from_slice(key).expect("key length validated by capabilities");
        cipher.decrypt_blocks(&mut blocks);
    }
    blocks_to_vec::<C>(&blocks)
}

fn raw_to_blocks<C>(data: &[u8]) -> Vec<Block<C>>
where
    C: BlockSizeUser,
{
    data.chunks(<C as BlockSizeUser>::block_size())
        .map(|chunk| {
            let mut block = Block::<C>::default();
            block[..chunk.len()].copy_from_slice(chunk);
            block
        })
        .collect()
}

fn blocks_to_vec<C>(blocks: &[Block<C>]) -> Vec<u8>
where
    C: BlockSizeUser,
{
    let mut out = Vec::with_capacity(blocks.len() * <C as BlockSizeUser>::block_size());
    for block in blocks {
        out.extend_from_slice(block);
    }
    out
}

fn check_iv(iv: &[u8], block_size: usize) -> Result<(), String> {
    if iv.is_empty() {
        return Err(tr("pipeline_error.mode_needs_iv", &[]));
    }
    if iv.len() != block_size {
        return Err(tr(
            "pipeline_error.iv_length_mismatch",
            &[
                ("need", (block_size).to_string()),
                ("actual", (iv.len()).to_string()),
            ],
        ));
    }
    Ok(())
}

/// 加密前填充
fn pad(pad: Pad, data: &[u8], block_size: usize) -> Result<Vec<u8>, String> {
    match pad {
        Pad::None => {
            if data.len() % block_size != 0 {
                return Err(tr(
                    "pipeline_error.data_not_block_aligned_none",
                    &[
                        ("len", (data.len()).to_string()),
                        ("block", (block_size).to_string()),
                    ],
                ));
            }
            Ok(data.to_vec())
        }
        Pad::Zero => {
            let mut out = data.to_vec();
            let rem = data.len() % block_size;
            if rem != 0 {
                out.extend(std::iter::repeat_n(0u8, block_size - rem));
            }
            Ok(out)
        }
        Pad::Pkcs7 => {
            let mut out = data.to_vec();
            let rem = data.len() % block_size;
            let n = block_size - rem;
            out.extend(std::iter::repeat_n(n as u8, n));
            Ok(out)
        }
    }
}

/// 解密后去填充
fn unpad(pad: Pad, mut data: Vec<u8>, block_size: usize) -> Result<Vec<u8>, String> {
    match pad {
        Pad::None => Ok(data),
        Pad::Zero => {
            while data.last() == Some(&0) {
                data.pop();
            }
            Ok(data)
        }
        Pad::Pkcs7 => {
            let Some(&last) = data.last() else {
                return Err(tr("pipeline_error.empty_ciphertext_pkcs7", &[]));
            };
            let n = last as usize;
            if n == 0 || n > block_size || n > data.len() {
                return Err(tr(
                    "pipeline_error.pkcs7_invalid_last_byte",
                    &[("n", (n).to_string())],
                ));
            }
            if !data[data.len() - n..].iter().all(|b| *b == last) {
                return Err(tr("pipeline_error.pkcs7_padding_check_failed", &[]));
            }
            data.truncate(data.len() - n);
            Ok(data)
        }
    }
}

// ============================================================================
// GCM（SP 800-38D）：CTR + GHASH，通用实现可同时服务 SM4 与 AES
// ============================================================================

fn gcm<C>(req: &SymRequest<'_>, data: &[u8]) -> Result<Vec<u8>, String>
where
    C: BlockCipherEncrypt + KeyInit + BlockSizeUser,
{
    let cipher = C::new_from_slice(req.key).expect("key length validated by capabilities");
    let h = ctr_block(&cipher, 0u128);
    let j0 = gcm_j0(&cipher, h, req.iv)?;
    let tag_len = if req.tag_len == 0 { 16 } else { req.tag_len };
    if !(4..=16).contains(&tag_len) {
        return Err(tr(
            "pipeline_error.gcm_tag_len_invalid",
            &[("len", (tag_len).to_string())],
        ));
    }

    let (ciphertext, tag) = if req.encrypt {
        let c = gcm_ctr(&cipher, j0, data);
        let s = ghash(h, req.aad, &c);
        let tag = xor_block(ctr_block(&cipher, j0), s);
        (c, tag.to_vec())
    } else {
        // 分离标签优先；否则密文尾部就是标签
        let (c, tag) = match req.tag {
            Some(tag) => {
                if tag.len() != tag_len {
                    return Err(tr(
                        "pipeline_error.gcm_tag_length_mismatch",
                        &[
                            ("need", (tag_len).to_string()),
                            ("actual", (tag.len()).to_string()),
                        ],
                    ));
                }
                (data.to_vec(), tag.to_vec())
            }
            None => {
                if data.len() < tag_len {
                    return Err(tr("pipeline_error.gcm_ciphertext_short", &[]));
                }
                let split = data.len() - tag_len;
                (data[..split].to_vec(), data[split..].to_vec())
            }
        };
        let s = ghash(h, req.aad, &c);
        let expected = xor_block(ctr_block(&cipher, j0), s);
        if tag[..] != expected[..tag_len] {
            return Err(tr("pipeline_error.gcm_tag_verify_failed", &[]));
        }
        (c, tag)
    };

    if req.encrypt {
        let mut out = ciphertext;
        out.extend_from_slice(&tag[..tag_len]);
        Ok(out)
    } else {
        Ok(gcm_ctr(&cipher, j0, &ciphertext))
    }
}

/// J0：96 位 nonce 用 nonce||0^31||1；其他长度按 GHASH 计算。
fn gcm_j0<C>(cipher: &C, h: u128, nonce: &[u8]) -> Result<u128, String>
where
    C: BlockCipherEncrypt + BlockSizeUser,
{
    let _ = cipher;
    if nonce.is_empty() {
        return Err(tr("pipeline_error.gcm_needs_iv", &[]));
    }
    if nonce.len() == 12 {
        let mut block = [0u8; 16];
        block[..12].copy_from_slice(nonce);
        block[15] = 1;
        return Ok(u128::from_be_bytes(block));
    }
    let mut padded = nonce.to_vec();
    let rem = nonce.len() % 16;
    if rem != 0 {
        padded.extend(std::iter::repeat_n(0u8, 16 - rem));
    }
    let mut y = 0u128;
    for chunk in padded.chunks(16) {
        let mut block = [0u8; 16];
        block.copy_from_slice(chunk);
        y = gf_mul(y ^ u128::from_be_bytes(block), h);
    }
    let mut len_block = [0u8; 16];
    len_block[8..].copy_from_slice(&((nonce.len() as u64) * 8).to_be_bytes());
    y = gf_mul(y ^ u128::from_be_bytes(len_block), h);
    Ok(y)
}

fn ctr_block<C>(cipher: &C, counter: u128) -> u128
where
    C: BlockCipherEncrypt + BlockSizeUser,
{
    let mut block = Block::<C>::default();
    if block.len() == 16 {
        block.copy_from_slice(&counter.to_be_bytes());
    }
    cipher.encrypt_block(&mut block);
    let mut raw = [0u8; 16];
    let n = raw.len().min(block.len());
    raw[..n].copy_from_slice(&block[..n]);
    u128::from_be_bytes(raw)
}

/// GCM 的 CTR：从 inc32(J0) 开始，逐块异或
fn gcm_ctr<C>(cipher: &C, j0: u128, data: &[u8]) -> Vec<u8>
where
    C: BlockCipherEncrypt + BlockSizeUser,
{
    let mut out = Vec::with_capacity(data.len());
    let mut counter = j0;
    for chunk in data.chunks(16) {
        counter = inc32(counter);
        let stream = ctr_block(cipher, counter).to_be_bytes();
        for (i, byte) in chunk.iter().enumerate() {
            out.push(byte ^ stream[i]);
        }
    }
    out
}

fn inc32(counter: u128) -> u128 {
    let low = counter as u32;
    (counter & !0xFFFF_FFFFu128) | u128::from(low.wrapping_add(1))
}

/// GHASH(H, A, C)
fn ghash(h: u128, aad: &[u8], ciphertext: &[u8]) -> u128 {
    let mut y = 0u128;
    for chunk in aad.chunks(16) {
        let mut block = [0u8; 16];
        block[..chunk.len()].copy_from_slice(chunk);
        y = gf_mul(y ^ u128::from_be_bytes(block), h);
    }
    for chunk in ciphertext.chunks(16) {
        let mut block = [0u8; 16];
        block[..chunk.len()].copy_from_slice(chunk);
        y = gf_mul(y ^ u128::from_be_bytes(block), h);
    }
    let mut len_block = [0u8; 16];
    len_block[..8].copy_from_slice(&((aad.len() as u64) * 8).to_be_bytes());
    len_block[8..].copy_from_slice(&((ciphertext.len() as u64) * 8).to_be_bytes());
    gf_mul(y ^ u128::from_be_bytes(len_block), h)
}

/// GF(2^128) 乘法（GCM 定义：右移 + 常量 R = 0xE1<<120）
fn gf_mul(x: u128, y: u128) -> u128 {
    let mut z = 0u128;
    let mut v = y;
    for i in 0..128 {
        if (x >> (127 - i)) & 1 == 1 {
            z ^= v;
        }
        let lsb = v & 1;
        v >>= 1;
        if lsb == 1 {
            v ^= 0xE100_0000_0000_0000_0000_0000_0000_0000u128;
        }
    }
    z
}

fn xor_block(a: u128, b: u128) -> [u8; 16] {
    (a ^ b).to_be_bytes()
}

// ============================================================================
// ChaCha20 / ChaCha20-Poly1305
// ============================================================================

fn chacha20(req: &SymRequest<'_>, data: &[u8]) -> Result<Vec<u8>, String> {
    if req.iv.len() != 12 {
        return Err(tr(
            "pipeline_error.chacha20_nonce_len",
            &[("len", (req.iv.len()).to_string())],
        ));
    }
    let mut buf = data.to_vec();
    let mut cipher = chacha20::ChaCha20::new_from_slices(req.key, req.iv)
        .expect("key/iv length validated before init");
    cipher.apply_keystream(&mut buf);
    Ok(buf)
}

fn chacha20_poly1305(req: &SymRequest<'_>, data: &[u8]) -> Result<Vec<u8>, String> {
    use chacha20poly1305::aead::{Aead, Payload};
    use chacha20poly1305::{ChaCha20Poly1305, KeyInit as _, Nonce};

    if req.iv.len() != 12 {
        return Err(tr(
            "pipeline_error.chacha20_poly1305_nonce_len",
            &[("len", (req.iv.len()).to_string())],
        ));
    }
    let cipher =
        ChaCha20Poly1305::new_from_slice(req.key).expect("key length validated by capabilities");
    let nonce = Nonce::try_from(req.iv).expect("nonce length validated before init");
    if req.encrypt {
        cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: data,
                    aad: req.aad,
                },
            )
            .map_err(|_| tr("pipeline_error.chacha_poly_encrypt_failed", &[]))
    } else {
        let (msg, tag) = match req.tag {
            Some(tag) => (data, tag.to_vec()),
            None => {
                if data.len() < 16 {
                    return Err(tr("pipeline_error.chacha_poly_ciphertext_short", &[]));
                }
                let split = data.len() - 16;
                (&data[..split], data[split..].to_vec())
            }
        };
        let mut combined = msg.to_vec();
        combined.extend_from_slice(&tag);
        cipher
            .decrypt(
                &nonce,
                Payload {
                    msg: &combined,
                    aad: req.aad,
                },
            )
            .map_err(|_| tr("pipeline_error.chacha_poly_tag_verify_failed", &[]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req<'a>(
        algo: Algo,
        encrypt: bool,
        mode: Mode,
        pad: Pad,
        key: &'a [u8],
        iv: &'a [u8],
    ) -> SymRequest<'a> {
        SymRequest {
            algo,
            encrypt,
            mode,
            pad,
            key,
            iv,
            aad: &[],
            tag: None,
            tag_len: 16,
        }
    }

    /// GB/T 32907-2016 标准测试向量：密钥与明文均为 0123456789abcdeffedcba9876543210
    #[test]
    fn test_sm4_ecb_standard_vector() {
        let key = hex::decode("0123456789abcdeffedcba9876543210").unwrap();
        let plain = hex::decode("0123456789abcdeffedcba9876543210").unwrap();
        let out = crypt(
            &req(Algo::Sm4, true, Mode::Ecb, Pad::None, &key, &[]),
            &plain,
        )
        .unwrap();
        assert_eq!(hex::encode_upper(out), "681EDF34D206965E86B3E94F536E4246");
        let back = crypt(
            &req(Algo::Sm4, false, Mode::Ecb, Pad::None, &key, &[]),
            &hex::decode("681EDF34D206965E86B3E94F536E4246").unwrap(),
        )
        .unwrap();
        assert_eq!(back, plain);
    }

    #[test]
    fn test_sm4_cbc_pkcs7_roundtrip() {
        let key = b"0123456789abcdef";
        let iv = b"abcdef0123456789";
        let data = b"hello pipeline";
        let ct = crypt(&req(Algo::Sm4, true, Mode::Cbc, Pad::Pkcs7, key, iv), data).unwrap();
        assert_ne!(ct, data);
        let pt = crypt(&req(Algo::Sm4, false, Mode::Cbc, Pad::Pkcs7, key, iv), &ct).unwrap();
        assert_eq!(pt, data);
    }

    /// NIST AES-128 ECB 单块（FIPS-197 附录 B）
    #[test]
    fn test_aes_ecb_nist_vector() {
        let key = hex::decode("2b7e151628aed2a6abf7158809cf4f3c").unwrap();
        let plain = hex::decode("3243f6a8885a308d313198a2e0370734").unwrap();
        let ct = crypt(
            &req(Algo::Aes, true, Mode::Ecb, Pad::None, &key, &[]),
            &plain,
        )
        .unwrap();
        assert_eq!(hex::encode_upper(ct), "3925841D02DC09FBDC118597196A0B32");
    }

    /// NIST SP 800-38D AES-GCM 测试向量（空 AAD、12 字节 nonce）
    #[test]
    fn test_aes_gcm_nist_vector() {
        let key = hex::decode("00000000000000000000000000000000").unwrap();
        let nonce = hex::decode("000000000000000000000000").unwrap();
        let plain = hex::decode("00000000000000000000000000000000").unwrap();
        let ct = crypt(
            &req(Algo::Aes, true, Mode::Gcm, Pad::None, &key, &nonce),
            &plain,
        )
        .unwrap();
        assert_eq!(
            hex::encode_upper(&ct),
            "0388DACE60B6A392F328C2B971B2FE78AB6E47D42CEC13BDF53A67B21257BDDF"
        );
        let pt = crypt(
            &req(Algo::Aes, false, Mode::Gcm, Pad::None, &key, &nonce),
            &ct,
        )
        .unwrap();
        assert_eq!(pt, plain);
    }

    /// RFC 8439 §2.8.2 的 ChaCha20-Poly1305 向量
    #[test]
    fn test_chacha20_poly1305_rfc8439() {
        let key = hex::decode("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f")
            .unwrap();
        let nonce = hex::decode("070000004041424344454647").unwrap();
        let aad = hex::decode("50515253c0c1c2c3c4c5c6c7").unwrap();
        let plain = b"Ladies and Gentlemen of the class of '99: If I could offer you only one tip for the future, sunscreen would be it.";
        let mut request = req(
            Algo::ChaCha20Poly1305,
            true,
            Mode::Ecb,
            Pad::None,
            &key,
            &nonce,
        );
        request.aad = &aad;
        let ct = crypt(&request, plain).unwrap();
        assert_eq!(
            hex::encode_upper(&ct[ct.len() - 16..]),
            "1AE10B594F09E26A7E902ECBD0600691"
        );
        let mut request = req(
            Algo::ChaCha20Poly1305,
            false,
            Mode::Ecb,
            Pad::None,
            &key,
            &nonce,
        );
        request.aad = &aad;
        assert_eq!(crypt(&request, &ct).unwrap(), plain);
    }

    #[test]
    fn test_wrong_key_length() {
        crate::i18n::pin_zh();
        let err = crypt(
            &req(Algo::Sm4, true, Mode::Ecb, Pad::None, b"short", &[]),
            b"data",
        )
        .unwrap_err();
        assert!(err.contains("密钥长度不符"), "{}", err);
    }

    /// ECB 解密遇到非整分组密文必须报错：补零解出来是垃圾明文，
    /// 而 padding=none 时也不会被后续校验拦住
    #[test]
    fn test_ecb_rejects_unaligned_ciphertext() {
        crate::i18n::pin_zh();
        let key = b"0123456789abcdef";
        let err = crypt(
            &req(Algo::Sm4, false, Mode::Ecb, Pad::None, key, &[]),
            b"not-a-full-block!",
        )
        .unwrap_err();
        assert!(err.contains("整数倍"), "{}", err);
    }

    #[test]
    fn test_zero_padding_roundtrip() {
        let key = b"0123456789abcdef";
        let data = b"abc";
        let ct = crypt(&req(Algo::Sm4, true, Mode::Ecb, Pad::Zero, key, &[]), data).unwrap();
        let pt = crypt(&req(Algo::Sm4, false, Mode::Ecb, Pad::Zero, key, &[]), &ct).unwrap();
        assert_eq!(pt, data);
    }

    #[test]
    fn test_gcm_rejects_wrong_tag() {
        let key = b"0123456789abcdef";
        let nonce = b"012345678901";
        let mut ct = crypt(
            &req(Algo::Sm4, true, Mode::Gcm, Pad::None, key, nonce),
            b"secret",
        )
        .unwrap();
        let last = ct.len() - 1;
        ct[last] ^= 0xFF;
        assert!(
            crypt(
                &req(Algo::Sm4, false, Mode::Gcm, Pad::None, key, nonce),
                &ct
            )
            .is_err()
        );
    }
}
