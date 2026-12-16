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
    HandleEdge, LayoutDirection, ResizeHandleContext, ResizeHandleRenderer, ResizeHandleState,
    StyledExt as _, TestTextExt as _, resize_handle,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, AnyView, App, AppContext as _, Axis, Bounds, BoxShadow, Context, Div, Element,
    ElementId, Empty, GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement,
    LayoutId, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Render, Rgba, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Style, StyleRefinement, Styled as _,
    TestSupportExt as _, WeakEntity, Window, div, point, px, size, svg,
};

use crate::palette::Palette;
use crate::tabset::{self, TabContent, TabStrip, style::TabPlacement};

use super::{
    DockArea, PORTAL_CONTROL, PortalIcons, PortalOptions, REGIONS,
    floating::Floats,
    panel::{MissingPanel, PortalPanelHandle},
};

/// 拖动中的面板预览多宽。
const PREVIEW_WIDTH: Pixels = px(96.0);

/// 鼠标离窗口这么远，拖着的页签才浮出去；擦着窗口边过不算。
const FLOAT_OUT_DISTANCE: Pixels = px(16.0);

pub(crate) struct PortalSkin {
    pub(crate) shared: Rc<Shared>,
    pub(crate) floats: Rc<Floats>,
}

/// 区域的皮和每个页签组的皮共用的一份。
pub(crate) struct Shared {
    /// 它属于哪块区域。建区域的时候才知道，所以先空着。
    area: RefCell<Option<WeakEntity<DockArea>>>,
    colors: RefCell<Palette>,
    settings: RefCell<PortalOptions>,
    /// 正在拖哪条停靠区的边。
    resizing_dock: Cell<Option<DockPlacement>>,
    /// 正拖着哪块能浮出去的面板：鼠标出了窗口就把它浮出去。
    dragging: Cell<Option<PanelId>>,
}

