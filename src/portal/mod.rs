//! portal：一块可以自由划分的区域。面板装在页签组里，页签组和分割任意嵌套；拖页签换组、拖到
//! 另一组旁边就地分割，拖分割条调大小，左、右、下还可以各挂一条可收起的停靠区。
//!
//! 布局树、拖放、调大小、存取都在 gpui-kit 的 dock 引擎里；面板浮出窗口、再回到排布里是这里自己的。
//! 上面是一层按 `Palette` 上色的皮，加一套写排布、找落点的 API。
//!
//! ```no_run
//! use anycms_gpui::{Palette, Portal, PortalDock, PortalLayout, PortalTarget};
//! use gpui_kit::{App, AppContext as _, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window, div};
//! # use anycms_gpui::PortalPanel;
//! # use gpui_kit::base::dock::{Panel, PanelEvent};
//! # use gpui_kit::{Context, FocusHandle, Focusable};
//! # struct Page { focus: FocusHandle }
//! # impl Panel for Page { fn panel_name(&self) -> &'static str { "page" } }
//! # impl gpui_kit::EventEmitter<PanelEvent> for Page {}
//! # impl Focusable for Page { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
//! # impl Render for Page {
//! #     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full() }
//! # }
//! # impl PortalPanel for Page {}
//! # fn page(cx: &mut App) -> Entity<Page> { cx.new(|cx| Page { focus: cx.focus_handle() }) }
//! # fn palette() -> Palette { unimplemented!() }
//!
//! struct Workbench {
//!     portal: Portal,
//!     pages: Vec<Entity<Page>>,
//! }
//!
//! impl Workbench {
//!     fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
//!         let palette = palette();
//!         let portal = Portal::new("workbench", palette, window, cx);
//!         let (sources, preview, inspector) = (page(cx), page(cx), page(cx));
//!         portal.set_center(
//!             PortalLayout::row()
//!                 .child_sized(PortalLayout::tabs().key("side").panel(sources.clone()), 260.0)
//!                 .child(PortalLayout::column().child(preview.clone()).child(inspector.clone())),
//!             window,
//!             cx,
//!         );
//!         portal.set_dock(
//!             gpui_kit::base::dock::DockPlacement::Bottom,
//!             PortalDock::new(PortalLayout::tabs().panel(page(cx))).size(180.0).collapsed(),
//!             window,
//!             cx,
//!         );
//!         Self {
//!             portal,
//!             pages: vec![sources, preview, inspector],
//!         }
//!     }
//!
//!     fn open_in_side(&mut self, page: Entity<Page>, window: &mut Window, cx: &mut Context<Self>) {
//!         // 并进起名叫 "side" 的那一组；想另开一组就写 PortalTarget::beside("side", Placement::Right)
//!         self.portal.add_panel(page, PortalTarget::group("side"), window, cx);
//!     }
//! }
//!
//! impl Render for Workbench {
//!     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
//!         div().size_full().child(self.portal.view())
//!     }
//! }
//! ```
//!
//! 要点：
//!
//! - 值存在应用自己的视图里，和别处一样。面板就是普通的视图，实现 [`PortalPanel`] 之后用
//!   `cx.new` 建出来再交给 portal；portal 只管它们排在哪儿。
//! - 排布是数据：[`PortalLayout`] 写一次交给 `set_center` / `set_dock`，之后用户怎么拖是另一回事，
//!   想存下来用 `dump`，下次 `load`。
//! - 面板的 `panel_name` 一旦用了就别改：存下来的排布靠它认面板。
//! - 面板能浮出去：拖着页签出了窗口，或者点页签行尾的浮出按钮，它画进自己的悬浮窗口；
//!   从标题栏关掉窗口，它回到原来那一页。`float_panel`、`dock_panel` 是同一件事的代码写法；
//!   窗口多大、外框是系统标题栏还是自绘，由 `PortalPanel::floating_window` 定。

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt,
    rc::Rc,
    sync::Arc,
};

use gpui_kit::base::dock::{
    DockEvent, DropTarget, InsertTarget, PaneNode, PaneRef, PanelView, register_panel,
};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Entity, IntoElement, SharedString, Subscription, Window,
    px,
};

use crate::palette::Palette;
use crate::tabset::style::{TabStyle, TabVariant};

use floating::Floats;
use panel::PortalPanelHandle;
use skin::PortalSkin;

mod floating;
mod layout;
mod panel;
mod skin;
#[cfg(test)]
mod tests;

