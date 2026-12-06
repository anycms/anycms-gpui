//! 排布怎么写，面板往哪儿放。
//!
//! 一块区域的排布是 [`PortalLayout`]：横排、竖排、页签组，任意嵌套；分割的每个格位可以给大小，
//! 每个容器可以起名字。把一块面板放进已有的排布用 [`PortalTarget`]：并进哪个页签组、在哪一组旁边新开一组。

use std::sync::Arc;

use gpui_kit::base::Placement;
use gpui_kit::base::dock::{DockLayout, DockPlacement, PanelId, PanelView};
use gpui_kit::{Axis, Entity, Pixels, SharedString, px};

use super::panel::{PortalPanel, PortalPanelHandle};

/// 写了百分比的格位按父容器这么宽折算像素；同一层的格位都写了大小时按比例分，用不上这个数。
pub const PERCENT_BASIS: f32 = 1000.0;

/// 一块区域怎么排：横排、竖排或页签组，可以任意嵌套。一块面板自己也算一份排布（只有一页的页签组），
/// 所以格位里可以直接写面板。
///
/// ```no_run
/// use anycms_gpui::{PortalLayout, PortalPanel};
/// use gpui_kit::base::dock::{Panel, PanelEvent};
/// use gpui_kit::{App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, Styled as _, Window, div};
/// # struct Page(FocusHandle);
/// # impl Panel for Page { fn panel_name(&self) -> &'static str { "page" } }
/// # impl gpui_kit::EventEmitter<PanelEvent> for Page {}
/// # impl Focusable for Page { fn focus_handle(&self, _: &App) -> FocusHandle { self.0.clone() } }
/// # impl Render for Page {
/// #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full() }
/// # }
/// # impl PortalPanel for Page {}
///
/// fn layout(sources: Entity<Page>, preview: Entity<Page>, inspector: Entity<Page>) -> PortalLayout {
///     PortalLayout::row()
///         // 左边一开始 260 像素宽，右边占满余下的
///         .child_sized(PortalLayout::tabs().key("side").panel(sources), 260.0)
///         .child(
///             PortalLayout::column()
///                 .child(preview)
///                 .child_percent(inspector, 30.0),
///         )
/// }
/// ```
///
/// 用错了（往页签组里 `child`、往分割里 `panel`、给分割设 `active`）调试时断言，否则当没写。
#[derive(Clone)]
pub struct PortalLayout {
    kind: Kind,
    key: Option<SharedString>,
}

#[derive(Clone)]
enum Kind {
    Split {
        axis: Axis,
        children: Vec<(PortalLayout, Option<Pixels>)>,
    },
    Tabs {
        panels: Vec<(PanelId, Arc<dyn PanelView>)>,
        active: usize,
    },
}

impl PortalLayout {
    /// 横排：几个格位左右排开，中间是竖的分割条。
    pub fn row() -> Self {
        Self::split(Axis::Horizontal)
    }

    /// 竖排：几个格位上下排开，中间是横的分割条。
    pub fn column() -> Self {
        Self::split(Axis::Vertical)
    }

    /// 页签组：几块面板叠在一处，一次显示一页，其余的从标题行上选。
    pub fn tabs() -> Self {
        Self {
            key: None,
            kind: Kind::Tabs {
                panels: Vec::new(),
                active: 0,
            },
        }
    }

    /// 只有一页的页签组。和 `panel.into()` 一样。
    pub fn single<P: PortalPanel>(panel: Entity<P>) -> Self {
        Self::tabs().panel(panel)
    }

    fn split(axis: Axis) -> Self {
        Self {
            key: None,
            kind: Kind::Split {
                axis,
                children: Vec::new(),
            },
        }
    }

    /// 给这个容器起名字，之后 [`PortalTarget`] 可以按名字找到它。
    ///
    /// 名字跟着容器走。用户把里面的面板全拖走了，或者分割只剩一格被并掉了，或者排布被整体换掉，
    /// 这个名字就找不到了；从存盘恢复的排布也没有名字。
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// 加一个弹性格位：和别的弹性格位平分剩下的大小。格位里可以是一份排布，也可以直接是一块面板。
    pub fn child(self, child: impl Into<PortalLayout>) -> Self {
        self.slotted(child.into(), None)
    }

    /// 加一个固定大小的格位：一开始 `size` 像素宽（竖排时高），之后可以拖分割条。
    ///
    /// 同一层的格位都写了大小时按比例分，窗口大小变了比例不变；有弹性格位时，固定格位保持大小，
    /// 弹性格位拿走余下的。
    pub fn child_sized(self, child: impl Into<PortalLayout>, size: f32) -> Self {
        self.slotted(child.into(), Some(px(size)))
    }

