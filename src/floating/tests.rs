use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{
    App, Bounds, Context, IntoElement, Pixels, Render, Styled, TestAppContext, TitlebarOptions,
    WindowBounds, WindowKind, div, point, px, size,
};

use super::*;

/// 空白的根视图，只为开窗。
struct Blank;

impl Render for Blank {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div().size_full()
    }
}

#[derive(Default)]
struct Seen {
    events: Vec<FloatingEvent>,
    /// 每次通知时开着的窗口数。
    windows: usize,
}

fn spec() -> FloatingWindow {
    FloatingWindow {
        title: "测试".into(),
        size: (200.0, 120.0),
        min_size: (120.0, 80.0),
        narrowest: 120.0,
        titlebar: FloatingTitlebar::System,
    }
}

/// 在一次更新里浮出去。
fn float_now(panel: &FloatablePanel, seen: &Rc<RefCell<Seen>>, cx: &mut App) {
    let seen = Rc::clone(seen);
    panel.float(
        None,
        None,
        spec(),
        cx,
        FloatingContent {
            view: Box::new(|_| Blank),
            on_event: Box::new(move |event, cx| {
                seen.borrow_mut().events.push(event);
                seen.borrow_mut().windows = cx.windows().len();
            }),
        },
    );
}

fn float(panel: &FloatablePanel, seen: &Rc<RefCell<Seen>>, cx: &mut TestAppContext) {
    cx.update(|cx| float_now(panel, seen, cx));
}

fn box_(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(x), px(y)),
        size: size(px(width), px(height)),
    }
}

/// 测试平台那块显示器看得见的范围，左右沿。
fn display_edges(cx: &TestAppContext) -> (f32, f32) {
    cx.update(|cx| {
        let bounds = cx.displays()[0].visible_bounds();
        (
            f32::from(bounds.origin.x),
            f32::from(bounds.origin.x + bounds.size.width),
        )
    })
}

/// 左右沿和宽度，比较起来方便。
fn span(bounds: Bounds<Pixels>) -> (f32, f32, f32, f32) {
    (
        f32::from(bounds.left()),
        f32::from(bounds.top()),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    )
}

#[test]
fn beside_main_window_tries_the_right_side_then_the_left_and_narrows_first() {
    let cx = TestAppContext::single();
    let (display_left, display_right) = display_edges(&cx);
    let tall = size(px(340.0), px(560.0));
    let wide = size(px(640.0), px(420.0));
    let beside = |main, wanted, min_width| {
        cx.update(|cx| beside_main_window(main, wanted, FLOATING_WINDOW_GAP, min_width, cx))
    };
    // 右边放得下：贴着主窗口右沿，隔 16，上沿对齐，宽度不变。
    assert_eq!(
        beside(box_(100.0, 50.0, 800.0, 600.0), tall, 340.0).map(span),
        Some((100.0 + 800.0 + 16.0, 50.0, 340.0, 560.0))
    );
    // 右边只剩一点：收窄到正好放得下，不窄过下限。
    let main = box_(
        display_left,
        10.0,
        display_right - display_left - 600.0,
        600.0,
    );
    assert_eq!(
        beside(main, wide, 200.0).map(span),
        Some((display_right - 600.0 + 16.0, 10.0, 600.0 - 16.0, 420.0))
    );
    assert_eq!(
        beside(main, wide, 700.0),
        None,
        "右边窄过下限，左边也没有地方"
    );
    // 右边窄过下限、左边有地方：换到左边，放得下就不收窄。
    let main = box_(display_right - 400.0, 20.0, 400.0, 600.0);
    assert_eq!(
        beside(main, tall, 200.0).map(span),
        Some((display_right - 400.0 - 16.0 - 340.0, 20.0, 340.0, 560.0))
    );
    // 不知道主窗口在哪块显示器上（移到屏幕外了）：当作左右都放得下。
    assert_eq!(
        beside(box_(-5000.0, 30.0, 800.0, 600.0), tall, 340.0).map(span),
        Some((-5000.0 + 800.0 + 16.0, 30.0, 340.0, 560.0))
    );
}

