//! 浮出去的面板：离开排布，画在自己的悬浮窗口里；窗口关了，回到原来那一组的原来那一页。
//! 摘面板、开窗、放回去、存盘都在这儿。页签行尾的浮出按钮、拖着页签出窗口在 `skin` 里。

use std::{cell::RefCell, rc::Rc, sync::Arc};

use gpui_kit::base::Placement;
use gpui_kit::base::StyledExt as _;
use gpui_kit::base::dock::{
    DockArea, DockPlacement, DockState, InsertTarget, NodeId, PaneNode, PaneRef, PanelId,
    PanelInfo, PanelState, PanelView,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Axis, Context, Div, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, Pixels, Render, Styled as _, TestSupportExt as _,
    WeakEntity, Window, div, px,
};

use crate::floating::{FloatablePanel, FloatingContent, FloatingEvent, FloatingTitlebar};
use crate::tabset::{self, TabPlacement};

use super::{
    DockAreaState, REGIONS,
    panel::PortalPanelHandle,
    skin::{Shared, content_frame, icon_button, panel_name, title_of},
};

/// 面板从哪儿浮出来的。
#[derive(Clone)]
struct Home {
    region: DockPlacement,
    /// 原来那一组还在：回到第几页。
    group: Option<(NodeId, usize)>,
    /// 它是组里唯一一页，组跟着它走了：回到原来那一格，挨着原来旁边的容器重新成一组。
    slot: Option<Slot>,
}

/// 排布里的一格。
#[derive(Clone)]
struct Slot {
    /// 挨着哪个容器、落在它哪一边。
    beside: (NodeId, Placement),
    /// 原来是那一层分割里第几格。
    at: usize,
    /// 它走之前那一层分割里各个格位多宽。只记自己那一格不够：别的格位已经把它让出的地方分掉了，
    /// 引擎把它们现有的宽度固化下来再叠上这一格，总宽就超了；所以回来时整层照这个重分。
    sizes: Vec<Pixels>,
}

/// 一块浮着的面板。
struct Floated {
    panel: Arc<dyn PanelView>,
    home: Home,
    /// 浮出来时它是不是那一组当前的页；回来时还是。
    active: bool,
    /// 它从哪扇窗口浮出来的，回去也在那儿。
    main: AnyWindowHandle,
    floating: FloatablePanel,
}

/// 一块区域里浮着的面板，按浮出去的先后。
pub(crate) struct Floats {
    /// 它属于哪块区域。建区域的时候才知道，所以先空着。
    area: RefCell<Option<WeakEntity<DockArea>>>,
    floated: RefCell<Vec<Floated>>,
}

impl Floats {
    pub(crate) fn new() -> Self {
        Self {
            area: RefCell::new(None),
            floated: RefCell::new(Vec::new()),
        }
    }

    pub(crate) fn attach(&self, area: WeakEntity<DockArea>) {
        *self.area.borrow_mut() = Some(area);
    }

    fn area(&self) -> Option<gpui_kit::Entity<DockArea>> {
        self.area.borrow().as_ref().and_then(|area| area.upgrade())
    }

    fn position(&self, id: PanelId, cx: &App) -> Option<usize> {
        self.floated
            .borrow()
            .iter()
            .position(|floated| floated.panel.panel_id(cx) == id)
    }

