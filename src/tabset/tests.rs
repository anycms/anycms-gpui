use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::test::{TestEventExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, IntoElement, MouseButton, Pixels, Point, Render,
    ScrollDelta, StyleRefinement, TestAppContext, Window, div, point, px, rgb, rgba, size,
};

use super::*;

#[derive(Clone, Copy)]
struct Spec {
    label: &'static str,
    disabled: bool,
    closable: bool,
}

fn tab(label: &'static str) -> Spec {
    Spec {
        label,
        disabled: false,
        closable: false,
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Event {
    Change(usize),
    Close(usize),
}

#[derive(Default)]
struct State {
    selected: Cell<Option<usize>>,
    events: Rc<RefCell<Vec<Event>>>,
}

struct Host {
    tabs: Vec<Spec>,
    style: TabVariant,
    placement: TabPlacement,
    even: bool,
    with_content: bool,
    fill: bool,
    state: Rc<State>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        let items = self
            .tabs
            .iter()
            .map(|spec| {
                let mut item = TabItem::new(spec.label);
                if spec.disabled {
                    item = item.disabled();
                }
                if spec.closable {
                    item = item.closable();
                }
                item
            })
            .collect();
        let events = Rc::clone(&self.state.events);
        // 没选的时候给个超出页数的序号，构件当作哪一页都没选。
        let picked = self.state.selected.get().unwrap_or(usize::MAX);
        let mut set = TabSet::new(palette(), "tabs", items)
            .selected(picked)
            .style(self.style)
            .placement(self.placement)
            .on_change({
                let events = Rc::clone(&events);
                move |ix, _, _| events.borrow_mut().push(Event::Change(ix))
            })
            .on_close(move |ix, _, _| events.borrow_mut().push(Event::Close(ix)));
        if self.even {
            set = set.even();
        }
        if self.with_content {
            set = set.content(|ix, _, _| {
                div()
                    .size_full()
                    .p(px(10.0))
                    .child(format!("第 {ix} 页"))
                    .into_any_element()
            });
        }
        let host = div().size_full();
        // `fill` 要外层是弹性容器才有得占。
        if self.fill {
            set = set.fill();
        }
        let host = if self.fill {
            host.flex().flex_col()
        } else {
            host
        };
        host.child(set)
    }
}

struct Fixture {
    window: AnyWindowHandle,
    state: Rc<State>,
}

/// 开一扇 `width` × `height` 的窗口，里面一个页签组。
fn open(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    tabs: Vec<Spec>,
    tune: impl FnOnce(&mut Host),
) -> Fixture {
    let state = Rc::new(State::default());
    let window = cx.open_window(size(px(width), px(height)), {
        let state = Rc::clone(&state);
        move |_, _| {
            let mut host = Host {
                tabs,
                style: TabVariant::Underline,
                placement: TabPlacement::Top,
                even: false,
                with_content: false,
                fill: false,
                state,
            };
            tune(&mut host);
            host
        }
    });
    Fixture {
        window: window.into(),
        state,
    }
}

fn with(cx: &mut TestAppContext, f: &Fixture, run: impl FnOnce(&mut Window, &mut App)) {
    cx.update_window(f.window, |_, window, cx| {
        window.render_frame(cx);
        run(window, cx)
    })
    .expect("窗口还开着");
}

fn events(f: &Fixture) -> Vec<Event> {
    f.state.events.borrow().clone()
}

fn tab_id(ix: usize) -> ElementId {
    ("tabset-tab", ix).into()
}

fn close_id(ix: usize) -> ElementId {
    ("tabset-close", ix).into()
}

/// 页签和内容框的位置对不对得上。
type SideCheck = fn(&Bounds<Pixels>, &Bounds<Pixels>) -> bool;

#[test]
fn clicking_a_tab_reports_it_and_disabled_tabs_stay_silent() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(
        &mut cx,
        600.0,
        300.0,
        vec![
            tab("甲"),
            Spec {
                label: "乙",
                disabled: true,
                closable: false,
            },
            tab("丙"),
        ],
        |_| {},
    );
    with(&mut cx, &f, |window, cx| {
        window.click(tab_id(1), cx);
        window.click(tab_id(2), cx);
    });
    assert_eq!(events(&f), vec![Event::Change(2)], "不可点的页点了不报");
}