    /// 加一个按百分比分大小的格位：`percent` 是占父容器的百分之几。
    ///
    /// 同一层的格位都写了大小（像素或百分比）才按比例分；混着弹性格位时，百分比按父容器
    /// [`PERCENT_BASIS`] 像素宽折成像素，当成固定大小。
    pub fn child_percent(self, child: impl Into<PortalLayout>, percent: f32) -> Self {
        debug_assert!(
            (0.0..=100.0).contains(&percent),
            "percent 是占父容器的百分之几：{percent}"
        );
        self.slotted(child.into(), Some(px(percent * PERCENT_BASIS / 100.0)))
    }

    fn slotted(mut self, child: PortalLayout, size: Option<Pixels>) -> Self {
        debug_assert!(
            matches!(self.kind, Kind::Split { .. }),
            "child、child_sized、child_percent 只能用在 row() 或 column() 上"
        );
        if let Kind::Split { children, .. } = &mut self.kind {
            children.push((child, size));
        }
        self
    }

    /// 往页签组里加一页，接在最后。
    pub fn panel<P: PortalPanel>(mut self, panel: Entity<P>) -> Self {
        debug_assert!(
            matches!(self.kind, Kind::Tabs { .. }),
            "panel、panels、active、show 只能用在 tabs() 上"
        );
        if let Kind::Tabs { panels, .. } = &mut self.kind {
            panels.push((
                PanelId::from(panel.entity_id()),
                Arc::new(PortalPanelHandle::new(panel)),
            ));
        }
        self
    }

    /// 往页签组里加几页，接在最后。
    pub fn panels<I, P>(self, panels: I) -> Self
    where
        I: IntoIterator<Item = Entity<P>>,
        P: PortalPanel,
    {
        panels.into_iter().fold(self, Self::panel)
    }

    /// 页签组一开始显示第几页，从 0 数。
    pub fn active(mut self, ix: usize) -> Self {
        debug_assert!(
            matches!(self.kind, Kind::Tabs { .. }),
            "panel、panels、active、show 只能用在 tabs() 上"
        );
        if let Kind::Tabs { active, .. } = &mut self.kind {
            *active = ix;
        }
        self
    }

    /// 页签组一开始显示这块面板；它不在这个组里就什么都不改。
    pub fn show<P: PortalPanel>(self, panel: &Entity<P>) -> Self {
        match self.index_of(PanelId::from(panel.entity_id())) {
            Some(ix) => self.active(ix),
            None => self,
        }
    }

    /// 这块面板在页签组里排第几页；不在，或者这不是页签组，返回空。
    pub(crate) fn index_of(&self, panel: PanelId) -> Option<usize> {
        match &self.kind {
            Kind::Tabs { panels, .. } => panels.iter().position(|(id, _)| *id == panel),
            Kind::Split { .. } => None,
        }
    }

    /// 引擎那边的同一个排布。
    pub(crate) fn lower(&self, cx: &gpui_kit::App) -> DockLayout {
        match &self.kind {
            Kind::Split { axis, children } => {
                let split = match axis {
                    Axis::Horizontal => DockLayout::h_split(),
                    Axis::Vertical => DockLayout::v_split(),
                };
                children.iter().fold(split, |split, (child, size)| {
                    split.child(child.lower(cx), *size)
                })
            }
            Kind::Tabs { panels, active } => panels
                .iter()
                .fold(DockLayout::tabs(), |tabs, (_, panel)| {
                    tabs.panel_view(Arc::clone(panel), cx)
                })
                .active_index(*active),
        }
    }

    /// 起了名字的容器，连同它里面的面板（从左到右、从上到下）。装进 portal 之后按面板把名字对回去。
    pub(crate) fn keys(&self) -> Vec<(SharedString, Vec<PanelId>)> {
        let mut keys = Vec::new();
        self.collect_keys(&mut keys);
        keys
    }

    fn collect_keys(&self, keys: &mut Vec<(SharedString, Vec<PanelId>)>) {
        if let Some(key) = &self.key {
            let panels = self.panel_ids();
            if !panels.is_empty() {
                keys.push((key.clone(), panels));
            }
        }
        if let Kind::Split { children, .. } = &self.kind {
            for (child, _) in children {
                child.collect_keys(keys);
            }
        }
    }

    /// 里面的面板，从左到右、从上到下。
    pub(crate) fn panel_ids(&self) -> Vec<PanelId> {
        match &self.kind {
            Kind::Split { children, .. } => children
                .iter()
                .flat_map(|(child, _)| child.panel_ids())
                .collect(),
            Kind::Tabs { panels, .. } => panels.iter().map(|(id, _)| *id).collect(),
        }
    }
}

impl std::fmt::Debug for PortalLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.describe())
    }
}

