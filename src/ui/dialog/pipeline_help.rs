// 「管道语法帮助」对话框
//
// 文档在编译期打包进可执行文件（`include_str!`），离线可用，
// 且永远与当前版本的解析器/函数表一致；「在官网查看」跳转在线版本。
//
// 数据源：`docs/pipeline-language.md`（中文真源，与 `src/pipeline/registry.rs` 双向绑定）；
// 非中文界面使用英文版 `docs/pipeline-language.en.md`。

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::text::TextView;
use gpui_kit::*;
use rust_i18n::t;

use super::{dialog_content_max_height, dialog_height};

/// 内嵌的管道语言文档（中文）：随二进制一起发布，不需要安装目录带 docs
pub(crate) const PIPELINE_LANGUAGE_DOC: &str = include_str!("../../../docs/pipeline-language.md");

/// 内嵌的管道语言文档（英文）：供非中文界面使用，与官网英文站同一份内容
pub(crate) const PIPELINE_LANGUAGE_DOC_EN: &str =
    include_str!("../../../docs/pipeline-language.en.md");

/// 去掉可选的 YAML frontmatter（仅站点 SEO 用），应用内只展示正文
fn strip_frontmatter(doc: &'static str) -> &'static str {
    let rest = doc
        .strip_prefix("---\r\n")
        .or_else(|| doc.strip_prefix("---\n"));
    let Some(rest) = rest else {
        return doc;
    };
    for sep in ["\r\n---\r\n", "\n---\n"] {
        if let Some((_, body)) = rest.split_once(sep) {
            return body.trim_start();
        }
    }
    doc
}

/// 在线文档地址：中文走 `/zh/`，其余语言走英文站
pub(crate) fn online_doc_url() -> &'static str {
    if rust_i18n::locale().starts_with("zh") {
        "https://netassistant.trydo.top/zh/pipeline-language"
    } else {
        "https://netassistant.trydo.top/pipeline-language"
    }
}

/// 打开语法帮助（Markdown 渲染 + 官网入口）
pub fn open_pipeline_help_dialog(window: &mut Window, cx: &mut App) {
    let doc = if rust_i18n::locale().starts_with("zh") {
        PIPELINE_LANGUAGE_DOC
    } else {
        strip_frontmatter(PIPELINE_LANGUAGE_DOC_EN)
    };
    window.open_dialog(cx, move |dialog, window, _cx| {
        let footer = DialogFooter::new()
            .child(
                DialogClose::new().child(
                    Button::new("pipeline-help-close")
                        .outline()
                        .label(t!("pipeline_help.close").to_string()),
                ),
            )
            .child(
                Button::new("pipeline-help-online")
                    .primary()
                    .label(t!("pipeline_help.online").to_string())
                    .on_click(|_, _window, cx| cx.open_url(online_doc_url())),
            );

        dialog
            .title(t!("pipeline_help.title").to_string())
            .w(px(900.0))
            .max_h(dialog_height(window))
            .keyboard(false)
            .on_cancel(|_, _, _| true)
            .footer(footer)
            .content(move |content, window, _cx| {
                content.child(
                    div().w_full().h(dialog_content_max_height(window)).child(
                        TextView::markdown("pipeline-help-doc", doc)
                            .scrollable(true)
                            .selectable(true),
                    ),
                )
            })
    });
}

#[cfg(test)]
mod tests {
    use super::{PIPELINE_LANGUAGE_DOC_EN, strip_frontmatter};

    #[test]
    fn strip_frontmatter_handles_lf_and_crlf() {
        let lf = "---\ntitle: T\n---\n\n# H\nbody";
        assert_eq!(strip_frontmatter(lf), "# H\nbody");

        let crlf = "---\r\ntitle: T\r\n---\r\n\r\n# H\r\nbody";
        assert_eq!(strip_frontmatter(crlf), "# H\r\nbody");

        let plain = "# H\nbody";
        assert_eq!(strip_frontmatter(plain), plain);
    }

    #[test]
    fn english_doc_has_frontmatter_stripped() {
        let doc = strip_frontmatter(PIPELINE_LANGUAGE_DOC_EN);
        assert!(!doc.starts_with("---"));
        assert!(doc.starts_with("# "));
    }
}