#[test]
fn closing_a_tab_reports_close_without_selecting_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let closable = |label: &'static str| Spec {
        closable: true,
        ..tab(label)
    };
    let f = open(
        &mut cx,
        600.0,
        300.0,
        vec![closable("甲"), closable("乙"), closable("丙")],
        |_| {},
    );
    with(&mut cx, &f, |window, cx| {
        window.click(close_id(1), cx);
        // 鼠标中键点在页签上也是关。
        let at: Point<Pixels> = window.find(tab_id(2)).bounds().center();
        window.pointer_down(at, MouseButton::Middle, cx);
        window.pointer_up(at, MouseButton::Middle, cx);
    });
    assert_eq!(events(&f), vec![Event::Close(1), Event::Close(2)]);
}

#[test]
fn arrow_keys_move_between_tabs_and_enter_selects() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(
        &mut cx,
        600.0,
        300.0,
        vec![
            tab("甲"),
            Spec {
                label: "乙",
                disabled: true,
                closable: false,
            },
            tab("丙"),
        ],
        |_| {},
    );
    with(&mut cx, &f, |window, cx| {
        // 点一下，页签行拿到焦点。
        window.click(tab_id(0), cx);
        window.press("right", cx);
        assert_eq!(events(&f), vec![Event::Change(0)], "光标挪过去不算选中");
        window.press("enter", cx);
    });
    assert_eq!(
        events(&f),
        vec![Event::Change(0), Event::Change(2)],
        "跳过不可点的页，回车才选中"
    );
}

#[test]
fn tabs_sit_on_the_side_they_are_placed_on() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let checks: [(TabPlacement, SideCheck); 4] = [
        (TabPlacement::Top, |tab, body| tab.bottom() <= body.top()),
        (TabPlacement::Bottom, |tab, body| tab.top() >= body.bottom()),
        (TabPlacement::Left, |tab, body| tab.right() <= body.left()),
        (TabPlacement::Right, |tab, body| tab.left() >= body.right()),
    ];
    for (placement, check) in checks {
        let f = open(
            &mut cx,
            600.0,
            400.0,
            vec![tab("甲"), tab("乙"), tab("丙")],
            |host| {
                host.placement = placement;
                host.with_content = true;
                host.style = TabVariant::Raised;
                host.state.selected.set(Some(0));
            },
        );
        with(&mut cx, &f, |window, _| {
            let tab = window.find(tab_id(0)).bounds();
            let body = window.find("tabset-content").bounds();
            assert!(
                check(&tab, &body),
                "{placement:?}：页签 {tab:?}，内容框 {body:?}"
            );
            // 当前页之外，横着排的页签一样高，竖着排的一样宽。
            let (second, third) = (
                window.find(tab_id(1)).bounds(),
                window.find(tab_id(2)).bounds(),
            );
            let (a, b) = match placement.vertical() {
                true => (second.size.width, third.size.width),
                false => (second.size.height, third.size.height),
            };
            assert!(
                a > px(0.0) && a == b,
                "{placement:?} 里页签的厚薄要一样：{a} 和 {b}"
            );
        });
    }
}