pub use gpui_kit::base::dock::{
    AnyDrag, DockArea, DockAreaState, DockPlacement, NodeId, PanelId, PanelInfo, PanelState,
};
pub use layout::{
    PERCENT_BASIS, PortalDock, PortalDockState, PortalGroup, PortalLayout, PortalTarget,
};
pub use panel::{PortalPanel, PortalPanelView};

/// 页签行上按钮的边长。
pub const PORTAL_CONTROL: f32 = 18.0;

/// 页签行长什么样、有哪些控件。
#[derive(Clone)]
pub struct PortalOptions {
    /// 当前页签上显示关闭按钮。
    pub close_buttons: bool,
    /// 页签行尾显示放大按钮：把这一组放大到占满整块区域，再点一下回来。
    pub zoom_buttons: bool,
    /// 页签行上显示收起 / 展开停靠区的按钮：左边那条在中间第一组的行首，右边那条在中间
    /// 最后一组的行尾，底下那条在它自己的页签行首。
    pub dock_buttons: bool,
    /// 页签能浮出去：拖着页签出了窗口就浮出去，页签行尾显示浮出按钮（只在当前页上）。面板浮出去
    /// 之后离开排布、画进自己的悬浮窗口，关掉那扇窗口它回到原来那一页。
    /// 这一项和 `PortalPanel::floatable` 都只管页签行上的操作，`float_panel` 不看。
    pub floating: bool,
    /// 页签行上的图标。
    pub icons: PortalIcons,
    /// 页签行的样子：内置的 [`TabVariant`]，或者自己实现的 [`TabStyle`]，和页签组用的是同一套。
    pub tab_style: Rc<dyn TabStyle>,
}

impl Default for PortalOptions {
    fn default() -> Self {
        Self {
            close_buttons: true,
            zoom_buttons: true,
            dock_buttons: true,
            floating: true,
            icons: PortalIcons::default(),
            tab_style: Rc::new(TabVariant::Underline),
        }
    }
}

impl fmt::Debug for PortalOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PortalOptions")
            .field("close_buttons", &self.close_buttons)
            .field("zoom_buttons", &self.zoom_buttons)
            .field("dock_buttons", &self.dock_buttons)
            .field("floating", &self.floating)
            .field("icons", &self.icons)
            .field(
                "tab_style",
                &std::any::type_name_of_val(&*self.tab_style)
                    .rsplit("::")
                    .next()
                    .unwrap_or("?"),
            )
            .finish()
    }
}

/// 页签行上的图标：svg 的路径。默认取 gpui-kit 自带的那套，应用可以换成自己的。
///
/// ```no_run
/// use anycms_gpui::{PortalIcons, PortalOptions};
///
/// let options = PortalOptions {
///     icons: PortalIcons {
///         close: "icons/x.svg".into(),
///         ..PortalIcons::default()
///     },
///     ..PortalOptions::default()
/// };
/// ```
///
/// 页签行换一种样子：
///
/// ```no_run
/// use std::rc::Rc;
///
/// use anycms_gpui::{PortalOptions, TabVariant};
///
/// let options = PortalOptions {
///     tab_style: Rc::new(TabVariant::Pill),
///     ..PortalOptions::default()
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortalIcons {
    /// 页签上的关闭。
    pub close: SharedString,
    /// 把这一组放大到占满整块区域。
    pub zoom_in: SharedString,
    /// 从放大回来。
    pub zoom_out: SharedString,
    /// 页签行尾把当前页浮出去。
    pub float: SharedString,
    /// 浮出去的窗口行尾，点了收回。
    pub dock_back: SharedString,
    /// 停靠区开着时的按钮，点了收起。
    pub dock_left: SharedString,
    /// 停靠区收着时的按钮，点了展开。
    pub dock_left_closed: SharedString,
    pub dock_right: SharedString,
    pub dock_right_closed: SharedString,
    pub dock_bottom: SharedString,
    pub dock_bottom_closed: SharedString,
}

impl Default for PortalIcons {
    fn default() -> Self {
        use gpui_kit::assets::IconName as I;

        Self {
            close: I::Close.path(),
            zoom_in: I::Maximize.path(),
            zoom_out: I::Minimize.path(),
            float: I::ExternalLink.path(),
            dock_back: I::WindowRestore.path(),
            dock_left: I::PanelLeft.path(),
            dock_left_closed: I::PanelLeftOpen.path(),
            dock_right: I::PanelRight.path(),
            dock_right_closed: I::PanelRightOpen.path(),
            dock_bottom: I::PanelBottom.path(),
            dock_bottom_closed: I::PanelBottomOpen.path(),
        }
    }
}

