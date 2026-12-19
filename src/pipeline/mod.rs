// 消息展示管线（解密 / 解析 / 取值 / 图表）
//
// 规划见 plans/plan-message-pipeline.md，语言参考见 docs/pipeline-language.md。
// 本模块只做纯逻辑（解析、求值、编解码、密钥读取），不依赖 UI；
// 运行时接入（入队计算、三态计数、图表序列）在 app.rs / message.rs。

pub mod codec;
pub mod eval;
pub mod highlight;
pub mod model;
pub mod parse;
pub mod registry;
pub mod secret;
pub mod series;
pub mod store;
pub mod value;

#[cfg(test)]
mod tests_vectors;

pub use model::{ChartAxis, ChartView, DisplayPipeline, DisplayPipelines, ViewSelection};
pub use series::SeriesStore;
pub use store::{CompiledChart, CompiledPipeline};
