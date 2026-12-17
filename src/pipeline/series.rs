// 图表序列（独立于消息保留窗口的环形缓冲）
//
// 规划 D16：消息窗口只是显示用的保留策略，图表需要看更长的时间跨度，
// 因此序列不随 `keep_last` 淘汰；容量由图表配置的 `window` 决定。
// 规划 H2：序列点带指纹，切换管道后旧点不参与绘制。

use std::collections::VecDeque;

/// 一个序列点：(x, y)
pub type SeriesPoint = (f64, f64);

/// 单连接的图表点集
#[derive(Debug, Default)]
pub struct SeriesStore {
    points: VecDeque<SeriesPoint>,
    /// 指纹：管道指纹 ^ 图表表达式指纹；不匹配即说明配置变了
    fp: u64,
    cap: usize,
}

impl SeriesStore {
    pub fn new() -> Self {
        Self {
            points: VecDeque::new(),
            fp: 0,
            cap: 500,
        }
    }

    /// 确认当前序列属于哪套配置；配置变化时清空旧点。
    pub fn ensure(&mut self, fp: u64, cap: usize) {
        let cap = cap.max(10);
        if self.fp != fp {
            self.fp = fp;
            self.points.clear();
        }
        if self.cap != cap {
            self.cap = cap;
            while self.points.len() > self.cap {
                self.points.pop_front();
            }
        }
    }

    /// 追加一个点（超出容量时丢最旧的）
    pub fn push(&mut self, x: f64, y: f64) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        self.points.push_back((x, y));
        while self.points.len() > self.cap {
            self.points.pop_front();
        }
    }

    pub fn points(&self) -> &VecDeque<SeriesPoint> {
        &self.points
    }

    pub fn clear(&mut self) {
        self.points.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capacity_and_fingerprint_reset() {
        let mut store = SeriesStore::new();
        store.ensure(1, 10);
        for i in 0..50 {
            store.push(i as f64, i as f64);
        }
        assert_eq!(store.points().len(), 10);
        assert_eq!(store.points().back(), Some(&(49.0, 49.0)));

        // 配置变化：旧点清空
        store.ensure(2, 10);
        assert!(store.points().is_empty());
    }

    /// 非有限值不入队（NaN / 1e400 之类），避免图表坐标轴被拉坏
    #[test]
    fn test_non_finite_points_ignored() {
        let mut store = SeriesStore::new();
        store.ensure(1, 100);
        store.push(f64::NAN, 1.0);
        store.push(1.0, f64::INFINITY);
        assert!(store.points().is_empty());
    }
}
