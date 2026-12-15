use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext as _, Bounds, Context, IntoElement, Render, SharedString, TestAppContext,
    Window, div, point, px, rgb, size,
};

use super::*;

/// 窗口测试用的浅色参考色板。
fn window_palette() -> crate::palette::Palette {
    crate::palette::test_palette(false)
}

#[test]
fn segmented_finds_selected_index() {
    let options = vec![
        (1, SharedString::from("一")),
        (2, SharedString::from("二")),
        (3, SharedString::from("三")),
    ];
    assert_eq!(segmented_index(&options, Some(2)), Some(1));
    assert_eq!(segmented_index(&options, Some(9)), None);
    assert_eq!(segmented_index(&options, None), None);
}

#[test]
fn numeric_input_clamps_and_snaps() {
    assert_eq!(parse_field_value("150", 0.0, 100.0, 5.0), Some(100.0));
    assert_eq!(parse_field_value("-3", 0.0, 100.0, 5.0), Some(0.0));
    assert_eq!(parse_field_value("42%", 0.0, 100.0, 1.0), Some(42.0));
    assert_eq!(parse_field_value("37.4", 0.0, 100.0, 0.5), Some(37.5));
    assert_eq!(parse_field_value("abc", 0.0, 100.0, 1.0), None);
    assert_eq!(clamp_to_step(f32::NAN, 0.0, 1.0, 0.1), 0.0);
    // 步长不整除范围时，贴着上限的那一格不越过上限。
    assert_eq!(clamp_to_step(100.0, 0.0, 100.0, 30.0), 90.0);
}

#[test]
fn wrapping_number_field_cycles_instead_of_clamping() {
    let resolve = |value: f32| resolve_field_value(value, 0.0, 360.0, 1.0, true);
    assert_eq!(resolve(359.0), 359.0);
    assert_eq!(resolve(360.0), 0.0, "一整圈回到 0");
    assert_eq!(resolve(370.0), 10.0);
    assert_eq!(resolve(-10.0), 350.0);
    assert_eq!(resolve(725.4), 5.0);
    assert_eq!(resolve(-90.0), 270.0, "以前存的负角度照样能显示");
    assert_eq!(
        resolve_field_value(370.0, 0.0, 360.0, 1.0, false),
        360.0,
        "别的数值框照旧夹住"
    );
    assert_eq!(resolve_field_value(f32::NAN, 0.0, 360.0, 1.0, true), 0.0);
}

#[test]
fn hex_color_goes_both_ways() {
    let red = rgb(0xDC2626);
    assert_eq!(format_hex_color(red), "#dc2626");
    assert_eq!(format_hex_color(red.opacity(0.6)), "#dc262699");
    assert_eq!(parse_hex_color("#dc2626"), Some(red));
    assert_eq!(parse_hex_color("2C70E6"), Some(rgb(0x2C70E6)));
    let translucent = parse_hex_color("#2c70e699").expect("带透明度也认");
    assert_eq!(
        (translucent.r, translucent.g, translucent.b),
        (rgb(0x2C70E6).r, rgb(0x2C70E6).g, rgb(0x2C70E6).b)
    );
    assert!((translucent.a - 153.0 / 255.0).abs() < 1e-6);
    for bad in [
        "",
        "#12345",
        "#1234567",
        "#123456789",
        "#gggggg",
        "rgb(1,2,3)",
    ] {
        assert_eq!(parse_hex_color(bad), None, "{bad} 不该认");
    }
}

#[test]
fn hsv_round_trips_and_matches_known_colors() {
    let near =
        |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(got, want)| (got - want).abs() < 1e-4);
    assert_eq!(rgb_to_hsv([1.0, 0.0, 0.0]), (0.0, 1.0, 1.0));
    assert_eq!(rgb_to_hsv([0.0, 1.0, 0.0]), (120.0, 1.0, 1.0));
    assert_eq!(rgb_to_hsv([0.0, 0.0, 1.0]), (240.0, 1.0, 1.0));
    assert_eq!(rgb_to_hsv([0.5, 0.5, 0.5]), (0.0, 0.0, 0.5), "灰色没有色相");
    assert!(near(hsv_to_rgb(120.0, 1.0, 1.0), [0.0, 1.0, 0.0]));
    assert!(near(hsv_to_rgb(300.0, 1.0, 1.0), [1.0, 0.0, 1.0]));
    assert!(
        near(hsv_to_rgb(-120.0, 1.0, 1.0), [0.0, 0.0, 1.0]),
        "负的角度绕回去：-120 度就是 240 度"
    );
    for color in [
        [0.9, 0.3, 0.2],
        [0.1, 0.8, 0.4],
        [0.25, 0.5, 0.95],
        [0.3, 0.3, 0.31],
    ] {
        let (h, s, v) = rgb_to_hsv(color);
        assert!(near(hsv_to_rgb(h, s, v), color), "{color:?}");
    }
}

