// 图表绘制与统计：对话框与消息区停靠条共用
//
// 口径：只画真实收到的点，不补零、不插值；"最近 N 点"只影响绘制切片，
// 序列本身仍保留（切换显示档位不会丢历史）。

use chrono::{Local, TimeZone, Utc};
use gpui_kit::component::chart::LineChart;
use gpui_kit::*;
use std::collections::VecDeque;

use crate::pipeline::series::SeriesPoint;
use crate::pipeline::value::format_number;

/// 横轴标签：epoch 秒 / 毫秒转本地时间，其余按数值显示。
pub fn series_label(x: f64) -> SharedString {
    // 兼容两种常见横轴口径：epoch 秒（rx.received_at）与 epoch 毫秒（epoch_ms）。
    // 秒级时间戳在本世纪不会达到 1e11，所以超过它一律按毫秒处理。
    let seconds = if x >= 100_000_000_000.0 {
        x / 1000.0
    } else {
        x
    };
    // 2000-01-01 之前的时间戳（老设备对时失败）仍按数值显示，避免把普通数值误当时间
    if (946_684_800.0..4_102_444_800.0).contains(&seconds) {
        let millis = (seconds * 1000.0).round() as i64;
        if let Some(at) = Utc.timestamp_millis_opt(millis).single() {
            return SharedString::from(at.with_timezone(&Local).format("%H:%M:%S").to_string());
        }
    }
    SharedString::from(format_number(x))
}

/// 取最近 `display` 个点（不足则全取）
pub fn visible_points(points: &VecDeque<SeriesPoint>, display: usize) -> Vec<SeriesPoint> {
    let skip = points.len().saturating_sub(display);
    points.iter().skip(skip).copied().collect()
}

/// 可见点集的统计（与图形同源：只算当前显示的 N 点）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartStats {
    pub count: usize,
    pub mean: f64,
    pub max: f64,
}

pub fn chart_stats(points: &[SeriesPoint]) -> Option<ChartStats> {
    let mut sum = 0.0;
    let mut max = f64::NEG_INFINITY;
    for (_, y) in points {
        sum += *y;
        max = max.max(*y);
    }
    (!points.is_empty()).then(|| ChartStats {
        count: points.len(),
        mean: sum / points.len() as f64,
        max,
    })
}

/// 统计数值显示：保留 3 位小数，去掉多余的 0
pub fn format_stat(value: f64) -> String {
    let rounded = (value * 1000.0).round() / 1000.0;
    format_number(rounded)
}

/// 图表主体（网格 / 刻度 / 悬浮提示）。
///
/// 调用方负责空态与错误态；这里只画有点的情况。
pub fn chart_body(points: &[SeriesPoint], interactive: bool) -> AnyElement {
    // 点多时关点标记，避免 500 个圆点糊成一条带
    let show_dots = points.len() <= 60;
    let mut chart = LineChart::<(f64, f64), SharedString, f64>::new(points.iter().copied())
        .x(|point| series_label(point.0))
        .y(|point| point.1)
        .grid(true)
        .grid_dashed(true)
        .x_axis(true)
        .y_axis(true)
        .x_tick_count(6)
        .interactive(interactive)
        .tooltip_title(|point| series_label(point.0))
        .tooltip_value(|_, value| SharedString::from(format_stat(value)));
    if show_dots {
        chart = chart.dot();
    }
    chart.into_any_element()
}

/// 折叠态火花线：只要形状，不要轴/网格/交互/入场动画。
///
/// 点集由调用方按显示档位切好（与统计同源），这里不再采样。`id` 必须稳定，
/// 停靠条每次收到消息都会重建元素，换 id 会让路径缓存失效并重放入场动画。
pub fn sparkline(id: impl Into<ElementId>, points: &[SeriesPoint]) -> AnyElement {
    // 横轴用点序号等距排布：折叠条不显示刻度，也避免同秒时间戳标签重复
    LineChart::new(points.iter().enumerate().map(|(i, (_, y))| (i, *y)))
        .id(id)
        .x(|(i, _)| SharedString::from(i.to_string()))
        .y(|(_, y)| *y)
        .grid(false)
        .x_axis(false)
        .y_axis(false)
        .interactive(false)
        .appear(false)
        .y_padding(2.0, 2.0)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    // 只导入被测函数：父模块把 gpui_kit 全量 glob 进来了，其中也含名为
    // `test` 的属性宏，`use super::*` 会让内建 `#[test]` 解析成它而无限展开。
    use super::{chart_stats, format_stat, series_label, visible_points};
    use crate::pipeline::series::SeriesPoint;
    use std::collections::VecDeque;

    fn deck(points: &[(f64, f64)]) -> VecDeque<SeriesPoint> {
        points.iter().copied().collect()
    }

    #[test]
    fn test_visible_points_keeps_tail() {
        let points = deck(&[(1.0, 1.0), (2.0, 2.0), (3.0, 3.0), (4.0, 4.0)]);
        assert_eq!(visible_points(&points, 2), vec![(3.0, 3.0), (4.0, 4.0)]);
        // 显示点数多于实际：全取
        assert_eq!(visible_points(&points, 100).len(), 4);
        assert!(visible_points(&points, 0).is_empty());
    }

    #[test]
    fn test_chart_stats_only_visible() {
        let points = [(1.0, 10.0), (2.0, 20.0), (3.0, 40.0)];
        let stats = chart_stats(&points).unwrap();
        assert_eq!(stats.count, 3);
        assert_eq!(stats.mean, 70.0 / 3.0);
        assert_eq!(stats.max, 40.0);
        assert!(chart_stats(&[]).is_none());
    }

    #[test]
    fn test_format_stat_trims() {
        assert_eq!(format_stat(23.5), "23.5");
        assert_eq!(format_stat(1.23456), "1.235");
        assert_eq!(format_stat(2.0), "2");
    }

    /// 同一个时刻，用秒或毫秒作为横轴时标签必须一致（epoch_ms 是常见写法）
    #[test]
    fn test_series_label_seconds_and_millis_agree() {
        let seconds = series_label(1_700_000_000.0).to_string();
        let millis = series_label(1_700_000_000_000.0).to_string();
        assert_eq!(seconds, millis);
        assert_ne!(seconds, "1700000000", "时间戳不应直接显示为数字");
    }

    /// 普通数值不能被误当成时间
    #[test]
    fn test_series_label_plain_number() {
        assert_eq!(series_label(23.5).to_string(), "23.5");
        assert_eq!(series_label(0.0).to_string(), "0");
    }
}
