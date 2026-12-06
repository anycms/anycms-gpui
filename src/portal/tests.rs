use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::base::Placement;
use gpui_kit::base::dock::{PaneNode, PaneRef, Panel, PanelEvent};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, Axis, Context, ElementId, Entity, EventEmitter, FocusHandle,
    Focusable, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Point, Render,
    ScrollDelta, Styled as _, TestAppContext, TestSupportExt as _, Window, div, point, px, rgb,
    size,
};

use super::skin::{close_id, dock_id, tab_id, zoom_id};
use super::*;
use crate::tabset::TabVariant;

const NAMES: [&str; 6] = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"];

/// 测试里的一块面板：名字是它的元素 id，被拿掉时记一笔。
struct Page {
    name: &'static str,
    focus: FocusHandle,
    removed: Rc<Cell<usize>>,
    /// 标题行尾部放几个控件。
    tools: usize,
}

fn page(cx: &mut App, ix: usize) -> Entity<Page> {
    cx.new(|cx| Page {
        name: NAMES[ix],
        focus: cx.focus_handle(),
        removed: Rc::default(),
        tools: 0,
    })
}

impl Panel for Page {
    fn panel_name(&self) -> &'static str {
        self.name
    }

    fn on_removed(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.removed.set(self.removed.get() + 1);
    }
}

impl EventEmitter<PanelEvent> for Page {}

impl Focusable for Page {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().id(self.name).test_support().size_full()
    }
}

impl PortalPanel for Page {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        format!("页 {}", self.name)
    }

    fn toolbar(&mut self, _: &mut Window, _: &mut Context<Self>) -> Vec<AnyElement> {
        (0..self.tools)
            .map(|ix| {
                div()
                    .id(ElementId::Name(format!("tool-{}-{}", self.name, ix).into()))
                    .test_support()
                    .w(px(10.0))
                    .h(px(10.0))
                    .into_any_element()
            })
            .collect()
    }
}

struct Host {
    portal: Portal,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.portal.view())
    }
}

struct Fixture {
    portal: Portal,
    pages: Vec<Entity<Page>>,
    window: AnyWindowHandle,
}

/// 开一扇 1000×600 的窗口，里面一块 portal，建好 `pages` 块面板交给 `fill` 排。
fn open(
    cx: &mut TestAppContext,
    pages: usize,
    fill: impl FnOnce(&Portal, &[Entity<Page>], &mut Window, &mut Context<Host>) + 'static,
) -> Fixture {
    struct Built {
        portal: Portal,
        pages: Vec<Entity<Page>>,
    }
    let kept = Rc::new(RefCell::new(None::<Built>));
    let slot = Rc::clone(&kept);
    let window = cx.open_window(size(px(1000.0), px(600.0)), move |window, cx| {
        let portal = Portal::new("test", palette(), window, cx);
        let pages: Vec<_> = (0..pages).map(|ix| page(cx, ix)).collect();
        fill(&portal, &pages, window, cx);
        *slot.borrow_mut() = Some(Built {
            portal: portal.clone(),
            pages,
        });
        Host { portal }
    });
    let built = kept.borrow_mut().take().expect("建窗口的闭包跑过了");
    Fixture {
        portal: built.portal,
        pages: built.pages,
        window: window.into(),
    }
}

fn with(cx: &mut TestAppContext, f: &Fixture, run: impl FnOnce(&mut Window, &mut App)) {
    cx.update_window(f.window, |_, window, cx| run(window, cx))
        .expect("窗口还开着");
}

fn frames(window: &mut Window, cx: &mut App) {
    for _ in 0..4 {
        window.render_frame(cx);
    }
}

fn ids(pages: &[Entity<Page>]) -> Vec<PanelId> {
    pages.iter().map(Portal::panel_id).collect()
}

fn id(page: &Entity<Page>) -> PanelId {
    Portal::panel_id(page)
}

fn center_of(window: &Window, id: impl Into<ElementId>) -> Point<Pixels> {
    window.find(id).bounds().center()
}

/// 中间那棵排布树的根。
fn root<'a>(portal: &Portal, cx: &'a App) -> &'a PaneNode {
    portal
        .read(cx)
        .layout(DockPlacement::Center)
        .map(|tree| tree.root())
        .expect("中间总有一棵树")
}