/// 找东西时按这个顺序过一遍每条区域。
pub(super) const REGIONS: [DockPlacement; 4] = [
    DockPlacement::Center,
    DockPlacement::Left,
    DockPlacement::Right,
    DockPlacement::Bottom,
];

/// 一块可以自由划分的区域。克隆它只是多一个句柄，指的是同一块区域。
#[derive(Clone)]
pub struct Portal {
    area: Entity<DockArea>,
    skin: Rc<PortalSkin>,
    /// 起了名字的容器在哪儿：名字，和它所在的区域、容器。
    keys: Rc<RefCell<HashMap<SharedString, (DockPlacement, NodeId)>>>,
    /// 排了期还没做的放大：`Some(Some(组))` 放大到它，`Some(None)` 还原，`None` 没排期。
    zoom: Rc<Cell<Option<Option<NodeId>>>>,
    floats: Rc<Floats>,
}

impl Portal {
    /// 一块空区域。排布之后用 `set_center`、`set_dock` 装进去。
    pub fn new(
        id: impl Into<SharedString>,
        palette: Palette,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let floats = Rc::new(Floats::new());
        let skin = Rc::new(PortalSkin::new(palette, Rc::clone(&floats)));
        let area = cx.new(|cx| {
            skin.attach(cx.weak_entity());
            floats.attach(cx.weak_entity());
            DockArea::new(id, None, window, cx).with_renderer(skin.clone())
        });
        Self {
            area,
            skin,
            keys: Rc::new(RefCell::new(HashMap::new())),
            zoom: Rc::new(Cell::new(None)),
            floats,
        }
    }

    /// 画出来的那块区域，放进应用自己的视图里。
    pub fn view(&self) -> impl IntoElement {
        self.area.clone()
    }

    pub fn palette(&self) -> Palette {
        self.skin.palette()
    }

    /// 换一套颜色，比如切深浅主题。
    pub fn set_palette(&self, palette: Palette, cx: &mut App) {
        self.skin.set_palette(palette);
        self.area.update(cx, |_, cx| cx.notify());
    }

    pub fn options(&self) -> PortalOptions {
        self.skin.options()
    }

    pub fn set_options(&self, options: PortalOptions, cx: &mut App) {
        self.skin.set_options(options);
        self.area.update(cx, |_, cx| cx.notify());
    }

    /// 存盘时带的版本号，`load` 时读回来。排布的写法变了就换一个，旧的不兼容的排布靠它认出来。
    pub fn set_version(&self, version: Option<usize>, cx: &mut App) {
        self.area
            .update(cx, |area, cx| area.set_version(version, cx));
    }
}

/// 装排布：中间和三条停靠区。
impl Portal {
    /// 换掉中间的排布。原来在那儿的面板离开区域（被告知 `on_removed`），不管它们现在被拖到了哪儿、
    /// 浮没浮着。
    pub fn set_center(&self, layout: PortalLayout, window: &mut Window, cx: &mut App) {
        self.floats.release(Some(DockPlacement::Center), cx);
        let keys = layout.keys();
        let engine = layout.lower(cx);
        self.area
            .update(cx, |area, cx| area.set_center(engine, window, cx));
        self.name_containers(DockPlacement::Center, keys, cx);
    }

    /// 换掉一条停靠区里的排布，没有这条停靠区就开一条。原来在别的区域里的面板不受影响，
    /// 从这条停靠区浮出去的也离开。
    ///
    /// `spec` 里写了大小、开没开、能不能收起；没写大小的沿用这条停靠区上一次的。
    pub fn set_dock(
        &self,
        placement: DockPlacement,
        spec: PortalDock,
        window: &mut Window,
        cx: &mut App,
    ) {
        let PortalDock {
            layout,
            size,
            open,
            collapsible,
        } = spec;
        self.floats.release(Some(placement), cx);
        let keys = layout.keys();
        let engine = layout.lower(cx);
        self.area.update(cx, |area, cx| {
            area.set_dock(placement, engine, window, cx);
            area.set_dock_collapsible(placement, collapsible, window, cx);
            if let Some(size) = size {
                area.set_dock_size(placement, size, window, cx);
            }
            if area.is_dock_open(placement) != open {
                area.toggle_dock(placement, window, cx);
            }
        });
        self.name_containers(placement, keys, cx);
    }

