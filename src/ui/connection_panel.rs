use crate::config::connection::{ConnectionConfig, ConnectionType};
use crate::custom_icons::CustomIconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, Size, StyledExt, Theme, ThemeMode,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use rust_i18n::t;

use crate::app::NetAssistantApp;

/// 连接列表的一行。
///
/// 「名称 / 地址 / 协议 / 角色」在 UI 侧是**四个独立信号**：
/// 协议走行首徽标，角色由分组承担，名称与地址决定主文本。
/// 因此这里按字段拆分，而不是像过去那样传一个 `display_label()` 字符串
/// （完整展示串仍保留在 `label` 里供 tooltip 使用）。
struct ConnectionRow {
    id: String,
    name: Option<String>,
    address: String,
    protocol: ConnectionType,
    is_client: bool,
    label: String,
}

impl ConnectionRow {
    fn from_config(config: &ConnectionConfig) -> Self {
        Self {
            id: config.id().to_string(),
            name: config.name().map(|name| name.to_string()),
            address: config.address(),
            protocol: config.protocol(),
            is_client: config.is_client(),
            label: config.display_label(),
        }
    }

    /// 行内主文本：有名称时显示名称，否则显示地址（完整信息在 tooltip 中）
    fn title(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.address)
    }

    /// 搜索匹配：名称 / 地址 / 协议名（大小写不敏感）
    fn matches(&self, query: &str) -> bool {
        self.address.to_lowercase().contains(query)
            || self
                .name
                .as_deref()
                .map_or(false, |name| name.to_lowercase().contains(query))
            || self.protocol.to_string().to_lowercase().contains(query)
    }
}

/// 协议在列表中的单字母标识（标签页复用同一字母，保持两处一致）
pub(crate) fn protocol_letter(protocol: ConnectionType) -> &'static str {
    match protocol {
        ConnectionType::Tcp => "T",
        ConnectionType::Udp => "U",
        ConnectionType::Mqtt => "M",
    }
}

/// 协议标识色与底色透明度。
///
/// 深色主题下同色相需要更高亮度，否则 #722ED1 这类深紫在 #0D1117 上读不出来。
fn protocol_palette(protocol: ConnectionType, dark: bool) -> (Hsla, f32) {
    let (hex, alpha) = match (protocol, dark) {
        (ConnectionType::Tcp, false) => (0x1677FF, 0.10),
        (ConnectionType::Udp, false) => (0x0097A7, 0.12),
        (ConnectionType::Mqtt, false) => (0x722ED1, 0.10),
        (ConnectionType::Tcp, true) => (0x74ADFF, 0.16),
        (ConnectionType::Udp, true) => (0x4DD0E1, 0.16),
        (ConnectionType::Mqtt, true) => (0xC792EA, 0.16),
    };
    (rgb(hex).into(), alpha)
}

/// 协议徽标（行首先导符；`size` 同时决定字号，用于标签页的紧凑版）
pub(crate) fn protocol_badge(
    protocol: ConnectionType,
    dark: bool,
    size: Pixels,
    mono_font: SharedString,
) -> Div {
    let (fg, alpha) = protocol_palette(protocol, dark);
    div()
        .w(size)
        .h(size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .bg(fg.alpha(alpha))
        .border_1()
        .border_color(fg.alpha(alpha * 2.6))
        .child(
            div()
                .text_size(px((size / px(1.0)) * 0.52))
                .font_family(mono_font)
                .font_medium()
                .text_color(fg)
                .child(protocol_letter(protocol)),
        )
}

pub struct ConnectionPanel<'a> {
    app: &'a NetAssistantApp,
}

impl<'a> ConnectionPanel<'a> {
    pub fn new(app: &'a NetAssistantApp) -> Self {
        Self { app }
    }