/// 测试里用的一套浅色调色板。
fn palette() -> Palette {
    let (bg, text, muted) = (rgb(0xf4f5f7), rgb(0x181c23), rgb(0x5c6675));
    Palette {
        dark: false,
        app_bg: bg,
        sidebar_bg: bg,
        panel_bg: rgb(0xffffff),
        row_bg: rgb(0xebeef3),
        field_bg: rgb(0xf8fafc),
        border: rgb(0xdce0e6),
        border_strong: rgb(0xc3c9d4),
        text_primary: text,
        text_muted: muted,
        text_faint: rgb(0x8d96a5),
        accent_bg: rgb(0x2563eb),
        accent_hover_bg: rgb(0x1d4ed8),
        accent_text: rgb(0xffffff),
        button_bg: rgb(0xebeef3),
        button_hover_bg: rgb(0xe0e6ef),
        button_active_bg: rgb(0xe0e6ef),
        ok: rgb(0x16a34a),
        warn: rgb(0xd97706),
        danger: rgb(0xdc2626),
        ok_fill: rgb(0x11833b),
        danger_fill: rgb(0xbb2020),
        stage_bg: rgb(0x181c23),
        scrim_bg: rgb(0x0000006b),
        toast_bg: rgb(0x1f2937),
        hud_bg: rgb(0x111827),
        hud_text: rgb(0xffffff),
        log_bg: rgb(0xf8fafc),
        r_sm: px(4.0),
        r_md: px(6.0),
        r_lg: px(10.0),
        gap_sm: px(6.0),
        gap_md: px(12.0),
        gap_lg: px(20.0),
        page_pad: px(20.0),
    }
}

#[test]
fn a_layout_lands_in_the_engine_tree() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 4, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child_sized(
                    PortalLayout::tabs()
                        .key("side")
                        .panel(pages[0].clone())
                        .panel(pages[1].clone())
                        .active(1),
                    260.0,
                )
                .child(
                    PortalLayout::column()
                        .key("main")
                        .child(pages[2].clone())
                        .child_percent(pages[3].clone(), 30.0),
                ),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |_, cx| {
        let PaneRef::Split {
            axis,
            children,
            sizes,
        } = root(&f.portal, cx).kind()
        else {
            panic!("根该是一层横排");
        };
        assert_eq!(axis, Axis::Horizontal);
        assert_eq!(sizes, [Some(px(260.0)), None], "固定 260，余下的弹性分");
        let [side, main] = children else {
            panic!("横排两格");
        };
        assert!(matches!(
            side.kind(),
            PaneRef::Tabs {
                panels,
                active_ix: 1
            } if panels == ids(&f.pages[0..2])
        ));
        assert!(matches!(
            main.kind(),
            PaneRef::Split {
                axis: Axis::Vertical,
                sizes: [None, Some(percent)],
                ..
            } if *percent == px(300.0)
        ));
        assert_eq!(f.portal.panels(DockPlacement::Center, cx), ids(&f.pages));
    });
}

#[test]
fn a_bare_panel_is_a_one_page_group() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 1, |portal, pages, window, cx| {
        portal.set_center(PortalLayout::column().child(pages[0].clone()), window, cx);
    });
    with(&mut cx, &f, |_, cx| {
        let PaneRef::Split { children, .. } = root(&f.portal, cx).kind() else {
            panic!("中间的根总是一层分割");
        };
        assert!(
            matches!(
                children[0].kind(),
                PaneRef::Tabs { panels, .. } if panels == ids(&f.pages)
            ),
            "面板自己包成一组"
        );
    });
}

#[test]
fn named_containers_are_found_by_the_panels_they_hold() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 3, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child(PortalLayout::tabs().key("side").panel(pages[0].clone()))
                .child(
                    PortalLayout::column()
                        .key("main")
                        .child(PortalLayout::tabs().key("stage").panel(pages[1].clone()))
                        .child(pages[2].clone()),
                ),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |_, cx| {
        let side = f.portal.find("side", cx).expect("起了名的组");
        assert_eq!(f.portal.group_panels(side, cx), ids(&f.pages[0..1]));
        let main = f.portal.find("main", cx).expect("起了名的分割");
        assert!(
            matches!(
                f.portal
                    .read(cx)
                    .layout(DockPlacement::Center)
                    .and_then(|tree| tree.find_node(main))
                    .map(|node| node.kind()),
                Some(PaneRef::Split {
                    axis: Axis::Vertical,
                    ..
                })
            ),
            "名字也认得出分割，不只是页签组"
        );
        let stage = f.portal.find(PortalGroup::of_panel(&f.pages[1]), cx);
        assert_eq!(stage, f.portal.find("stage", cx), "按面板找到的是同一组");
        assert_eq!(
            f.portal.region_of(id(&f.pages[1]), cx),
            Some(DockPlacement::Center)
        );
        assert_eq!(f.portal.find("没起过", cx), None);
    });
    // 把 "stage" 里唯一的面板拿走：那一组没了，只剩一格的竖排跟着被并掉，两个名字都找不到。
    with(&mut cx, &f, |window, cx| {
        f.portal.remove_panel(f.pages[1].clone(), window, cx);
        assert_eq!(f.portal.find("stage", cx), None);
        assert_eq!(f.portal.find("main", cx), None, "分割只剩一格，被并掉了");
        assert!(f.portal.find("side", cx).is_some(), "没动过的还在");
        assert_eq!(f.pages[1].read(cx).removed.get(), 1, "面板被告知拿掉了");
    });
}