    /// 整条停靠区拿掉，里面的面板离开区域，从它浮出去的也是。
    pub fn remove_dock(&self, placement: DockPlacement, window: &mut Window, cx: &mut App) {
        self.floats.release(Some(placement), cx);
        self.area
            .update(cx, |area, cx| area.remove_dock(placement, window, cx));
        self.keys.borrow_mut().retain(|_, (at, _)| *at != placement);
    }

    /// 这条停靠区现在的样子；没有这条停靠区返回空。
    pub fn dock(&self, placement: DockPlacement, cx: &App) -> Option<PortalDockState> {
        let area = self.area.read(cx);
        area.dock_size(placement).map(|size| PortalDockState {
            size: f32::from(size),
            open: area.is_dock_open(placement),
            collapsible: area.is_dock_collapsible(placement),
        })
    }

    pub fn set_dock_open(
        &self,
        placement: DockPlacement,
        open: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.area.update(cx, |area, cx| {
            if area.is_dock_open(placement) != open {
                area.toggle_dock(placement, window, cx);
            }
        });
    }

    pub fn toggle_dock(&self, placement: DockPlacement, window: &mut Window, cx: &mut App) {
        self.area
            .update(cx, |area, cx| area.toggle_dock(placement, window, cx));
    }

    pub fn set_dock_size(
        &self,
        placement: DockPlacement,
        size: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.area.update(cx, |area, cx| {
            area.set_dock_size(placement, px(size), window, cx);
        });
    }

    pub fn set_dock_collapsible(
        &self,
        placement: DockPlacement,
        collapsible: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.area.update(cx, |area, cx| {
            area.set_dock_collapsible(placement, collapsible, window, cx);
        });
    }

    /// 把 `layout` 里起了名字的容器对到装好的树上。排布装进去时会被整理（空容器拿掉、只有一格的
    /// 分割并掉），所以不能按位置数，按容器里的面板认。
    fn name_containers(
        &self,
        region: DockPlacement,
        wanted: Vec<(SharedString, Vec<PanelId>)>,
        cx: &App,
    ) {
        let mut found = Vec::new();
        if let Some(tree) = self.area.read(cx).layout(region) {
            let mut nodes = Vec::new();
            collect_nodes(tree.root(), &mut nodes);
            for (key, panels) in wanted {
                // 套着的几层面板相同（比如一层分割里只有一组页签）时取最里头那个。
                if let Some((node, _)) = nodes.iter().rev().find(|(_, held)| *held == panels) {
                    found.push((key, (region, *node)));
                }
            }
        }
        let mut keys = self.keys.borrow_mut();
        keys.retain(|_, (at, _)| *at != region);
        keys.extend(found);
    }
}

/// 面板增删挪。
impl Portal {
    /// 把一块面板按 `target` 放进来。面板已经在这儿了就只是挪个地方。
    pub fn add_panel<P: PortalPanel>(
        &self,
        panel: Entity<P>,
        target: impl Into<PortalTarget>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let target = target.into();
        let view: Arc<dyn PanelView> = Arc::new(PortalPanelHandle::new(panel));
        let id = view.panel_id(cx);
        // 浮着的先收掉窗口，再当新来的放进去。
        self.floats.discard(id, cx);
        match &target {
            PortalTarget::Region { region, size } => self.area.update(cx, |area, cx| {
                area.add_panel_view(view, *region, *size, window, cx);
            }),
            PortalTarget::Group { .. } | PortalTarget::Beside { .. } => {
                let Some(insert) = self.insert_target(&target, cx) else {
                    tracing::warn!("portal 里找不到这个落点：{target:?}");
                    return;
                };
                let fresh = self.area.read(cx).panel(id).is_none();
                self.area.update(cx, |area, cx| {
                    // 引擎只肯挪它已经拿着的面板，所以新的先随手登记在中间，再挪到落点。
                    if fresh {
                        area.add_panel_view(view, DockPlacement::Center, None, window, cx);
                    }
                    area.move_panel(id, insert, window, cx);
                });
            }
        }
    }

