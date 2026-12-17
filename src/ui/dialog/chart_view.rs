// 「图表」对话框
//
// 图表消费管道主值（`self`）或原始字节（`rx`）：x / y 都是表达式，
// 与消息视图共用同一套函数（规划 D17 / H1）。
// 数据来自 `SeriesStore`：独立环形缓冲，不随消息保留窗口淘汰。

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use rust_i18n::t;

use crate::app::NetAssistantApp;
use crate::pipeline::model::CHART_DISPLAY_CHOICES;
use crate::ui::chart_panel::{chart_body, chart_stats, format_stat, visible_points};

use super::dialog_height;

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
                    .on_click(move |_, _window, cx| {
                        let _ = save_entity.update(cx, |app, cx| {
                            let saved = app.save_chart_dialog(cx);
                            if saved {
                                app.close_chart_dialog(cx);
                            }
                            cx.notify();
                        });
                    }),
            );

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
                move |content, _window, cx| {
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

                    // 表单
                    let form = div()
                        .flex()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("chart_view.x_label").to_string()),
                                )
                                .child(Input::new(&chart_state.x_input)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(t!("chart_view.y_label").to_string()),
                                )
                                .child(Input::new(&chart_state.y_input)),
                        );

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

                    content.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(form)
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
                            ),
                    )
                }
            })
    });
}