#[test]
fn long_labels_shrink_before_they_scroll() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(
        &mut cx,
        300.0,
        200.0,
        vec![
            tab("标题很长很长很长很长很长"),
            tab("乙"),
            tab("丙丙丙丙丙丙丙丙"),
        ],
        |_| {},
    );
    with(&mut cx, &f, |window, cx| {
        window.render_frame(cx);
        let widths: Vec<Pixels> = (0..3)
            .map(|ix| window.find(tab_id(ix)).bounds().size.width)
            .collect();
        let total: f32 = widths.iter().map(|w| f32::from(*w)).sum();
        assert!(
            total <= 300.0 - 4.0,
            "三个页签都还在行里，没有挤出去：{widths:?}"
        );
        assert!(
            widths.iter().all(|w| *w >= px(88.0)),
            "收到最窄就不再收：{widths:?}"
        );
        assert!(
            window.find(tab_id(2)).bounds().right() <= px(300.0),
            "最后一页也看得见"
        );
    });
}

#[test]
fn a_selected_tab_out_of_view_is_scrolled_in() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let tabs: Vec<Spec> = [
        "一", "二", "三", "四", "五", "六", "七", "八", "九", "十", "十一",
    ]
    .map(tab)
    .to_vec();
    let f = open(&mut cx, 300.0, 200.0, tabs, |_| {});
    f.state.selected.set(Some(9));
    with(&mut cx, &f, |window, cx| {
        window.render_frame(cx);
        window.render_frame(cx);
        let tab = window.find(tab_id(9)).bounds();
        assert!(
            tab.left() >= px(0.0) && tab.right() <= px(300.0),
            "当前页要滚进视野：{tab:?}"
        );
        assert!(
            window.find(tab_id(0)).bounds().right() <= px(0.0),
            "前面的页滚出去了"
        );
    });
}

#[test]
fn the_wheel_scrolls_a_horizontal_strip() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let tabs: Vec<Spec> = [
        "一", "二", "三", "四", "五", "六", "七", "八", "九", "十", "十一",
    ]
    .map(tab)
    .to_vec();
    let f = open(&mut cx, 300.0, 200.0, tabs, |_| {});
    with(&mut cx, &f, |window, cx| {
        let first = window.find(tab_id(0)).bounds();
        assert_eq!(first.left(), px(0.0), "头一页一开始就在最前面");
        // 鼠标滚轮只有上下，横着排的页签拿它左右滚。
        window.scroll(
            tab_id(0),
            ScrollDelta::Pixels(point(px(0.0), px(-120.0))),
            cx,
        );
        assert!(
            window.find(tab_id(0)).bounds().right() < px(0.0),
            "滚轮往下，页签往左滚"
        );
    });
}

#[test]
fn even_tabs_share_the_strip() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(
        &mut cx,
        400.0,
        200.0,
        vec![tab("甲"), tab("乙乙乙乙"), tab("丙")],
        |host| {
            host.even = true;
        },
    );
    with(&mut cx, &f, |window, _| {
        let widths: Vec<Pixels> = (0..3)
            .map(|ix| window.find(tab_id(ix)).bounds().size.width)
            .collect();
        assert!(
            widths.windows(2).all(|pair| pair[0] == pair[1]),
            "平分整行：{widths:?}"
        );
        assert!(widths[0] > px(100.0), "三个页签分 400 宽：{widths:?}");
    });
}

#[test]
fn a_filling_tabset_takes_the_room_it_is_given() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, 400.0, 300.0, vec![tab("甲")], |host| {
        host.with_content = true;
        host.fill = true;
        host.state.selected.set(Some(0));
    });
    with(&mut cx, &f, |window, _| {
        let body = window.find("tabset-content").bounds();
        assert_eq!(body.origin.y, px(36.0), "页签行 36 高，内容框紧接在后面");
        assert_eq!(
            body.size.height,
            px(264.0),
            "剩下的高度都归内容框：{body:?}"
        );
    });
}

