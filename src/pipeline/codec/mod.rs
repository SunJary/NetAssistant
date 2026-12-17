// 编解码子模块入口
//
// algo：算法能力表（单一事实源）
// sym：对称加解密（SM4/AES/3DES/ChaCha20）
// digest：摘要与校验（含密钥派生）
// encoding：Base64/Hex/字符集/压缩/BCD/URL/JWT

pub mod algo;
pub mod digest;
pub mod encoding;
pub mod sym;
