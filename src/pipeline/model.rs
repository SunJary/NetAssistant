// 管道与视图的持久化模型（全部字段 serde default，旧配置零迁移）

use crate::message::MessageDisplayMode;
use serde::{Deserialize, Serialize};

/// 管道集合（配置文件里的 `display_pipelines`）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayPipelines {
    /// schema 版本（当前 1）
    #[serde(default = "default_version")]
    pub v: u32,
    #[serde(default)]
    pub items: Vec<DisplayPipeline>,
}

fn default_version() -> u32 {
    1
}

impl Default for DisplayPipelines {
    fn default() -> Self {
        Self {
            v: default_version(),
            items: Vec::new(),
        }
    }
}

impl DisplayPipelines {
    pub fn find(&self, id: &str) -> Option<&DisplayPipeline> {
        self.items.iter().find(|pipeline| pipeline.id == id)
    }

    pub fn find_mut(&mut self, id: &str) -> Option<&mut DisplayPipeline> {
        self.items.iter_mut().find(|pipeline| pipeline.id == id)
    }

    /// 新增或按 id 原地替换（保持列表顺序）
    pub fn upsert(&mut self, pipeline: DisplayPipeline) {
        match self.find_mut(&pipeline.id) {
            Some(existing) => *existing = pipeline,
            None => self.items.push(pipeline),
        }
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|pipeline| pipeline.id != id);
        before != self.items.len()
    }
}

/// 一条命名管道：一行一步
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayPipeline {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub steps: Vec<String>,
}

/// 某连接当前选中的视图（`pipeline_id = None` 即原始视图）
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ViewSelection {
    #[serde(default)]
    pub pipeline_id: Option<String>,
    #[serde(default)]
    pub format: MessageDisplayMode,
}

impl ViewSelection {
    pub fn is_raw(&self) -> bool {
        self.pipeline_id.is_none()
    }
}

/// 图表保留点数下限（序列环形缓冲的内部容量，不出现在界面）
pub const CHART_RETAIN_MIN: usize = 2000;

/// 图表保留点数上限（防止手改配置喂进过大的容量）
pub const CHART_RETAIN_MAX: usize = 200_000;

/// 可选显示点数（停靠条与对话框共用；50 档是折叠态火花线的默认密度）
pub const CHART_DISPLAY_CHOICES: [usize; 4] = [50, 100, 500, 2000];

/// 图表表达式所属的轴：错误文案与字段选择器共用同一套标签
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartAxis {
    X,
    Y,
}

impl ChartAxis {
    pub fn label(self) -> String {
        match self {
            Self::X => crate::i18n::tr("pipeline_error.axis_x", &[]),
            Self::Y => crate::i18n::tr("pipeline_error.axis_y", &[]),
        }
    }
}

/// 图表视图配置（每连接一份）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartView {
    /// 目前只有 line
    #[serde(default = "default_kind")]
    pub kind: String,
    /// 横轴表达式；空 = 接收时间
    #[serde(default)]
    pub x: String,
    /// 纵轴表达式
    #[serde(default = "default_y")]
    pub y: String,
    /// 保留点数（环形缓冲容量）；旧配置可能是 500，读取时按 `retain_cap` 抬到下限
    #[serde(default = "default_window")]
    pub window: usize,
    /// 显示最近多少个点（默认 50，只影响绘制，不丢历史）
    #[serde(default = "default_display")]
    pub display: usize,
}

fn default_kind() -> String {
    "line".to_string()
}

fn default_y() -> String {
    "float(self)".to_string()
}

fn default_window() -> usize {
    CHART_RETAIN_MIN
}

fn default_display() -> usize {
    50
}

impl ChartView {
    /// 实际保留容量：至少 `CHART_RETAIN_MIN`，保证最大显示档位不丢历史
    pub fn retain_cap(&self) -> usize {
        self.window.clamp(CHART_RETAIN_MIN, CHART_RETAIN_MAX)
    }

    /// 实际显示点数：夹在 `[10, 保留容量]`
    pub fn display_points(&self) -> usize {
        self.display.clamp(10, self.retain_cap())
    }
}

impl Default for ChartView {
    fn default() -> Self {
        Self {
            kind: default_kind(),
            x: String::new(),
            y: default_y(),
            window: default_window(),
            display: default_display(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_legacy_empty_json_reads_defaults() {
        let config: DisplayPipelines = serde_json::from_str("{}").unwrap();
        assert_eq!(config.v, 1);
        assert!(config.items.is_empty());
    }

    #[test]
    fn test_upsert_keeps_order() {
        let mut config = DisplayPipelines::default();
        let first = DisplayPipeline {
            id: "a".into(),
            name: "A".into(),
            steps: vec!["trim".into()],
        };
        config.upsert(first.clone());
        config.upsert(DisplayPipeline {
            id: "b".into(),
            name: "B".into(),
            steps: vec![],
        });
        config.upsert(DisplayPipeline {
            id: "a".into(),
            name: "A2".into(),
            steps: vec![],
        });
        assert_eq!(config.items.len(), 2);
        assert_eq!(config.items[0].name, "A2");
        assert!(config.remove("a"));
        assert!(!config.remove("a"));
    }

    #[test]
    fn test_selection_defaults_to_raw() {
        let selection: ViewSelection = serde_json::from_str("{}").unwrap();
        assert!(selection.is_raw());
        assert_eq!(selection.format, MessageDisplayMode::Normal);
    }

    /// 旧配置只有 window=500、没有 display：套用新默认 50 点，保留容量抬到下限
    #[test]
    fn test_legacy_chart_view_reads_display() {
        let view: ChartView = serde_json::from_str(r#"{"y":"float(self)","window":500}"#).unwrap();
        assert_eq!(view.display, 50);
        assert_eq!(view.retain_cap(), CHART_RETAIN_MIN);
        assert_eq!(view.display_points(), 50);
    }

    /// display 不能超过保留容量，也不能小于 10
    #[test]
    fn test_chart_display_clamped() {
        let view = ChartView {
            window: CHART_RETAIN_MIN,
            display: 5,
            ..ChartView::default()
        };
        assert_eq!(view.display_points(), 10);

        let view = ChartView {
            window: 0,
            display: 99_999,
            ..ChartView::default()
        };
        assert_eq!(view.retain_cap(), CHART_RETAIN_MIN);
        assert_eq!(view.display_points(), CHART_RETAIN_MIN);
    }
}