#[test]
fn color_wheel_hits_tell_the_ring_from_the_square() {
    let bounds = Bounds {
        origin: point(px(100.0), px(100.0)),
        size: size(px(COLOR_WHEEL_SIZE), px(COLOR_WHEEL_SIZE)),
    };
    let at = |x: f32, y: f32| point(px(100.0 + x), px(100.0 + y));
    let center = COLOR_WHEEL_SIZE / 2.0;
    let half = COLOR_WHEEL_SQUARE / 2.0;
    let ring = center - COLOR_WHEEL_RING / 2.0;

    // 色相环：三点钟方向是 0 度，六点钟方向是 90 度。
    assert_eq!(
        color_wheel_hit(bounds, at(center + ring, center)),
        Some(ColorWheelHit::Hue(0.0))
    );
    let Some(ColorWheelHit::Hue(hue)) = color_wheel_hit(bounds, at(center, center + ring)) else {
        panic!("色相环下方应是色相");
    };
    assert!((hue - 90.0).abs() < 1e-3, "{hue}");
    assert_eq!(
        color_wheel_hit(bounds, at(center + ring, center)).map(ColorWheelHit::zone),
        Some(ColorWheelZone::Hue)
    );

    // 方块的正中。
    assert_eq!(
        color_wheel_hit(bounds, at(center, center)),
        Some(ColorWheelHit::SatVal { s: 0.5, v: 0.5 })
    );
    // 方块的左上角：饱和度 0、亮度 1。
    assert_eq!(
        color_wheel_hit(bounds, at(center - half, center - half)),
        Some(ColorWheelHit::SatVal { s: 0.0, v: 1.0 })
    );
    assert_eq!(
        color_wheel_hit(bounds, at(center, center)).map(ColorWheelHit::zone),
        Some(ColorWheelZone::Square)
    );

    // 环和方块之间的缝、盘外、盘的四个角都不算。
    assert_eq!(color_wheel_hit(bounds, at(center + 50.0, center)), None);
    assert_eq!(color_wheel_hit(bounds, at(5.0, 5.0)), None);
    assert_eq!(
        color_wheel_hit(bounds, at(COLOR_WHEEL_SIZE - 1.0, 1.0)),
        None
    );
}

#[test]
fn dragging_past_the_wheel_stays_in_the_zone_it_started_in() {
    let bounds = Bounds {
        origin: point(px(0.0), px(0.0)),
        size: size(px(COLOR_WHEEL_SIZE), px(COLOR_WHEEL_SIZE)),
    };
    let far = point(px(400.0), px(-300.0));
    // 方块里开始：拖到天上去也钳在方块里。
    assert_eq!(
        color_wheel_drag_hit(bounds, far, ColorWheelZone::Square),
        ColorWheelHit::SatVal { s: 1.0, v: 1.0 }
    );
    let behind = point(px(-400.0), px(COLOR_WHEEL_SIZE / 2.0));
    assert_eq!(
        color_wheel_drag_hit(bounds, behind, ColorWheelZone::Square),
        ColorWheelHit::SatVal { s: 0.0, v: 0.5 }
    );
    // 环上开始：只看角度。
    assert_eq!(
        color_wheel_drag_hit(bounds, behind, ColorWheelZone::Hue),
        ColorWheelHit::Hue(180.0)
    );
}

#[test]
fn wheel_hit_becomes_a_color() {
    let near =
        |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(got, want)| (got - want).abs() < 1e-4);
    // 拖色相：保留原来的饱和度和亮度。
    assert!(near(
        color_wheel_color(ColorWheelHit::Hue(120.0), [1.0, 0.0, 0.0], 0.0),
        [0.0, 1.0, 0.0]
    ));
    // 灰色没有饱和度，换色相还是灰的。
    assert!(near(
        color_wheel_color(ColorWheelHit::Hue(120.0), [0.5, 0.5, 0.5], 0.0),
        [0.5, 0.5, 0.5]
    ));
    // 拖方块：用记住的色相。
    assert!(near(
        color_wheel_color(
            ColorWheelHit::SatVal { s: 1.0, v: 1.0 },
            [0.5, 0.5, 0.5],
            240.0
        ),
        [0.0, 0.0, 1.0]
    ));
}

