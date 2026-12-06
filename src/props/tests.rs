use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext as _, Context, IntoElement, Pixels, Render, TestAppContext, Window, div, px,
    rgb, size,
};

use super::*;
use crate::fields::{FIELD_GAP, FIELD_HEIGHT, number_field};

#[test]
fn sections_start_open_and_remember_what_collapsed() {
    let mut sections = PropertySections::default();
    assert!(sections.is_open("transform"), "没记下的都算展开");
    assert!(!sections.toggle("transform"), "点一下收起");
    assert!(!sections.is_open("transform"));
    assert!(sections.toggle("transform"), "再点一下展开");
    assert!(sections.is_open("transform"));

    let mut sections = PropertySections::collapsed(["chroma", "crop"]);
    assert!(!sections.is_open("chroma"));
    assert!(!sections.is_open("crop"));
    assert!(sections.is_open("transform"));
    assert!(
        !sections.set_open("chroma", false),
        "已经收着的再收一次不算变"
    );
    assert!(sections.set_open("chroma", true));
    assert!(sections.is_open("chroma"));
    assert!(
        !sections.set_open("chroma", true),
        "已经开着的再开一次不算变"
    );
    sections.collapse(["chroma", "transform"]);
    assert_eq!(
        sections,
        PropertySections::collapsed(["chroma", "crop", "transform"])
    );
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fit {
    Contain,
    Restore,
}

#[derive(Default)]
struct Log {
    /// 数值框交上来的值，按先后。
    numbers: Vec<(&'static str, f32)>,
    picks: Vec<Fit>,
    toggles: Vec<bool>,
}

/// 一个属性面板：一节里放着各行的输入控件。
struct Page {
    sections: PropertySections,
    log: Rc<RefCell<Log>>,
}

impl Render for Page {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let log = Rc::clone(&self.log);
        let open = self.sections.is_open("shape");
        let mut panel = property_panel("panel").child(property_section(
            p,
            "sec-shape",
            "形状",
            open,
            cx.listener(|this, _, _, cx| {
                this.sections.toggle("shape");
                cx.notify();
            }),
        ));
        if let Some(body) = property_section_body(
            open,
            div()
                .flex()
                .flex_col()
                .child(property_row(
                    p,
                    "位置",
                    property_pair(
                        {
                            let log = Rc::clone(&log);
                            number_field(
                                p,
                                "n-x",
                                "X",
                                10.0,
                                0.0,
                                20.0,
                                1.0,
                                Some("px".into()),
                                move |value, _, _| log.borrow_mut().numbers.push(("x", value)),
                            )
                        },
                        {
                            let log = Rc::clone(&log);
                            number_field(
                                p,
                                "n-y",
                                "Y",
                                5.0,
                                0.0,
                                20.0,
                                1.0,
                                None,
                                move |value, _, _| log.borrow_mut().numbers.push(("y", value)),
                            )
                        },
                        None,
                    ),
                ))
                .child(property_row(
                    p,
                    "旋转",
                    property_span(
                        {
                            let log = Rc::clone(&log);
                            number_field(
                                p,
                                "n-rot",
                                "",
                                350.0,
                                0.0,
                                360.0,
                                1.0,
                                Some("°".into()),
                                move |value, _, _| log.borrow_mut().numbers.push(("rot", value)),
                            )
                            .wraps()
                            .default_value(0.0)
                        },
                        None,
                    ),
                ))
                .child(property_row(
                    p,
                    "适配",
                    property_segments(
                        p,
                        "fit",
                        [
                            ("contain", "等比", Fit::Contain),
                            ("restore", "恢复", Fit::Restore),
                        ],
                        |fit| fit == Fit::Restore,
                        {
                            let log = Rc::clone(&log);
                            move |fit, _, _| log.borrow_mut().picks.push(fit)
                        },
                    ),
                ))
                .child(property_toggle(p, "启用", false, {
                    let log = Rc::clone(&log);
                    move |next, _, _| log.borrow_mut().toggles.push(next)
                })),
        ) {
            panel = panel.child(body);
        }
        panel
    }
}

fn open_page(
    cx: &mut TestAppContext,
    sections: PropertySections,
) -> (Rc<RefCell<Log>>, gpui_kit::AnyWindowHandle) {
    let log = Rc::new(RefCell::new(Log::default()));
    let page_log = Rc::clone(&log);
    let window = cx.open_window(size(px(420.0), px(600.0)), move |_, _| Page {
        sections,
        log: page_log,
    });
    (log, window.into())
}

fn frames(window: &mut Window, cx: &mut App) {
    for _ in 0..4 {
        window.render_frame(cx);
    }
}

fn left(window: &Window, id: &'static str) -> Pixels {
    window.find(id).bounds().left()
}

fn right(window: &Window, id: &'static str) -> Pixels {
    window.find(id).bounds().right()
}

/// 点进一个数值框，让它的输入框拿到焦点。
fn focus_number(window: &mut Window, cx: &mut App, id: &'static str) {
    window.click(id, cx);
    frames(window, cx);
}

#[test]
fn section_header_hides_and_shows_its_body() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_page(&mut cx, PropertySections::default());
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        for id in [
            "sec-shape",
            "n-x",
            "n-y",
            "n-rot",
            "fit-contain",
            "fit-restore",
            "toggle-启用",
        ] {
            assert!(window.try_find(id).is_some(), "{id} 应该画出来了");
        }
        window.click("sec-shape", cx);
        frames(window, cx);
        assert!(window.try_find("sec-shape").is_some(), "标题行还在");
        assert!(window.try_find("n-x").is_none(), "收起后正文不渲染");
        assert!(window.try_find("fit-contain").is_none());
        window.click("sec-shape", cx);
        frames(window, cx);
        assert!(window.try_find("n-x").is_some(), "再点一下展开");
        assert!(log.borrow().numbers.is_empty(), "开关分节不碰任何值");
    })
    .expect("渲染属性面板");
}

