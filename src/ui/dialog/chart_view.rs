// 「图表」对话框
//
// 图表消费管道主值（`self`）或原始字节（`rx`）：x / y 都是表达式，
// 与消息视图共用同一套函数（规划 D17 / H1）。
// 数据来自 `SeriesStore`：独立环形缓冲，不随消息保留窗口淘汰。
//
// 表达式门槛全在"怎么写出来"这一层，所以这里提供三件外圈设施：
// 「取字段」浮层（点选插入）、模板（一键填两栏）、试算（拿最近一条接收消息求值）。

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::ElementExt as _;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::Theme;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::NetAssistantApp;
use crate::pipeline::ChartAxis;
use crate::pipeline::model::CHART_DISPLAY_CHOICES;
use crate::ui::chart_panel::{chart_body, chart_stats, format_stat, visible_points};

use super::chart_fields::{
    CHART_TEMPLATES, ChartFieldItem, chart_field_groups, render_chart_field_picker,
};
use super::dialog_height;
use super::{dialog_content_max_height, open_pipeline_help_dialog};

/// 打开图表对话框（命令式，由 Root 管理层叠）
pub fn open_chart_dialog(app: WeakEntity<NetAssistantApp>, window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, move |dialog, window, _cx| {
        let save_entity = app.clone();
        let footer = DialogFooter::new()
            .child(
                DialogClose::new().child(
                    Button::new("chart-close")
                        .outline()
                        .label(t!("chart_view.close").to_string()),
                ),
            )
            .child(
                Button::new("chart-save")
                    .primary()
                    .label(t!("chart_view.save").to_string())
                    .on_click(move |_, window, cx| {
                        // 保存成功后要关掉对话框图层：只清状态会把内容闭包变成空壳，
                        // 留下一个没有内容的弹窗（标题 + 两个按钮）。
                        let saved = save_entity
                            .update(cx, |app, cx| {
                                let saved = app.save_chart_dialog(cx);
                                if saved {
                                    app.close_chart_dialog(cx);
                                }
                                saved
                            })
                            .unwrap_or(false);
                        if saved {
                            window.close_dialog(cx);
                        }
                    }),
            );
        // 工具栏在内容区顶部：语法帮助与管道编辑器共用同一份离线文档
        dialog
            .title(t!("chart_view.title").to_string())
            .w(px(760.0))
            .max_h(dialog_height(window))
            .keyboard(false)
            .on_cancel({
                let cancel_entity = app.clone();
                move |_, _, cx| {
                    let _ = cancel_entity.update(cx, |app, cx| app.close_chart_dialog(cx));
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
                    let Some(chart_state) = state.chart_dialog.as_ref() else {
                        return content;
                    };
                    let theme = cx.theme().clone();
                    let tab_id = chart_state.tab_id.clone();
                    let display = chart_state.display;
                    let picker = chart_state.picker;

                    let x_row = render_axis_row(
                        ChartAxis::X,
                        t!("chart_view.x_label").to_string(),
                        &chart_state.x_input,
                        chart_state.x_error.clone(),
                        &theme,
                        entity.downgrade(),
                    );
                    let y_row = render_axis_row(
                        ChartAxis::Y,
                        t!("chart_view.y_label").to_string(),
                        &chart_state.y_input,
                        chart_state.y_error.clone(),
                        &theme,
                        entity.downgrade(),
                    );

                    // 试算条：等价于管道编辑器的 trace，只是只取一条消息
                    let probe_line = match chart_state.probe.as_ref() {
                        None => div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("chart_view.probe_waiting").to_string())
                            .into_any_element(),
                        Some(probe) => match &probe.value {
                            Ok(value) => div()
                                .text_xs()
                                .text_color(theme.success)
                                .child(
                                    t!(
                                        "chart_view.probe_ok",
                                        value = format_stat(*value),
                                        time = probe.at_text.clone().unwrap_or_default(),
                                        source = probe.source.clone()
                                    )
                                    .to_string(),
                                )
                                .into_any_element(),
                            Err(reason) => div()
                                .text_xs()
                                .text_color(theme.danger)
                                .child(
                                    t!(
                                        "chart_view.probe_fail",
                                        reason = reason.as_str()
                                    )
                                    .to_string(),
                                )
                                .into_any_element(),
                        },
                    };

                    // 显示窗口：三档固定值，只影响绘制切片
                    let mut display_row = div().flex().items_center().gap_1();
                    for choice in CHART_DISPLAY_CHOICES {
                        let active = display == choice;
                        let app_for_click = content_app.clone();
                        display_row = display_row.child(
                            div()
                                .id(("chart-display", choice))
                                .cursor_pointer()
                                .text_xs()
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded(px(2.0))
                                .when(active, |d| {
                                    d.bg(theme.primary).text_color(theme.primary_foreground)
                                })
                                .when(!active, |d| {
                                    d.bg(theme.secondary)
                                        .text_color(theme.secondary_foreground)
                                        .hover(|d| d.bg(theme.secondary_hover))
                                })
                                .child(t!("chart_view.display_choice", n = choice).to_string())
                                .on_mouse_down(MouseButton::Left, move |_, _window, cx| {
                                    let _ = app_for_click.update(cx, |app, cx| {
                                        app.set_chart_dialog_display(choice, cx);
                                    });
                                }),
                        );
                    }
                    let display_form = div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(t!("chart_view.display_label").to_string()),
                        )
                        .child(display_row);

                    let status = chart_state
                        .status
                        .clone()
                        .map(|text| div().text_xs().text_color(theme.danger).child(text));

                    // 图表数据（按显示档位切片）
                    let (points, chart_error) = match state.pipeline_views.get(&tab_id) {
                        Some(view) => (
                            visible_points(view.series.points(), display),
                            view.chart_error.clone(),
                        ),
                        None => (Vec::new(), None),
                    };

                    let chart_element: AnyElement = if let Some(error) = chart_error {
                        div()
                            .text_xs()
                            .text_color(theme.danger)
                            .child(error)
                            .into_any_element()
                    } else if points.is_empty() {
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("chart_view.empty").to_string())
                            .into_any_element()
                    } else {
                        chart_body(&points, true)
                    };

                    let summary = chart_stats(&points)
                        .map(|stats| {
                            t!(
                                "chart_view.summary",
                                points = stats.count,
                                mean = format_stat(stats.mean),
                                max = format_stat(stats.max)
                            )
                            .to_string()
                        })
                        .unwrap_or_else(|| t!("chart_view.empty").to_string());

                    // 模板：点一下把两栏都填好，省掉"从空白输入框开始"
                    let mut template_row = div().flex().flex_wrap().items_center().gap_1().child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("chart_view.template").to_string()),
                    );
                    for (index, template) in CHART_TEMPLATES.iter().enumerate() {
                        let chip_entity = content_app.clone();
                        template_row = template_row.child(
                            div()
                                .id(("chart-template", index))
                                .cursor_pointer()
                                .text_xs()
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(px(2.0))
                                .bg(theme.secondary)
                                .text_color(theme.secondary_foreground)
                                .hover(|d| d.bg(theme.secondary_hover))
                                .child(t!(template.label_key).to_string())
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    let _ = chip_entity.update(cx, |app, cx| {
                                        app.chart_dialog_apply_template(index, window, cx);
                                    });
                                }),
                        );
                    }
                    // 复制 / 语法帮助：都放这一行右侧，和模板同属"外圈设施"
                    let copy_entity = content_app.clone();
                    template_row = template_row
                        .child(div().flex_1())
                        .child(tool_chip(
                            "chart-copy",
                            t!("chart_view.copy").to_string(),
                            theme.muted_foreground,
                            theme.secondary,
                            move |_window, cx| {
                                let _ = copy_entity.update(cx, |app, cx| app.chart_dialog_copy(cx));
                            },
                        ))
                        .child(tool_chip(
                            "chart-help",
                            t!("chart_view.help").to_string(),
                            theme.muted_foreground,
                            theme.secondary,
                            open_pipeline_help_dialog,
                        ));

                    let mut root = div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(x_row)
                        .child(y_row)
                        .child(probe_line)
                        .child(template_row)
                        .child(display_form)
                        .children(status)
                        .child(
                            div()
                                .h(px(260.0))
                                .w_full()
                                .border_1()
                                .border_color(theme.border)
                                .rounded_md()
                                .p_2()
                                .child(chart_element),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(summary),
                        );

                    // 「取字段」浮层：锚在触发按钮右下，字段来自最近一条接收消息的主值
                    if let Some(axis) = picker {
                        let bounds = match axis {
                            ChartAxis::X => chart_state.x_bounds,
                            ChartAxis::Y => chart_state.y_bounds,
                        };
                        if let Some(bounds) = bounds {
                            let fields = state.chart_field_json(&tab_id);
                            let groups = chart_field_groups(fields.as_ref());
                            let dismiss_entity = content_app.clone();
                            let pick_entity = content_app.clone();
                            root = root.child(render_chart_field_picker(
                                groups,
                                bounds,
                                &theme,
                                move |_event, _window, cx| {
                                    let _ = dismiss_entity
                                        .update(cx, |app, cx| app.chart_dialog_close_picker(cx));
                                },
                                move |item: &ChartFieldItem, window, cx| {
                                    let _ = pick_entity.update(cx, |app, cx| {
                                        app.chart_dialog_insert_field(axis, item, window, cx);
                                    });
                                },
                            ));
                        }
                    }

                    // 表单变高后要能滚动：max_h 放外层、滚动放内层（见 dialog_content_max_height 文档）
                    content.child(
                        div().max_h(dialog_content_max_height(window)).child(
                            div().overflow_y_scrollbar().child(root),
                        ),
                    )
                }
            })
    });
}

