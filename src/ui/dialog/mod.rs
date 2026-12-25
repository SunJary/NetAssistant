mod add_client;
pub mod chart_fields;
mod chart_view;
mod decoder_selection;
mod favorite_list;
mod favorite_remark;
mod import_file;
mod mqtt_subscriptions;
mod new_connection;
mod pipeline_editor;
mod pipeline_help;
mod port_limit_help;
mod rename_connection;
mod reply_rule_edit;
mod reply_rules;
mod reply_rules_copy;
mod stress_config;
mod timed_task;
pub mod variable_picker;

pub use add_client::open_add_client_dialog;
pub use chart_view::open_chart_dialog;
pub use decoder_selection::{DecoderSelectionDialogState, open_decoder_selection_dialog};
pub use favorite_list::FavoriteListPanel;
pub use favorite_remark::open_favorite_remark_dialog;
pub use import_file::{ImportFileDialogState, open_import_file_dialog};
pub use mqtt_subscriptions::{MqttSubscriptionDialogState, open_mqtt_subscriptions_dialog};
pub use new_connection::open_new_connection_dialog;
pub use pipeline_editor::open_pipeline_editor_dialog;
pub use pipeline_help::open_pipeline_help_dialog;
pub(crate) use pipeline_help::{PIPELINE_LANGUAGE_DOC, online_doc_url};
pub use port_limit_help::open_port_limit_help_dialog;
pub use rename_connection::open_rename_connection_dialog;
pub use reply_rule_edit::{ReplyRuleEditDialogState, open_reply_rule_edit_dialog};
pub use reply_rules::{ReplyRulesDialogState, TransferStatusKind, open_reply_rules_dialog};
pub use reply_rules_copy::{ReplyRulesCopyDialogState, open_reply_rule_copy_dialog};
pub use stress_config::{StressConfigDialogState, open_stress_config_dialog};
pub use timed_task::{TimedTaskDialogState, open_timed_task_dialog};

use gpui_kit::{AnyElement, App, Pixels, RenderOnce, ViewElement, Window, px};

/// 弹窗内浮层的延迟优先级包装
///
/// `layer_priority()` 读取的是布局期的线程局部层基址（gpui-base `LayerScope` 设置），
/// 而对话框内容闭包在 `LayerScope` 之外执行：在闭包里直接调用只能拿到基址 0，
/// 结果仍是裸 `POPUP_PRIORITY`，浮层会被弹窗层（基址 + 10）盖住，表现为点击没反应。
/// 包成 `RenderOnce` 后，`render` 延迟到弹窗内容布局期（`LayerScope` 内）运行，
/// 优先级才能解析到当前弹窗层之上。
pub(crate) struct DialogOverlay {
    inner: AnyElement,
}

impl DialogOverlay {
    pub(crate) fn new(child: impl gpui_kit::IntoElement) -> Self {
        Self {
            inner: child.into_any_element(),
        }
    }
}

impl RenderOnce for DialogOverlay {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl gpui_kit::IntoElement {
        gpui_kit::deferred(self.inner)
            .with_priority(gpui_kit::base::layer_priority(gpui_kit::base::POPUP_PRIORITY))
    }
}

impl gpui_kit::IntoElement for DialogOverlay {
    type Element = ViewElement<Self>;

    fn into_element(self) -> Self::Element {
        ViewElement::new(self)
    }

    fn into_any_element(self) -> AnyElement {
        gpui_kit::Element::into_any(self.into_element())
    }
}

/// 对话框标准最大高度：窗口高度 × 0.8，永不超过窗口高度 - 32px，下限 240。
///
/// Dialog 自带 top 偏移(视口/10)，公式已留足余量；
/// 最小窗口 600×300 时结果 = 240，保证标题与底部按钮始终在窗口内。
///
/// 用 min/max 链而非 clamp：clamp(min > max) 会 panic，而链式写法无前置条件，
/// 异常 bounds（如 DPI 缩放导致的极端值）下也能安全退化到下限 240。
pub fn dialog_height(window: &Window) -> Pixels {
    let win_h = (window.bounds().size.height / px(1.0)) as f32;
    px((win_h * 0.8).min(win_h - 32.0).max(240.0))
}

