pub mod chart_panel;
pub mod components;
pub mod connection_panel;
pub mod connection_tab;
pub mod dialog;
pub mod main_window;
pub mod send_task_panel;
pub mod stress_panel;
pub mod tab_container;
pub mod toolbox_panel;
pub mod uptime_label;

use gpui_kit::component::Theme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 可拖拽分隔条：左侧连接列表与连接信息栏共用。
///
/// 命中区 8px（比视觉线宽一倍，4px 太窄难以按中），视觉线 4px。
/// 反馈分两档：悬停浅蓝、拖拽中实蓝 —— 松手后立刻回到浅蓝，
/// 用户能明确感知"拖动已结束"，而不是松手后仍停在主色上。
pub(crate) fn resize_handle(theme: &Theme, active: bool) -> Div {
    div()
        .w(px(8.0))
        .h_full()
        .flex_shrink_0()
        .flex()
        .justify_center()
        .cursor_col_resize()
        .child(
            div()
                .w(px(4.0))
                .h_full()
                .when(active, |line| line.bg(theme.primary))
                .when(!active, |line| {
                    line.bg(theme.border)
                        .hover(|style| style.bg(theme.primary.alpha(0.35)))
                }),
        )
}