#[test]
fn a_dock_takes_its_size_and_open_state_from_the_spec() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(PortalLayout::single(pages[0].clone()), window, cx);
        portal.set_dock(
            DockPlacement::Left,
            PortalDock::new(PortalLayout::tabs().panel(pages[1].clone()))
                .size(240.0)
                .collapsed(),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        assert_eq!(
            f.portal.dock(DockPlacement::Left, cx),
            Some(PortalDockState {
                size: 240.0,
                open: false,
                collapsible: true,
            })
        );
        assert_eq!(f.portal.dock(DockPlacement::Right, cx), None);
        assert_eq!(
            f.portal.region_of(id(&f.pages[1]), cx),
            Some(DockPlacement::Left)
        );
        f.portal
            .set_dock_open(DockPlacement::Left, true, window, cx);
        assert!(
            f.portal
                .dock(DockPlacement::Left, cx)
                .is_some_and(|d| d.open)
        );
        f.portal.toggle_dock(DockPlacement::Left, window, cx);
        assert!(
            !f.portal
                .dock(DockPlacement::Left, cx)
                .is_some_and(|d| d.open)
        );
        f.portal
            .set_dock_open(DockPlacement::Left, true, window, cx);
        // 换一次排布：没写大小就沿用，不许收起的收不起来。
        f.portal.set_dock(
            DockPlacement::Left,
            PortalDock::new(PortalLayout::tabs().panel(f.pages[1].clone()))
                .collapsed()
                .fixed(),
            window,
            cx,
        );
        let dock = f.portal.dock(DockPlacement::Left, cx).expect("停靠区还在");
        assert_eq!(dock.size, 240.0, "没写大小就用上一次的");
        assert!(dock.open, "不许收起，写着收起也还开着");
        f.portal
            .set_dock_size(DockPlacement::Left, 300.0, window, cx);
        assert_eq!(
            f.portal.dock(DockPlacement::Left, cx).map(|dock| dock.size),
            Some(300.0)
        );
        f.portal.remove_dock(DockPlacement::Left, window, cx);
        assert_eq!(f.portal.dock(DockPlacement::Left, cx), None);
        assert_eq!(f.portal.region_of(id(&f.pages[1]), cx), None);
        assert_eq!(f.pages[1].read(cx).removed.get(), 1);
    });
}

#[test]
fn a_panel_can_land_in_a_region_a_named_group_or_beside_one() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 5, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child(PortalLayout::tabs().key("side").panel(pages[0].clone()))
                .child(pages[1].clone()),
            window,
            cx,
        );
    });
    let [alpha, beta, gamma, delta, epsilon] = f.pages.clone().try_into().unwrap();
    with(&mut cx, &f, |window, cx| {
        // 一条还没有的区域：开一条，大小照写的。
        f.portal.add_panel(
            gamma.clone(),
            PortalTarget::region(DockPlacement::Right).sized(300.0),
            window,
            cx,
        );
        assert_eq!(
            f.portal.region_of(id(&gamma), cx),
            Some(DockPlacement::Right)
        );
        assert_eq!(
            f.portal
                .dock(DockPlacement::Right, cx)
                .map(|dock| dock.size),
            Some(300.0)
        );

        // 并进起了名的组，插在最前。
        f.portal
            .add_panel(delta.clone(), PortalTarget::group("side").at(0), window, cx);
        let side = f.portal.find("side", cx).expect("组还在");
        assert_eq!(f.portal.group_panels(side, cx), [id(&delta), id(&alpha)]);
        assert_eq!(
            f.portal.active_panel(side, cx),
            Some(id(&delta)),
            "并进去的显示出来"
        );

        // 按面板找组：并进 beta 那一组。
        f.portal.add_panel(
            epsilon.clone(),
            PortalTarget::group(PortalGroup::of_panel(&beta)),
            window,
            cx,
        );
        assert_eq!(
            f.portal
                .group_panels(f.portal.group_of(id(&beta), cx).unwrap(), cx),
            [id(&beta), id(&epsilon)]
        );

        // 在 "side" 右边新开一组：alpha 挪过去，自己一组，不是并进去。
        f.portal.add_panel(
            alpha.clone(),
            PortalTarget::beside("side", Placement::Right).sized(150.0),
            window,
            cx,
        );
        let own = f.portal.group_of(id(&alpha), cx).unwrap();
        assert_ne!(own, f.portal.find("side", cx).unwrap());
        assert_eq!(f.portal.group_panels(own, cx), [id(&alpha)], "自己一组");
        assert_eq!(
            f.portal
                .group_panels(f.portal.find("side", cx).unwrap(), cx),
            [id(&delta)],
            "原来那一组少了它，没留重复的"
        );
        assert_eq!(
            f.portal.panels(DockPlacement::Center, cx).len(),
            4,
            "中间是 alpha、beta、delta、epsilon"
        );

        // 找不到的落点：面板不动。
        f.portal
            .add_panel(delta.clone(), PortalTarget::group("没起过"), window, cx);
        assert_eq!(f.portal.group_of(id(&delta), cx), f.portal.find("side", cx));
    });
}

