// 「展示管道」编辑器对话框
//
// 三栏（规划 G）：左侧管道列表、中间步骤编辑区（行号 + 语法着色 + 错误波浪线）、
// 右侧函数面板 + 密钥卡片 + trace 预览。
// 步骤一行一个表达式，保存时做保存期校验（语法 / 未知函数 / 参数 / 算法能力表），
// 错误带「第 N 步第 M 列」，同时以诊断波浪线标在编辑器对应位置。
//
// 状态挂在 `app.pipeline_editor`，内容闭包每帧从 app 读取最新状态。

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::{Editor, Input};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::text::TextView;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::{EditorRightTab, NetAssistantApp};
use crate::pipeline::registry::{FUNCTIONS, FunctionSpec, Tag, matches_filter};

use super::{
    PIPELINE_LANGUAGE_DOC, dialog_content_max_height, dialog_height, online_doc_url,
    open_pipeline_help_dialog,
};

/// 打开管道编辑器（命令式，由 Root 管理层叠）
pub fn open_pipeline_editor_dialog(
    app: WeakEntity<NetAssistantApp>,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_dialog(cx, move |dialog, window, _cx| {
        let delete_entity = app.clone();
        let save_entity = app.clone();
        let help_entity = app.clone();
        let footer = DialogFooter::new()
            .child(
                Button::new("pipeline-help")
                    .outline()
                    .label(t!("pipeline_editor.help").to_string())
                    .on_click(move |_, _window, cx| {
                        let _ = help_entity.update(cx, |app, cx| {
                            app.editor_show_doc(cx);
                        });
                    }),
            )
            .child(
                DialogClose::new().child(
                    Button::new("pipeline-close")
                        .outline()
                        .label(t!("pipeline_editor.close").to_string()),
                ),
            )
            .child(
                Button::new("pipeline-delete")
                    .outline()
                    .label(t!("pipeline_editor.delete").to_string())
                    .on_click(move |_, window, cx| {
                        let _ = delete_entity.update(cx, |app, cx| {
                            app.editor_delete_pipeline(window, cx);
                        });
                    }),
            )
            .child(
                Button::new("pipeline-save")
                    .primary()
                    .label(t!("pipeline_editor.save").to_string())
                    .on_click(move |_, window, cx| {
                        let _ = save_entity.update(cx, |app, cx| {
                            app.editor_save_pipeline(window, cx);
                        });
                    }),
            );

        dialog
            .title(t!("pipeline_editor.title").to_string())
            .w(px(980.0))
            .max_h(dialog_height(window))
            .keyboard(false)
            .on_cancel({
                let cancel_entity = app.clone();
                move |_, _, cx| {
                    let _ = cancel_entity.update(cx, |app, cx| app.close_pipeline_editor(cx));
                    true
                }
            })
            .footer(footer)
            .content({
                let content_app = app.clone();
                move |content, window, cx| {
                    let Some(entity) = content_app.upgrade() else {
                        return content;
                    };
                    let state = entity.read(cx);
                    let Some(editor) = state.pipeline_editor.as_ref() else {
                        return content;
                    };
                    let theme = cx.theme().clone();
                    let pipelines = state.storage.display_pipelines().clone();
                    let selected_id = editor.selected_id.clone();
                    let status = editor.status.clone();
                    let error = editor.error.clone();
                    let preview = editor.preview.clone();

                    // 左侧：管道列表 + 新建
                    let mut list = div().flex().flex_col().gap_1().p_2();
                    for pipeline in &pipelines.items {
                        let id = pipeline.id.clone();
                        let active = selected_id.as_deref() == Some(id.as_str());
                        let pick_entity = entity.clone();
                        list = list.child(
                            div()
                                .id(format!("pipeline-row-{}", id))
                                .px_2()
                                .py_1p5()
                                .rounded_md()
                                .cursor_pointer()
                                .text_sm()
                                .when(active, |d| {
                                    d.bg(theme.primary).text_color(theme.primary_foreground)
                                })
                                .when(!active, |d| d.hover(|d| d.bg(theme.secondary)))
                                .child(pipeline.name.clone())
                                .on_mouse_down(MouseButton::Left, {
                                    move |_event, window, cx| {
                                        let id = id.clone();
                                        pick_entity.update(cx, |app, cx| {
                                            app.editor_select_pipeline(Some(id), window, cx);
                                        });
                                    }
                                }),
                        );
                    }
                    let new_entity = entity.clone();
                    list = list.child(
                        div()
                            .id("pipeline-new")
                            .px_2()
                            .py_1p5()
                            .rounded_md()
                            .cursor_pointer()
                            .text_sm()
                            .text_color(theme.primary)
                            .hover(|d| d.bg(theme.secondary))
                            .child(t!("pipeline_editor.new").to_string())
                            .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                                new_entity.update(cx, |app, cx| {
                                    app.editor_select_pipeline(None, window, cx);
                                });
                            }),
                    );
                    let sidebar = div()
                        .w(px(200.0))
                        .flex_shrink_0()
                        .h_full()
                        .border_r_1()
                        .border_color(theme.border)
                        .child(div().h_full().overflow_y_scrollbar().child(list));

                    // 中间：名称 / 步骤 / 错误条 / 状态行
                    let name_row = div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(t!("pipeline_editor.name_label").to_string()),
                        )
                        .child(Input::new(&editor.name_input));

                    let steps_box = div()
                        .flex_1()
                        .min_h(px(200.0))
                        .border_1()
                        .border_color(theme.border)
                        .rounded_md()
                        .overflow_hidden()
                        .child(
                            Editor::new(&editor.steps_input)
                                .w_full()
                                .h_full()
                                .bordered(false),
                        );

                    let error_strip = error.as_ref().map(|error| {
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(theme.danger.opacity(0.12))
                            .text_xs()
                            .text_color(theme.danger)
                            .child(format!("✗ {}", error.describe()))
                    });

                    let status_row = status.map(|(ok, text)| {
                        div()
                            .text_xs()
                            .text_color(if ok { theme.success } else { theme.danger })
                            .child(text)
                    });

                    let center = div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .child(name_row)
                        .child(
                            div()
                                .flex_1()
                                .min_h(px(220.0))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("pipeline_editor.steps_label").to_string()),
                                )
                                .child(steps_box),
                        )
                        .children(error_strip)
                        .children(status_row);

                    // 右侧：函数面板 / 密钥 / 文档 + 预览
                    let query = editor.function_query_text.trim().to_lowercase();
                    let selected_tags = editor.function_tags.clone();
                    let tags_expanded = editor.tags_expanded;
                    let specs: &'static [FunctionSpec] = FUNCTIONS;

                    // 筛选口径：分类单选、标签多选取**并集**，两者再与搜索词取**交集**
                    let matches_query = |spec: &FunctionSpec| {
                        query.is_empty()
                            || spec.name.to_lowercase().contains(&query)
                            || spec.doc.to_lowercase().contains(&query)
                            || crate::pipeline::registry::doc_en(spec.name)
                                .is_some_and(|en| en.to_lowercase().contains(&query))
                    };
                    let chip = |label: String, active: bool, id: String| {
                        div()
                            .id(id)
                            .px_2()
                            .py_0p5()
                            .rounded_full()
                            .border_1()
                            .border_color(theme.border)
                            .text_xs()
                            .cursor_pointer()
                            .when(active, |d| {
                                d.bg(theme.primary)
                                    .border_color(theme.primary)
                                    .text_color(theme.primary_foreground)
                            })
                            .when(!active, |d| {
                                d.text_color(theme.muted_foreground)
                                    .hover(|d| d.bg(theme.secondary))
                            })
                            .child(label)
                    };

                    // 标签 chip：默认只显示前几个（已选优先），行尾箭头展开全部；多选取并集
                    const VISIBLE_TAGS: usize = 4;
                    let mut visible_tags: Vec<Tag> = Vec::new();
                    if tags_expanded {
                        visible_tags.extend_from_slice(Tag::ALL);
                    } else {
                        visible_tags.extend(selected_tags.iter().copied());
                        for tag in Tag::ALL {
                            if visible_tags.len() >= VISIBLE_TAGS {
                                break;
                            }
                            if !visible_tags.contains(tag) {
                                visible_tags.push(*tag);
                            }
                        }
                    }
                    let has_hidden = visible_tags.len() < Tag::ALL.len();
                    let mut tag_row = div().flex().flex_wrap().items_center().gap_1();
                    for tag in &visible_tags {
                        let tag = *tag;
                        let count = specs
                            .iter()
                            .filter(|spec| matches_query(spec) && matches_filter(spec.name, &[tag]))
                            .count();
                        let chip_entity = entity.clone();
                        tag_row = tag_row.child(
                            chip(
                                format!("{} {}", tag.label(), count),
                                selected_tags.contains(&tag),
                                format!("pipeline-tag-{:?}", tag),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                move |_, _window, cx| {
                                    chip_entity.update(cx, |app, cx| {
                                        app.editor_toggle_function_tag(tag, cx);
                                    });
                                },
                            ),
                        );
                    }
                    if tags_expanded || has_hidden {
                        let chip_entity = entity.clone();
                        tag_row = tag_row.child(
                            chip(
                                if tags_expanded { "▴" } else { "▾" }.to_string(),
                                false,
                                "pipeline-tags-toggle".to_string(),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                move |_, _, cx| {
                                    chip_entity.update(cx, |app, cx| {
                                        app.editor_toggle_tag_panel(cx);
                                    });
                                },
                            ),
                        );
                    }
                    let chips_row = div().flex().flex_col().gap_1().child(tag_row);

                    let mut function_list = div().flex().flex_col().gap_0p5();
                    let mut any_function = false;
                    for spec in specs.iter().filter(|spec| {
                        matches_query(spec) && matches_filter(spec.name, &selected_tags)
                    }) {
                        any_function = true;
                        let insert_entity = entity.clone();
                        let doc_entity = entity.clone();
                        let name = spec.name.to_string();
                        let doc = spec.localized_doc().to_string();
                        let signature = spec.signature();
                        function_list = function_list.child(
                            div()
                                .id(format!("pipeline-fn-{}", spec.name))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .px_2()
                                .py_0p5()
                                .rounded_sm()
                                .text_xs()
                                .cursor_pointer()
                                .hover(|d| d.bg(theme.secondary))
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .font_family("JetBrains Mono")
                                        .child(name.clone()),
                                )
                                .child(
                                    div()
                                        .id(format!("pipeline-fn-doc-{}", spec.name))
                                        .flex_shrink_0()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .cursor_pointer()
                                        .hover(|d| d.text_color(theme.primary))
                                        .child(t!("pipeline_editor.view_doc").to_string())
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            move |_event, _window, cx| {
                                                // 别让单击冒泡成行的双击插入
                                                cx.stop_propagation();
                                                doc_entity.update(cx, |app, cx| {
                                                    app.editor_show_doc(cx);
                                                });
                                            },
                                        ),
                                )
                                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                    if event.click_count != 2 {
                                        return;
                                    }
                                    let name = name.clone();
                                    insert_entity.update(cx, |app, cx| {
                                        app.editor_insert_function(&name, window, cx);
                                    });
                                })
                                .tooltip(move |window, cx| {
                                    let signature = signature.clone();
                                    let doc = doc.clone();
                                    Tooltip::element(move |_window, cx| {
                                        let muted = cx.theme().muted_foreground;
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .max_w(px(340.0))
                                            .child(
                                                div()
                                                    .font_family("JetBrains Mono")
                                                    .text_xs()
                                                    .child(signature.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(doc.clone()),
                                            )
                                    })
                                    .build(window, cx)
                                }),
                        );
                    }
                    if !any_function {
                        let clear_entity = entity.clone();
                        function_list = function_list.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .p_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("pipeline_editor.function_empty").to_string()),
                                )
                                .child(
                                    Button::new("pipeline-function-clear")
                                        .outline()
                                        .label(t!("pipeline_editor.function_clear").to_string())
                                        .on_click(move |_, window, cx| {
                                            clear_entity.update(cx, |app, cx| {
                                                app.editor_clear_function_filters(window, cx);
                                            });
                                        }),
                                ),
                        );
                    }
                    let right_tab = editor.right_tab;
                    let mut tab_bar = div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .border_b(px(1.0))
                        .border_color(theme.border);
                    for (tab, label) in [
                        (
                            EditorRightTab::Functions,
                            t!("pipeline_editor.tab_functions").to_string(),
                        ),
                        (
                            EditorRightTab::Keys,
                            t!("pipeline_editor.tab_keys").to_string(),
                        ),
                        (
                            EditorRightTab::Doc,
                            t!("pipeline_editor.tab_doc").to_string(),
                        ),
                    ] {
                        let tab_entity = entity.clone();
                        let active = right_tab == tab;
                        tab_bar = tab_bar.child(
                            div()
                                .id(format!("pipeline-tab-{:?}", tab))
                                .pb_1()
                                .text_xs()
                                .cursor_pointer()
                                .when(active, |d| {
                                    d.text_color(theme.foreground)
                                        .border_b(px(2.0))
                                        .border_color(theme.primary)
                                })
                                .when(!active, |d| d.text_color(theme.muted_foreground))
                                .child(label)
                                .on_mouse_down(MouseButton::Left, move |_, _window, cx| {
                                    tab_entity.update(cx, |app, cx| {
                                        app.editor_set_right_tab(tab, cx);
                                    });
                                }),
                        );
                    }

                    let function_panel = div()
                        .flex_1()
                        .min_h(px(150.0))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(Input::new(&editor.function_query))
                        .child(chips_row)
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .border_1()
                                .border_color(theme.border)
                                .rounded_md()
                                .overflow_y_scrollbar()
                                .child(function_list),
                        );

                    let doc_panel = div()
                        .flex_1()
                        .min_h(px(150.0))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div().flex_1().min_h_0().overflow_hidden().child(
                                TextView::markdown("editor-pipeline-doc", PIPELINE_LANGUAGE_DOC)
                                    .scrollable(true)
                                    .selectable(true)
                                    .h_full(),
                            ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_1()
                                .child(
                                    Button::new("pipeline-doc-online")
                                        .outline()
                                        .label(t!("pipeline_editor.doc_online").to_string())
                                        .on_click(|_, _window, cx| {
                                            cx.open_url(online_doc_url());
                                        }),
                                )
                                .child(
                                    Button::new("pipeline-doc-window")
                                        .outline()
                                        .label(t!("pipeline_editor.doc_window").to_string())
                                        .on_click(|_, window, cx| {
                                            open_pipeline_help_dialog(window, cx);
                                        }),
                                ),
                        );

                    let key_save_entity = entity.clone();
                    let key_names = state.storage.key_names();
                    let backend = state.secrets.backend();
                    let missing_keys = editor.missing_keys.clone();
                    let pending_key_delete = editor.pending_key_delete.clone();

                    let mut key_panel = div().flex_1().min_h(px(150.0)).flex().flex_col().gap_2();
                    if !backend.is_protected() {
                        key_panel = key_panel.child(
                            div()
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .bg(theme.warning.opacity(0.12))
                                .text_xs()
                                .text_color(theme.warning)
                                .child(
                                    t!("pipeline_keys.unprotected", backend = backend.label())
                                        .to_string(),
                                ),
                        );
                    }

                    // 缺失密钥：当前步骤引用了、但还没录入的，置顶并给一键录入
                    if !missing_keys.is_empty() {
                        let mut missing_box = div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .p_2()
                            .rounded_md()
                            .border_1()
                            .border_color(theme.warning)
                            .child(
                                div().text_xs().text_color(theme.warning).child(
                                    t!("pipeline_keys.missing", names = missing_keys.join(", "))
                                        .to_string(),
                                ),
                            );
                        for name in &missing_keys {
                            let use_entity = entity.clone();
                            let name_owned = name.clone();
                            let label = name.clone();
                            missing_box = missing_box.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .font_family("JetBrains Mono")
                                            .child(label),
                                    )
                                    .child(
                                        div()
                                            .id(format!("pipeline-key-enter-{}", name))
                                            .flex_shrink_0()
                                            .text_xs()
                                            .cursor_pointer()
                                            .text_color(theme.primary)
                                            .hover(|d| d.text_color(theme.foreground))
                                            .child(t!("pipeline_keys.enter").to_string())
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                move |_event, window, cx| {
                                                    let name = name_owned.clone();
                                                    use_entity.update(cx, |app, cx| {
                                                        app.editor_use_key(&name, window, cx);
                                                    });
                                                },
                                            ),
                                    ),
                            );
                        }
                        key_panel = key_panel.child(missing_box);
                    }

                    // 已命名密钥：掩码显示；复制名称 / 覆盖 / 删除（两步确认）
                    let mut key_rows = div().flex().flex_col().gap_0p5();
                    if key_names.is_empty() {
                        key_rows = key_rows.child(
                            div()
                                .p_2()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(t!("pipeline_keys.empty").to_string()),
                        );
                    }
                    for name in &key_names {
                        let saved = state.secrets.has(name);
                        let confirming = pending_key_delete.as_deref() == Some(name.as_str());
                        let use_entity = entity.clone();
                        let delete_entity = entity.clone();
                        let insert_entity = entity.clone();
                        let copy_name = format!("secret.{}", name);
                        let use_name = name.clone();
                        let delete_name = name.clone();
                        let insert_name = name.clone();
                        key_rows = key_rows.child(
                            div()
                                .id(format!("pipeline-key-{}", name))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .hover(|d| d.bg(theme.secondary))
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .id(format!("pipeline-key-name-{}", name))
                                                .truncate()
                                                .text_xs()
                                                .font_family("JetBrains Mono")
                                                .cursor_pointer()
                                                .hover(|d| d.text_color(theme.primary))
                                                .child(name.clone())
                                                // 点名字 = 把密钥名插到光标处（预填的 `secret.` 后面）
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    move |_event, window, cx| {
                                                        let name = insert_name.clone();
                                                        insert_entity.update(cx, |app, cx| {
                                                            app.editor_insert_key_name(
                                                                &name, window, cx,
                                                            );
                                                        });
                                                    },
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(if saved {
                                                    theme.muted_foreground
                                                } else {
                                                    theme.warning
                                                })
                                                .child(if saved {
                                                    t!("pipeline_keys.saved_mark").to_string()
                                                } else {
                                                    t!("pipeline_keys.not_set").to_string()
                                                }),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .id(format!("pipeline-key-copy-{}", name))
                                                .text_xs()
                                                .cursor_pointer()
                                                .text_color(theme.muted_foreground)
                                                .hover(|d| d.text_color(theme.primary))
                                                .child(t!("pipeline_keys.copy").to_string())
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    move |_event, _window, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                copy_name.clone(),
                                                            ),
                                                        );
                                                    },
                                                ),
                                        )
                                        .child(
                                            div()
                                                .id(format!("pipeline-key-override-{}", name))
                                                .text_xs()
                                                .cursor_pointer()
                                                .text_color(theme.muted_foreground)
                                                .hover(|d| d.text_color(theme.primary))
                                                .child(t!("pipeline_keys.override").to_string())
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    move |_event, window, cx| {
                                                        let name = use_name.clone();
                                                        use_entity.update(cx, |app, cx| {
                                                            app.editor_use_key(&name, window, cx);
                                                        });
                                                    },
                                                ),
                                        )
                                        .child(
                                            div()
                                                .id(format!("pipeline-key-delete-{}", name))
                                                .text_xs()
                                                .cursor_pointer()
                                                .text_color(if confirming {
                                                    theme.danger
                                                } else {
                                                    theme.muted_foreground
                                                })
                                                .hover(|d| d.text_color(theme.danger))
                                                .child(if confirming {
                                                    t!("pipeline_keys.delete_confirm").to_string()
                                                } else {
                                                    t!("pipeline_keys.delete").to_string()
                                                })
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    move |_event, _window, cx| {
                                                        let name = delete_name.clone();
                                                        delete_entity.update(cx, |app, cx| {
                                                            app.editor_confirm_key_delete(
                                                                &name, cx,
                                                            );
                                                        });
                                                    },
                                                ),
                                        ),
                                ),
                        );
                    }

                    // 录入表单：名称 + 掩码内容（眼睛图标临时显示明文）
                    let key_form = div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(t!("pipeline_editor.key_label").to_string()),
                        )
                        .child(
                            div()
                                .flex()
                                .gap_1()
                                .child(
                                    div()
                                        .w(px(96.0))
                                        .flex_shrink_0()
                                        .child(Input::new(&editor.key_name_input)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(Input::new(&editor.key_value_input).mask_toggle()),
                                ),
                        )
                        .child(
                            Button::new("pipeline-save-key")
                                .outline()
                                .label(t!("pipeline_editor.save_key").to_string())
                                .on_click(move |_, window, cx| {
                                    key_save_entity.update(cx, |app, cx| {
                                        app.editor_save_secret(window, cx);
                                    });
                                }),
                        );

                    key_panel = key_panel
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scrollbar()
                                .child(key_rows),
                        )
                        .child(key_form);

                    let preview_card = div()
                        .h(px(150.0))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_2()
                        .rounded_md()
                        .bg(theme.secondary)
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(t!("pipeline_editor.preview_label").to_string()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scrollbar()
                                .text_xs()
                                .font_family("JetBrains Mono")
                                .text_color(theme.foreground)
                                .child(preview.clone().unwrap_or_else(|| {
                                    t!("pipeline_editor.preview_empty").to_string()
                                })),
                        );

                    let right_width = if right_tab == EditorRightTab::Doc {
                        380.0
                    } else {
                        300.0
                    };
                    let right = div()
                        .w(px(right_width))
                        .flex_shrink_0()
                        .h_full()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .border_l_1()
                        .border_color(theme.border)
                        .child(tab_bar)
                        .child(match right_tab {
                            EditorRightTab::Doc => doc_panel,
                            EditorRightTab::Keys => key_panel,
                            EditorRightTab::Functions => function_panel,
                        })
                        .child(preview_card);

                    content.child(
                        div()
                            .h(px(620.0))
                            .max_h(dialog_content_max_height(window))
                            .flex()
                            .flex_row()
                            .overflow_hidden()
                            .child(sidebar)
                            .child(center)
                            .child(right),
                    )
                }
            })
    });
}