impl PortalSkin {
    pub(crate) fn new(palette: Palette, floats: Rc<Floats>) -> Self {
        Self {
            shared: Rc::new(Shared {
                area: RefCell::new(None),
                colors: RefCell::new(palette),
                settings: RefCell::new(PortalOptions::default()),
                resizing_dock: Cell::new(None),
                dragging: Cell::new(None),
            }),
            floats,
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
    pub(super) fn palette(&self) -> Palette {
        *self.colors.borrow()
    }

    pub(super) fn settings(&self) -> PortalOptions {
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

    pub(super) fn area(&self) -> Option<gpui_kit::Entity<DockArea>> {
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

/// 页签行尾浮出按钮的元素 id：一块面板一个。
pub(super) fn float_id(panel: PanelId) -> ElementId {
    ("portal-float", panel.as_u64()).into()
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

/// 一块面板的标题：经 [`PortalPanelHandle`] 放进来的画它的标题，其余的画名字（登记成测试文字）。
/// 用在页签里，外面包着标题的 `Label` 节点（`tabset::tab`）。
pub(super) fn title_of(
    panel: &Arc<dyn PanelView>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match PortalPanelHandle::of(panel) {
        Some(handle) => handle.title(window, cx),
        None => {
            let name = panel_name(panel, cx);
            name.clone().test_text(name).into_any_element()
        }
    }
}

/// 拖动时跟着鼠标走的那一小块里的标题：名字是个 `Label` 节点，读屏软件念得到；自己画标题的面板还是画它的。
fn drag_title(panel: &Arc<dyn PanelView>, window: &mut Window, cx: &mut App) -> AnyElement {
    match PortalPanelHandle::of(panel) {
        Some(handle) => handle.title(window, cx),
        None => {
            let name = panel_name(panel, cx);
            div()
                .id("portal-drag-title")
                .test_support()
                .role(Role::Label)
                .aria_value(name.clone())
                .child(name.clone().test_text(name))
                .into_any_element()
        }
    }
}

/// 一块面板的无障碍名称：它的名字。
pub(super) fn panel_name(panel: &Arc<dyn PanelView>, cx: &mut App) -> SharedString {
    SharedString::from(panel.panel_name(cx))
}

/// 这块面板现在能不能浮出去：选项开着、区域没锁没放大、面板自己肯。
fn can_float(panel: &Arc<dyn PanelView>, floating: bool, cx: &App) -> bool {
    floating && PortalPanelHandle::of(panel).is_some_and(|handle| handle.floatable(cx))
}

/// 拖动面板时跟着鼠标走的那一小块：面板的标题，和页签一样高。
struct DragPreview {
    panel: Arc<dyn PanelView>,
    palette: Palette,
    height: Pixels,
}

impl Render for DragPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        div()
            .id("portal-drag")
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(self.height)
            .px(px(12.0))
            .rounded(p.r_sm)
            .border_1()
            .border_color(p.border_strong)
            .bg(p.panel_bg)
            .text_sm()
            .text_color(p.text_primary)
            .child(drag_title(&self.panel, window, cx))
    }
}

/// 分割条、停靠区的边：一根细线。鼠标压上去中间鼓起一小段，拖着走的时候线也变成主题色。
fn divider(p: Palette, handle: &ResizeHandleContext) -> AnyElement {
    let line = match handle.axis() {
        Axis::Horizontal => div().w(px(1.0)).h_full(),
        Axis::Vertical => div().h(px(1.0)).w_full(),
    };
    let active = handle.is_active();
    line.flex_none()
        .relative()
        .bg(if active { p.accent_bg } else { p.border_strong })
        .when(
            active || handle.state() == ResizeHandleState::Hovered,
            |line| {
                line.child(pill(
                    handle.axis(),
                    match active {
                        true => p.accent_bg,
                        false => Palette::tint(p.accent_bg, 0.6),
                    },
                ))
            },
        )
        .into_any_element()
}

/// 分割条上鼓起的那一小段。
fn pill(axis: Axis, color: Rgba) -> impl IntoElement {
    div()
        .id("portal-handle-pill")
        .test_support()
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
pub(super) fn icon_button(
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

/// 内容框，按页签行样式的 `frame` 画：底色、边线、圆角；和页签行连成一体的，挨着的那条边不描线。
/// 边线画成描在里头的阴影，不占地方，面板的大小不随样式变。
pub(super) fn content_frame(shared: &Shared) -> Stateful<Div> {
    let frame = shared.settings().tab_style.frame(shared.palette());
    // 横着排的页签行在上头，连成一体时不描顶边。
    let line = |offset: Point<Pixels>| BoxShadow {
        color: frame.border.unwrap_or_default().into(),
        offset,
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: true,
    };
    div()
        .id("portal-group-content")
        .relative()
        .bg(frame.bg)
        .when(frame.border.is_some(), |this| {
            this.shadow(vec![
                line(point(px(1.0), px(0.0))),
                line(point(px(-1.0), px(0.0))),
                line(point(px(0.0), px(-1.0))),
            ])
            .when(!frame.joined, |this| {
                this.shadow(vec![line(point(px(0.0), px(1.0)))])
            })
        })
        .map(|this| match frame.joined {
            true => this.rounded_b(frame.radius),
            false => this.rounded(frame.radius),
        })
}

/// 一个页签组的皮。每个组建一份。
struct GroupSkin {
    shared: Rc<Shared>,
    floats: Rc<Floats>,
}

impl GroupSkin {
    fn tab_bar(&self, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> AnyElement {
        let p = self.shared.palette();
        let options = self.shared.settings();
        let style = &options.tab_style;
        let bar = style.bar(p);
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
        // 只有一页、且这一页说自己不要页签行（画布自带文档页签）：整行不画。
        // 组里多一页就照常画，否则没地方切回来。
        if visible.len() == 1
            && PortalPanelHandle::of(&group.panels()[visible[0]])
                .is_some_and(|panel| !panel.tab_bar(cx))
        {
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
        let floats = Rc::clone(&self.floats);
        // 锁上、放大着的时候不能拖面板，也就不能浮出去。
        let floating = options.floating
            && !self.shared.area().is_some_and(|area| {
                let area = area.read(cx);
                area.is_locked() || area.is_zoomed()
            });

        // 收起的组哪一页都不算当前页。
        let selected = (!collapsed)
            .then_some(shown_ix)
            .flatten()
            .and_then(|ix| visible.iter().position(|&at| at == ix));
        let strip = TabStrip::new(
            ("portal-strip", group.node().as_u64()).into(),
            window,
            cx,
            TabPlacement::Top,
            &bar,
            style.indicator(p),
            style.band(p, TabPlacement::Top),
            visible.len(),
            selected,
        );
        let labels = strip.labels();
        let look = style.tab(p, TabPlacement::Top);
        let tabs = visible
            .iter()
            .enumerate()
            .map(|(at, &ix)| {
                let panel = Arc::clone(&group.panels()[ix]);
                let id = panel.panel_id(cx);
                let current = !collapsed && Some(ix) == shown_ix;
                let closable = !collapsed
                    && options.close_buttons
                    && current
                    && group.is_panel_closable(id, cx);
                let drag = group
                    .is_draggable()
                    .then(|| group.drag_panel(ix, cx))
                    .flatten();
                let close = closable.then(|| {
                    let group = group.clone();
                    (
                        options.icons.close.clone(),
                        Rc::new(move |_: usize, window: &mut Window, cx: &mut App| {
                            cx.stop_propagation();
                            group.close(id, window, cx);
                        }) as tabset::Callback,
                    )
                });
                let select = {
                    let group = group.clone();
                    let reopen = reopen.clone();
                    move |at: usize, window: &mut Window, cx: &mut App| {
                        group.select_tab(at, window, cx);
                        if let Some(area) = &reopen {
                            area.update(cx, |area, cx| {
                                if !area.is_dock_open(DockPlacement::Bottom) {
                                    area.toggle_dock(DockPlacement::Bottom, window, cx);
                                }
                            });
                        }
                    }
                };
                let mut tab = tabset::tab(
                    at,
                    (tab_id(id), close_id(id)),
                    TabContent {
                        label: title_of(&panel, window, cx),
                        name: panel_name(&panel, cx),
                        icon: None,
                        badge: None,
                        prefix: None,
                        suffix: None,
                    },
                    current,
                    false,
                    &look,
                    false,
                    Some(Rc::new(select) as tabset::Callback),
                    close,
                    labels.clone(),
                    p,
                );
                if !collapsed {
                    let height = bar.height;
                    tab = tab
                        .when_some(drag, |tab, drag| {
                            tab.on_drag(drag, {
                                let panel = Arc::clone(&panel);
                                let palette = p;
                                let shared = Rc::clone(&self.shared);
                                let track = can_float(&panel, floating, cx);
                                move |drag, offset, _, cx| {
                                    cx.stop_propagation();
                                    if track {
                                        shared.dragging.set(Some(id));
                                    }
                                    drag.set_drag_offset(offset);
                                    drag.set_preview_size(size(PREVIEW_WIDTH, height));
                                    cx.new(|_| DragPreview {
                                        panel: Arc::clone(&panel),
                                        palette,
                                        height,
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
                div().child(tab).into_any_element()
            })
            .collect();

        let mut bar_el = div()
            .id("portal-tab-bar")
            .test_support()
            .flex_shrink_0()
            .h(bar.height)
            .min_w(px(0.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(tabset::BAR_GAP))
            .refine_style(&bar.frame)
            .child(TabDragTracker {
                shared: Rc::clone(&self.shared),
                floats: Rc::clone(&floats),
            });
        // 页签行的样子：挨着内容那条边上的细线，垫在页签背后的色带和选中标记。
        bar_el = bar_el
            .when_some(bar.border, |bar, color| {
                bar.child(tabset::bar_line(TabPlacement::Top, color))
            })
            .children(strip.under());
        // 左边和底下那条的按钮在页签行开头；右边那条的排在行尾。
        if let Some((placement, open, area)) = leading {
            bar_el = bar_el.child(dock_toggle(placement, open, &options.icons, p, area));
        }
        // 页签多了放不下时先收缩、标题截断，再放不下就顺着滚，换了页当前页自己滚进视野。
        bar_el = bar_el.child(strip.viewport(strip.strip(tabs, false)));
        // 页签后面空着的地方：面板拖到这里就并进这一组。
        bar_el = bar_el.child(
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
        // 画在页签上面一层：当前页两头的脚，贴着标题的选中标记。
        bar_el = bar_el.children(strip.front());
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
                .pr(px(4.0));
            for tool in tools {
                tail = tail.child(tool);
            }
            // 浮出按钮只在当前页上，同关闭按钮。
            if let Some(id) = group
                .active_panel()
                .filter(|panel| can_float(panel, floating, cx))
                .map(|panel| panel.panel_id(cx))
            {
                let (shared, floats) = (Rc::clone(&self.shared), Rc::clone(&floats));
                tail = tail.child(icon_button(
                    float_id(id),
                    options.icons.float.clone(),
                    p,
                    move |window, cx| {
                        floats.float(id, Rc::clone(&shared), window, cx);
                    },
                ));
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
            bar_el = bar_el.child(tail);
        }
        if let Some((placement, open, area)) = trailing {
            bar_el = bar_el.child(dock_toggle(placement, open, &options.icons, p, area));
        }
        bar_el.into_any_element()
    }
}

impl TabGroupRenderer for GroupSkin {
    /// 页签组的框不铺底色：页签行上空着的地方、内容框圆角外头露出来的是区域自己的底。
    fn frame(&self, _: &TabGroupContext, _: &mut Window, _: &mut App) -> Stateful<Div> {
        div().id("portal-group")
    }

    /// 内容框，按页签行样式的 `frame` 画：底色、边线、圆角；和页签行连成一体的，挨着的那条边不描线。
    /// 边线画成描在里头的阴影，不占地方，面板的大小不随样式变。
    fn content_frame(&self, _: &TabGroupContext, _: &mut Window, _: &mut App) -> Stateful<Div> {
        content_frame(&self.shared)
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
            floats: Rc::clone(&self.floats),
        })
    }
}

/// 拖着页签出了窗口：松手之前就浮出去，新窗口接手。同 [`DockResizeTracker`]，挂在窗口上听。
struct TabDragTracker {
    shared: Rc<Shared>,
    floats: Rc<Floats>,
}

impl Element for TabDragTracker {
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
        window.on_mouse_event({
            let shared = Rc::clone(&self.shared);
            let floats = Rc::clone(&self.floats);
            move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.bubble() {
                    return;
                }
                let Some(id) = shared.dragging.get() else {
                    return;
                };
                let size = window.viewport_size();
                let far = FLOAT_OUT_DISTANCE;
                if event.position.x > -far
                    && event.position.y > -far
                    && event.position.x < size.width + far
                    && event.position.y < size.height + far
                {
                    return;
                }
                shared.dragging.set(None);
                cx.stop_active_drag(window);
                floats.float(id, Rc::clone(&shared), window, cx);
            }
        });
        window.on_mouse_event({
            let shared = Rc::clone(&self.shared);
            move |_: &MouseUpEvent, phase, _, _| {
                if phase.bubble() {
                    shared.dragging.set(None);
                }
            }
        });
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
