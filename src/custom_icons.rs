use gpui_kit::SharedString;
use gpui_kit::component::{IconName, IconNamed};

/// 自定义图标名称枚举，扩展了 gpui-component 的 IconName
#[derive(Clone)]
pub enum CustomIconName {
    // 包含所有 gpui-component 内置图标
    IconName(IconName),
    // 添加自定义图标
    FilePlusCorner,
    /// 普通文件（Hash 块文件条）
    File,
    Pencil,
    Braces,
    Minimize2,
    /// JSON 分栏聚焦（展开占满本栏）
    Maximize2,
    Languages,
    /// 发送任务面板(list-checks)
    ListChecks,
    CirclePlay,
    CirclePause,
    CircleStop,
    Repeat,
    Trash2,
    /// 工具箱入口
    Wrench,
    /// 更新/下载
    Download,
    /// 服务端客户端列表
    Users,
    /// MQTT 订阅 / 主题树
    ListTree,
}

impl From<IconName> for CustomIconName {
    fn from(value: IconName) -> Self {
        CustomIconName::IconName(value)
    }
}

impl IconNamed for CustomIconName {
    fn path(self) -> SharedString {
        match self {
            // 转发内置图标路径
            CustomIconName::IconName(icon_name) => icon_name.path(),
            // 自定义图标路径（使用与内置图标相同的格式）
            CustomIconName::FilePlusCorner => "icons/file-plus-corner.svg".into(),
            CustomIconName::File => "icons/file.svg".into(),
            CustomIconName::Pencil => "icons/pencil.svg".into(),
            CustomIconName::Braces => "icons/braces.svg".into(),
            CustomIconName::Minimize2 => "icons/minimize-2.svg".into(),
            CustomIconName::Maximize2 => "icons/maximize-2.svg".into(),
            CustomIconName::Languages => "icons/languages.svg".into(),
            CustomIconName::ListChecks => "icons/list-checks.svg".into(),
            CustomIconName::CirclePlay => "icons/circle-play.svg".into(),
            CustomIconName::CirclePause => "icons/circle-pause.svg".into(),
            CustomIconName::CircleStop => "icons/circle-stop.svg".into(),
            CustomIconName::Repeat => "icons/repeat.svg".into(),
            CustomIconName::Trash2 => "icons/trash-2.svg".into(),
            CustomIconName::Wrench => "icons/wrench.svg".into(),
            CustomIconName::Download => "icons/download.svg".into(),
            CustomIconName::Users => "icons/users.svg".into(),
            CustomIconName::ListTree => "icons/list-tree.svg".into(),
        }
    }
}