    pub fn render(
        self,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let dark = matches!(theme.mode, ThemeMode::Dark);

        let query = self.app.connection_query.trim().to_lowercase();
        let filter = self.app.connection_protocol_filter;
        let filtering = !query.is_empty() || filter.is_some();

        let clients = self.rows(true, &query, filter);
        let servers = self.rows(false, &query, filter);
        let total = clients.len() + servers.len();
        let present = self.present_protocols();

        div()
            .w_full()
            .h_full()
            .px_2()
            .flex()
            .flex_col()
            .bg(theme.background)
            .border_r_1()
            .border_color(theme.border)
            .child(
                div().px_1().py_1().child(
                    div()
                        .text_xs()
                        .font_medium()
                        .text_color(theme.muted_foreground)
                        .child(t!("connection_panel.title").to_string()),
                ),
            )
            .child(
                // 搜索：输入即过滤（订阅在 app 侧，本地字符串匹配，无异步）
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_1()
                    .pb_1()
                    .child(
                        Icon::new(IconName::Search)
                            .size(px(12.0))
                            .text_color(theme.muted_foreground),
                    )
                    .child(div().flex_1().min_w_0().child(
                        Input::new(&self.app.connection_search_input).with_size(Size::Small),
                    )),
            )
            .child(self.render_filters(&present, total, &theme, dark, cx))
            .when(filtering && total == 0, |panel| {
                panel.child(
                    div().flex().items_center().justify_center().py_6().child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(t!("connection_panel.no_match").to_string()),
                    ),
                )
            })
            .when(!(filtering && total == 0), |panel| {
                panel
                    .child(self.render_group(
                        window,
                        cx,
                        "client-connections",
                        "client-connections-content",
                        t!("connection_panel.client").to_string(),
                        self.app.client_expanded,
                        clients,
                        "client-new-button",
                        true,
                        filtering,
                        &theme,
                        dark,
                    ))
                    .child(
                        self.render_group(
                            window,
                            cx,
                            "server-connections",
                            "server-connections-content",
                            t!("connection_panel.server").to_string(),
                            self.app.server_expanded,
                            servers,
                            "server-new-button",
                            false,
                            filtering,
                            &theme,
                            dark,
                        )
                        .mt_3(),
                    )
            })
    }

    /// 拉取某一角色下的连接行，并按搜索词与协议筛选
    fn rows(
        &self,
        is_client: bool,
        query: &str,
        filter: Option<ConnectionType>,
    ) -> Vec<ConnectionRow> {
        let configs = if is_client {
            self.app.storage.client_connections()
        } else {
            self.app.storage.server_connections()
        };
        configs
            .iter()
            .copied()
            .map(ConnectionRow::from_config)
            .filter(|row| {
                filter.map_or(true, |protocol| row.protocol == protocol)
                    && (query.is_empty() || row.matches(query))
            })
            .collect()
    }

    /// 当前列表里出现过的协议（用于过滤 chip，顺序固定，不存在的协议不占位）
    fn present_protocols(&self) -> Vec<ConnectionType> {
        let mut protocols = Vec::new();
        let all = [
            self.app.storage.client_connections(),
            self.app.storage.server_connections(),
        ];
        for configs in all {
            for config in configs.iter() {
                let protocol = config.protocol();
                if !protocols.contains(&protocol) {
                    protocols.push(protocol);
                }
            }
        }
        protocols
    }

    /// 过滤 chip 行：「全部」+ 每种协议一个字母 chip（与行内徽标同形同色）
    fn render_filters(
        &self,
        present: &[ConnectionType],
        total: usize,
        theme: &Theme,
        dark: bool,
        cx: &mut Context<NetAssistantApp>,
    ) -> Div {
        let active = self.app.connection_protocol_filter;
        let all_selected = active.is_none();

        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .px_1()
            .pb_1();

        row = row.child(
            div()
                .id("conn-filter-all")
                .px_2()
                .py_1()
                .rounded(px(5.0))
                .cursor_pointer()
                .text_size(px(10.0))
                .font_medium()
                .when(all_selected, |chip| {
                    chip.bg(theme.primary).text_color(theme.primary_foreground)
                })
                .when(!all_selected, |chip| {
                    chip.bg(theme.secondary)
                        .text_color(theme.muted_foreground)
                        .hover(|style| style.bg(theme.secondary_hover))
                })
                .child(format!("{} {}", t!("connection_panel.filter_all"), total))
                .tooltip(|window, cx| {
                    Tooltip::new(t!("connection_panel.filter_all").to_string()).build(window, cx)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|app, _event, _window, cx| {
                        if app.connection_protocol_filter.is_some() {
                            app.connection_protocol_filter = None;
                            cx.notify();
                        }
                    }),
                ),
        );

        for &protocol in present {
            let selected = active == Some(protocol);
            let (fg, alpha) = protocol_palette(protocol, dark);
            row = row.child(
                div()
                    .id(format!("conn-filter-{}", protocol))
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0))
                    .border_1()
                    .cursor_pointer()
                    .font_family(theme.mono_font_family.clone())
                    .font_medium()
                    .text_size(px(10.0))
                    .when(selected, |chip| {
                        chip.bg(fg)
                            .text_color(theme.primary_foreground)
                            .border_color(fg)
                    })
                    .when(!selected, |chip| {
                        chip.bg(fg.alpha(alpha))
                            .text_color(fg)
                            .border_color(fg.alpha(alpha * 2.6))
                    })
                    .child(protocol_letter(protocol))
                    .tooltip({
                        let name = protocol.to_string();
                        move |window, cx| Tooltip::new(name.clone()).build(window, cx)
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |app, _event, _window, cx| {
                            // 再次点击同一 chip = 取消筛选
                            app.connection_protocol_filter =
                                if app.connection_protocol_filter == Some(protocol) {
                                    None
                                } else {
                                    Some(protocol)
                                };
                            cx.notify();
                        }),
                    ),
            );
        }

        row
    }

    #[allow(clippy::too_many_arguments)]
    fn render_group(
        &self,
        window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
        id: &'static str,
        content_id: &'static str,
        title: String,
        is_expanded: bool,
        rows: Vec<ConnectionRow>,
        new_button_id: &'static str,
        is_client: bool,
        force_expand: bool,
        theme: &Theme,
        dark: bool,
    ) -> Div {
        // 筛选（搜索词或协议）期间强制展开，否则命中项会被折叠状态藏起来
        let expanded = is_expanded || force_expand;

        let new_connection_button = div()
            .id(new_button_id)
            .p_1()
            .cursor_pointer()
            .child(Icon::new(CustomIconName::FilePlusCorner).text_color(theme.primary))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(
                    move |app: &mut NetAssistantApp,
                          _event: &MouseDownEvent,
                          window: &mut Window,
                          cx: &mut Context<NetAssistantApp>| {
                        // 阻止事件传播，防止点击穿透到展开事件
                        cx.stop_propagation();
                        app.open_new_connection(is_client, window, cx);
                    },
                ),
            );

        let header = div()
            .id(id)
            .px_2()
            .py_1()
            .flex()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .rounded_md()
            .hover(|style| style.bg(theme.secondary))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_medium()
                            .text_color(theme.muted_foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .font_family(theme.mono_font_family.clone())
                            .text_color(theme.muted_foreground)
                            .child(rows.len().to_string()),
                    )
                    .child(new_connection_button),
            )
            .child(
                Icon::new(if expanded {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .size(px(12.0))
                .text_color(theme.muted_foreground),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |app, _event, _window, _cx| {
                    if is_client {
                        app.client_expanded = !app.client_expanded;
                    } else {
                        app.server_expanded = !app.server_expanded;
                    }
                }),
            );

        let mut content = div().id(content_id).flex().flex_col().gap_1().pt_1().pl_1();
        if expanded {
            for row in rows {
                content = content.child(self.render_row(window, cx, row, theme, dark));
            }
        }

        div().flex().flex_col().child(header).child(content)
    }

    fn render_row(
        &self,
        _window: &mut Window,
        cx: &mut Context<NetAssistantApp>,
        row: ConnectionRow,
        theme: &Theme,
        dark: bool,
    ) -> impl IntoElement {
        let is_active = self.app.active_tab == row.id;
        let is_open = self.app.connection_tabs.contains_key(&row.id);

        // 右键菜单：闭包在菜单打开时才构建，故先捕获弱引用与 id
        let menu_app_weak = cx.entity().downgrade();
        let menu_conn_id = row.id.clone();
        let menu_is_client = row.is_client;
        let menu_edit_app = menu_app_weak.clone();
        let menu_edit_id = menu_conn_id.clone();
        let menu_rename_app = menu_app_weak.clone();
        let menu_rename_id = menu_conn_id.clone();
        let menu_copy_app = menu_app_weak.clone();
        let menu_copy_id = menu_conn_id.clone();
        let menu_delete_app = menu_app_weak.clone();
        let menu_delete_id = menu_conn_id.clone();

        let label = row.label.clone();
        let row_id = row.id.clone();
        let row_id_hover = row.id.clone();
        let row_id_close = row.id.clone();
        let is_client = row.is_client;
        let title = row.title().to_string();
        // 已打开 + 该行正被悬停 → 圆点让位给"关闭"×
        let show_close = is_open && self.app.hovered_connection.as_deref() == Some(row.id.as_str());
        // 错误状态：关闭的标签页也要能从列表直接看出哪条连接出过问题
        let has_error = self.app.connection_tabs.get(&row.id).map_or(false, |tab| {
            !tab.error_queue.is_empty() || tab.error_message.is_some()
        });

        div()
            .id(format!("conn-row-{}", row.id))
            .h(px(30.0))
            .flex()
            .items_center()
            .gap_2()
            .pl(px(6.0))
            .pr(px(6.0))
            .rounded_md()
            .cursor_pointer()
            .on_hover(cx.listener(move |app, hovered: &bool, _window, cx| {
                let is_this = app.hovered_connection.as_deref() == Some(row_id_hover.as_str());
                if *hovered {
                    if !is_this {
                        app.hovered_connection = Some(row_id_hover.clone());
                        cx.notify();
                    }
                } else if is_this {
                    // 只在"仍是本行"时清空，避免相邻行的退出事件覆盖新进入的行
                    app.hovered_connection = None;
                    cx.notify();
                }
            }))
            .when(is_active, |el| el.bg(theme.accent))
            .when(!is_active, |el| el.hover(|style| style.bg(theme.secondary)))
            // 活跃标记：左侧 2px 主色竖条（绝对定位，不改变行内布局）
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(6.0))
                    .w(px(2.0))
                    .h(px(18.0))
                    .rounded(px(1.0))
                    .when(is_active, |bar| bar.bg(theme.primary)),
            )
            .child(protocol_badge(
                row.protocol,
                dark,
                px(18.0),
                theme.mono_font_family.clone(),
            ))
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_sm()
                    .when(is_active, |el| el.text_color(theme.accent_foreground))
                    .when(!is_active, |el| el.text_color(theme.foreground))
                    .child(title),
            )
            // 行尾槽位：固定 14px，hover 时圆点换成 × 也不会让文本左右跳
            .child(
                div()
                    .w(px(14.0))
                    .h(px(14.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(show_close, |slot| {
                        slot.child(
                            div()
                                .id(format!("conn-row-close-{}", row_id_close))
                                .w(px(14.0))
                                .h(px(14.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(3.0))
                                .cursor_pointer()
                                .hover(|style| style.bg(theme.border))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(theme.muted_foreground)
                                        .child("×"),
                                )
                                .on_mouse_down(MouseButton::Left, {
                                    let close_id = row_id_close.clone();
                                    cx.listener(move |app, _event, _window, cx| {
                                        // 阻止冒泡：关标签不应顺带把该连接激活
                                        cx.stop_propagation();
                                        app.close_tab_and_fix_active(close_id.clone(), cx);
                                    })
                                }),
                        )
                    })
                    .when(!show_close, |slot| {
                        slot.child(
                            div()
                                .w(px(7.0))
                                .h(px(7.0))
                                .rounded(px(4.0))
                                .when(is_open, |dot| dot.bg(theme.primary))
                                .when(has_error, |dot| dot.bg(theme.danger))
                                .when(!is_open && !has_error, |dot| {
                                    dot.border_1()
                                        .border_color(theme.muted_foreground.alpha(0.45))
                                }),
                        )
                    }),
            )
            .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(
                    move |app: &mut NetAssistantApp,
                          _event: &MouseDownEvent,
                          window: &mut Window,
                          cx: &mut Context<NetAssistantApp>| {
                        // 直接使用连接配置的原始ID作为标签页ID
                        let tab_id = row_id.clone();

                        let connection_config = if is_client {
                            let client_configs = app.storage.client_connections();
                            match client_configs.iter().find(|c| {
                                matches!(c, ConnectionConfig::Client(client) if client.id == row_id)
                            }) {
                                Some(config) => (*config).clone(),
                                None => return,
                            }
                        } else {
                            let server_configs = app.storage.server_connections();
                            match server_configs.iter().find(|c| {
                                matches!(c, ConnectionConfig::Server(server) if server.id == row_id)
                            }) {
                                Some(config) => (*config).clone(),
                                None => return,
                            }
                        };

                        app.ensure_tab_exists(tab_id.clone(), connection_config, window, cx);
                        app.active_tab = tab_id;
                        cx.notify();
                    },
                ),
            )
            // 右键菜单: 编辑 / 重命名 / 复制 / 删除
            .context_menu(move |menu, _window, _cx| {
                menu.item(
                    PopupMenuItem::new(t!("context_menu.edit").to_string()).on_click({
                        let app = menu_edit_app.clone();
                        let conn_id = menu_edit_id.clone();
                        move |_, window, cx| {
                            let Some(app) = app.upgrade() else {
                                return;
                            };
                            app.update(cx, |app, cx| {
                                app.open_edit_connection(conn_id.clone(), window, cx);
                            });
                        }
                    }),
                )
                .item(
                    PopupMenuItem::new(t!("context_menu.rename").to_string()).on_click({
                        let app = menu_rename_app.clone();
                        let conn_id = menu_rename_id.clone();
                        move |_, window, cx| {
                            let Some(app) = app.upgrade() else {
                                return;
                            };
                            app.update(cx, |app, cx| {
                                app.open_rename_connection(conn_id.clone(), window, cx);
                            });
                        }
                    }),
                )
                .item(
                    PopupMenuItem::new(t!("context_menu.duplicate").to_string()).on_click({
                        let app = menu_copy_app.clone();
                        let conn_id = menu_copy_id.clone();
                        move |_, window, cx| {
                            let Some(app) = app.upgrade() else {
                                return;
                            };
                            app.update(cx, |app, cx| {
                                app.open_copy_connection(conn_id.clone(), window, cx);
                            });
                        }
                    }),
                )
                .separator()
                .item(
                    PopupMenuItem::new(t!("context_menu.delete").to_string()).on_click({
                        let app = menu_delete_app.clone();
                        let conn_id = menu_delete_id.clone();
                        let is_client = menu_is_client;
                        move |_, _window, cx| {
                            let Some(app) = app.upgrade() else {
                                return;
                            };
                            app.update(cx, |app, cx| {
                                // 直接使用连接配置的原始ID作为标签页ID
                                app.close_tab(conn_id.clone(), cx);
                                if is_client {
                                    app.storage.remove_client_connection(&conn_id);
                                } else {
                                    app.storage.remove_server_connection(&conn_id);
                                }
                                cx.notify();
                            });
                        }
                    }),
                )
            })
    }
}
