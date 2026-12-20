// 回复规则的可读文案（条件摘要 / 应答摘要 / 调试面板谓词标签）
//
// 这些函数的唯一职责是"给人看"：文案必须跟随界面语言，所以统一收在这里，
// 数据模型（model.rs）与匹配器（matcher.rs）只保留语义判定，不产出自然语言。
// 文案键在 `locales/dialogs_b.yml` 的 `reply_summary:` 段（7 个语种齐全）。

use crate::reply::model::{
    BytePattern, ChecksumAt, Constraint, Endian, JsonCmp, MatchNode, ReplyPayload, RuleCodec,
};
use rust_i18n::t;

/// 字节模式的可读形式（hex 紧凑大写；文本加引号；空模式显式标注）
pub fn pattern_display(pattern: &BytePattern) -> String {
    match pattern {
        BytePattern::Hex(s) => {
            let compact = crate::reply::model::normalize_hex_text(s);
            if compact.is_empty() {
                t!("reply_summary.empty_pattern").to_string()
            } else {
                compact.to_uppercase()
            }
        }
        BytePattern::Text(s) => {
            if s.is_empty() {
                t!("reply_summary.empty_pattern").to_string()
            } else {
                format!("\"{}\"", s)
            }
        }
    }
}

/// 校验值位置的可读描述
pub fn checksum_at_summary(at: &ChecksumAt) -> String {
    match at {
        ChecksumAt::Fixed { offset, width } => t!(
            "reply_summary.checksum_at_fixed",
            offset = offset,
            width = width.bytes()
        )
        .to_string(),
        ChecksumAt::Trailing { n, width } => t!(
            "reply_summary.checksum_at_trailing",
            n = n,
            width = width.bytes()
        )
        .to_string(),
    }
}

/// 位置约束的可读描述（PrefixRange 的 constraints 元素）
pub fn constraint_summary(c: &Constraint) -> String {
    match c {
        Constraint::ByteEq { offset, value } => format!("[{}] == {:02X}", offset, value),
        Constraint::ByteMaskNonZero { offset, mask } => format!("[{}] & {:02X} != 0", offset, mask),
        Constraint::ByteIn { offset, values } => {
            let list: Vec<String> = values.iter().map(|v| format!("{:02X}", v)).collect();
            format!("[{}] ∈ [{}]", offset, list.join(" "))
        }
        Constraint::LengthFromByte {
            len_offset,
            width,
            endian,
            base,
        } => {
            let endian = match endian {
                Endian::Big => "BE",
                Endian::Little => "LE",
            };
            t!(
                "reply_summary.frame_len_from_byte",
                base = base,
                width = width.bytes(),
                offset = len_offset,
                endian = endian
            )
            .to_string()
        }
    }
}

/// JSON 比较运算符的文案（符号用 `Cmp::symbol` 那套，词形运算符走 i18n）
pub fn json_cmp_text(cmp: JsonCmp) -> String {
    match cmp {
        JsonCmp::Eq => "==".to_string(),
        JsonCmp::Ne => "!=".to_string(),
        JsonCmp::Gt => ">".to_string(),
        JsonCmp::Ge => ">=".to_string(),
        JsonCmp::Lt => "<".to_string(),
        JsonCmp::Le => "<=".to_string(),
        JsonCmp::Contains => t!("reply_summary.json_op_contains").to_string(),
        JsonCmp::Exists => t!("reply_summary.json_op_exists").to_string(),
    }
}