#[test]
fn moving_and_removing_panels_let_empty_groups_disappear() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 3, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child(PortalLayout::tabs().key("side").panel(pages[0].clone()))
                .child(pages[1].clone()),
            window,
            cx,
        );
    });
    let [alpha, beta, gamma] = f.pages.clone().try_into().unwrap();
    with(&mut cx, &f, |window, cx| {
        f.portal.move_panel(
            id(&alpha),
            PortalTarget::group(PortalGroup::of_panel(&beta)),
            window,
            cx,
        );
        assert_eq!(
            f.portal.group_of(id(&alpha), cx),
            f.portal.group_of(id(&beta), cx)
        );
        let PaneRef::Split { children, .. } = root(&f.portal, cx).kind() else {
            panic!("中间的根总是一层分割");
        };
        assert!(
            matches!(
                children,
                [group] if matches!(group.kind(), PaneRef::Tabs { panels, .. } if panels == [id(&beta), id(&alpha)])
            ),
            "只剩一组，外面那层分割空着"
        );

        f.portal
            .add_panel(gamma.clone(), DockPlacement::Bottom, window, cx);
        f.portal.move_panel(
            id(&gamma),
            PortalTarget::region(DockPlacement::Center),
            window,
            cx,
        );
        assert_eq!(
            f.portal.region_of(id(&gamma), cx),
            Some(DockPlacement::Center)
        );

        f.portal.remove_panel(beta.clone(), window, cx);
        f.portal.remove_panel(gamma.clone(), window, cx);
        assert_eq!(beta.read(cx).removed.get(), 1);
        assert_eq!(gamma.read(cx).removed.get(), 1);
        assert_eq!(
            f.portal.panels(DockPlacement::Center, cx),
            [id(&alpha)],
            "拿掉的面板不在了，剩下的还在"
        );
        assert!(
            f.portal.dock(DockPlacement::Bottom, cx).is_some(),
            "停靠区空着也还在，等下一块面板"
        );
    });
}

/// 一个容器现在的样子。
fn kind_of<'a>(portal: &Portal, node: NodeId, cx: &'a App) -> Option<PaneRef<'a>> {
    portal
        .read(cx)
        .layout(DockPlacement::Center)
        .and_then(|tree| tree.find_node(node))
        .map(|node| node.kind())
}

#[test]
fn splits_can_be_sized_groups_zoomed_and_the_whole_thing_locked() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 3, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child(PortalLayout::tabs().key("side").panel(pages[0].clone()))
                .child(
                    PortalLayout::column()
                        .key("main")
                        .child(pages[1].clone())
                        .child(pages[2].clone()),
                ),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        f.portal
            .set_split_sizes("main", vec![120.0, 480.0], window, cx);
        let main = f.portal.find("main", cx).unwrap();
        assert!(matches!(
            kind_of(&f.portal, main, cx),
            Some(PaneRef::Split { sizes, .. }) if sizes == [Some(px(120.0)), Some(px(480.0))]
        ));

        assert!(!f.portal.is_locked(cx));
        f.portal.set_locked(true, window, cx);
        assert!(f.portal.is_locked(cx));
    });
    let mut side = None;
    // 同一次更新里连着排三次放大：更新结束时只算最后一次，也不会没完没了地互相触发。
    with(&mut cx, &f, |window, cx| {
        side = f.portal.find("side", cx);
        f.portal.zoom_in("side", window, cx);
        f.portal.zoom_out(window, cx);
        f.portal.zoom_in("side", window, cx);
    });
    with(&mut cx, &f, |window, cx| {
        assert_eq!(f.portal.zoomed_group(cx), side);
        f.portal.zoom_out(window, cx);
    });
    with(&mut cx, &f, |_, cx| {
        assert_eq!(f.portal.zoomed_group(cx), None);
    });
}

fn tabs_state(panels: Vec<PanelState>) -> PanelState {
    PanelState {
        panel_name: "TabPanel".into(),
        children: panels,
        info: PanelInfo::tabs(0),
    }
}

fn stack_state(children: Vec<PanelState>, sizes: Vec<Pixels>) -> PanelState {
    PanelState {
        panel_name: "StackPanel".into(),
        children,
        info: PanelInfo::stack(sizes, Axis::Horizontal),
    }
}

