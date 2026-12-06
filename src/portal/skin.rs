//! portal 的外观，颜色都取自 `Palette`：区域的底、分割条、停靠区的边、页签行、拖动时的预览和落点提示。
//! 拖放、调大小、落点怎么算都在引擎里，这里只管画。

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use gpui_kit::base::dock::{
    DockAreaRenderer, DockContext, DockEvent, DockPlacement, DragPanel, DropIndicator, NodeId,
    PaneNode, PaneRef, PanelId, PanelView, TabGroupContext, TabGroupRenderer,
};
use gpui_kit::base::{
    HandleEdge, LayoutDirection, ResizeHandleContext, ResizeHandleRenderer, resize_handle,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, AnyView, App, AppContext as _, Axis, Bounds, Context, Div, Element, ElementId,
    Empty, GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Render, Rgba, SharedString, Stateful,
    StatefulInteractiveElement as _, Style, StyleRefinement, Styled as _, TestSupportExt as _,
    WeakEntity, Window, div, px, size, svg,
};

use crate::palette::Palette;

use super::{
    DockArea, PORTAL_CONTROL, PORTAL_TAB_HEIGHT, PortalIcons, PortalOptions,
    panel::{MissingPanel, PortalPanelHandle},
};

/// 找东西时按这个顺序过一遍每条区域。
const REGIONS: [DockPlacement; 4] = [
    DockPlacement::Center,
    DockPlacement::Left,
    DockPlacement::Right,
    DockPlacement::Bottom,
];

/// 拖动中的面板预览占多大。
const PREVIEW_SIZE: gpui_kit::Size<Pixels> = size(px(96.0), px(PORTAL_TAB_HEIGHT));

pub(crate) struct PortalSkin {
    pub(crate) shared: Rc<Shared>,
}

/// 区域的皮和每个页签组的皮共用的一份。
pub(crate) struct Shared {
    /// 它属于哪块区域。建区域的时候才知道，所以先空着。
    area: RefCell<Option<WeakEntity<DockArea>>>,
    colors: RefCell<Palette>,
    settings: RefCell<PortalOptions>,
    /// 正在拖哪条停靠区的边。
    resizing_dock: Cell<Option<DockPlacement>>,
}

impl PortalSkin {
    pub(crate) fn new(palette: Palette) -> Self {
        Self {
            shared: Rc::new(Shared {
                area: RefCell::new(None),
                colors: RefCell::new(palette),
                settings: RefCell::new(PortalOptions::default()),
                resizing_dock: Cell::new(None),
            }),
        }
    }

    pub(crate) fn attach(&self, area: WeakEntity<DockArea>) {
        *self.shared.area.borrow_mut() = Some(area);
    }

    pub(crate) fn palette(&self) -> Palette {
        self.shared.palette()
    }

    pub(crate) fn set_palette(&self, palette: Palette) {
        self.shared.colors.replace(palette);
    }

    pub(crate) fn options(&self) -> PortalOptions {
        self.shared.settings()
    }

    pub(crate) fn set_options(&self, options: PortalOptions) {
        self.shared.settings.replace(options);
    }
}

impl Shared {
    fn palette(&self) -> Palette {
        *self.colors.borrow()
    }

    fn settings(&self) -> PortalOptions {
        self.settings.borrow().clone()
    }

    /// 这个页签组里该放哪条停靠区的收起 / 展开按钮，和那条停靠区现在开没开。
    ///
    /// 左边和底下那条放在各自区域最靠前的组里，右边那条放在中间最靠后的组里；
    /// 停靠区不许收起、或者这一组正放大着，就不放。
    fn dock_button(&self, node: NodeId, cx: &App) -> Option<(DockPlacement, bool)> {
        let area = self.area()?;
        let area = area.read(cx);
        let first = |region: DockPlacement| {
            area.layout(region)
                .and_then(|tree| left_top_group(tree.root()))
        };
        let last = area
            .layout(DockPlacement::Center)
            .and_then(|tree| right_top_group(tree.root()));
        let placement = match node {
            node if first(DockPlacement::Center) == Some(node) => DockPlacement::Left,
            node if last == Some(node) => DockPlacement::Right,
            node if first(DockPlacement::Bottom) == Some(node) => DockPlacement::Bottom,
            _ => return None,
        };
        (area.has_dock(placement) && area.is_dock_collapsible(placement))
            .then_some((placement, area.is_dock_open(placement)))
    }

    fn area(&self) -> Option<gpui_kit::Entity<DockArea>> {
        self.area.borrow().as_ref().and_then(|area| area.upgrade())
    }