    /// 挪一块已经在区域里的面板。
    pub fn move_panel(
        &self,
        panel: PanelId,
        target: impl Into<PortalTarget>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let target = target.into();
        self.floats.dock(panel, window, cx);
        let insert = match &target {
            PortalTarget::Region { region, .. } => self
                .area
                .read(cx)
                .layout(*region)
                .and_then(|tree| first_group(tree.root()))
                .map(|node| InsertTarget::Tabs {
                    node,
                    ix: None,
                    activate: true,
                }),
            PortalTarget::Group { .. } | PortalTarget::Beside { .. } => {
                self.insert_target(&target, cx)
            }
        };
        let Some(insert) = insert else {
            tracing::warn!("portal 里找不到这个落点：{target:?}");
            return;
        };
        self.area
            .update(cx, |area, cx| area.move_panel(panel, insert, window, cx));
    }

    /// 拿掉一块面板。它原来是那一组的最后一页，那一组也跟着没了，旁边的补上来。
    pub fn remove_panel<P: PortalPanel>(
        &self,
        panel: Entity<P>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let id = Self::panel_id(&panel);
        if self.floats.discard(id, cx) {
            return;
        }
        self.area.update(cx, |area, cx| {
            area.remove_panel(panel, window, cx);
        });
    }

    /// 显示这块面板：它所在的那个页签组换成它当当前页。
    pub fn select_panel<P: PortalPanel>(
        &self,
        panel: &Entity<P>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let id = Self::panel_id(panel);
        self.area
            .update(cx, |area, cx| area.select_panel(id, window, cx));
    }

    /// 一块面板在排布里的编号。
    pub fn panel_id<P: 'static>(panel: &Entity<P>) -> PanelId {
        PanelId::from(panel.entity_id())
    }

    fn insert_target(&self, target: &PortalTarget, cx: &App) -> Option<InsertTarget> {
        match target {
            PortalTarget::Group { group, at } => Some(InsertTarget::Tabs {
                node: self.find(group.clone(), cx)?,
                ix: *at,
                activate: true,
            }),
            PortalTarget::Beside {
                group,
                placement,
                size,
            } => Some(InsertTarget::Split {
                node: self.find(group.clone(), cx)?,
                placement: *placement,
                size: *size,
            }),
            PortalTarget::Region { .. } => None,
        }
    }
}

/// 浮出、收回。
impl Portal {
    /// 让一块面板浮出去：它离开排布，画在自己的悬浮窗口里，窗口开在 `window` 旁边，多大由面板的
    /// `floating_window` 定。已经浮着就把它那扇窗口提到前面。面板不在这块区域里返回 `false`。
    ///
    /// 不看 `PortalPanel::floatable` 和 `PortalOptions::floating`：那两个管的是页签行上给不给浮。
    /// 面板被告知 `on_removed`，回来时再 `on_added_to`。
    pub fn float_panel<P: PortalPanel>(
        &self,
        panel: &Entity<P>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        self.floats.float(
            Self::panel_id(panel),
            Rc::clone(&self.skin.shared),
            window,
            cx,
        )
    }

    /// 把浮着的面板收回来：窗口关掉，回到原来那一组的原来那一页；那一组已经没了，并进那条区域的
    /// 第一个页签组。它没浮着返回 `false`。
    pub fn dock_panel<P: PortalPanel>(
        &self,
        panel: &Entity<P>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        self.floats.dock(Self::panel_id(panel), window, cx)
    }

    /// 面板浮着，或者正要浮出去。悬浮窗口没经标题栏就没了的，问到的时候它已经回去了。
    pub fn is_floating<P: PortalPanel>(&self, panel: &Entity<P>, cx: &mut App) -> bool {
        self.floats.is_floating(Self::panel_id(panel), cx)
    }

    /// 浮着的面板那扇窗口；没浮着返回空。
    pub fn floating_window<P: PortalPanel>(
        &self,
        panel: &Entity<P>,
        cx: &mut App,
    ) -> Option<AnyWindowHandle> {
        self.floats.window(Self::panel_id(panel), cx)
    }
}

/// 查。
impl Portal {
    /// 一个页签组（或起了名字的分割）在排布树里的编号。容器已经没了返回空。
    pub fn find(&self, group: impl Into<PortalGroup>, cx: &App) -> Option<NodeId> {
        match group.into() {
            PortalGroup::Named(key) => self
                .keys
                .borrow()
                .get(&key)
                .filter(|(_, node)| self.holds(*node, cx))
                .map(|(_, node)| *node),
            PortalGroup::OfPanel(panel) => self.group_of(panel, cx),
        }
    }