/// 按存下来的状态重建一块测试面板。
fn rebuild(state: &PanelState, _: &mut Window, cx: &mut App) -> Entity<Page> {
    let name = NAMES
        .iter()
        .copied()
        .find(|name| *name == state.panel_name)
        .unwrap_or("alpha");
    cx.new(|cx| Page {
        name,
        focus: cx.focus_handle(),
        removed: Rc::default(),
        tools: 0,
    })
}

#[test]
fn a_layout_round_trips_through_dump_and_load() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 3, |portal, pages, window, cx| {
        for name in NAMES {
            portal.register_panel(cx, name, rebuild);
        }
        portal.set_center(
            PortalLayout::row()
                .child(
                    PortalLayout::tabs()
                        .key("side")
                        .panel(pages[0].clone())
                        .panel(pages[1].clone()),
                )
                .child(pages[2].clone()),
            window,
            cx,
        );
        portal.set_version(Some(7), cx);
    });
    let names = |portal: &Portal, cx: &App| -> Vec<String> {
        portal
            .panels(DockPlacement::Center, cx)
            .iter()
            .filter_map(|id| portal.read(cx).panel(*id))
            .map(|view| view.panel_name(cx).to_owned())
            .collect()
    };
    with(&mut cx, &f, |window, cx| {
        assert!(f.portal.find("side", cx).is_some());
        let dumped = f.portal.dump(cx);
        assert_eq!(dumped.version, Some(7));
        f.portal.load(dumped, window, cx).expect("读得回去");
        assert_eq!(
            names(&f.portal, cx),
            ["alpha", "beta", "gamma"],
            "面板按登记的构造函数重建"
        );
        assert!(
            f.portal.find("side", cx).is_none(),
            "重新装出来的排布没有名字"
        );
        assert!(
            f.portal.group_of(id(&f.pages[0]), cx).is_none(),
            "旧的面板不在区域里了"
        );
        assert_eq!(f.pages[0].read(cx).removed.get(), 1);
        let alpha = named(&f.portal, "alpha", cx).expect("alpha 重建出来了");
        let group = f.portal.group_of(alpha, cx).expect("alpha 在一组里");
        assert_eq!(f.portal.group_panels(group, cx).len(), 2, "一组还是两页");

        for name in NAMES {
            f.portal.register_panel(cx, name, rebuild);
        }

        // 这个版本不认识的面板：留个空位，再存盘时原样写回去。
        let state = DockAreaState {
            version: None,
            center: stack_state(
                vec![
                    tabs_state(vec![PanelState::new("alpha")]),
                    tabs_state(vec![PanelState::new("mystery")]),
                ],
                vec![px(300.0), px(400.0)],
            ),
            left_dock: None,
            right_dock: None,
            bottom_dock: None,
        };
        f.portal
            .load(state, window, cx)
            .expect("认不出的面板不算错");
        assert_eq!(
            names(&f.portal, cx),
            ["alpha", "PortalMissingPanel"],
            "认不出的留一块空面板"
        );
        let again = f.portal.dump(cx);
        assert_eq!(again.center.children[1].children[0].panel_name, "mystery");
    });
}

/// 叫这个名字的面板。
fn named(portal: &Portal, name: &str, cx: &App) -> Option<PanelId> {
    portal
        .panels(DockPlacement::Center, cx)
        .into_iter()
        .find(|id| {
            portal
                .read(cx)
                .panel(*id)
                .is_some_and(|view| view.panel_name(cx) == name)
        })
}

#[test]
fn layout_changes_are_reported_once_per_edit() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 3, |_, _, _, _| {});
    let hits = Rc::new(RefCell::new(Vec::<()>::new()));
    let kept = Rc::new(RefCell::new(Vec::<Subscription>::new()));
    with(&mut cx, &f, |window, cx| {
        {
            let hits = Rc::clone(&hits);
            let subscription = f.portal.on_layout_changed(cx, move |_, _| {
                hits.borrow_mut().push(());
            });
            kept.borrow_mut().push(subscription);
        }
        f.portal.set_center(
            PortalLayout::row()
                .child(f.pages[0].clone())
                .child(f.pages[1].clone()),
            window,
            cx,
        );
        f.portal.add_panel(
            f.pages[2].clone(),
            PortalTarget::group(PortalGroup::of_panel(&f.pages[1])),
            window,
            cx,
        );
        f.portal.select_panel(&f.pages[2], window, cx);
        f.portal.select_panel(&f.pages[0], window, cx);
    });
    // 通知在这次更新结束时才送到。
    with(&mut cx, &f, |_, _| {
        assert_eq!(
            hits.borrow().len(),
            3,
            "装排布、加面板、换当前页各一次；已经是当前页的不算"
        );
    });
}

