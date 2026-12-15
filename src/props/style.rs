//! 属性面板的外观：分节标题行长什么样、名称和控件怎么排、行距和留白，外加四套现成的搭配。
//! 颜色还是都从 `Palette` 取，这里只说形状。

use gpui_kit::{Pixels, SharedString, px};

/// 分节标题行的样子。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SectionLook {
    /// 标题行是一条有底色的横带，正文里的行通栏铺开（Unity、Blender 的属性面板）。
    #[default]
    Band,
    /// 标题行只有折角箭头和文字，分节之间一条细线；正文缩进到标题文字下面（Figma、Unreal）。
    Plain,
    /// 每一节是一张带边框的卡片，行与行之间一条细线（macOS 的设置、Xcode）。
    Card,
}

/// 一行里名称和控件怎么排。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RowLayout {
    /// 名称在左，控件在右，占同一行。
    #[default]
    Inline,
    /// 名称在上，控件占满一行：面板窄、或者控件本身带着名称的时候用。
    Stacked,
}

/// 行距和留白。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// 行挨着行。
    Compact,
    /// 不挤不松。
    #[default]
    Comfortable,
    /// 行与行之间留出空来。
    Spacious,
}

/// 折角箭头在标题行的哪一头。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    /// 在标题前面。
    #[default]
    Leading,
    /// 在标题行的末尾。
    Trailing,
}

/// 属性面板的外观。四套现成的在 [`PropertyStyle`](self#implementations) 上，
/// 也能拿一套来改：
///
/// ```no_run
/// use anycms_gpui::PropertyStyle;
///
/// // 横带标题、通栏的行，再加上隔行的浅底。
/// let striped_inspector = PropertyStyle {
///     striped: true,
///     ..PropertyStyle::inspector()
/// };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct PropertyStyle {
    pub sections: SectionLook,
    pub rows: RowLayout,
    pub density: Density,
    pub chevron: Side,
    /// 名称列的宽度；名称放不下一行就截断。
    pub label_width: f32,
    /// 隔一行铺一层浅底。
    pub striped: bool,
    /// 标题行和正文四周留白；不留的话横带和行通栏铺到面板两边。
    pub inset: bool,
    /// 折角箭头、恢复默认值、搜索、必填标记、出错说明这些图标。
    pub icons: PropertyIcons,
}

impl Default for PropertyStyle {
    fn default() -> Self {
        Self::inspector()
    }
}

impl PropertyStyle {
    /// 游戏引擎的检查器：横带标题，名称和标题文字对齐，行通栏铺开，悬停整行变色。
    pub fn inspector() -> Self {
        Self {
            sections: SectionLook::Band,
            rows: RowLayout::Inline,
            density: Density::Comfortable,
            chevron: Side::Leading,
            label_width: 88.0,
            striped: false,
            inset: false,
            icons: PropertyIcons::default(),
        }
    }

    /// 设计工具（Figma、Sketch）那一类：细线分开的标题，紧凑的行，正文四周留白。
    pub fn designer() -> Self {
        Self {
            sections: SectionLook::Plain,
            density: Density::Compact,
            label_width: 76.0,
            inset: true,
            ..Self::inspector()
        }
    }

    /// 分组的设置：每一节是一张卡片，行与行之间一条细线，折角箭头在末尾。
    pub fn settings() -> Self {
        Self {
            sections: SectionLook::Card,
            chevron: Side::Trailing,
            label_width: 112.0,
            inset: true,
            ..Self::inspector()
        }
    }

    /// 老的那一套自由函数（`property_panel`、`property_section`、`property_row`）画出来的样子：
    /// 细线分开的分节、名称列固定宽。从它们换到 `PropertyPanel` 时用它，样子不变，但有了滚动条。
    pub fn classic() -> Self {
        Self {
            sections: SectionLook::Plain,
            label_width: crate::fields::FIELD_LABEL_WIDTH,
            inset: false,
            ..Self::inspector()
        }
    }

    /// 名称在上、控件在下的表单。
    pub fn form() -> Self {
        Self {
            sections: SectionLook::Plain,
            rows: RowLayout::Stacked,
            inset: true,
            ..Self::inspector()
        }
    }

    /// 行与行之间的距离。
    pub fn row_gap(&self) -> Pixels {
        px(match self.density {
            Density::Compact => 2.0,
            Density::Comfortable => 4.0,
            Density::Spacious => 8.0,
        })
    }

    /// 正文左右各留的空白。
    pub fn padding(&self) -> Pixels {
        px(match self.density {
            Density::Compact => 8.0,
            Density::Comfortable => 10.0,
            Density::Spacious => 12.0,
        })
    }

    /// 分节标题行的高。
    pub fn header_height(&self) -> Pixels {
        px(match self.density {
            Density::Compact => 24.0,
            Density::Comfortable => 28.0,
            Density::Spacious => 32.0,
        })
    }

    /// [`Self::inset`] 留出来的那一圈空白。
    pub fn inset_padding(&self) -> Pixels {
        match self.inset {
            true => px(INSET),
            false => px(0.0),
        }
    }
}

/// [`PropertyStyle::inset`] 留的那一圈。
pub const INSET: f32 = 12.0;

/// 属性面板上的图标：svg 的路径。默认取 gpui-kit 自带的那套，应用可以换成自己的。
///
/// ```no_run
/// use anycms_gpui::{PropertyIcons, PropertyStyle};
///
/// let style = PropertyStyle {
///     icons: PropertyIcons {
///         reset: "icons/undo.svg".into(),
///         ..PropertyIcons::default()
///     },
///     ..PropertyStyle::inspector()
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyIcons {
    /// 分节展开着，点了收起。
    pub collapse: SharedString,
    /// 分节收着，点了展开。
    pub expand: SharedString,
    /// 这一行改过默认值，点了恢复。
    pub reset: SharedString,
    /// 搜索框开头的放大镜。
    pub search: SharedString,
    /// 必填的行，名称前面的标记（一颗星号）。
    pub required: SharedString,
    /// 出错说明前面的感叹号。
    pub invalid: SharedString,
}

impl Default for PropertyIcons {
    fn default() -> Self {
        use gpui_kit::assets::IconName as I;

        Self {
            collapse: I::ChevronDown.path(),
            expand: I::ChevronRight.path(),
            reset: I::Undo2.path(),
            search: I::Search.path(),
            required: I::Asterisk.path(),
            invalid: I::CircleAlert.path(),
        }
    }
}
