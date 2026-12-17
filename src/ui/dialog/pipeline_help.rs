// 「管道语法帮助」对话框
//
// 文档在编译期打包进可执行文件（`include_str!`），离线可用，
// 且永远与当前版本的解析器/函数表一致；「在官网查看」跳转在线版本。
//
// 数据源：`docs/pipeline-language.md`（与 `src/pipeline/registry.rs` 双向绑定）。

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::text::TextView;
use gpui_kit::*;
use rust_i18n::t;

use super::{dialog_content_max_height, dialog_height};

/// 内嵌的管道语言文档：随二进制一起发布，不需要安装目录带 docs
pub(crate) const PIPELINE_LANGUAGE_DOC: &str = include_str!("../../../docs/pipeline-language.md");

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
                        TextView::markdown("pipeline-help-doc", PIPELINE_LANGUAGE_DOC)
                            .scrollable(true)
                            .selectable(true),
                    ),
                )
            })
    });
}