/// 一块元素里某个位置：`dx`、`dy` 是占它宽、高的几分之几。
fn zone(window: &Window, id: &'static str, dx: f32, dy: f32) -> Point<Pixels> {
    let bounds = window.find(id).bounds();
    point(
        bounds.origin.x + bounds.size.width * dx,
        bounds.origin.y + bounds.size.height * dy,
    )
}

fn width(window: &Window, id: &'static str) -> Pixels {
    window.find(id).bounds().size.width
}

fn is_shown(window: &Window, id: &'static str) -> bool {
    window.try_find(id).is_some()
}

#[test]
fn clicking_a_tab_shows_that_page() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::tabs()
                .panel(pages[0].clone())
                .panel(pages[1].clone()),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(is_shown(window, "alpha"), "第一页画着");
        assert!(!is_shown(window, "beta"), "只画当前页");
        assert!(
            window.try_find(tab_id(id(&f.pages[0]))).is_some()
                && window.try_find(tab_id(id(&f.pages[1]))).is_some(),
            "两个页签都在页签行上"
        );
        window.click(tab_id(id(&f.pages[1])), cx);
        frames(window, cx);
        assert!(is_shown(window, "beta"));
        assert!(!is_shown(window, "alpha"));
    });
    // 排布树是在这次更新结束时跟着改的。
    with(&mut cx, &f, |_, cx| {
        assert_eq!(
            f.portal
                .active_panel(f.portal.group_of(id(&f.pages[1]), cx).unwrap(), cx),
            Some(id(&f.pages[1]))
        );
    });
}

#[test]
fn the_close_button_takes_away_exactly_that_page() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::tabs()
                .panel(pages[0].clone())
                .panel(pages[1].clone())
                .active(1),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        // 关闭按钮只在当前页上。
        assert!(window.try_find(close_id(id(&f.pages[0]))).is_none());
        window.click(close_id(id(&f.pages[1])), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(
            f.portal.panels(DockPlacement::Center, cx),
            [id(&f.pages[0])]
        );
        assert!(is_shown(window, "alpha"), "剩下那页补上来");
        assert!(!is_shown(window, "beta"));
        assert_eq!(f.pages[1].read(cx).removed.get(), 1);
    });
}

#[test]
fn close_buttons_can_be_turned_off() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    // 只有一组时无处可关，不画关闭按钮；所以这里放两页。
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::tabs()
                .panel(pages[0].clone())
                .panel(pages[1].clone())
                .active(1),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(window.try_find(close_id(id(&f.pages[1]))).is_some());
        f.portal.set_options(
            PortalOptions {
                close_buttons: false,
                ..PortalOptions::default()
            },
            cx,
        );
        frames(window, cx);
        assert!(window.try_find(close_id(id(&f.pages[1]))).is_none());
    });
}

#[test]
fn toolbar_buttons_and_the_zoom_button_sit_at_the_end_of_the_tab_bar() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        pages[0].update(cx, |page, _| page.tools = 2);
        portal.set_center(
            PortalLayout::row()
                .child(pages[0].clone())
                .child(pages[1].clone()),
            window,
            cx,
        );
    });
    let mut group = None;
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(is_shown(window, "tool-alpha-0"));
        group = f.portal.group_of(id(&f.pages[0]), cx);
        assert!(is_shown(window, "tool-alpha-1"));
        assert!(
            window.find("tool-alpha-1").bounds().origin.x
                < window
                    .find(zoom_id(group.expect("alpha 在一组里")))
                    .bounds()
                    .origin
                    .x,
            "放大按钮排在面板自己的控件后面"
        );
        window.click(zoom_id(group.expect("alpha 在一组里")), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(f.portal.zoomed_group(cx), group);
        assert!(!is_shown(window, "beta"), "放大时别的组让开");
        window.click(zoom_id(group.expect("alpha 在一组里")), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(f.portal.zoomed_group(cx), None);
        assert!(is_shown(window, "beta"));
    });
}

#[test]
fn dragging_a_tab_onto_another_group_joins_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child_sized(
                    PortalLayout::tabs().key("side").panel(pages[0].clone()),
                    300.0,
                )
                .child(pages[1].clone()),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_ne!(
            f.portal.group_of(id(&f.pages[0]), cx),
            f.portal.group_of(id(&f.pages[1]), cx),
            "一开始各在一组"
        );
        let from = center_of(window, tab_id(id(&f.pages[0])));
        window.drag(from, center_of(window, "beta"), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        let group = f.portal.group_of(id(&f.pages[0]), cx).unwrap();
        assert_eq!(
            f.portal.group_of(id(&f.pages[1]), cx),
            Some(group),
            "拖到另一组的内容上就并进去"
        );
        assert_eq!(
            f.portal.group_panels(group, cx),
            [id(&f.pages[1]), id(&f.pages[0])]
        );
        assert!(is_shown(window, "alpha"));
        assert!(!is_shown(window, "beta"), "并进去的成为当前页");
    });
}