/// 生成条件摘要（规则列表 / 编辑弹窗顶部的"一眼看懂"）。
///
/// 组合节点用本地化的连接词展开为一整行，调用方无需再关心分隔符。
pub fn matcher_summary(node: &MatchNode) -> String {
    match node {
        MatchNode::All { children } => {
            if children.is_empty() {
                return t!("reply_summary.match_all").to_string();
            }
            let sep = t!("reply_summary.join_and").to_string();
            children
                .iter()
                .map(matcher_summary)
                .collect::<Vec<_>>()
                .join(&sep)
        }
        MatchNode::Any { children } => {
            let sep = t!("reply_summary.join_or").to_string();
            children
                .iter()
                .map(matcher_summary)
                .collect::<Vec<_>>()
                .join(&sep)
        }
        MatchNode::Not { child } => {
            t!("reply_summary.not", inner = matcher_summary(child)).to_string()
        }
        MatchNode::Contains { bytes } => {
            t!("reply_summary.contains", pattern = pattern_display(bytes)).to_string()
        }
        MatchNode::FixedExact { len, bytes } => t!(
            "reply_summary.fixed_exact",
            len = len,
            pattern = pattern_display(bytes)
        )
        .to_string(),
        MatchNode::FixedMask { len, bytes, .. } => t!(
            "reply_summary.fixed_mask",
            len = len,
            pattern = pattern_display(bytes)
        )
        .to_string(),
        MatchNode::PrefixRange {
            prefix,
            min_len,
            max_len,
            constraints,
        } => {
            let mut parts = vec![
                t!(
                    "reply_summary.prefix_range",
                    prefix = pattern_display(prefix),
                    min = min_len,
                    max = max_len
                )
                .to_string(),
            ];
            for c in constraints {
                parts.push(constraint_summary(c));
            }
            parts.join(" · ")
        }
        MatchNode::Length { min, max } => {
            if min == max {
                t!("reply_summary.frame_len_eq", len = min).to_string()
            } else {
                t!("reply_summary.frame_len_range", min = min, max = max).to_string()
            }
        }
        MatchNode::ByteAt { offset, op } => {
            t!("reply_summary.byte_at", offset = offset, op = op.summary()).to_string()
        }
        MatchNode::ScalarAt {
            offset,
            width,
            endian,
            signed,
            cmp,
            value,
        } => {
            let sign = if *signed { "i" } else { "u" };
            let endian = match endian {
                Endian::Big => "be",
                Endian::Little => "le",
            };
            format!(
                "{}{}{}[{}] {} {}",
                sign,
                width.bytes() * 8,
                endian,
                offset,
                cmp.symbol(),
                value
            )
        }
        MatchNode::Suffix { bytes } => {
            t!("reply_summary.suffix", pattern = pattern_display(bytes)).to_string()
        }
        MatchNode::Regex { pattern } => t!("reply_summary.regex", pattern = pattern).to_string(),
        MatchNode::From { addrs } => t!("reply_summary.from", addrs = addrs.join(", ")).to_string(),
        MatchNode::FieldEq {
            accessor,
            offset,
            cmp,
            value,
        } => format!("{}({}) {} {}", accessor, offset, cmp.symbol(), value),
        MatchNode::JsonEq { path, cmp, value } => {
            if matches!(cmp, JsonCmp::Exists) {
                t!("reply_summary.json_exists", path = path).to_string()
            } else {
                t!(
                    "reply_summary.json_cmp",
                    path = path,
                    op = json_cmp_text(*cmp),
                    value = value
                )
                .to_string()
            }
        }
        MatchNode::ChecksumValid { algorithm, at, .. } => t!(
            "reply_summary.checksum_valid",
            algorithm = algorithm.name(),
            at = checksum_at_summary(at)
        )
        .to_string(),
    }
}