#[test]
fn collapsed_sections_start_without_a_body() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_log, window) = open_page(&mut cx, PropertySections::collapsed(["shape"]));
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        assert!(window.try_find("sec-shape").is_some());
        assert!(window.try_find("n-x").is_none(), "一开始收着的分节没有正文");
    })
    .expect("渲染属性面板");
}

/// 布局会有半像素的舍入，差半像素以内算对齐。
fn close(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() <= px(0.5)
}

#[test]
fn rows_share_one_grid() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_log, window) = open_page(&mut cx, PropertySections::default());
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        // 控件区从名称列之后开始，每行都在同一条竖线上。
        let controls = left(window, "n-x");
        assert!(close(left(window, "n-rot"), controls), "旋转");
        assert!(
            close(left(window, "fit-contain") - px(2.0), controls),
            "适配"
        );
        // 两格：第二格紧跟着第一格。
        assert!(close(
            left(window, "n-y"),
            right(window, "n-x") + px(FIELD_GAP)
        ));
        // 成对的格子后面留着行尾按钮位，所以占满两格的旋转框停在按钮位之前。
        let slot_left = right(window, "n-rot") + px(FIELD_GAP);
        assert!(slot_left <= right(window, "fit-restore") + px(2.0));
        // 控件区的终点：适配按钮组（连内边距）和行尾按钮位的右边缘落在同一条竖线上。
        let end = right(window, "fit-restore") + px(2.0);
        assert!(
            close(end, slot_left + px(FIELD_HEIGHT)),
            "按钮位 {slot_left:?}，适配到 {end:?}"
        );
        for id in ["n-x", "n-y", "n-rot"] {
            assert_eq!(
                window.find(id).bounds().size.height,
                px(FIELD_HEIGHT),
                "{id}"
            );
        }
    })
    .expect("渲染属性面板");
}

#[test]
fn number_field_arrow_keys_step_shift_and_clamp() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_page(&mut cx, PropertySections::default());
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        focus_number(window, cx, "n-x");
        window.press("up", cx);
        frames(window, cx);
        assert_eq!(
            log.borrow().numbers.last(),
            Some(&("x", 11.0)),
            "上键加一步"
        );

        // Shift 一步十格；超出范围夹在边界上。
        window.press("shift-up", cx);
        frames(window, cx);
        assert_eq!(log.borrow().numbers.last(), Some(&("x", 20.0)));
        // 面板没有把新值写回来（传给数值框的还是 10），所以下键从 10 减一步。
        window.press("down", cx);
        frames(window, cx);
        assert_eq!(log.borrow().numbers.last(), Some(&("x", 9.0)));

        // 左右键不是这个构件的事，不交值。
        let before = log.borrow().numbers.len();
        window.press("left", cx);
        frames(window, cx);
        assert_eq!(log.borrow().numbers.len(), before);
    })
    .expect("渲染属性面板");
}

#[test]
fn wrapping_number_field_turns_past_a_full_circle() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_page(&mut cx, PropertySections::default());
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        focus_number(window, cx, "n-rot");
        // 350 加十：过了 359 绕回 0。
        window.press("shift-up", cx);
        frames(window, cx);
        assert_eq!(log.borrow().numbers, [("rot", 0.0)], "过一圈绕回来");
    })
    .expect("渲染属性面板");
}

#[test]
fn segments_fire_and_disabled_one_does_not() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_page(&mut cx, PropertySections::default());
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        window.click("fit-contain", cx);
        frames(window, cx);
        assert_eq!(log.borrow().picks, [Fit::Contain]);
        window.click("fit-restore", cx);
        frames(window, cx);
        assert_eq!(log.borrow().picks, [Fit::Contain], "置灰的那段不响应");
    })
    .expect("渲染属性面板");
}

#[test]
fn toggle_row_reports_the_new_state() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_page(&mut cx, PropertySections::default());
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        window.click("toggle-启用", cx);
        frames(window, cx);
        assert_eq!(log.borrow().toggles, [true], "关着的开关点一下报开");
    })
    .expect("渲染属性面板");
}
