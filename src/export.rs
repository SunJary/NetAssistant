use crate::message::{Message, MessageDirection};
use std::path::Path;

use crate::i18n::tr;

/// 导出格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Txt,
    Json,
    Csv,
}

impl ExportFormat {
    /// 根据文件扩展名推断导出格式
    pub fn from_extension(path: &Path) -> Option<Self> {
        match path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .as_deref()
        {
            Some("txt") => Some(Self::Txt),
            Some("json") => Some(Self::Json),
            Some("csv") => Some(Self::Csv),
            _ => None,
        }
    }
}

/// 将消息列表导出为纯文本格式
///
/// 格式示例：
/// ```text
/// [发送] 2024-01-01 12:00:00.123 Hello World
/// [接收] 2024-01-01 12:00:01.456 (127.0.0.1:8080) Response data
/// ```
pub fn format_as_txt(messages: &[Message]) -> String {
    let mut output = String::new();

    for msg in messages {
        let direction = match msg.direction {
            MessageDirection::Sent => tr("export.sent", &[]),
            MessageDirection::Received => tr("export.received", &[]),
        };

        let source_part = match &msg.source {
            Some(src) => format!(" ({})", src),
            None => String::new(),
        };

        output.push_str(&format!(
            "[{}] {}{} {}\n",
            direction,
            msg.timestamp_text(),
            source_part,
            msg.raw_text_transient()
        ));
    }

    output
}

/// 将消息列表导出为 JSON 格式
///
/// 格式示例：
/// ```json
/// [
///   {
///     "timestamp": "2024-01-01 12:00:00.123",
///     "direction": "sent",
///     "type": "text",
///     "source": null,
///     "content": "Hello World"
///   }
/// ]
/// ```
pub fn format_as_json(messages: &[Message]) -> Result<String, serde_json::Error> {
    #[derive(serde::Serialize)]
    struct ExportMessage {
        timestamp: String,
        direction: String,
        #[serde(rename = "type")]
        msg_type: String,
        source: Option<String>,
        content: String,
    }

    let export_messages: Vec<ExportMessage> = messages
        .iter()
        .map(|msg| ExportMessage {
            timestamp: msg.timestamp_text(),
            direction: match msg.direction {
                MessageDirection::Sent => "sent".to_string(),
                MessageDirection::Received => "received".to_string(),
            },
            msg_type: match msg.message_type {
                crate::message::MessageType::Text => "text".to_string(),
                crate::message::MessageType::Hex => "hex".to_string(),
            },
            source: msg.source.clone(),
            content: msg.raw_text_transient().into_owned(),
        })
        .collect();

    serde_json::to_string_pretty(&export_messages)
}

/// 将消息列表导出为 CSV 格式
///
/// 格式示例：
/// ```csv
/// 时间戳,方向,类型,来源,内容
/// 2024-01-01 12:00:00.123,发送,文本,,Hello World
/// ```
pub fn format_as_csv(messages: &[Message]) -> String {
    let mut output = String::new();

    // CSV 表头
    output.push_str(&tr("export.csv_header", &[]));
    output.push('\n');

    for msg in messages {
        let direction = match msg.direction {
            MessageDirection::Sent => tr("export.sent", &[]),
            MessageDirection::Received => tr("export.received", &[]),
        };

        let msg_type = match msg.message_type {
            crate::message::MessageType::Text => tr("export.type_text", &[]),
            crate::message::MessageType::Hex => tr("export.type_hex", &[]),
        };

        let source = msg.source.as_deref().unwrap_or("");
        let content = msg.raw_text_transient();

        output.push_str(&format!(
            "{},{},{},{},{}\n",
            csv_escape(&msg.timestamp_text()),
            csv_escape(&direction),
            csv_escape(&msg_type),
            csv_escape(source),
            csv_escape(&content),
        ));
    }

    output
}

/// CSV 字段转义：如果包含逗号、引号或换行，则用双引号包裹
pub(crate) fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// 根据格式导出消息列表为字符串
pub fn format_messages(messages: &[Message], format: ExportFormat) -> Result<String, String> {
    if messages.is_empty() {
        return Err(tr("export.empty", &[]));
    }

    match format {
        ExportFormat::Txt => Ok(format_as_txt(messages)),
        ExportFormat::Json => format_as_json(messages)
            .map_err(|e| tr("export.json_failed", &[("error", e.to_string())])),
        ExportFormat::Csv => Ok(format_as_csv(messages)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::MessageType;

    fn create_test_message(
        direction: MessageDirection,
        data: &[u8],
        msg_type: MessageType,
    ) -> Message {
        Message::new(direction, data.to_vec(), msg_type)
    }

    #[test]
    fn test_format_txt() {
        crate::i18n::pin_zh();
        let messages = vec![
            create_test_message(MessageDirection::Sent, b"Hello", MessageType::Text),
            create_test_message(MessageDirection::Received, b"World", MessageType::Text),
        ];

        let result = format_as_txt(&messages);
        assert!(result.contains("[发送]"));
        assert!(result.contains("[接收]"));
        assert!(result.contains("Hello"));
        assert!(result.contains("World"));
    }

    #[test]
    fn test_format_json() {
        let messages = vec![create_test_message(
            MessageDirection::Sent,
            b"Hello",
            MessageType::Text,
        )];

        let result = format_as_json(&messages).unwrap();
        assert!(result.contains("\"direction\": \"sent\""));
        assert!(result.contains("\"content\": \"Hello\""));
    }

    #[test]
    fn test_format_csv() {
        crate::i18n::pin_zh();
        let messages = vec![
            create_test_message(MessageDirection::Sent, b"Hello", MessageType::Text),
            create_test_message(MessageDirection::Received, b"World", MessageType::Hex),
        ];

        let result = format_as_csv(&messages);
        assert!(result.starts_with("时间戳,方向,类型,来源,内容\n"));
        assert!(result.contains("发送"));
        assert!(result.contains("接收"));
        assert!(result.contains("文本"));
        assert!(result.contains("十六进制"));
    }

    #[test]
    fn test_csv_escape() {
        assert_eq!(csv_escape("simple"), "simple");
        assert_eq!(csv_escape("with,comma"), "\"with,comma\"");
        assert_eq!(csv_escape("with\"quote"), "\"with\"\"quote\"");
        assert_eq!(csv_escape("with\nnewline"), "\"with\nnewline\"");
    }

    #[test]
    fn test_format_empty_messages() {
        crate::i18n::pin_zh();
        let result = format_messages(&[], ExportFormat::Txt);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "没有可导出的消息记录");
    }

    #[test]
    fn test_export_format_from_extension() {
        assert_eq!(
            ExportFormat::from_extension(Path::new("test.txt")),
            Some(ExportFormat::Txt)
        );
        assert_eq!(
            ExportFormat::from_extension(Path::new("test.JSON")),
            Some(ExportFormat::Json)
        );
        assert_eq!(
            ExportFormat::from_extension(Path::new("test.Csv")),
            Some(ExportFormat::Csv)
        );
        assert_eq!(
            ExportFormat::from_extension(Path::new("test.unknown")),
            None
        );
    }
}