    /// 浮出去。已经浮着就把它那扇窗口提到前面。面板不在排布里，返回 `false`。
    ///
    /// 面板被告知 `on_removed`，回来时再 `on_added_to`。
    pub(crate) fn float(
        self: &Rc<Self>,
        id: PanelId,
        shared: Rc<Shared>,
        main: &mut Window,
        cx: &mut App,
    ) -> bool {
        self.settle(cx);
        if let Some(at) = self.position(id, cx) {
            if let Some(window) = self.floated.borrow()[at].floating.window() {
                let _ = window.update(cx, |_, window, _| window.activate_window());
            }
            return true;
        }
        let Some(area) = self.area() else {
            return false;
        };
        let found = (|| {
            let dock = area.read(cx);
            let region = REGIONS.into_iter().find(|region| {
                dock.layout(*region)
                    .is_some_and(|tree| tree.find_panel_node(id).is_some())
            })?;
            let tree = dock.layout(region)?;
            let node = tree.find_panel_node(id)?;
            let PaneRef::Tabs { panels, active_ix } = tree.find_node(node)?.kind() else {
                return None;
            };
            let at = panels.iter().position(|panel| *panel == id)?;
            let panel = Arc::clone(dock.panel(id)?);
            // 它是组里唯一一页：组跟着它走，回来时在原来那一格重新成一组。
            let slot = if panels.len() == 1 {
                let written = dock.dump(cx);
                region_state(&written, region)
                    .and_then(|written| beside(tree.root(), written, node))
            } else {
                None
            };
            let home = match slot {
                Some(slot) => Home {
                    region,
                    group: None,
                    slot: Some(slot),
                },
                None => Home {
                    region,
                    group: Some((node, at)),
                    slot: None,
                },
            };
            Some((home, active_ix == at, panel))
        })();
        let Some((home, active, panel)) = found else {
            return false;
        };
        let Some(handle) = PortalPanelHandle::of(&panel) else {
            return false;
        };
        let window = handle.floating_window(cx);
        let titlebar = window.titlebar;
        let (bounds, main_handle) = (main.window_bounds(), main.window_handle());
        // 新窗口贴在上一个浮出去的窗口外侧，谁也不压。
        let other = self
            .floated
            .borrow()
            .last()
            .and_then(|floated| floated.floating.window());
        area.update(cx, |area, cx| handle.detach(area, main, cx));
        let floating = FloatablePanel::default();
        self.floated.borrow_mut().push(Floated {
            panel: Arc::clone(&panel),
            home,
            active,
            main: main_handle,
            floating: floating.clone(),
        });
        let floats = Rc::clone(self);
        let view_floats = Rc::clone(self);
        floating.float(
            Some(bounds),
            other,
            window,
            cx,
            FloatingContent {
                view: Box::new(move |cx| {
                    FloatingPanel::new(panel, shared, view_floats, main_handle, titlebar, cx)
                }),
                on_event: Box::new(move |event, cx| floats.gone(id, event, cx)),
            },
        );
        true
    }

    /// 收回来：窗口关掉，面板回到原处。没浮着返回 `false`。
    pub(crate) fn dock(self: &Rc<Self>, id: PanelId, main: &mut Window, cx: &mut App) -> bool {
        let Some(floated) = self.take(id, cx) else {
            return false;
        };
        floated.floating.dock(cx);
        self.place(floated, main, cx);
        true
    }

    /// 浮着的面板离开区域：窗口关掉，不再放回去。它刚才浮着返回 `true`。
    pub(crate) fn discard(&self, id: PanelId, cx: &mut App) -> bool {
        let Some(floated) = self.take(id, cx) else {
            return false;
        };
        floated.floating.dock(cx);
        true
    }

    /// 浮着的面板那扇窗口；没浮着、还没开出来返回空。
    pub(crate) fn window(self: &Rc<Self>, id: PanelId, cx: &mut App) -> Option<AnyWindowHandle> {
        self.settle(cx);
        let at = self.position(id, cx)?;
        self.floated.borrow()[at].floating.window()
    }

    /// 悬浮窗口关了、没开成：面板放回去。
    fn gone(self: &Rc<Self>, id: PanelId, event: FloatingEvent, cx: &mut App) {
        if !matches!(event, FloatingEvent::Opened) {
            self.send_home(id, cx);
        }
    }

    /// 悬浮窗口没经标题栏就没了（被程序关掉）：下一次问到的时候放回去。
    fn settle(self: &Rc<Self>, cx: &mut App) {
        let mut gone = Vec::new();
        for floated in self.floated.borrow().iter() {
            if !floated.floating.is_open(cx) {
                gone.push(floated.panel.panel_id(cx));
            }
        }
        for id in gone {
            self.send_home(id, cx);
        }
    }