/// 调试面板的原子谓词标签（含参数值 —— 需要看到"期望什么"）
pub fn atomic_label(node: &MatchNode) -> String {
    match node {
        MatchNode::All { .. } => t!("reply_summary.label_all").to_string(),
        MatchNode::Any { .. } => t!("reply_summary.label_any").to_string(),
        MatchNode::Not { .. } => t!("reply_summary.label_not").to_string(),
        MatchNode::Contains { bytes } => {
            t!("reply_summary.contains", pattern = pattern_display(bytes)).to_string()
        }
        MatchNode::FixedExact { len, bytes } => t!(
            "reply_summary.fixed_exact",
            len = len,
            pattern = pattern_display(bytes)
        )
        .to_string(),
        MatchNode::FixedMask { len, bytes, mask } => t!(
            "reply_summary.label_fixed_mask",
            len = len,
            pattern = pattern_display(bytes),
            mask = crate::reply::frame::format_hex(mask, true)
        )
        .to_string(),
        MatchNode::PrefixRange {
            prefix,
            min_len,
            max_len,
            constraints,
        } => t!(
            "reply_summary.label_prefix_range",
            prefix = pattern_display(prefix),
            min = min_len,
            max = max_len,
            n = constraints.len()
        )
        .to_string(),
        MatchNode::Length { min, max } => {
            t!("reply_summary.label_length", min = min, max = max).to_string()
        }
        MatchNode::ByteAt { offset, op } => {
            t!("reply_summary.byte_at", offset = offset, op = op.summary()).to_string()
        }
        MatchNode::ScalarAt {
            offset,
            width,
            endian,
            signed,
            cmp,
            value,
        } => {
            let sign = if *signed { "i" } else { "u" };
            let endian = match endian {
                Endian::Big => "be",
                Endian::Little => "le",
            };
            format!(
                "{}{}{}[{}] {} {}",
                sign,
                width.bytes() * 8,
                endian,
                offset,
                cmp.symbol(),
                value
            )
        }
        MatchNode::Suffix { bytes } => {
            t!("reply_summary.suffix", pattern = pattern_display(bytes)).to_string()
        }
        MatchNode::Regex { pattern } => t!("reply_summary.regex", pattern = pattern).to_string(),
        MatchNode::From { addrs } => t!("reply_summary.from", addrs = addrs.join(", ")).to_string(),
        MatchNode::FieldEq {
            accessor,
            offset,
            cmp,
            value,
        } => format!("{}({}) {} {}", accessor, offset, cmp.symbol(), value),
        MatchNode::JsonEq { path, cmp, value } => {
            if matches!(cmp, JsonCmp::Exists) {
                t!("reply_summary.json_exists", path = path).to_string()
            } else {
                t!(
                    "reply_summary.json_cmp",
                    path = path,
                    op = json_cmp_text(*cmp),
                    value = value
                )
                .to_string()
            }
        }
        MatchNode::ChecksumValid { algorithm, at, .. } => t!(
            "reply_summary.checksum_valid",
            algorithm = algorithm.name(),
            at = checksum_at_summary(at)
        )
        .to_string(),
    }
}

/// 组合节点的类别名（调试面板里"被短路"的子树也能看懂）
pub fn node_kind_label(node: &MatchNode) -> String {
    match node {
        MatchNode::All { .. } => t!("reply_summary.label_all").to_string(),
        MatchNode::Any { .. } => t!("reply_summary.label_any").to_string(),
        MatchNode::Not { .. } => t!("reply_summary.label_not").to_string(),
        other => atomic_label(other),
    }
}