#[test]
fn dragging_a_tab_past_another_groups_edge_splits_the_layout() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child_sized(
                    PortalLayout::tabs().key("side").panel(pages[0].clone()),
                    300.0,
                )
                .child(pages[1].clone()),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        let from = center_of(window, tab_id(id(&f.pages[0])));
        // beta 那一组的下沿：落在这儿就是在它下面新开一组。
        window.drag(from, zone(window, "beta", 0.5, 0.95), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        let (alpha, beta) = (
            f.portal.group_of(id(&f.pages[0]), cx),
            f.portal.group_of(id(&f.pages[1]), cx),
        );
        assert_ne!(alpha, beta, "两组各归各");
        let PaneRef::Split { children, .. } = root(&f.portal, cx).kind() else {
            panic!("中间的根总是一层分割");
        };
        let [only] = children else {
            panic!("原来那层横排空了，只剩一格");
        };
        assert!(
            matches!(
                only.kind(),
                PaneRef::Split {
                    axis: Axis::Vertical,
                    children,
                    ..
                } if children.len() == 2
            ),
            "beta 在上、alpha 在下"
        );
        assert!(is_shown(window, "alpha"));
    });
}

#[test]
fn dragging_a_divider_moves_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child_sized(pages[0].clone(), 300.0)
                .child(pages[1].clone()),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(width(window, "alpha"), px(300.0));
        window.drag(point(px(300.0), px(300.0)), point(px(400.0), px(300.0)), cx);
        frames(window, cx);
        assert_eq!(width(window, "alpha"), px(400.0), "分割条跟着鼠标走");
        assert_eq!(window.find("beta").bounds().origin.x, px(400.0));
    });
}

#[test]
fn dragging_a_docks_edge_resizes_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(PortalLayout::single(pages[0].clone()), window, cx);
        portal.set_dock(
            DockPlacement::Left,
            PortalDock::new(PortalLayout::single(pages[1].clone())).size(200.0),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(width(window, "beta"), px(200.0));
        // 左边那条停靠区的边抓手在它自己的最右 5 像素里。
        window.drag(point(px(198.0), px(300.0)), point(px(300.0), px(300.0)), cx);
        frames(window, cx);
        assert_eq!(
            f.portal.dock(DockPlacement::Left, cx).map(|dock| dock.size),
            Some(300.0)
        );
        assert_eq!(width(window, "beta"), px(300.0));
    });
}

#[test]
fn a_collapsed_bottom_dock_keeps_its_tabs_and_reopens_from_them() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(PortalLayout::single(pages[0].clone()), window, cx);
        portal.set_dock(
            DockPlacement::Bottom,
            PortalDock::new(PortalLayout::single(pages[1].clone()))
                .size(180.0)
                .collapsed(),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(
            !f.portal
                .dock(DockPlacement::Bottom, cx)
                .is_some_and(|dock| dock.open)
        );
        assert!(
            window.try_find(tab_id(id(&f.pages[1]))).is_some(),
            "收着的停靠区留着页签"
        );
        assert!(!is_shown(window, "beta"), "内容不画");
        window.click(tab_id(id(&f.pages[1])), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(
            f.portal
                .dock(DockPlacement::Bottom, cx)
                .is_some_and(|dock| dock.open)
        );
        assert!(is_shown(window, "beta"));
    });
}