    /// 面板浮着，或者正要浮出去。
    pub(crate) fn is_floating(self: &Rc<Self>, id: PanelId, cx: &mut App) -> bool {
        self.settle(cx);
        self.position(id, cx).is_some()
    }

    /// `region` 的排布要被整个换掉（`None` 是全部）：从那儿浮出去的面板跟着离开。
    pub(crate) fn release(&self, region: Option<DockPlacement>, cx: &mut App) {
        let mut kept = Vec::new();
        for floated in std::mem::take(&mut *self.floated.borrow_mut()) {
            if region.is_none_or(|region| floated.home.region == region) {
                floated.floating.dock(cx);
            } else {
                kept.push(floated);
            }
        }
        *self.floated.borrow_mut() = kept;
    }

    /// 存盘时把浮着的面板写回它原来的页签组：下次启动它们都排在原处。
    pub(crate) fn dump(&self, state: &mut DockAreaState, cx: &App) {
        let Some(area) = self.area() else {
            return;
        };
        let area = area.read(cx);
        for floated in self.floated.borrow().iter() {
            let region = floated.home.region;
            let Some(tree) = area.layout(region) else {
                continue;
            };
            let Some(mut written) = region_state(state, region).cloned() else {
                continue;
            };
            let panel = floated.panel.dump(cx);
            // 停靠区的大小、开没开在它自己的那层上，所以整层换掉再装回去。
            let dock = match region {
                DockPlacement::Center => None,
                region => dock_slot(state, region).take(),
            };
            if seat(
                &mut written,
                tree.root(),
                &floated.home,
                floated.active,
                panel,
            )
            .is_none()
            {
                if let Some(dock) = dock {
                    put_dock(state, region, dock);
                }
                continue;
            }
            match dock {
                None => state.center = written,
                Some(dock) => put_dock(
                    state,
                    region,
                    DockState::new(written, region, dock.size(), dock.open()),
                ),
            }
        }
    }

    fn take(&self, id: PanelId, cx: &App) -> Option<Floated> {
        let at = self.position(id, cx)?;
        Some(self.floated.borrow_mut().remove(at))
    }

    fn send_home(self: &Rc<Self>, id: PanelId, cx: &mut App) {
        let Some(floated) = self.take(id, cx) else {
            return;
        };
        floated.floating.dock(cx);
        let main = floated.main;
        let floats = Rc::clone(self);
        cx.defer(move |cx| {
            let _ = cx.update_window(main, |_, window, cx| floats.place(floated, window, cx));
        });
    }