/// 内容区滚动上限：dialog_height 预留标题 + 底部按钮 + 上下内边距 + 间距的固定高度
/// （pt/pb 16×2 + 标题行 ~20 + 按钮行 ~32 + 间距 8×2 + 边框 2 ≈ 102，取 128 余量）。
///
/// 使用结构（经 `tests/dialog_layout.rs` 无头测试验证）——max_h 放外层普通 div 钳制可视区，
/// `overflow_y_scrollbar()` 放内层 div 且**自身不限高**：
///
/// ```ignore
/// div().max_h(dialog_content_max_height(window)).child(
///     div().overflow_y_scrollbar().child(表单),
/// )
/// ```
///
/// 不能把 max_h 直接放在滚动容器上：`overflow_y_scrollbar` 会把该元素保留为滚动跟踪元素，
/// 其自身高度被钳成可视区高度后，滚动机制认为内容未溢出，滚轮不响应；
/// 也不能不设上限依赖 Dialog 面板的 flex 收缩（面板高度是 auto，收缩不可靠）。
pub fn dialog_content_max_height(window: &Window) -> Pixels {
    dialog_height(window) - px(128.0)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::component::{ElementExt as _, Root, WindowExt as _};
    use gpui_kit::{
        Anchor, App, AppContext as _, Bounds, Context, InteractiveElement as _, IntoElement,
        Modifiers, MouseButton, ParentElement as _, Pixels, Render, Styled as _, TestAppContext,
        VisualTestContext, Window, anchored, div, point, px,
    };

    use super::DialogOverlay;

    /// 复现「取字段」浮层：内容闭包里读宿主实体 → 点按钮置状态并 notify → 渲染浮层
    struct Host {
        opened: bool,
        picker_open: bool,
        bounds: Option<Bounds<Pixels>>,
        picked: Rc<Cell<bool>>,
        /// 在弹窗内容布局/预绘制期记录的 `layer_priority` 解析结果
        resolved_priority: Rc<Cell<usize>>,
        /// 在内容闭包（构建元素树）期记录的 `layer_priority` 解析结果
        eager_priority: Rc<Cell<usize>>,
    }

    impl Host {
        fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
            let host = cx.entity().downgrade();
            window.open_dialog(cx, move |dialog, _window, _cx| {
                let content_host = host.clone();
                dialog
                    .title("Picker Test")
                    .w(px(420.))
                    .content(move |content, _window, cx| {
                        let Some(entity) = content_host.upgrade() else {
                            return content;
                        };
                        let (picker_open, bounds, resolved_priority, eager_priority) = {
                            let state = entity.read(cx);
                            (
                                state.picker_open,
                                state.bounds,
                                state.resolved_priority.clone(),
                                state.eager_priority.clone(),
                            )
                        };
                        eager_priority.set(gpui_kit::base::layer_priority(
                            gpui_kit::base::POPUP_PRIORITY,
                        ));
                        let prepaint_entity = entity.downgrade();
                        let prepaint: Box<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)> =
                            Box::new(move |bounds, _window, cx| {
                                let _ = prepaint_entity.update(cx, |host, _| {
                                    host.bounds = Some(bounds);
                                });
                            });
                        let click_entity = entity.downgrade();
                        let trigger = div()
                            .on_prepaint(prepaint)
                            .id("picker-trigger")
                            .debug_selector(|| "picker-trigger".to_string())
                            .w(px(80.))
                            .h(px(24.))
                            .child("trigger")
                            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                let _ = click_entity.update(cx, |host, cx| {
                                    host.picker_open = !host.picker_open;
                                    cx.notify();
                                });
                            });
                        let mut root = div()
                            .flex()
                            .flex_col()
                            .child(trigger)
                            .child(
                                gpui_kit::canvas(
                                    move |_bounds, _window, _cx| {
                                        resolved_priority.set(
                                            gpui_kit::base::layer_priority(
                                                gpui_kit::base::POPUP_PRIORITY,
                                            ),
                                        );
                                    },
                                    |_, _, _, _| {},
                                )
                                .size(px(1.)),
                            );
                        if picker_open
                            && let Some(bounds) = bounds
                        {
                            let pick_entity = entity.downgrade();
                            let dismiss_entity = entity.downgrade();
                            let popup = anchored()
                                .anchor(Anchor::TopRight)
                                .position(bounds.bottom_right())
                                .offset(point(px(2.), px(2.)))
                                .child(
                                    div()
                                        .occlude()
                                        .w(px(200.))
                                        .h(px(80.))
                                        .on_mouse_down_out(move |_, _, cx| {
                                            let _ = dismiss_entity.update(cx, |host, cx| {
                                                host.picker_open = false;
                                                cx.notify();
                                            });
                                        })
                                        .child(
                                            div()
                                                .debug_selector(|| "picker-row".to_string())
                                                .w(px(200.))
                                                .h(px(24.))
                                                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                                    let _ = pick_entity.update(cx, |host, cx| {
                                                        host.picked.set(true);
                                                        host.picker_open = false;
                                                        cx.notify();
                                                    });
                                                }),
                                        ),
                                );
                            root = root.child(DialogOverlay::new(popup));
                        }
                        content.child(root)
                    })
                    .on_cancel(|_, _, _| true)
            });
        }
    }

    impl Render for Host {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if !self.opened {
                self.opened = true;
                self.open(window, cx);
            }
            div().size_full()
        }
    }

    fn draw(cx: &mut VisualTestContext) {
        cx.run_until_parked();
        cx.update(|window, cx| {
            _ = window.draw(cx);
        });
    }

    /// 弹窗里的浮层必须画在弹窗层之上并能接收点击（回归：gpui-base 1.1 分层优先级）
    #[gpui_kit::test]
    fn dialog_overlay_picker_sits_above_dialog_and_receives_clicks(cx: &mut TestAppContext) {
        cx.update(gpui_kit::component::init);
        let picked = Rc::new(Cell::new(false));
        let resolved_priority = Rc::new(Cell::new(0));
        let eager_priority = Rc::new(Cell::new(0));
        let picked_for_host = picked.clone();
        let resolved_for_host = resolved_priority.clone();
        let eager_for_host = eager_priority.clone();
        let (_, mut cx) = cx.add_window_view(move |window, cx| {
            let host = cx.new(|_cx| Host {
                opened: false,
                picker_open: false,
                bounds: None,
                picked: picked_for_host.clone(),
                resolved_priority: resolved_for_host.clone(),
                eager_priority: eager_for_host.clone(),
            });
            Root::new(host, window, cx)
        });
        draw(&mut cx);
        draw(&mut cx);
        draw(&mut cx);

        // 内容闭包（构建元素树）在 LayerScope 之外执行：此时解析到的是裸 POPUP_PRIORITY，
        // 直接拿去 with_priority 会被弹窗层（基址 + 10）盖住 —— 所以不能在这里提前求值。
        let eager = eager_priority.get();
        assert!(
            eager < 1000,
            "内容闭包应处于 LayerScope 之外（提前求值只能得到裸优先级），实际={eager}"
        );
        // 延迟到 RenderOnce::render（弹窗内容布局期，LayerScope 内）再求值，才应解析到
        // 「弹窗层基址 + POPUP_PRIORITY」，高于弹窗自身的「基址 + 10」
        let resolved = resolved_priority.get();
        assert!(
            resolved >= 1000 + gpui_kit::base::POPUP_PRIORITY,
            "弹窗内容里的 layer_priority 应解析到弹窗层之上，实际={resolved}"
        );

        let trigger = cx.debug_bounds("picker-trigger").expect("trigger bounds");
        cx.simulate_click(trigger.center(), Modifiers::none());
        draw(&mut cx);
        let row = cx
            .debug_bounds("picker-row")
            .expect("picker popup should render after clicking trigger");
        cx.simulate_click(row.center(), Modifiers::none());
        draw(&mut cx);
        assert!(
            picked.get(),
            "点击浮层内的字段行应命中浮层（浮层须在弹窗层之上）"
        );
    }
}