#[test]
fn place_floating_avoids_both_windows_then_only_the_main_window() {
    let cx = TestAppContext::single();
    let (display_left, display_right) = display_edges(&cx);
    let wide = size(px(640.0), px(420.0));
    let place = |main, other, min_width| {
        cx.update(|cx| place_floating(main, other, wide, FLOATING_WINDOW_GAP, min_width, cx))
    };
    // 另一个悬浮窗口在主窗口右边：新窗口排在它右边，放不下就收窄，两个都不压。
    let main = box_(display_left, 0.0, 1000.0, 800.0);
    let console = box_(display_left + 1016.0, 0.0, 340.0, 560.0);
    let placed = place(main, Some(console), 320.0);
    assert_eq!(
        span(placed),
        (
            display_left + 1016.0 + 340.0 + 16.0,
            0.0,
            display_right - display_left - 1372.0,
            420.0,
        )
    );
    assert!(placed.left() >= console.right(), "不压另一个悬浮窗口");
    assert!(placed.left() >= main.right(), "不压主窗口");
    // 另一个悬浮窗口在主窗口左边：右边还有地方，照样排在主窗口右边。
    let console = box_(display_left, 0.0, 340.0, 560.0);
    let main = box_(display_left + 356.0, 0.0, 800.0, 800.0);
    let placed = place(main, Some(console), 320.0);
    assert_eq!(
        f32::from(placed.left()),
        display_left + 356.0 + 800.0 + 16.0
    );

    // 合起来两侧都放不下：只避开主窗口，排到它右边，哪怕压着另一个悬浮窗口。
    let main = box_(display_left, 0.0, 1280.0, 800.0);
    let console = box_(display_left + 1296.0, 0.0, 340.0, 560.0);
    let placed = place(main, Some(console), 320.0);
    assert_eq!(
        span(placed),
        (
            display_left + 1296.0,
            0.0,
            display_right - display_left - 1296.0,
            420.0,
        )
    );
    assert!(placed.left() >= main.right(), "不压主窗口");
    // 主窗口自己也避不开：贴着显示器右沿，宽度不变，压在主窗口右边那一段上。
    let main = box_(
        display_left + 200.0,
        30.0,
        display_right - display_left - 400.0,
        600.0,
    );
    let placed = place(main, None, 5000.0);
    assert_eq!(
        span(placed),
        (
            (display_right - 640.0).max(display_right - 200.0 - 640.0),
            30.0,
            640.0,
            420.0,
        )
    );
}

#[test]
fn joined_horizontally_spans_both_windows_and_keeps_the_main_top() {
    let main = box_(100.0, 40.0, 800.0, 600.0);
    let joined = joined_horizontally(main, box_(916.0, 40.0, 340.0, 560.0));
    assert_eq!(span(joined), (100.0, 40.0, 1156.0, 600.0));
    // 另一个窗口在主窗口左边：合起来从它的左沿到主窗口的右沿。
    let joined = joined_horizontally(main, box_(0.0, 100.0, 640.0, 420.0));
    assert_eq!(span(joined), (0.0, 40.0, 900.0, 600.0));
}

#[test]
fn floating_panel_opens_once_docks_and_returns_on_title_bar_close() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let panel = FloatablePanel::default();
    let seen = Rc::new(RefCell::new(Seen::default()));
    assert!(!cx.update(|cx| panel.is_open(cx)));

    // 开出来之后通知一次，那时窗口已经在了。
    float(&panel, &seen, &mut cx);
    cx.run_until_parked();
    let handle = panel.window().expect("窗口开着");
    assert_eq!(cx.update(|cx| cx.windows().len()), 1);
    assert_eq!(seen.borrow().events, [FloatingEvent::Opened]);
    assert_eq!(seen.borrow().windows, 1);
    assert!(cx.update(|cx| panel.is_open(cx)));
    // 已经浮着再浮：不重复开窗。
    float(&panel, &seen, &mut cx);
    cx.run_until_parked();
    assert_eq!(panel.window(), Some(handle));
    assert_eq!(seen.borrow().events, [FloatingEvent::Opened]);

    // 用户从窗口的标题栏关掉它：内容回到面板，并且通知一声。
    cx.update(|cx| panel.window_closed(cx));
    assert!(!cx.update(|cx| panel.is_open(cx)), "窗口没了就回到面板");
    assert_eq!(
        seen.borrow().events,
        [FloatingEvent::Opened, FloatingEvent::Closed]
    );
    assert!(!cx.update(|cx| panel.dock(cx)), "已经没窗口可关");

    // 窗口没经标题栏就没了（比如被程序关掉）：下次问的时候自动回到面板，不用再通知。
    float(&panel, &seen, &mut cx);
    cx.run_until_parked();
    let handle = panel.window().expect("窗口开着");
    cx.update(|cx| {
        cx.update_window(handle, |_, window, _| window.remove_window())
            .expect("关窗口");
    });
    assert!(!cx.update(|cx| panel.is_open(cx)));
    assert!(panel.window().is_none());
}