/// 单轴表单的按钮坐标回调（长签名只写一处）
type PrepaintHandler = Box<dyn Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static>;

/// 单轴表单：标签 + 「取字段」按钮 + 输入框 + 行内错误
///
/// `on_prepaint` 必须在 `.id()` 之前挂上，否则拿不到按钮坐标，浮层就没法锚定。
fn render_axis_row(
    axis: ChartAxis,
    label: String,
    input: &Entity<InputState>,
    error: Option<String>,
    theme: &Theme,
    app: WeakEntity<NetAssistantApp>,
) -> AnyElement {
    let pick_app = app.clone();
    let prepaint_app = app.clone();
    let prepaint: PrepaintHandler = Box::new(move |bounds, _window, cx| {
        let _ = prepaint_app.update(cx, |app, _| {
            if let Some(dialog) = app.chart_dialog.as_mut() {
                match axis {
                    ChartAxis::X => dialog.x_bounds = Some(bounds),
                    ChartAxis::Y => dialog.y_bounds = Some(bounds),
                }
            }
        });
    });

    let mut row = div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(label),
                )
                .child(
                    div()
                        .on_prepaint(prepaint)
                        .id(("chart-pick", axis as usize))
                        .cursor_pointer()
                        .text_xs()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(2.0))
                        .bg(theme.secondary)
                        .text_color(theme.secondary_foreground)
                        .hover(|d| d.bg(theme.secondary_hover))
                        .child(format!("{} ▾", t!("chart_view.pick_button")))
                        .on_mouse_down(MouseButton::Left, move |_, _window, cx| {
                            let _ = pick_app
                                .update(cx, |app, cx| app.chart_dialog_toggle_picker(axis, cx));
                        }),
                ),
        )
        .child(Input::new(input));
    if let Some(error) = error {
        row = row.child(div().text_xs().text_color(theme.danger).child(error));
    }
    row.into_any_element()
}

/// 工具栏小按钮（复制表达式 / 语法帮助）
fn tool_chip(
    id: &'static str,
    label: String,
    text_color: Hsla,
    bg: Hsla,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .cursor_pointer()
        .text_xs()
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(2.0))
        .bg(bg)
        .text_color(text_color)
        .hover(|d| d.opacity(0.8))
        .child(label)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_click(window, cx);
        })
        .into_any_element()
}