    /// 放回原处：那一组还在，回到原来那一页；它是组里唯一一页，在原来那一格重新成一组；
    /// 那儿也认不出了，并进那条区域的第一个页签组。
    fn place(&self, floated: Floated, main: &mut Window, cx: &mut App) {
        let Floated {
            panel,
            home,
            active,
            ..
        } = floated;
        let id = panel.panel_id(cx);
        // 落点、回来时不该它当当前页时这一组原来显示的那页、重新成一组时那一层分割的宽度。
        let (seat, shown, layer) =
            self.area().map_or((None, None, None), |area| {
                let tree = area.read(cx).layout(home.region);
                let group = home
                    .group
                    .and_then(|(node, at)| Some((tree?.find_node(node)?, at)));
                match group {
                    // 那一组还在：回到原来那一页。
                    Some((node, at)) => match node.kind() {
                        PaneRef::Tabs { panels, active_ix } => (
                            Some(InsertTarget::Tabs {
                                node: node.id(),
                                ix: Some(at.min(panels.len())),
                                activate: active,
                            }),
                            // 登记时引擎会先把它当当前页，所以记下这一组原来显示的那页。
                            (!active).then(|| panels.get(active_ix).copied()).flatten(),
                            None,
                        ),
                        PaneRef::Split { .. } => (None, None, None),
                    },
                    // 它是组里唯一一页：在原来那一格重新成一组。
                    None => match home.slot.as_ref().filter(|slot| {
                        tree.is_some_and(|tree| tree.find_node(slot.beside.0).is_some())
                    }) {
                        Some(slot) => (
                            Some(InsertTarget::Split {
                                node: slot.beside.0,
                                placement: slot.beside.1,
                                size: None,
                            }),
                            None,
                            Some((slot.beside.0, slot.sizes.clone())),
                        ),
                        // 那儿也认不出了：并进那条区域的第一个页签组。
                        None => (None, None, None),
                    },
                }
            });
        let Some(area) = self.area() else {
            return;
        };
        area.update(cx, |area, cx| match seat {
            Some(target) => {
                // 引擎只肯挪它已经拿着的面板，所以先随手登记在中间，再挪回原处。
                if area.panel(id).is_none() {
                    area.add_panel_view(Arc::clone(&panel), DockPlacement::Center, None, main, cx);
                }
                area.move_panel(id, target, main, cx);
                if let Some(shown) = shown {
                    area.select_panel(shown, main, cx);
                }
                // 新的一组占了原来那一格。那一层分割的格数没变：整层照它走之前那么分。
                let sized = layer.and_then(|(beside, sizes)| {
                    let (parent, _) = parent_of(area.layout(home.region)?.root(), beside)?;
                    let PaneRef::Split { children, .. } = parent.kind() else {
                        return None;
                    };
                    (children.len() == sizes.len()).then_some((parent.id(), sizes))
                });
                if let Some((layer, sizes)) = sized {
                    area.set_split_sizes(layer, sizes, main, cx);
                }
            }
            None => area.add_panel_view(panel, home.region, None, main, cx),
        });
    }
}

/// `wanted` 的父容器，和它是第几格。
fn parent_of(node: &PaneNode, wanted: NodeId) -> Option<(&PaneNode, usize)> {
    let PaneRef::Split { children, .. } = node.kind() else {
        return None;
    };
    if let Some(ix) = children.iter().position(|child| child.id() == wanted) {
        return Some((node, ix));
    }
    children.iter().find_map(|child| parent_of(child, wanted))
}

/// 存盘的排布里一条区域写的那棵树。
fn region_state(state: &DockAreaState, region: DockPlacement) -> Option<&PanelState> {
    let dock = match region {
        DockPlacement::Center => return Some(&state.center),
        region => match region {
            DockPlacement::Left => &state.left_dock,
            DockPlacement::Right => &state.right_dock,
            DockPlacement::Bottom => &state.bottom_dock,
            DockPlacement::Center => unreachable!(),
        },
    };
    dock.as_ref().map(DockState::panel)
}

/// 存盘的排布里一条停靠区在哪儿；中间的那条不在这儿。
fn dock_slot(state: &mut DockAreaState, region: DockPlacement) -> &mut Option<DockState> {
    match region {
        DockPlacement::Left => &mut state.left_dock,
        DockPlacement::Right => &mut state.right_dock,
        DockPlacement::Bottom => &mut state.bottom_dock,
        DockPlacement::Center => unreachable!("中间那条不在停靠区里"),
    }
}

fn put_dock(state: &mut DockAreaState, region: DockPlacement, dock: DockState) {
    *dock_slot(state, region) = Some(dock);
}

/// `wanted` 在排布里占的那一格。`state` 是这棵树存盘时的样子，格位的宽度从那儿读。
/// 挨着的是它前一格的那个，回来落在那后头；它是第一格，就挨着后一格，落在那前头。
fn beside(node: &PaneNode, state: &PanelState, wanted: NodeId) -> Option<Slot> {
    let PaneRef::Split { axis, children, .. } = node.kind() else {
        return None;
    };
    if let Some(ix) = children.iter().position(|child| child.id() == wanted) {
        let (after, next) = match ix {
            0 => (false, children.get(1)?),
            ix => (true, &children[ix - 1]),
        };
        let placement = match (axis, after) {
            (Axis::Horizontal, true) => Placement::Right,
            (Axis::Horizontal, false) => Placement::Left,
            (Axis::Vertical, true) => Placement::Bottom,
            (Axis::Vertical, false) => Placement::Top,
        };
        let PanelInfo::Stack { sizes, .. } = &state.info else {
            return None;
        };
        return Some(Slot {
            beside: (next.id(), placement),
            at: ix,
            sizes: sizes.clone(),
        });
    }
    children
        .iter()
        .zip(state.children.iter())
        .find_map(|(child, written)| beside(child, written, wanted))
}