#[test]
fn hue_ring_bitmap_can_be_built() {
    assert!(color_wheel::hue_ring_image().is_some(), "色相环位图能生成");
}

/// 分段控件的一页：三段，选中第二段，选中的段记到 `picked` 里。
struct SegPage {
    picked: Rc<RefCell<Vec<i32>>>,
}

impl Render for SegPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = window_palette();
        let picked = Rc::clone(&self.picked);
        div().size_full().p(px(10.0)).child(segmented(
            p,
            "seg",
            vec![
                (1, SharedString::from("一")),
                (2, SharedString::from("二")),
                (3, SharedString::from("三")),
            ],
            Some(2),
            move |value, _, _| picked.borrow_mut().push(value),
        ))
    }
}

fn open_seg_page(cx: &mut TestAppContext) -> (Rc<RefCell<Vec<i32>>>, gpui_kit::AnyWindowHandle) {
    let picked = Rc::new(RefCell::new(Vec::new()));
    let page_picked = Rc::clone(&picked);
    let window = cx.open_window(size(px(300.0), px(80.0)), move |_, _| SegPage {
        picked: page_picked,
    });
    (picked, window.into())
}

fn seg_frames(window: &mut Window, cx: &mut App) {
    for _ in 0..4 {
        window.render_frame(cx);
    }
}

#[test]
fn segments_still_commit_on_click() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (picked, window) = open_seg_page(&mut cx);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        window.click("segment-0", cx);
        seg_frames(window, cx);
        assert_eq!(*picked.borrow(), [1], "点哪段选哪段，跟以前一样");
        // 鼠标给的焦点不画待选框。
        assert!(window.try_find("ring").is_none(), "鼠标点的焦点不画待选框");
    })
    .expect("渲染分段控件");
}

#[test]
fn segmented_moves_with_arrows_and_commits_with_space() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (picked, window) = open_seg_page(&mut cx);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        // 键盘进来（测试里用 focus_next 模拟 Tab）：整组一个停靠点，焦点是程序给的，
        // 还不算键盘焦点，不画待选框；待选段已经跟着选中段走了。
        window.focus_next(cx);
        seg_frames(window, cx);
        assert!(window.try_find("ring").is_none(), "程序给的焦点不画待选框");
        // 一按键盘就是键盘焦点了：待选框画在选中的那段上，空格确认报的也是它。
        window.press("right", cx);
        seg_frames(window, cx);
        assert!(window.try_find("ring").is_some(), "键盘一动就画待选框");
        window.press("left", cx);
        seg_frames(window, cx);
        let ring = window.find("ring").bounds();
        assert!(
            (ring.left() - window.find("segment-1").bounds().left()).abs() <= px(1.0),
            "待选框落回选中的那段"
        );
        window.press("space", cx);
        seg_frames(window, cx);
        assert_eq!(*picked.borrow(), [2], "空格确认待选段");

        // 方向键挪待选段，先挪再确认。
        window.press("right", cx);
        seg_frames(window, cx);
        assert!(window.try_find("ring").is_some(), "键盘挪动后待选框还在");
        let ring = window.find("ring").bounds();
        assert!(
            (ring.left() - window.find("segment-2").bounds().left()).abs() <= px(1.0),
            "右键挪到第三段"
        );
        window.press("enter", cx);
        seg_frames(window, cx);
        assert_eq!(*picked.borrow(), [2, 3], "回车也确认");

        // 上下键同样挪。
        window.press("up", cx);
        seg_frames(window, cx);
        window.press("enter", cx);
        seg_frames(window, cx);
        assert_eq!(*picked.borrow(), [2, 3, 2], "上键挪回第二段");
        // 到头绕回：末段再往右绕回第一段。
        window.press("right", cx);
        seg_frames(window, cx);
        window.press("right", cx);
        seg_frames(window, cx);
        window.press("enter", cx);
        seg_frames(window, cx);
        assert_eq!(*picked.borrow(), [2, 3, 2, 1], "末段往右绕回第一段");
        let ring = window.find("ring").bounds();
        assert!(
            (ring.left() - window.find("segment-0").bounds().left()).abs() <= px(1.0),
            "绕回后待选框落在第一段上"
        );
        // 首段往左绕回末段。
        window.press("left", cx);
        seg_frames(window, cx);
        window.press("enter", cx);
        seg_frames(window, cx);
        assert_eq!(*picked.borrow(), [2, 3, 2, 1, 3], "首段往左绕回末段");

        // 方向键自己不报值：只挪待选段，确认才报。
        assert_eq!(picked.borrow().len(), 5, "方向键只挪待选段，不报值");
    })
    .expect("分段控件的键盘操作");
}