impl PortalLayout {
    /// 排布写成一行，日志和测试里看个大概。
    fn describe(&self) -> String {
        let prefix = match &self.key {
            Some(key) => format!("#{key} "),
            None => String::new(),
        };
        match &self.kind {
            Kind::Split { axis, children } => {
                let name = match axis {
                    Axis::Horizontal => "row",
                    Axis::Vertical => "column",
                };
                let children = children
                    .iter()
                    .map(|(child, size)| {
                        let size = match size {
                            Some(size) => format!("{}px", f32::from(*size)),
                            None => "flex".into(),
                        };
                        format!("{size} {}", child.describe())
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{prefix}{name}[{children}]")
            }
            Kind::Tabs { panels, active } => {
                format!("{prefix}tabs({}, {})", panels.len(), active)
            }
        }
    }
}

/// 一条停靠区（左、右、下）怎么开：里面放什么、多宽、开没开。
#[derive(Clone, Debug)]
pub struct PortalDock {
    pub(crate) layout: PortalLayout,
    pub(crate) size: Option<Pixels>,
    pub(crate) open: bool,
    pub(crate) collapsible: bool,
}

impl PortalDock {
    /// 一条开着的、可以收起的停靠区；多宽用上一次的，没有就取引擎的默认值。
    pub fn new(layout: PortalLayout) -> Self {
        Self {
            layout,
            size: None,
            open: true,
            collapsible: true,
        }
    }

    /// 多宽（底下的那条是多高）。
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(px(size));
        self
    }

    /// 一开始收着。
    pub fn collapsed(mut self) -> Self {
        self.open = false;
        self
    }

    /// 不让收起。
    pub fn fixed(mut self) -> Self {
        self.collapsible = false;
        self
    }
}

/// 一条停靠区现在的样子。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PortalDockState {
    /// 多宽（底下的那条是多高）。
    pub size: f32,
    pub open: bool,
    pub collapsible: bool,
}

/// 一块面板往哪儿放。
///
/// - [`PortalTarget::region`]：并进一条区域的第一个页签组，区域是空的就新开一组。
/// - [`PortalTarget::group`]：并进某个页签组，`at` 指定插在第几页，不指定接在最后。
/// - [`PortalTarget::beside`]：在某个容器旁边新开一组，`sized` 指定新组多宽。
///
/// 页签组用 [`PortalGroup`] 找：按名字，或者按「哪块面板所在的组」。
#[derive(Clone, Debug, PartialEq)]
pub enum PortalTarget {
    Region {
        region: DockPlacement,
        size: Option<Pixels>,
    },
    Group {
        group: PortalGroup,
        at: Option<usize>,
    },
    Beside {
        group: PortalGroup,
        placement: Placement,
        size: Option<Pixels>,
    },
}

impl PortalTarget {
    /// 并进一条区域的第一个页签组。
    pub fn region(region: DockPlacement) -> Self {
        Self::Region { region, size: None }
    }

    /// 并进某个页签组。
    pub fn group(group: impl Into<PortalGroup>) -> Self {
        Self::Group {
            group: group.into(),
            at: None,
        }
    }

    /// 在某个容器旁边新开一组。
    pub fn beside(group: impl Into<PortalGroup>, placement: Placement) -> Self {
        Self::Beside {
            group: group.into(),
            placement,
            size: None,
        }
    }

    /// 并进页签组时插在第几页，从 0 数。并进去的面板会显示出来。
    pub fn at(mut self, ix: usize) -> Self {
        if let Self::Group { at, .. } = &mut self {
            *at = Some(ix);
        } else {
            debug_assert!(false, "at 只能用在 group 上");
        }
        self
    }

    /// 新开一组或新开一条停靠区时多宽；并进已有的页签组用不上。
    pub fn sized(mut self, size: f32) -> Self {
        let size = Some(px(size));
        match &mut self {
            Self::Region { size: to, .. } | Self::Beside { size: to, .. } => *to = size,
            Self::Group { .. } => {
                debug_assert!(false, "sized 只能用在 region 或 beside 上");
            }
        }
        self
    }
}

impl From<DockPlacement> for PortalTarget {
    fn from(region: DockPlacement) -> Self {
        Self::region(region)
    }
}

/// 怎么找一个页签组。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PortalGroup {
    /// 排布里用 `key` 起了名字的容器。
    Named(SharedString),
    /// 某块面板所在的页签组。
    OfPanel(PanelId),
}

impl PortalGroup {
    pub fn named(key: impl Into<SharedString>) -> Self {
        Self::Named(key.into())
    }

    /// 某块面板所在的页签组。
    pub fn of_panel<P: 'static>(panel: &Entity<P>) -> Self {
        Self::OfPanel(PanelId::from(panel.entity_id()))
    }
}

impl<P: PortalPanel> From<Entity<P>> for PortalLayout {
    fn from(panel: Entity<P>) -> Self {
        Self::single(panel)
    }
}

impl From<&str> for PortalGroup {
    fn from(key: &str) -> Self {
        Self::named(key.to_owned())
    }
}

impl From<PanelId> for PortalGroup {
    fn from(panel: PanelId) -> Self {
        Self::OfPanel(panel)
    }
}
