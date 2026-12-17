// 已连接时长标签（独立浅层实体）
//
// 「已连接 Ns」每秒都在变化，但 GPUI 只在 notify 时才重绘。若由根视图每秒
// notify，整棵界面元素树都会被重建；这里把它做成独立实体，自己的 1s ticker
// 只重绘这一行文本，消息列表等大块内容完全不参与。
//
// ticker 仅在已连接时运行（render 时按需启动，断开后自动退出），
// 因此同一时刻最多只有一个在跑（只有活动标签页会渲染）。

use std::time::{Duration, Instant};

use gpui_kit::*;

pub struct UptimeLabel {
    /// 连接建立时刻；None = 未连接（显示 "—"）
    connected_at: Option<Instant>,
    /// 1s ticker 是否已启动
    ticking: bool,
}

impl UptimeLabel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let _ = cx;
        Self {
            connected_at: None,
            ticking: false,
        }
    }

    /// 连接建立/断开时同步（由网络事件处理调用）
    pub fn set_connected_at(&mut self, at: Option<Instant>, cx: &mut Context<Self>) {
        self.connected_at = at;
        if at.is_some() {
            self.ensure_ticking(cx);
        }
        cx.notify();
    }

    /// 按需启动 1s ticker：没有连接就直接返回，断开后循环自行退出
    fn ensure_ticking(&mut self, cx: &mut Context<Self>) {
        if self.ticking || self.connected_at.is_none() {
            return;
        }
        self.ticking = true;
        cx.spawn(
            async move |this: WeakEntity<Self>, async_cx: &mut AsyncApp| {
                loop {
                    async_cx
                        .background_executor()
                        .timer(Duration::from_secs(1))
                        .await;
                    let keep = this.update(async_cx, |label, cx| {
                        if label.connected_at.is_some() {
                            cx.notify();
                            true
                        } else {
                            false
                        }
                    });
                    if !keep.unwrap_or(false) {
                        let _ = this.update(async_cx, |label, _| label.ticking = false);
                        break;
                    }
                }
            },
        )
        .detach();
    }

    /// 时长文案：<1m 显示秒，<1h 显示 m/s，其余 h/m
    fn text(&self) -> String {
        match self.connected_at {
            Some(at) => {
                let secs = at.elapsed().as_secs();
                if secs < 60 {
                    format!("{}s", secs)
                } else if secs < 3600 {
                    format!("{}m{:02}s", secs / 60, secs % 60)
                } else {
                    format!("{}h{:02}m", secs / 3600, (secs % 3600) / 60)
                }
            }
            None => "—".to_string(),
        }
    }
}

impl Render for UptimeLabel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 切到该标签页时若已连接但 ticker 未启动，这里补上
        self.ensure_ticking(cx);
        // 颜色/字号由外层容器继承（消息区头部为次级色，状态栏为成功色）
        div().whitespace_nowrap().child(self.text())
    }
}