    /// 一个容器在哪条区域里。
    fn region_of(&self, node: gpui_kit::base::dock::NodeId, cx: &App) -> Option<DockPlacement> {
        let area = self.area()?;
        let area = area.read(cx);
        REGIONS.into_iter().find(|placement| {
            area.layout(*placement)
                .is_some_and(|tree| tree.find_node(node).is_some())
        })
    }
}

/// 页签的元素 id：一块面板一个，哪个组里都一样。
pub(super) fn tab_id(panel: PanelId) -> ElementId {
    ("portal-tab", panel.as_u64()).into()
}

/// 页签上关闭按钮的元素 id。
pub(super) fn close_id(panel: PanelId) -> ElementId {
    ("portal-close", panel.as_u64()).into()
}

/// 页签行尾放大按钮的元素 id：一个页签组一个。
pub(super) fn zoom_id(group: NodeId) -> ElementId {
    ("portal-zoom", group.as_u64()).into()
}

/// 收起 / 展开停靠区的按钮的元素 id：一条停靠区一个。
pub(super) fn dock_id(placement: DockPlacement) -> ElementId {
    ("portal-dock", placement as u64).into()
}

/// 一个容器里最靠前（最左、最上）的页签组。
fn left_top_group(node: &PaneNode) -> Option<NodeId> {
    match node.kind() {
        PaneRef::Tabs { .. } => Some(node.id()),
        PaneRef::Split { children, .. } => children.first().and_then(left_top_group),
    }
}

/// 一个容器里最靠后（最右、最上）的页签组。
fn right_top_group(node: &PaneNode) -> Option<NodeId> {
    match node.kind() {
        PaneRef::Tabs { .. } => Some(node.id()),
        PaneRef::Split { axis, children, .. } => match axis {
            Axis::Vertical => children.first(),
            Axis::Horizontal => children.last(),
        }
        .and_then(right_top_group),
    }
}

/// 一块面板的标题：经 [`PortalPanelHandle`] 放进来的画它的标题，其余的画名字。
fn title_of(panel: &Arc<dyn PanelView>, window: &mut Window, cx: &mut App) -> AnyElement {
    match PortalPanelHandle::of(panel) {
        Some(handle) => handle.title(window, cx),
        None => SharedString::from(panel.panel_name(cx)).into_any_element(),
    }
}

/// 拖动面板时跟着鼠标走的那一小块：面板的标题。
struct DragPreview {
    panel: Arc<dyn PanelView>,
    palette: Palette,
}

impl Render for DragPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        div()
            .id("portal-drag")
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(px(PORTAL_TAB_HEIGHT))
            .px(px(12.0))
            .rounded(p.r_sm)
            .border_1()
            .border_color(p.border_strong)
            .bg(p.panel_bg)
            .text_sm()
            .text_color(p.text_primary)
            .child(title_of(&self.panel, window, cx))
    }
}

/// 分割条、停靠区的边：一根细线，鼠标压上去变成主题色，中间鼓起一小段。
fn divider(p: Palette, handle: &ResizeHandleContext) -> AnyElement {
    let line = match handle.axis() {
        Axis::Horizontal => div().w(px(1.0)).h_full(),
        Axis::Vertical => div().h(px(1.0)).w_full(),
    };
    line.flex_none()
        .relative()
        .bg(if handle.is_active() {
            p.accent_bg
        } else {
            p.border_strong
        })
        .when(handle.is_active(), |line| {
            line.child(pill(handle.axis(), p.accent_bg))
        })
        .into_any_element()
}

/// 分割条上鼓起的那一小段。
fn pill(axis: Axis, color: Rgba) -> Div {
    div()
        .absolute()
        .top_1_2()
        .left_1_2()
        .map(|pill| match axis {
            Axis::Horizontal => pill.mt(px(-12.0)).ml(px(-1.5)).w(px(3.0)).h(px(24.0)),
            Axis::Vertical => pill.mt(px(-1.5)).ml(px(-12.0)).w(px(24.0)).h(px(3.0)),
        })
        .rounded(px(2.0))
        .bg(color)
}

/// 页签行上的小图标按钮：关闭、放大、收起 / 展开停靠区。
///
/// 图标的颜色要写死在 svg 上：画的时候它拿不到外层文字的颜色。
fn icon_button(
    id: impl Into<ElementId>,
    icon: SharedString,
    p: Palette,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .flex_shrink_0()
        .w(px(PORTAL_CONTROL))
        .h(px(PORTAL_CONTROL))
        .flex()
        .items_center()
        .justify_center()
        .rounded(p.r_sm)
        .cursor_pointer()
        .hover(move |style| style.bg(p.button_hover_bg))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(
            svg()
                .path(icon)
                .flex_shrink_0()
                .size(px(12.0))
                .text_color(p.text_muted),
        )
}