/// 回复内容摘要（规则列表第二行）
pub fn reply_summary(payload: &ReplyPayload) -> String {
    let mode = if payload.hex_mode {
        "Hex".to_string()
    } else {
        t!("reply_rule_edit.mode_text").to_string()
    };
    let codec = match payload.codec {
        RuleCodec::Inherit => t!("reply_rule_edit.codec_inherit").to_string(),
        RuleCodec::Raw => t!("reply_rule_edit.codec_raw").to_string(),
        RuleCodec::Lf => t!("reply_rule_edit.codec_lf").to_string(),
        RuleCodec::Crlf => t!("reply_rule_edit.codec_crlf").to_string(),
    };
    let text = if payload.text.chars().count() > 40 {
        let head: String = payload.text.chars().take(40).collect();
        format!("{}…", head)
    } else {
        payload.text.clone()
    };
    t!(
        "reply_summary.reply",
        text = text,
        mode = mode,
        codec = codec
    )
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::checksum::ChecksumAlgorithm;
    use crate::reply::model::{ByteOp, Cmp, Width};

    /// 16 种节点都要给出非空摘要（文案内容随语言变化，只锁结构不锁字面）
    #[test]
    fn test_matcher_summary_all_nodes() {
        let cases: Vec<MatchNode> = vec![
            MatchNode::All {
                children: vec![MatchNode::Length { min: 1, max: 8 }],
            },
            MatchNode::Any {
                children: vec![
                    MatchNode::Length { min: 1, max: 8 },
                    MatchNode::Length { min: 10, max: 20 },
                ],
            },
            MatchNode::Not {
                child: Box::new(MatchNode::Length { min: 0, max: 0 }),
            },
            MatchNode::Contains {
                bytes: BytePattern::Hex("01 03".to_string()),
            },
            MatchNode::FixedExact {
                len: 2,
                bytes: BytePattern::Hex("01 03".to_string()),
            },
            MatchNode::FixedMask {
                len: 2,
                bytes: BytePattern::Hex("01 03".to_string()),
                mask: vec![0xFF, 0x00],
            },
            MatchNode::PrefixRange {
                prefix: BytePattern::Hex("01 03".to_string()),
                min_len: 8,
                max_len: 8,
                constraints: vec![Constraint::ByteMaskNonZero {
                    offset: 1,
                    mask: 0x03,
                }],
            },
            MatchNode::Length { min: 8, max: 8 },
            MatchNode::ByteAt {
                offset: 0,
                op: ByteOp::Eq { value: 1 },
            },
            MatchNode::ScalarAt {
                offset: 2,
                width: Width::U16,
                endian: Endian::Big,
                signed: false,
                cmp: Cmp::Ge,
                value: 30,
            },
            MatchNode::Suffix {
                bytes: BytePattern::Hex("0D 0A".to_string()),
            },
            MatchNode::Regex {
                pattern: "^AA".to_string(),
            },
            MatchNode::From {
                addrs: vec!["127.0.0.1".to_string()],
            },
            MatchNode::FieldEq {
                accessor: "u16be".to_string(),
                offset: 2,
                cmp: Cmp::Eq,
                value: 3,
            },
            MatchNode::JsonEq {
                path: "action".to_string(),
                cmp: JsonCmp::Eq,
                value: "online".to_string(),
            },
            MatchNode::ChecksumValid {
                algorithm: ChecksumAlgorithm::Crc16Modbus,
                at: ChecksumAt::Trailing {
                    n: 2,
                    width: Width::U16,
                },
                range: Some((0, 6)),
            },
        ];
        assert_eq!(cases.len(), 16, "必须覆盖全部 16 种节点");
        for node in cases {
            let summary = matcher_summary(&node);
            assert!(!summary.trim().is_empty(), "{:?} 的摘要不应为空", node);
            assert!(!atomic_label(&node).trim().is_empty());
        }

        // 与语言无关的部分（hex/数值/符号）必须出现在摘要里
        let json = matcher_summary(&MatchNode::JsonEq {
            path: "action".to_string(),
            cmp: JsonCmp::Eq,
            value: "login".to_string(),
        });
        assert!(json.contains("JSON($.action) == login"), "实际: {}", json);
        let len = matcher_summary(&MatchNode::Length { min: 8, max: 8 });
        assert!(len.contains('8'), "实际: {}", len);
        let range = matcher_summary(&MatchNode::Length { min: 1, max: 8 });
        assert!(range.contains("1..8"), "实际: {}", range);
        let combo = matcher_summary(&MatchNode::All {
            children: vec![
                MatchNode::Length { min: 8, max: 8 },
                MatchNode::ByteAt {
                    offset: 0,
                    op: ByteOp::Eq { value: 1 },
                },
            ],
        });
        assert!(combo.contains("8"), "实际: {}", combo);
        assert!(combo.contains("== 01"), "实际: {}", combo);
    }

    /// 空 `All` = 匹配全部报文；连接词不得残留成对空格
    #[test]
    fn test_matcher_summary_match_all() {
        let text = matcher_summary(&MatchNode::All { children: vec![] });
        assert!(!text.trim().is_empty());
        assert!(!text.contains("  "), "不应出现连续空格: {}", text);
    }

    /// 回复摘要只有一种形态
    #[test]
    fn test_reply_summary() {
        let payload = ReplyPayload {
            text: "ok".to_string(),
            hex_mode: false,
            codec: RuleCodec::Inherit,
        };
        let summary = reply_summary(&payload);
        assert!(summary.contains("ok"), "实际: {}", summary);

        // 超长文本截断（列表一行放不下）
        let long = ReplyPayload {
            text: "x".repeat(50),
            hex_mode: true,
            codec: RuleCodec::Raw,
        };
        let summary = reply_summary(&long);
        assert!(summary.contains("Hex"), "实际: {}", summary);
        assert!(summary.contains('…'), "实际: {}", summary);
    }

    /// 字节模式的展示：紧凑大写 / 文本加引号 / 空模式有占位文案
    #[test]
    fn test_pattern_display() {
        assert_eq!(
            pattern_display(&BytePattern::Hex("01 0a".to_string())),
            "010A"
        );
        assert_eq!(
            pattern_display(&BytePattern::Text("AT".to_string())),
            "\"AT\""
        );
        let empty = pattern_display(&BytePattern::Hex("".to_string()));
        assert!(!empty.is_empty());
    }
}