#[test]
fn dock_buttons_collapse_and_reopen_a_dock() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 4, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child(pages[0].clone())
                .child(pages[1].clone()),
            window,
            cx,
        );
        for (placement, page) in [
            (DockPlacement::Left, &pages[2]),
            (DockPlacement::Right, &pages[3]),
        ] {
            portal.set_dock(
                placement,
                PortalDock::new(PortalLayout::single(page.clone())).size(200.0),
                window,
                cx,
            );
        }
    });
    let open = |f: &Fixture, placement, cx: &App| {
        f.portal.dock(placement, cx).is_some_and(|dock| dock.open)
    };
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        // 左边那条的按钮在中间第一组的页签行首，右边那条在最后一组的行尾。
        assert!(window.try_find(dock_id(DockPlacement::Left)).is_some());
        assert!(window.try_find(dock_id(DockPlacement::Right)).is_some());
        assert!(window.try_find(dock_id(DockPlacement::Bottom)).is_none());
        window.click(dock_id(DockPlacement::Left), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(!open(&f, DockPlacement::Left, cx), "点一下收起");
        assert!(!is_shown(window, "gamma"));
        window.click(dock_id(DockPlacement::Left), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(open(&f, DockPlacement::Left, cx), "再点一下展开");
        assert!(is_shown(window, "gamma"));
        window.click(dock_id(DockPlacement::Right), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(!open(&f, DockPlacement::Right, cx));
        // 收起的底下那条只剩页签行，按钮也在那上面。
        f.portal.set_dock(
            DockPlacement::Bottom,
            PortalDock::new(PortalLayout::single(f.pages[2].clone()))
                .size(150.0)
                .collapsed(),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(window.try_find(dock_id(DockPlacement::Bottom)).is_some());
        window.click(dock_id(DockPlacement::Bottom), cx);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(open(&f, DockPlacement::Bottom, cx));
        f.portal.set_options(
            PortalOptions {
                dock_buttons: false,
                ..PortalOptions::default()
            },
            cx,
        );
        frames(window, cx);
        assert!(window.try_find(dock_id(DockPlacement::Left)).is_none());
    });
}

#[test]
fn icons_default_to_the_bundled_set_and_can_be_swapped() {
    let icons = PortalIcons::default();
    let paths = [
        &icons.close,
        &icons.zoom_in,
        &icons.zoom_out,
        &icons.dock_left,
        &icons.dock_left_closed,
        &icons.dock_right,
        &icons.dock_right_closed,
        &icons.dock_bottom,
        &icons.dock_bottom_closed,
    ];
    for path in paths {
        assert!(path.ends_with(".svg"), "{path}");
    }
    for (a, b) in paths.iter().zip(&paths[1..]) {
        assert_ne!(a, b, "每个按钮一个图标");
    }
    let swapped = PortalIcons {
        close: "icons/my-x.svg".into(),
        ..icons
    };
    assert_eq!(swapped.close, "icons/my-x.svg");
    assert_eq!(swapped.dock_left, PortalIcons::default().dock_left);
}

/// 五页挤在一个 300 宽的组里，当前页是最后一页：页签收到最窄，多出来的滚出去，当前页留在视野里。
fn crowded(cx: &mut TestAppContext) -> Fixture {
    open(cx, 6, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child_sized(
                    PortalLayout::tabs()
                        .panels(pages[..5].iter().cloned())
                        .active(4),
                    300.0,
                )
                .child(PortalLayout::single(pages[5].clone())),
            window,
            cx,
        );
    })
}

#[test]
fn tabs_shrink_then_scroll_and_the_current_one_stays_in_view() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = crowded(&mut cx);
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        // 那一组的内容框和它的页签行一样宽。
        let bar = window.find("epsilon").bounds();
        let last = window.find(tab_id(id(&f.pages[4]))).bounds();
        assert!(
            last.left() >= bar.left() && last.right() <= bar.right(),
            "当前页要滚进视野：{last:?}，页签行 {bar:?}"
        );
        assert!(
            window.find(tab_id(id(&f.pages[0]))).bounds().right() <= bar.left(),
            "前面的页签滚出去了"
        );
        assert!(
            last.size.width >= px(88.0),
            "收到最窄就不再收：{:?}",
            last.size.width
        );
    });
}

#[test]
fn the_wheel_scrolls_the_tab_bar() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = crowded(&mut cx);
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        let before = window.find(tab_id(id(&f.pages[4]))).bounds().left();
        // 鼠标滚轮只有上下，横着排的页签拿它左右滚。
        window.scroll(
            tab_id(id(&f.pages[4])),
            ScrollDelta::Pixels(point(px(0.0), px(120.0))),
            cx,
        );
        assert!(
            window.find(tab_id(id(&f.pages[4]))).bounds().left() > before,
            "滚轮往上，页签往右滚"
        );
    });
}

#[test]
fn the_tab_bar_takes_its_look_from_the_options() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::tabs()
                .panel(pages[0].clone())
                .panel(pages[1].clone()),
            window,
            cx,
        );
    });
    let bar_height = |window: &Window| window.find("portal-tab-bar").bounds().size.height;
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(bar_height(window), px(36.0), "默认是凸起的那种");
        f.portal.set_options(
            PortalOptions {
                tab_style: Rc::new(TabVariant::Pill),
                ..PortalOptions::default()
            },
            cx,
        );
        frames(window, cx);
        assert_eq!(bar_height(window), px(34.0), "换了样式，页签行跟着变高矮");
    });
}

#[test]
fn a_divider_shows_its_handle_under_the_pointer() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 2, |portal, pages, window, cx| {
        portal.set_center(
            PortalLayout::row()
                .child_sized(pages[0].clone(), 300.0)
                .child(pages[1].clone()),
            window,
            cx,
        );
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(!is_shown(window, "portal-handle-pill"));
        // 分割条在两组的交界上，横贯整扇窗口。
        window.simulate_mouse_move(point(px(300.0), px(300.0)), cx);
        frames(window, cx);
        assert!(is_shown(window, "portal-handle-pill"), "压上去鼓出把手");
        window.simulate_mouse_move(point(px(150.0), px(300.0)), cx);
        frames(window, cx);
        assert!(!is_shown(window, "portal-handle-pill"), "移开就收回去");
    });
}