/// 一只数值框：值挂在一个 `Rc` 上，测试从外面改它，模拟面板外的改动。
struct SyncPage {
    value: Rc<RefCell<f32>>,
    sync: bool,
    committed: Rc<RefCell<Vec<f32>>>,
}

impl Render for SyncPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = window_palette();
        let committed = Rc::clone(&self.committed);
        let value = self.value.borrow();
        div().size_full().p(px(10.0)).child(
            number_field(p, "sync-num", "N", *value, 0.0, 100.0, 1.0, None, {
                let committed = Rc::clone(&committed);
                move |value, _, _| committed.borrow_mut().push(value)
            })
            .sync_while_focused(self.sync),
        )
    }
}

/// [`open_sync_page`] 交回来的东西：提交记录、窗口、外面改值的口子。
type SyncPageHandle = (
    Rc<RefCell<Vec<f32>>>,
    gpui_kit::AnyWindowHandle,
    Rc<RefCell<f32>>,
);

fn open_sync_page(cx: &mut TestAppContext, sync: bool) -> SyncPageHandle {
    let committed = Rc::new(RefCell::new(Vec::new()));
    let value = Rc::new(RefCell::new(10.0_f32));
    let (page_committed, page_value) = (Rc::clone(&committed), Rc::clone(&value));
    let window = cx.open_window(size(px(300.0), px(80.0)), move |_, _| SyncPage {
        value: page_value,
        sync,
        committed: page_committed,
    });
    (committed, window.into(), value)
}

/// 点进数值框，让它的输入框拿到焦点。
fn focus_sync_input(window: &mut Window, cx: &mut App) {
    window.click("sync-num", cx);
    seg_frames(window, cx);
}

/// 数值框的提交（回车）走输入框的事件，事件要等一轮 effect 才送到订户：
/// 按完回车转一圈任务再断言。
fn press_enter_and_settle(cx: &mut TestAppContext, window: gpui_kit::AnyWindowHandle) {
    cx.update_window(window, |_, window, cx| {
        window.press("enter", cx);
    })
    .expect("按回车");
    cx.run_until_parked();
}

#[test]
fn focused_input_ignores_external_value_by_default() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (committed, window, value) = open_sync_page(&mut cx, false);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        focus_sync_input(window, cx);
        // 焦点在外，面板外把值改成 15。
        *value.borrow_mut() = 15.0;
        seg_frames(window, cx);
    })
    .expect("改外部值");
    press_enter_and_settle(&mut cx, window);
    assert_eq!(
        committed.borrow().last(),
        Some(&10.0),
        "默认焦点期间外部值不进来"
    );
}

#[test]
fn sync_while_focused_lets_external_values_through() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (committed, window, value) = open_sync_page(&mut cx, true);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        focus_sync_input(window, cx);
        // 焦点在外，面板外把值改成 15：这次要写进输入框。
        *value.borrow_mut() = 15.0;
        seg_frames(window, cx);
    })
    .expect("改外部值");
    press_enter_and_settle(&mut cx, window);
    assert_eq!(
        committed.borrow().last(),
        Some(&15.0),
        "开了 sync_while_focused 外部值写得进来"
    );
}

#[test]
fn number_field_lets_external_value_in_when_unfocused() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_committed, window, value) = open_sync_page(&mut cx, false);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        // 没点进去（输入框没焦点），外部值照旧写进来。
        *value.borrow_mut() = 15.0;
        seg_frames(window, cx);
        assert_eq!(
            window.find("sync-num-input").value(),
            Some("15"),
            "没焦点的时候外部值照旧跟进"
        );
    })
    .expect("改外部值");
}

/// 一只文字框：值挂在 `Rc` 上，测试从外面改它。
struct TextPage {
    value: Rc<RefCell<SharedString>>,
    sync: bool,
}

impl Render for TextPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = window_palette();
        let value = self.value.borrow().clone();
        div().size_full().p(px(10.0)).child(
            text_field(p, "sync-text", "T", "", value, |_, _, _| {}).sync_while_focused(self.sync),
        )
    }
}