/// 收起 / 展开一条停靠区的按钮。开着画「收起」的图标，收着画「展开」的。
fn dock_toggle(
    placement: DockPlacement,
    open: bool,
    icons: &PortalIcons,
    p: Palette,
    area: gpui_kit::Entity<DockArea>,
) -> impl IntoElement {
    let icon = match (placement, open) {
        (DockPlacement::Left, true) => icons.dock_left.clone(),
        (DockPlacement::Left, false) => icons.dock_left_closed.clone(),
        (DockPlacement::Right, true) => icons.dock_right.clone(),
        (DockPlacement::Right, false) => icons.dock_right_closed.clone(),
        (_, true) => icons.dock_bottom.clone(),
        (_, false) => icons.dock_bottom_closed.clone(),
    };
    icon_button(dock_id(placement), icon, p, move |window, cx| {
        area.update(cx, |area, cx| area.toggle_dock(placement, window, cx));
    })
}

/// 一个页签组的皮。每个组建一份。
struct GroupSkin {
    shared: Rc<Shared>,
}

impl GroupSkin {
    fn tab_bar(&self, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> AnyElement {
        let p = self.shared.palette();
        let options = self.shared.settings();
        let collapsed = group.is_collapsed();
        let droppable = group.is_droppable();
        let visible: Vec<usize> = group
            .panels()
            .iter()
            .enumerate()
            .filter(|(_, panel)| panel.visible(cx))
            .map(|(ix, _)| ix)
            .collect();
        if visible.is_empty() {
            return Empty.into_any_element();
        }
        let displayed = group.active_panel().map(|panel| panel.panel_id(cx));
        let shown_ix = displayed.and_then(|id| {
            group
                .panels()
                .iter()
                .position(|panel| panel.panel_id(cx) == id)
        });
        // 收起的底下那条停靠区只剩一排页签：点一下重新打开。
        let reopen = (collapsed
            && self.shared.region_of(group.node(), cx) == Some(DockPlacement::Bottom))
        .then(|| self.shared.area())
        .flatten();
        let tint = Palette::tint(p.accent_bg, 0.18);
        let dock = match (
            options.dock_buttons && !group.is_zoomed(),
            self.shared.dock_button(group.node(), cx),
            self.shared.area(),
        ) {
            (true, Some((placement, open)), Some(area)) => Some((placement, open, area)),
            _ => None,
        };
        let leading = dock
            .clone()
            .filter(|(placement, ..)| !matches!(placement, DockPlacement::Right));
        let trailing = dock.filter(|(placement, ..)| matches!(placement, DockPlacement::Right));

        let mut bar = div()
            .id("portal-tab-bar")
            .flex_shrink_0()
            .h(px(PORTAL_TAB_HEIGHT))
            .min_w(px(0.0))
            .overflow_hidden()
            .flex()
            .flex_row()
            .items_center()
            .bg(p.row_bg)
            .border_b_1()
            .border_color(p.border);
        // 左边和底下那条的按钮在页签行开头；右边那条的排在行尾。
        if let Some((placement, open, area)) = leading {
            bar = bar
                .child(div().flex_shrink_0().w(px(4.0)))
                .child(dock_toggle(placement, open, &options.icons, p, area));
        }
        for &ix in &visible {
            let panel = Arc::clone(&group.panels()[ix]);
            let id = panel.panel_id(cx);
            let current = !collapsed && Some(ix) == shown_ix;
            let closable =
                !collapsed && options.close_buttons && current && group.is_panel_closable(id, cx);
            let drag = group
                .is_draggable()
                .then(|| group.drag_panel(ix, cx))
                .flatten();
            // 页签多了放不下时各让一点、标题截断，不去挤行尾的按钮。
            let mut tab = div()
                .id(tab_id(id))
                .test_support()
                .min_w(px(48.0))
                .h_full()
                .max_w(px(200.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .px(px(10.0))
                .rounded_t(p.r_sm)
                .text_sm()
                .whitespace_nowrap()
                .text_color(if current {
                    p.text_primary
                } else {
                    p.text_muted
                })
                .when(current, |tab| tab.bg(p.panel_bg));
            if !collapsed {
                tab = tab
                    .cursor_pointer()
                    .hover(move |style| style.bg(p.button_hover_bg));
            }
            tab = tab.on_click({
                let group = group.clone();
                let reopen = reopen.clone();
                move |_, window, cx| {
                    group.select_tab(ix, window, cx);
                    if let Some(area) = &reopen {
                        area.update(cx, |area, cx| {
                            if !area.is_dock_open(DockPlacement::Bottom) {
                                area.toggle_dock(DockPlacement::Bottom, window, cx);
                            }
                        });
                    }
                }
            });
            tab = tab.child(
                div()
                    .min_w_0()
                    .truncate()
                    .child(title_of(&panel, window, cx)),
            );
            if closable {
                tab = tab.child(icon_button(close_id(id), options.icons.close.clone(), p, {
                    let group = group.clone();
                    move |window, cx| {
                        cx.stop_propagation();
                        group.close(id, window, cx);
                    }
                }));
            }
            if !collapsed {
                tab = tab
                    .when_some(drag, |tab, drag| {
                        tab.on_drag(drag, {
                            let panel = Arc::clone(&panel);
                            let palette = p;
                            move |drag, offset, _, cx| {
                                cx.stop_propagation();
                                drag.set_drag_offset(offset);
                                drag.set_preview_size(PREVIEW_SIZE);
                                cx.new(|_| DragPreview {
                                    panel: Arc::clone(&panel),
                                    palette,
                                })
                            }
                        })
                    })
                    .when(droppable, |tab| {
                        tab.drag_over::<DragPanel>(move |style, _, _, _| style.bg(tint))
                            .on_drop({
                                let group = group.clone();
                                move |drag: &DragPanel, window, cx| {
                                    group.drop_panel(drag.clone(), Some(ix), true, window, cx);
                                }
                            })
                    });
            }
            bar = bar.child(tab);
        }

        // 页签后面空着的地方：面板拖到这里就并进这一组。
        bar = bar.child(
            div()
                .id("portal-tab-space")
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .when(droppable && !collapsed, |space| {
                    space
                        .drag_over::<DragPanel>(move |style, _, _, _| style.bg(tint))
                        .on_drop({
                            let group = group.clone();
                            move |drag: &DragPanel, window, cx| {
                                // 从这一组拖出去的落回最后一页的位置，别的组来的接在最后。
                                let at = (drag.source() == group.node())
                                    .then_some(group.panels().len().saturating_sub(1));
                                group.drop_panel(drag.clone(), at, false, window, cx);
                            }
                        })
                }),
        );
        if !collapsed {
            let tools = match group.active_panel().and_then(PortalPanelHandle::of) {
                Some(handle) => handle.toolbar(window, cx),
                None => Vec::new(),
            };
            let zoomed = group.is_zoomed();
            let zoomable = group.active_panel().is_some_and(|panel| panel.zoomable(cx));
            let mut tail = div()
                .flex_shrink_0()
                .h_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .pl(px(6.0))
                .pr(px(4.0));
            for tool in tools {
                tail = tail.child(tool);
            }
            if options.zoom_buttons && (zoomed || zoomable) {
                let icon = match zoomed {
                    true => options.icons.zoom_out.clone(),
                    false => options.icons.zoom_in.clone(),
                };
                tail = tail.child(icon_button(zoom_id(group.node()), icon, p, {
                    let group = group.clone();
                    move |window, cx| group.toggle_zoom(window, cx)
                }));
            }
            bar = bar.child(tail);
        }
        if let Some((placement, open, area)) = trailing {
            bar = bar
                .child(div().flex_shrink_0().w(px(4.0)))
                .child(dock_toggle(placement, open, &options.icons, p, area));
        }
        bar.into_any_element()
    }
}

impl TabGroupRenderer for GroupSkin {
    fn frame(&self, _: &TabGroupContext, _: &mut Window, _: &mut App) -> Stateful<Div> {
        div().id("portal-group").bg(self.shared.palette().panel_bg)
    }

    fn content_frame(&self, _: &TabGroupContext, _: &mut Window, _: &mut App) -> Stateful<Div> {
        div().id("portal-group-content").relative()
    }

    fn render_tab_bar(
        &self,
        group: &TabGroupContext,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.tab_bar(group, window, cx)
    }

    fn render_active_panel(
        &self,
        panel: AnyView,
        group: &TabGroupContext,
        _: &mut Window,
        _: &mut App,
    ) -> AnyElement {
        if group.is_collapsed() {
            return Empty.into_any_element();
        }
        div()
            .flex_1()
            .relative()
            .child(panel.cached(StyleRefinement::default().absolute().size_full()))
            .into_any_element()
    }

    fn render_drop_indicator(
        &self,
        indicator: DropIndicator,
        _: &mut Window,
        _: &mut App,
    ) -> Option<AnyElement> {
        let p = self.shared.palette();
        let to = indicator.to();
        Some(
            div()
                .absolute()
                .left(to.origin().x)
                .top(to.origin().y)
                .w(to.size().width)
                .h(to.size().height)
                .rounded(p.r_sm)
                .border_1()
                .border_color(p.accent_bg)
                .bg(Palette::tint(p.accent_bg, 0.18))
                .into_any_element(),
        )
    }
}

/// 停靠区边上的拖动带着的东西。它自己不画，边就是抓手。
#[derive(Clone)]
struct DockResize;

impl Render for DockResize {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl DockAreaRenderer for PortalSkin {
    fn frame(&self, _: &mut Window, _: &mut App) -> Stateful<Div> {
        div().id("portal").bg(self.palette().app_bg)
    }

    fn render_split_handle(
        &self,
        handle: &ResizeHandleContext,
        _: &mut Window,
        _: &mut App,
    ) -> Option<AnyElement> {
        Some(divider(self.palette(), handle))
    }

    fn render_dock(
        &self,
        dock: &DockContext,
        content: AnyElement,
        _: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let placement = dock.placement();
        let shared = Rc::clone(&self.shared);
        // 边把手放在停靠区里侧：左边那条贴着它的右边，其余贴着左边（顶边）。
        let edge = match placement.physical(LayoutDirection::global(cx)) {
            DockPlacement::Left => HandleEdge::Trailing,
            _ => HandleEdge::Leading,
        };
        let id: ElementId = match placement {
            DockPlacement::Left => "portal-edge-left".into(),
            DockPlacement::Right => "portal-edge-right".into(),
            DockPlacement::Bottom => "portal-edge-bottom".into(),
            DockPlacement::Center => "portal-edge-center".into(),
        };
        let palette = self.palette();
        let appearance: ResizeHandleRenderer =
            Rc::new(move |handle, _, _| Some(divider(palette, handle)));
        let handle = resize_handle::<DockResize, DockResize>(id, placement.axis())
            .inside(edge)
            .with_appearance(appearance)
            .on_drag(DockResize, {
                let shared = Rc::clone(&shared);
                move |_, _, _, cx| {
                    cx.stop_propagation();
                    shared.resizing_dock.set(Some(placement));
                    cx.new(|_| DockResize)
                }
            });
        div()
            .flex()
            .size_full()
            .relative()
            .child(content)
            .child(handle)
            .child(DockResizeTracker {
                dock: dock.clone(),
                shared,
            })
            .into_any_element()
    }

    /// 认不出的面板：留一块写着自己名字的空面板，内容等认得它的版本来画。
    fn build_placeholder(
        &self,
        state: &gpui_kit::base::dock::PanelState,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<dyn PanelView>> {
        Some(Arc::new(PortalPanelHandle::new(
            cx.new(|cx| MissingPanel::new(state.clone(), cx)),
        )))
    }

    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        Rc::new(GroupSkin {
            shared: Rc::clone(&self.shared),
        })
    }
}

/// 把窗口里的鼠标移动接给正在拖的那条停靠区的边。
///
/// 拖动开始以后鼠标早就离开了边上那一条，所以不能挂在边自己身上，得在整个窗口上听。
struct DockResizeTracker {
    dock: DockContext,
    shared: Rc<Shared>,
}

impl Element for DockResizeTracker {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (window.request_layout(Style::default(), None, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        let placement = self.dock.placement();
        window.on_mouse_event({
            let dock = self.dock.clone();
            let shared = Rc::clone(&self.shared);
            move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.bubble() || shared.resizing_dock.get() != Some(placement) {
                    return;
                }
                dock.resize_to(event.position, window, cx);
            }
        });
        window.on_mouse_event({
            let dock = self.dock.clone();
            let shared = Rc::clone(&self.shared);
            move |_: &MouseUpEvent, phase, window, cx| {
                if !phase.bubble() || shared.resizing_dock.get() != Some(placement) {
                    return;
                }
                shared.resizing_dock.set(None);
                dock.end_resize(window, cx);
                // 宽度记在停靠区自己身上，不在排布树里，所以没人替订阅者通知这一下。
                if let Some(area) = shared.area() {
                    area.update(cx, |_, cx| cx.emit(DockEvent::LayoutChanged));
                }
            }
        });
    }
}