    /// 面板所在的页签组；面板不在这块区域里返回空。
    pub fn group_of(&self, panel: PanelId, cx: &App) -> Option<NodeId> {
        let area = self.area.read(cx);
        REGIONS.into_iter().find_map(|placement| {
            area.layout(placement)
                .and_then(|tree| tree.find_panel_node(panel))
        })
    }

    /// 面板在哪条区域里。
    pub fn region_of(&self, panel: PanelId, cx: &App) -> Option<DockPlacement> {
        let area = self.area.read(cx);
        REGIONS.into_iter().find(|placement| {
            area.layout(*placement)
                .is_some_and(|tree| tree.find_panel_node(panel).is_some())
        })
    }

    /// 一条区域里的面板，从左到右、从上到下。
    pub fn panels(&self, region: DockPlacement, cx: &App) -> Vec<PanelId> {
        self.area
            .read(cx)
            .layout(region)
            .map(|tree| tree.panels().collect())
            .unwrap_or_default()
    }

    /// 一个页签组里的面板，按页签的顺序。
    pub fn group_panels(&self, group: NodeId, cx: &App) -> Vec<PanelId> {
        self.node(group, cx)
            .and_then(|node| match node.kind() {
                PaneRef::Tabs { panels, .. } => Some(panels.to_vec()),
                PaneRef::Split { .. } => None,
            })
            .unwrap_or_default()
    }

    /// 一个页签组当前的页。
    pub fn active_panel(&self, group: NodeId, cx: &App) -> Option<PanelId> {
        self.node(group, cx).and_then(|node| match node.kind() {
            PaneRef::Tabs { panels, active_ix } => panels.get(active_ix).copied(),
            PaneRef::Split { .. } => None,
        })
    }

    /// 排布树里的一个容器。
    fn node<'a>(&self, node: NodeId, cx: &'a App) -> Option<&'a PaneNode> {
        let area = self.area.read(cx);
        REGIONS
            .into_iter()
            .find_map(|placement| area.layout(placement)?.find_node(node))
    }

    fn holds(&self, node: NodeId, cx: &App) -> bool {
        self.node(node, cx).is_some()
    }

    /// 改一个分割里各个格位的大小，从左到右、从上到下。
    pub fn set_split_sizes(
        &self,
        split: impl Into<PortalGroup>,
        sizes: Vec<f32>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(node) = self.find(split, cx) else {
            return;
        };
        let sizes = sizes.into_iter().map(px).collect();
        self.area.update(cx, |area, cx| {
            area.set_split_sizes(node, sizes, window, cx);
        });
    }
}

/// 放大、锁定。
impl Portal {
    /// 让一个页签组占满整块区域，其余的先让开。这次更新结束时生效。
    pub fn zoom_in(&self, group: impl Into<PortalGroup>, window: &mut Window, cx: &mut App) {
        if let Some(node) = self.find(group, cx) {
            self.request_zoom(Some(node), window, cx);
        }
    }

    /// 从放大回来。这次更新结束时生效。
    pub fn zoom_out(&self, window: &mut Window, cx: &mut App) {
        self.request_zoom(None, window, cx);
    }

    /// 放大留到这次更新之后做，同一次更新里排了几次只做最后一次。
    ///
    /// 引擎靠页签组报上来的事件记放大状态。同一次更新里连着改两次，两组事件会轮流追上对方、
    /// 再各报一次，没完没了；挪到更新之后、并成一次，事件报回来时状态已经对上了。
    fn request_zoom(&self, target: Option<NodeId>, window: &mut Window, cx: &mut App) {
        let pending = Rc::clone(&self.zoom);
        pending.set(Some(target));
        let area = self.area.clone();
        let handle = window.window_handle();
        cx.defer(move |cx| {
            let Some(target) = pending.take() else {
                return;
            };
            _ = cx.update_window(handle, |_, window, cx| {
                area.update(cx, |area, cx| match target {
                    Some(node) => area.set_zoomed_in(node, window, cx),
                    None => area.set_zoomed_out(window, cx),
                });
            });
        });
    }

    /// 正占满整块区域的那个页签组。
    pub fn zoomed_group(&self, cx: &App) -> Option<NodeId> {
        self.area.read(cx).zoomed_group()
    }

    /// 锁上之后不能拖动、分割、关闭面板，调大小照旧。
    pub fn set_locked(&self, locked: bool, window: &mut Window, cx: &mut App) {
        self.area
            .update(cx, |area, cx| area.set_locked(locked, window, cx));
    }