#[test]
fn docking_before_the_window_opens_cancels_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let panel = FloatablePanel::default();
    let seen = Rc::new(RefCell::new(Seen::default()));
    // 开窗推迟到这次更新之后：在同一次更新里收回，窗口就不会开出来。
    cx.update(|cx| {
        float_now(&panel, &seen, cx);
        assert!(panel.dock(cx), "排了期的浮出被收回");
    });
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| cx.windows().len()), 0, "不再开窗");
    assert!(panel.window().is_none());
    assert!(!cx.update(|cx| panel.is_open(cx)));
    assert!(seen.borrow().events.is_empty(), "没开成就不通知");
    assert!(!cx.update(|cx| panel.dock(cx)), "没东西浮着");

    // 开着的时候收回：窗口关掉，内容回到面板。
    float(&panel, &seen, &mut cx);
    cx.run_until_parked();
    let handle = panel.window().expect("窗口开着");
    assert!(cx.update(|cx| panel.dock(cx)));
    assert!(
        handle.update(&mut cx, |_, _, _| ()).is_err(),
        "收回之后窗口没了"
    );
    assert!(panel.window().is_none());
    assert!(!cx.update(|cx| panel.is_open(cx)));

    // 收回之后能再浮出去。
    float(&panel, &seen, &mut cx);
    cx.run_until_parked();
    assert!(cx.update(|cx| panel.is_open(cx)));
    assert_eq!(cx.update(|cx| cx.windows().len()), 1);
}

#[test]
fn floating_window_options_carry_title_size_and_minimum() {
    let cx = TestAppContext::single();
    let main = Some(WindowBounds::Windowed(box_(100.0, 50.0, 800.0, 600.0)));
    let options = cx.update(|cx| spec().options(main, None, cx));
    assert_eq!(options.window_min_size, Some(size(px(120.0), px(80.0))));
    assert!(matches!(options.kind, WindowKind::Floating));
    let Some(TitlebarOptions {
        title: Some(title), ..
    }) = options.titlebar
    else {
        panic!("要有标题栏");
    };
    assert_eq!(title, "测试");
    let WindowBounds::Windowed(bounds) = options.window_bounds.expect("有位置") else {
        panic!("普通窗口");
    };
    assert_eq!(span(bounds), (100.0 + 800.0 + 16.0, 50.0, 200.0, 120.0));
    // 全屏的主窗口贴不着，或者还不知道主窗口在哪儿：开在备用位置，宽度不变。
    for main in [
        None,
        Some(WindowBounds::Fullscreen(box_(0.0, 0.0, 1000.0, 800.0))),
    ] {
        let options = cx.update(|cx| spec().options(main, None, cx));
        let WindowBounds::Windowed(bounds) = options.window_bounds.expect("有位置") else {
            panic!("普通窗口");
        };
        assert_eq!(span(bounds), (160.0, 120.0, 200.0, 120.0));
    }
}

#[test]
fn self_drawn_window_drops_the_system_titlebar() {
    let cx = TestAppContext::single();
    let main = Some(WindowBounds::Windowed(box_(100.0, 50.0, 800.0, 600.0)));
    let mut spec = spec();
    spec.titlebar = FloatingTitlebar::SelfDrawn;
    let options = cx.update(|cx| spec.options(main, None, cx));
    assert!(options.titlebar.is_none(), "自绘不带系统标题栏");
    assert!(options.app_owns_titlebar_drag, "拖动归应用自己");
    assert!(matches!(options.kind, WindowKind::Floating));
    // 摆位和外框无关：还是贴在主窗口右边那一块。
    let WindowBounds::Windowed(bounds) = options.window_bounds.expect("有位置") else {
        panic!("普通窗口");
    };
    assert_eq!(span(bounds), (100.0 + 800.0 + 16.0, 50.0, 200.0, 120.0));
}

#[test]
fn self_drawn_panel_opens_and_docks_like_any_other() {
    let cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let panel = FloatablePanel::default();
    let seen = Rc::new(RefCell::new(Seen::default()));
    let mut window = spec();
    window.titlebar = FloatingTitlebar::SelfDrawn;
    let seen2 = Rc::clone(&seen);
    cx.update(|cx| {
        panel.float(
            None,
            None,
            window,
            cx,
            FloatingContent {
                view: Box::new(|_| Blank),
                on_event: Box::new(move |event, _cx| {
                    seen2.borrow_mut().events.push(event);
                }),
            },
        );
    });
    cx.run_until_parked();
    assert!(cx.update(|cx| panel.is_open(cx)), "自绘的窗口开出来了");
    assert_eq!(seen.borrow().events, [FloatingEvent::Opened]);
    cx.update(|cx| panel.window_closed(cx));
    assert!(!cx.update(|cx| panel.is_open(cx)));
    assert_eq!(
        seen.borrow().events,
        [FloatingEvent::Opened, FloatingEvent::Closed]
    );
}