#[test]
fn indicator_follows_its_anchor() {
    let bar = Bounds {
        origin: point(px(0.0), px(0.0)),
        size: size(px(200.0), px(40.0)),
    };
    let view = Bounds {
        origin: point(px(0.0), px(0.0)),
        size: size(px(200.0), px(40.0)),
    };
    let tab = Bounds {
        origin: point(px(20.0), px(6.0)),
        size: size(px(80.0), px(28.0)),
    };
    let label = Bounds {
        origin: point(px(32.0), px(10.0)),
        size: size(px(30.0), px(20.0)),
    };
    let top = Axes::new(TabPlacement::Top);
    let edge = Indicator {
        anchor: IndicatorAnchor::Edge,
        thickness: px(2.0),
        radius: px(0.0),
        color: rgb(0x000000),
    };
    // 贴边的标记：挨着内容的那条边是底边。
    assert_eq!(
        mark_bounds(tab, None, bar, view, top, edge),
        Some(Bounds {
            origin: point(px(20.0), px(38.0)),
            size: size(px(80.0), px(2.0))
        })
    );
    // 贴着标题的标记：和标题一样长，贴着页签挨着内容的那条边；太短的撑到最短、居中。
    let mark = Indicator {
        anchor: IndicatorAnchor::Label,
        ..edge
    };
    let full = mark_bounds(tab, Some(label), bar, view, top, mark).expect("在视野里");
    assert_eq!(
        (full.origin, full.size),
        (point(px(31.0), px(32.0)), size(px(32.0), px(2.0)))
    );
    let short = Bounds {
        origin: point(px(44.0), px(10.0)),
        size: size(px(8.0), px(20.0)),
    };
    assert_eq!(
        mark_bounds(tab, Some(short), bar, view, top, mark).map(|rect| rect.size.width),
        Some(px(32.0)),
        "标题比最短还短，就按最短画"
    );
    // 滚出视野的部分裁掉。
    let scrolled = Bounds {
        origin: point(px(40.0), px(0.0)),
        size: size(px(200.0), px(40.0)),
    };
    assert_eq!(
        mark_bounds(tab, Some(label), bar, scrolled, top, mark).map(|rect| rect.size.width),
        Some(px(23.0)),
        "左边裁到视野边上"
    );
    assert_eq!(
        mark_bounds(tab, None, bar, scrolled, top, edge).map(|rect| rect.size.width),
        Some(px(60.0)),
        "贴边的标记也裁"
    );
    // 页签在右：挨着内容的那条边是左边，往右量。
    let right = Axes::new(TabPlacement::Right);
    assert_eq!(
        mark_bounds(tab, None, bar, view, right, edge),
        Some(Bounds {
            origin: point(px(0.0), px(6.0)),
            size: size(px(2.0), px(28.0))
        })
    );
    // 整块滚出视野就不画。
    let away = Bounds {
        origin: point(px(200.0), px(0.0)),
        size: size(px(100.0), px(40.0)),
    };
    assert_eq!(mark_bounds(tab, None, bar, away, top, edge), None);
}

#[test]
fn the_band_breaks_at_the_selected_tab_which_reaches_over_it() {
    let (start, end) = (px(0.0), px(300.0));
    let view = (px(0.0), px(200.0));
    let r = Some(px(8.0));
    // 没选页：一整条，右头在视野外不圆角。
    assert_eq!(
        band_shape(start, end, None, view, r),
        BandShape {
            segments: vec![(start, end, true, false)],
            fillets: vec![],
        }
    );
    // 当前页在中间：截成前后两段，一直排到它边上（挨着它的那头远端的角也是圆的），两边各一只内凹的脚。
    assert_eq!(
        band_shape(start, end, Some((px(90.0), px(150.0))), view, r),
        BandShape {
            segments: vec![(start, px(90.0), true, true), (px(150.0), end, true, false)],
            fillets: vec![(px(90.0), -1.0), (px(150.0), 1.0)],
        }
    );
    // 当前页打头：只有后面一段和后面一只脚。
    assert_eq!(
        band_shape(start, end, Some((start, px(60.0))), view, r),
        BandShape {
            segments: vec![(px(60.0), end, true, false)],
            fillets: vec![(px(60.0), 1.0)],
        }
    );
    // 当前页贴着视野边上，脚伸到视野外：不画。
    assert_eq!(
        band_shape(start, end, Some((px(5.0), px(60.0))), view, r).fillets,
        vec![(px(60.0), 1.0)]
    );
    // 样式不要脚就是直角相接。
    assert!(
        band_shape(start, end, Some((px(90.0), px(150.0))), view, None)
            .fillets
            .is_empty()
    );
}