    pub fn is_locked(&self, cx: &App) -> bool {
        self.area.read(cx).is_locked()
    }
}

/// 存取。
impl Portal {
    /// 把现在的排布写出来。每次改动之后想存盘，配合 `on_layout_changed`。
    ///
    /// 浮着的面板写在它原来的页签组里：下次 `load` 它们排在原处，不浮着。
    pub fn dump(&self, cx: &App) -> DockAreaState {
        let mut state = self.area.read(cx).dump(cx);
        self.floats.dump(&mut state, cx);
        state
    }

    /// 按写出来的排布把面板重建出来，面板靠 `register_panel` 登记的构造函数建。
    /// 认不出的面板留一个空位，下次存盘时原样写回去。失败的话区域不变，返回原因。
    ///
    /// 重新装出来的排布没有名字：`PortalGroup::Named` 找不到东西了，按面板找。
    pub fn load(
        &self,
        state: DockAreaState,
        window: &mut Window,
        cx: &mut App,
    ) -> Result<(), String> {
        self.keys.borrow_mut().clear();
        // 浮着的面板存盘时写在原处，装进来的是排布里的它；开着的窗口关掉。
        self.floats.release(None, cx);
        self.area
            .update(cx, |area, cx| area.load(state, window, cx))
            .map_err(|err| format!("{err:#}"))
    }

    /// 登记一种面板怎么从存盘的排布里重建，按 `panel_name` 认；`state` 是面板自己 `dump` 写的东西。
    ///
    /// 面板要用的视图由应用建好、留住，登记的构造函数只负责拿一个过来包成面板。
    pub fn register_panel<P: PortalPanel>(
        &self,
        cx: &mut App,
        panel_name: &str,
        builder: impl Fn(&PanelState, &mut Window, &mut App) -> Entity<P> + 'static,
    ) {
        register_panel(cx, panel_name, move |context, window, cx| {
            Arc::new(PortalPanelHandle::new(builder(context.state(), window, cx)))
        });
    }
}

/// 变化的时候告诉一声。
impl Portal {
    /// 排布变了：拖了、分割了、调了大小、开关了停靠区。每次改动都报一次，存盘的话自己攒一攒。
    pub fn on_layout_changed(
        &self,
        cx: &mut App,
        on_change: impl Fn(Portal, &mut App) + 'static,
    ) -> Subscription {
        let portal = self.clone();
        cx.subscribe(&self.area, move |_, event: &DockEvent, cx| {
            if matches!(event, DockEvent::LayoutChanged) {
                on_change(portal.clone(), cx);
            }
        })
    }

    /// 应用自己拖着的东西落在了区域里：哪一组，组的哪一边（`None` 是并进去）。
    pub fn on_drag_drop(
        &self,
        cx: &mut App,
        on_drop: impl Fn(AnyDrag, DropTarget, &mut App) + 'static,
    ) -> Subscription {
        cx.subscribe(&self.area, move |_, event: &DockEvent, cx| {
            if let DockEvent::DragDrop { item, target } = event {
                on_drop(item.clone(), *target, cx);
            }
        })
    }

    /// 引擎自己的那块区域。这里没包到的查询和操作直接找它。
    pub fn read<'a>(&self, cx: &'a App) -> &'a DockArea {
        self.area.read(cx)
    }
}

/// 一个容器里最靠前的那个页签组，从左到右、从上到下数。
fn first_group(node: &PaneNode) -> Option<NodeId> {
    match node.kind() {
        PaneRef::Tabs { .. } => Some(node.id()),
        PaneRef::Split { children, .. } => children.iter().find_map(first_group),
    }
}

/// 一个容器里的面板，从左到右、从上到下。
fn panels_of(node: &PaneNode) -> Vec<PanelId> {
    match node.kind() {
        PaneRef::Tabs { panels, .. } => panels.to_vec(),
        PaneRef::Split { children, .. } => children.iter().flat_map(panels_of).collect(),
    }
}

/// 一棵树里的每个容器和它里面的面板，从外到里。
fn collect_nodes(node: &PaneNode, out: &mut Vec<(NodeId, Vec<PanelId>)>) {
    out.push((node.id(), panels_of(node)));
    if let PaneRef::Split { children, .. } = node.kind() {
        for child in children {
            collect_nodes(child, out);
        }
    }
}