/// 把 `panel` 按 `home` 写进 `state`，和放回去是同一个落点。原来的地方都认不出了返回空。
fn seat(
    state: &mut PanelState,
    tree: &PaneNode,
    home: &Home,
    active: bool,
    panel: PanelState,
) -> Option<()> {
    if let Some((node, at)) = home.group
        && let Some(group) = group_at(state, tree, node)
    {
        join(group, at, active, panel);
        return Some(());
    }
    if let Some(slot) = &home.slot
        && let Some((parent, ix)) = slot_at(state, tree, slot.beside.0)
    {
        let at = match slot.beside.1 {
            Placement::Right | Placement::Bottom => ix + 1,
            Placement::Left | Placement::Top => ix,
        };
        let PanelInfo::Stack { sizes, .. } = &mut parent.info else {
            return None;
        };
        parent.children.insert(at, tabs_state(vec![panel], 0));
        // 那一层还是原来那些格：整层照它走之前那么分；不是，只把自己那一格的宽度放回去。
        match slot.sizes.len() == parent.children.len() {
            true => *sizes = slot.sizes.clone(),
            false => {
                let own = slot.sizes[slot.at.min(slot.sizes.len() - 1)];
                sizes.insert(at, own);
            }
        }
        return Some(());
    }
    let group = match first_tabs(state) {
        Some(group) => group,
        None => {
            *state = PanelState {
                panel_name: "StackPanel".into(),
                children: vec![tabs_state(vec![panel], 0)],
                info: PanelInfo::stack(vec![px(0.0)], Axis::Horizontal),
            };
            return Some(());
        }
    };
    join(group, usize::MAX, active, panel);
    Some(())
}

fn tabs_state(panels: Vec<PanelState>, active: usize) -> PanelState {
    PanelState {
        panel_name: "TabPanel".into(),
        children: panels,
        info: PanelInfo::tabs(active),
    }
}

/// 接进一个页签组：`at` 是原来第几页，超出范围就接在最后。
fn join(group: &mut PanelState, at: usize, active: bool, panel: PanelState) {
    let PanelState { children, info, .. } = group;
    let PanelInfo::Tabs { active_index } = info else {
        return;
    };
    let at = at.min(children.len());
    children.insert(at, panel);
    // 回来时还当它的页；不是的话，插在当前页前面或原位，当前页往后挪一格。
    *active_index = match (active, at <= *active_index) {
        (true, _) => at,
        (false, true) => *active_index + 1,
        (false, false) => *active_index,
    };
}

/// `state` 里对应 `node` 的那个页签组。
fn group_at<'a>(
    state: &'a mut PanelState,
    node: &PaneNode,
    wanted: NodeId,
) -> Option<&'a mut PanelState> {
    if node.id() == wanted {
        return Some(state);
    }
    let PaneRef::Split { children, .. } = node.kind() else {
        return None;
    };
    children
        .iter()
        .zip(state.children.iter_mut())
        .find_map(|(child, written)| group_at(written, child, wanted))
}

/// `state` 里 `wanted` 的父容器，和它是第几格。
fn slot_at<'a>(
    state: &'a mut PanelState,
    node: &PaneNode,
    wanted: NodeId,
) -> Option<(&'a mut PanelState, usize)> {
    let PaneRef::Split { children, .. } = node.kind() else {
        return None;
    };
    if let Some(ix) = children.iter().position(|child| child.id() == wanted) {
        return Some((state, ix));
    }
    children
        .iter()
        .zip(state.children.iter_mut())
        .find_map(|(child, written)| slot_at(written, child, wanted))
}