#[test]
fn mirror_turns_a_top_look_into_a_bottom_one() {
    let look = TabLook {
        base: StyleRefinement::default().pt(px(4.0)).rounded_tl(px(6.0)),
        ..TabLook::default()
    };
    let bottom = mirror(look.clone(), TabPlacement::Bottom).base;
    assert_eq!(bottom.padding.top, None, "上面的留白挪到下面");
    assert_eq!(bottom.padding.bottom, Some(px(4.0).into()));
    assert_eq!(bottom.corner_radii.top_left, None);
    assert_eq!(bottom.corner_radii.bottom_left, Some(px(6.0).into()));
    // 在右：左右对调，上下不动。
    let right = mirror(look, TabPlacement::Right).base;
    assert_eq!(right.padding.top, Some(px(4.0).into()));
    assert_eq!(right.corner_radii.top_right, Some(px(6.0).into()));
}

#[test]
fn band_corners_round_only_where_the_band_end_is_in_view() {
    let axes = Axes::new(TabPlacement::Top);
    let corners = axes.far_corners(true, false, px(8.0));
    assert_eq!((corners.top_left, corners.top_right), (px(8.0), px(0.0)));
    let axes = Axes::new(TabPlacement::Right);
    let corners = axes.far_corners(false, true, px(8.0));
    assert_eq!(
        (corners.top_right, corners.bottom_right),
        (px(0.0), px(8.0))
    );
}

#[test]
fn every_variant_lays_out_in_every_placement() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for style in [
        TabVariant::Underline,
        TabVariant::Pill,
        TabVariant::Tint,
        TabVariant::Card,
        TabVariant::Raised,
    ] {
        for placement in [
            TabPlacement::Top,
            TabPlacement::Bottom,
            TabPlacement::Left,
            TabPlacement::Right,
        ] {
            let f = open(
                &mut cx,
                500.0,
                400.0,
                vec![tab("甲"), tab("乙乙"), tab("丙")],
                |host| {
                    host.style = style;
                    host.placement = placement;
                    host.with_content = true;
                    host.state.selected.set(Some(1));
                },
            );
            with(&mut cx, &f, |window, cx| {
                window.render_frame(cx);
                window.render_frame(cx);
                let body = window.find("tabset-content").bounds();
                assert!(
                    body.size.width > px(0.0) && body.size.height > px(0.0),
                    "{style:?} 在 {placement:?} 时内容框有地方画"
                );
                let tab = window.find(tab_id(1)).bounds();
                assert!(
                    tab.size.width > px(0.0) && tab.size.height > px(0.0),
                    "{style:?} 在 {placement:?} 时页签画得出来"
                );
            });
        }
    }
}

/// 浅色的一套，和 gallery 里的差不多。
fn palette() -> Palette {
    let (bg, text, muted) = (rgb(0xf4f5f7), rgb(0x181c23), rgb(0x5c6675));
    Palette {
        dark: false,
        app_bg: bg,
        sidebar_bg: rgb(0xeceef2),
        panel_bg: rgb(0xffffff),
        row_bg: rgb(0xebeef3),
        field_bg: rgb(0xf8fafc),
        border: rgb(0xdce0e6),
        border_strong: rgb(0xc3c9d4),
        text_primary: text,
        text_muted: muted,
        text_faint: rgb(0x6b7482),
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
        scrim_bg: rgba(0x0000006b),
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