fn open_text_page(
    cx: &mut TestAppContext,
    sync: bool,
) -> (gpui_kit::AnyWindowHandle, Rc<RefCell<SharedString>>) {
    let value = Rc::new(RefCell::new(SharedString::from("甲")));
    let page_value = Rc::clone(&value);
    let window = cx.open_window(size(px(300.0), px(80.0)), move |_, _| TextPage {
        value: page_value,
        sync,
    });
    (window.into(), value)
}

#[test]
fn text_field_takes_external_value_while_focused_only_when_asked() {
    for sync in [false, true] {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        let (window, value) = open_text_page(&mut cx, sync);
        cx.update_window(window, |_, window, cx| {
            seg_frames(window, cx);
            window.click("sync-text-input", cx);
            seg_frames(window, cx);
            // 焦点在外，面板外把值换成「乙」。
            *value.borrow_mut() = "乙".into();
            seg_frames(window, cx);
            let shown = window.find("sync-text-input").value().map(str::to_string);
            match sync {
                false => assert_eq!(shown.as_deref(), Some("甲"), "默认焦点期间外部值不进来"),
                true => assert_eq!(
                    shown.as_deref(),
                    Some("乙"),
                    "开了 sync_while_focused，外部值在框里"
                ),
            }
        })
        .expect("渲染文字框");
    }
}

/// 五个带框的控件和不带框的数值框，都标成出错的（`invalid` 是假的话都没标）。
struct InvalidPage {
    invalid: bool,
    picked: Rc<RefCell<Vec<i32>>>,
}

impl Render for InvalidPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = window_palette();
        let (invalid, picked) = (self.invalid, Rc::clone(&self.picked));
        div()
            .size_full()
            .w(px(320.0))
            .p(px(10.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(text_field(p, "bad-text", "文字", "", "甲", |_, _, _| {}).invalid(invalid))
            .child(
                number_field(
                    p,
                    "bad-number",
                    "数量",
                    5.0,
                    0.0,
                    10.0,
                    1.0,
                    None,
                    |_, _, _| {},
                )
                .invalid(invalid),
            )
            .child(
                select_field(
                    p,
                    "bad-select",
                    "分类",
                    vec![(1, SharedString::from("甲"))],
                    Some(1),
                    |_, _, _| {},
                )
                .invalid(invalid),
            )
            .child(
                slider_field(
                    p,
                    "bad-slider",
                    "折扣",
                    0.5,
                    0.0,
                    1.0,
                    0.1,
                    None,
                    |_, _, _| {},
                )
                .invalid(invalid),
            )
            .child(
                segmented(
                    p,
                    "bad-seg",
                    vec![(1, SharedString::from("甲")), (2, SharedString::from("乙"))],
                    None,
                    move |value, _, _| picked.borrow_mut().push(value),
                )
                .invalid(invalid),
            )
            .child(
                number_field(p, "bad-bare", "", 1.0, 0.0, 10.0, 1.0, None, |_, _, _| {})
                    .bare()
                    .axis('X')
                    .invalid(invalid),
            )
    }
}

fn open_invalid_page(
    cx: &mut TestAppContext,
    invalid: bool,
) -> (Rc<RefCell<Vec<i32>>>, gpui_kit::AnyWindowHandle) {
    let picked = Rc::new(RefCell::new(Vec::new()));
    let page_picked = Rc::clone(&picked);
    let window = cx.open_window(size(px(340.0), px(340.0)), move |_, _| InvalidPage {
        invalid,
        picked: page_picked,
    });
    (picked, window.into())
}

/// 红框和控件自己的框：各是一对 `(红框, 框)`。
const INVALID_RINGS: [(&str, &str); 6] = [
    ("bad-text-invalid", "bad-text-input"),
    ("bad-number-invalid", "bad-number-input"),
    ("bad-select-invalid", "input"),
    ("bad-slider-invalid", "bad-slider-input"),
    ("bad-seg-invalid", "bad-seg"),
    ("bad-bare-invalid", "bad-bare"),
];

#[test]
fn invalid_ring_sits_exactly_on_the_controls_own_frame() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_picked, window) = open_invalid_page(&mut cx, true);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        for (ring, frame) in INVALID_RINGS {
            let (ring, frame) = (window.find(ring).bounds(), window.find(frame).bounds());
            for (got, want) in [
                (ring.left(), frame.left()),
                (ring.right(), frame.right()),
                (ring.top(), frame.top()),
                (ring.bottom(), frame.bottom()),
            ] {
                assert!((got - want).abs() <= px(0.5), "{frame:?} 的红框差了");
            }
        }
    })
    .expect("渲染出错的控件");
}