fn first_tabs(state: &mut PanelState) -> Option<&mut PanelState> {
    if matches!(state.info, PanelInfo::Tabs { .. }) {
        return Some(state);
    }
    state.children.iter_mut().find_map(first_tabs)
}

/// 浮出去的面板那扇窗口里画的：一行标题，样子同页签行上的当前页；下面是内容；行尾是收回的按钮。
struct FloatingPanel {
    panel: Arc<dyn PanelView>,
    shared: Rc<Shared>,
    floats: Rc<Floats>,
    main: AnyWindowHandle,
    /// 窗口的外框。自绘的窗口没有系统标题栏，画出来的这一行就是拖动把手。
    titlebar: FloatingTitlebar,
    /// 调色板、页签行的样式换了跟着重画。
    _colors: Option<gpui_kit::Subscription>,
}

impl FloatingPanel {
    fn new(
        panel: Arc<dyn PanelView>,
        shared: Rc<Shared>,
        floats: Rc<Floats>,
        main: AnyWindowHandle,
        titlebar: FloatingTitlebar,
        cx: &mut Context<Self>,
    ) -> Self {
        let colors = shared
            .area()
            .map(|area| cx.observe(&area, |_, _, cx| cx.notify()));
        Self {
            panel,
            shared,
            floats,
            main,
            titlebar,
            _colors: colors,
        }
    }
}

impl Render for FloatingPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.shared.palette();
        let options = self.shared.settings();
        let style = &options.tab_style;
        let bar = style.bar(p);
        let id = self.panel.panel_id(cx);
        let title = tabset::tab(
            0,
            (float_title_id(id), float_title_id(id)),
            tabset::TabContent {
                label: title_of(&self.panel, window, cx),
                name: panel_name(&self.panel, cx),
                icon: None,
                badge: None,
                prefix: None,
                suffix: None,
            },
            true,
            false,
            &style.tab(p, TabPlacement::Top),
            false,
            None,
            None,
            None,
            p,
        );
        let (floats, main) = (Rc::clone(&self.floats), self.main);
        // 自绘的窗口没有系统标题栏：标题和它右边的空档按下去就拖窗口。
        let drag = self.titlebar == FloatingTitlebar::SelfDrawn;
        let grab = |d: Div| {
            d.when(drag, |d| {
                d.on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            })
        };
        div()
            .id("portal-floating")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.app_bg)
            .child(
                div()
                    .id("portal-floating-bar")
                    .test_support()
                    .flex_shrink_0()
                    .h(bar.height)
                    .min_w(px(0.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(bar.gap)
                    .refine_style(&bar.frame)
                    .when_some(bar.border, |bar, color| {
                        bar.child(tabset::bar_line(TabPlacement::Top, color))
                    })
                    .child(grab(div()).child(title))
                    .child(grab(div()).flex_1().min_w(px(0.0)).h_full())
                    .child(icon_button(
                        dock_back_id(id),
                        options.icons.dock_back.clone(),
                        p,
                        move |_, cx| {
                            let floats = Rc::clone(&floats);
                            cx.defer(move |cx| {
                                let _ = cx.update_window(main, |_, window, cx| {
                                    floats.dock(id, window, cx);
                                });
                            });
                        },
                    )),
            )
            .child(
                content_frame(&self.shared).flex_1().min_h(px(0.0)).child(
                    self.panel
                        .view()
                        .cached(gpui_kit::StyleRefinement::default().absolute().size_full()),
                ),
            )
    }
}

/// 浮出去的面板那扇窗口里标题的元素 id。
fn float_title_id(panel: PanelId) -> gpui_kit::ElementId {
    ("portal-float-title", panel.as_u64()).into()
}

/// 浮出去的面板那扇窗口里「收回」按钮的元素 id。
fn dock_back_id(panel: PanelId) -> gpui_kit::ElementId {
    ("portal-dock-back", panel.as_u64()).into()
}