#[test]
fn controls_without_an_error_draw_no_ring() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_picked, window) = open_invalid_page(&mut cx, false);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        for (ring, frame) in INVALID_RINGS {
            assert!(window.try_find(ring).is_none(), "{frame} 没出错就不画红框");
            assert!(window.try_find(frame).is_some(), "{frame} 照旧画出来");
        }
        // 没出错的输入框拿到焦点，也不画自己的焦点环：还是 gpui-kit 的那一圈。
        window.click("bad-text-input", cx);
        seg_frames(window, cx);
        assert_eq!(window.find("bad-text-input").focused(), Some(true));
        for (id, _) in INVALID_RINGS {
            let focus = id.trim_end_matches("-invalid").to_string() + "-focus";
            assert!(window.try_find(focus).is_none());
        }
    })
    .expect("渲染控件");
}

#[test]
fn invalid_controls_still_take_input() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (picked, window) = open_invalid_page(&mut cx, true);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        // 红框不挡鼠标：点出错的文字框，照样拿到焦点、照样打得了字。
        window.click("bad-text-input", cx);
        seg_frames(window, cx);
        assert_eq!(window.find("bad-text-input").focused(), Some(true));
        window.press("z", cx);
        seg_frames(window, cx);
        assert_eq!(window.find("bad-text-input").value(), Some("甲z"));
        // 分段控件的红框盖在整组上，段照样点得中。
        window.click("segment-1", cx);
        seg_frames(window, cx);
        assert_eq!(*picked.borrow(), [2]);
    })
    .expect("出错的控件还能操作");
}

#[test]
fn focused_invalid_control_gets_a_ring_in_the_same_colour() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_picked, window) = open_invalid_page(&mut cx, true);
    cx.update_window(window, |_, window, cx| {
        seg_frames(window, cx);
        let bands = [
            "bad-text-focus",
            "bad-number-focus",
            "bad-select-focus",
            "bad-slider-focus",
        ];
        let only = |window: &Window, kept: &'static str, why: &str| {
            for band in bands {
                if band != kept {
                    assert!(!window.try_find(band).is_some(), "{why}：{band} 该收回去");
                }
            }
            assert!(window.try_find(kept).is_some(), "{why}：{kept} 该画出来");
        };
        // 焦点环在框外面 4 像素处：3 像素宽，和红框之间空 1 像素，和 gpui-kit 的一圈一样大。
        let wraps = |window: &Window, band: &'static str, frame: &'static str| {
            let (band, frame) = (window.find(band).bounds(), window.find(frame).bounds());
            for (got, want) in [
                (band.left(), frame.left() - px(4.0)),
                (band.right(), frame.right() + px(4.0)),
                (band.top(), frame.top() - px(4.0)),
                (band.bottom(), frame.bottom() + px(4.0)),
            ] {
                assert!((got - want).abs() <= px(0.5), "{frame} 的焦点环差了");
            }
        };

        for band in bands {
            assert!(window.try_find(band).is_none(), "没拿到焦点不画 {band}");
        }
        window.click("bad-text-input", cx);
        seg_frames(window, cx);
        only(window, "bad-text-focus", "点文字框");
        wraps(window, "bad-text-focus", "bad-text-input");

        // 数值框上盖着一层，点那一下才交给输入框。
        window.click("bad-number-scrub", cx);
        seg_frames(window, cx);
        only(window, "bad-number-focus", "点数值框");
        wraps(window, "bad-number-focus", "bad-number-input");

        window.click("input", cx);
        seg_frames(window, cx);
        only(window, "bad-select-focus", "点下拉框");
        wraps(window, "bad-select-focus", "input");
        // 再点一下把菜单收起来：焦点还在它上面，环不收。
        window.click("input", cx);
        seg_frames(window, cx);
        only(window, "bad-select-focus", "收起菜单");

        window.click("bad-slider-input", cx);
        seg_frames(window, cx);
        only(window, "bad-slider-focus", "点滑杆的数值框");
        wraps(window, "bad-slider-focus", "bad-slider-input");

        // 焦点挪到分段控件上：环收回去，红框还在。
        window.click("segment-0", cx);
        seg_frames(window, cx);
        for band in bands {
            assert!(window.try_find(band).is_none(), "失焦后不画 {band}");
        }
        assert!(window.try_find("bad-slider-invalid").is_some());
    })
    .expect("出错的控件拿到焦点");
}
