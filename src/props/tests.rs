use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    App, AppContext as _, ClickEvent, Context, ElementId, IntoElement, Modifiers, MouseButton,
    Pixels, Render, ScrollDelta, SharedString, TestAppContext, Window, div, point, px, rgb, rgba,
    size,
};

use super::*;
use crate::fields::{
    FIELD_GAP, FIELD_HEIGHT, angle_field, axis_color, color_field, dial_angle, icon_choice,
    number_field, text_field,
};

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
    resets: u32,
    tools: Vec<&'static str>,
    /// 搜索框报来的搜索词，按先后。
    queries: Vec<String>,
    angles: Vec<f32>,
    colors: Vec<gpui_kit::Rgba>,
    choices: Vec<i32>,
    /// 提交栏的按钮，按点到的先后。
    clicks: Vec<&'static str>,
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

fn left(window: &Window, id: impl Into<ElementId>) -> Pixels {
    window.find(id).bounds().left()
}

fn right(window: &Window, id: impl Into<ElementId>) -> Pixels {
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

/// 用 `PropertyPanel` 画的一块：顶上搜索框，两节；`rows` 是再加多少行，把内容撑出滚动区。
#[derive(Default)]
struct Inspector {
    sections: PropertySections,
    query: SharedString,
    style: PropertyStyle,
    log: Rc<RefCell<Log>>,
    rows: usize,
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let log = Rc::clone(&self.log);
        let style = self.style.clone();
        let view = cx.entity();
        let toggle = |key: &'static str| {
            let view = view.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| {
                    this.sections.toggle(key);
                    cx.notify();
                })
            }
        };
        let number = |name: &'static str, suffix: Option<&'static str>| {
            let log = Rc::clone(&log);
            number_field(
                p,
                name,
                "",
                10.0,
                0.0,
                360.0,
                1.0,
                suffix.map(Into::into),
                move |value, _, _| log.borrow_mut().numbers.push((name, value)),
            )
        };
        let mut last = PropertyPanel::new(p, style.clone(), "panel")
            .search(PropertySearch::new(
                p,
                style.clone(),
                "search",
                self.query.clone(),
                {
                    let view = view.clone();
                    let log = Rc::clone(&log);
                    move |value, _, cx| {
                        log.borrow_mut().queries.push(value.to_string());
                        view.update(cx, |this, cx| {
                            this.query = value;
                            cx.notify();
                        })
                    }
                },
            ))
            .section(
                "sec-shape",
                "形状",
                self.sections.is_open("shape"),
                toggle("shape"),
            )
            .filter(PropertyFilter::new(&self.query))
            .tool(IconName::RotateCw.path(), "重置这一节", {
                let log = Rc::clone(&log);
                move |_, _| log.borrow_mut().tools.push("shape")
            })
            .row("位置", number("n-x", None))
            .row("旋转", number("n-rot", Some("°")))
            .keywords("rotate rotation")
            .reset(true, {
                let log = Rc::clone(&log);
                move |_, _| log.borrow_mut().resets += 1
            })
            .section(
                "sec-color",
                "颜色",
                self.sections.is_open("color"),
                toggle("color"),
            )
            .filter(PropertyFilter::new(&self.query))
            .row("填充", div());
        for ix in 0..self.rows {
            last = last.row(format!("第 {ix} 行"), div());
        }
        div().size_full().child(last)
    }
}

/// 一行在测试里的名字：所属分节的 id，加上 `-row-` 和名称。
fn row_id(section: &str, key: &str) -> ElementId {
    super::shared::named(
        &super::shared::id_name(&ElementId::Name(section.into())),
        &format!("-row-{key}"),
    )
}

fn open_inspector(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut Inspector),
) -> (Rc<RefCell<Log>>, gpui_kit::AnyWindowHandle) {
    let log = Rc::new(RefCell::new(Log::default()));
    let mut inspector = Inspector {
        log: Rc::clone(&log),
        ..Inspector::default()
    };
    edit(&mut inspector);
    let window = cx.open_window(size(px(420.0), px(600.0)), move |_, _| inspector);
    (log, window.into())
}

fn top(window: &Window, id: impl Into<ElementId>) -> Pixels {
    window.find(id).bounds().top()
}

fn bottom(window: &Window, id: impl Into<ElementId>) -> Pixels {
    window.find(id).bounds().bottom()
}

#[test]
fn presets_are_four_different_layouts() {
    let (inspector, designer, settings, form) = (
        PropertyStyle::inspector(),
        PropertyStyle::designer(),
        PropertyStyle::settings(),
        PropertyStyle::form(),
    );
    assert_eq!(PropertyStyle::default(), inspector);
    assert_eq!(inspector.sections, SectionLook::Band);
    assert_eq!(designer.sections, SectionLook::Plain);
    assert_eq!(settings.sections, SectionLook::Card);
    assert_eq!(form.rows, RowLayout::Stacked);
    assert!(!inspector.inset && designer.inset && settings.inset && form.inset);
    assert_eq!(inspector.density, Density::Comfortable);
    assert_eq!(designer.density, Density::Compact);
    assert_eq!(designer.row_gap(), px(2.0));
    assert_eq!(form.header_height(), px(28.0));
    assert_eq!(designer.inset_padding(), px(super::style::INSET));
    assert_eq!(inspector.inset_padding(), px(0.0));
}

#[test]
fn filter_matches_every_term_ignoring_case() {
    assert!(PropertyFilter::default().is_empty());
    assert!(PropertyFilter::default().matches("什么都匹配"));
    let filter = PropertyFilter::new("  Blend  混合 ");
    assert!(filter.matches("混合模式 BLEND mode"));
    assert!(!filter.matches("混合模式 normal"), "每一项都得找到");
    assert!(!filter.matches("正片叠底"));
}

#[test]
fn axis_letters_take_their_colours_from_the_palette() {
    let p = palette();
    assert_eq!(axis_color(p, 'X'), Some(p.danger));
    assert_eq!(axis_color(p, 'y'), Some(p.ok));
    assert_eq!(axis_color(p, 'Z'), Some(p.accent_bg));
    assert_eq!(axis_color(p, 'w'), Some(p.warn));
    assert_eq!(axis_color(p, 'A'), None);
}

#[test]
fn panel_toggles_sections_and_keeps_inputs_inside_their_rows() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_log, window) = open_inspector(&mut cx, |_| {});
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        for id in [row_id("sec-shape", "位置"), row_id("sec-color", "填充")] {
            assert!(window.try_find(id.clone()).is_some(), "{id:?} 应该画出来了");
        }
        // 名称列同宽、控件从同一条竖线开始。
        assert!(close(
            left(window, row_id("sec-shape", "位置")),
            left(window, row_id("sec-shape", "旋转"))
        ));
        let width = |id: ElementId| window.find(id).bounds().size.width;
        assert_eq!(
            width(row_id("sec-shape", "位置")),
            width(row_id("sec-shape", "旋转"))
        );
        assert!(close(left(window, "n-x"), left(window, "n-rot")));
        // 输入框装得下一行高，上下两行的不压在一起。
        let (first, second) = (
            window.find("n-x-input").bounds(),
            window.find("n-rot-input").bounds(),
        );
        assert_eq!(first.size.height, px(FIELD_HEIGHT - 2.0));
        assert!(first.top() >= top(window, "n-x") && first.bottom() <= bottom(window, "n-x"));
        assert!(first.bottom() < second.top(), "{first:?} 和 {second:?}");

        window.click("sec-shape", cx);
        frames(window, cx);
        assert!(
            window.try_find(row_id("sec-shape", "位置")).is_none(),
            "收起后正文不画"
        );
        assert!(window.try_find("sec-shape").is_some(), "标题行还在");
        assert!(
            window.try_find(row_id("sec-color", "填充")).is_some(),
            "别的节不受影响"
        );
    })
    .expect("渲染属性面板");
}

#[test]
fn stacked_rows_put_the_control_under_the_label() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_log, window) = open_inspector(&mut cx, |this| this.style = PropertyStyle::form());
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (label, control) = (
            window.find(row_id("sec-shape", "位置-label")).bounds(),
            window.find("n-x").bounds(),
        );
        assert!(close(label.origin.x, control.origin.x), "左边对齐");
        assert!(label.bottom() <= control.top(), "控件在名称下面");
    })
    .expect("渲染属性面板");
}

#[test]
fn search_keeps_matching_rows_and_shows_them_even_in_a_collapsed_section() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_inspector(&mut cx, |this| {
        this.sections.collapse(["shape", "color"]);
        this.query = "ROT".into();
    });
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        assert!(
            window.try_find("sec-color").is_none(),
            "一行都不匹配的整节不画"
        );
        assert!(
            window.try_find(row_id("sec-shape", "位置")).is_none(),
            "对不上的行不画"
        );
        assert!(
            window.try_find(row_id("sec-shape", "旋转")).is_some(),
            "收着的节里匹配上的行照画"
        );
        assert!(window.try_find("n-rot").is_some());

        // Esc 清空搜索词：搜索框里报一个空的出来。
        window.click("search", cx);
        frames(window, cx);
        window.press("escape", cx);
        frames(window, cx);
        assert_eq!(
            log.borrow().queries.last().map(String::as_str),
            Some(""),
            "Esc 清空搜索词"
        );
        assert!(window.try_find("sec-color").is_some(), "节都回来");
        assert!(
            window.try_find("n-rot").is_none(),
            "清空以后照旧按开合状态画"
        );
    })
    .expect("渲染属性面板");
}

#[test]
fn reset_and_section_tools_fire_without_toggling_the_section() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_inspector(&mut cx, |_| {});
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let tool = |key: &str| {
            super::shared::named(
                &super::shared::id_name(&ElementId::Name("sec-shape".into())),
                key,
            )
        };
        window.click(tool("-row-旋转-tool-0"), cx);
        frames(window, cx);
        window.click(tool("-tool-0"), cx);
        frames(window, cx);
        assert_eq!(log.borrow().resets, 1, "行尾的按钮点了恢复默认值");
        assert_eq!(log.borrow().tools, ["shape"], "标题行上的按钮各点各的");
        assert!(
            window.try_find(row_id("sec-shape", "位置")).is_some(),
            "点按钮不连标题行一起触发"
        );
    })
    .expect("渲染属性面板");
}

#[test]
fn joined_fields_share_one_box() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(420.0), px(200.0)), move |_, _| GroupPage {
        log: Rc::new(RefCell::new(Log::default())),
    });
    let window: gpui_kit::AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (x, y) = (window.find("g-x").bounds(), window.find("g-y").bounds());
        assert!(
            close(left(window, "g-y"), right(window, "g-x") + px(1.0)),
            "中间一条细线"
        );
        assert_eq!(x.size.height, px(FIELD_HEIGHT));
        assert_eq!(x.top(), y.top());
        assert_eq!(x.size.width, y.size.width, "两格一样宽");
        assert_eq!(
            window.find("g-x-input").bounds().size.height,
            px(FIELD_HEIGHT - 2.0)
        );
    })
    .expect("渲染拼在一起的字段");
}

struct GroupPage {
    log: Rc<RefCell<Log>>,
}

impl Render for GroupPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let log = Rc::clone(&self.log);
        div().size_full().p(px(10.0)).child(PropertyRow::new(
            p,
            PropertyStyle::inspector(),
            "group",
            "位置",
            property_group(
                p,
                [
                    number_field(p, "g-x", "X", 1.0, 0.0, 10.0, 1.0, None, {
                        let log = Rc::clone(&log);
                        move |_, _, _| log.borrow_mut().numbers.push(("gx", 1.0))
                    })
                    .bare()
                    .axis('X'),
                    number_field(p, "g-y", "Y", 2.0, 0.0, 10.0, 1.0, None, {
                        let log = Rc::clone(&log);
                        move |_, _, _| log.borrow_mut().numbers.push(("gy", 2.0))
                    })
                    .bare()
                    .axis('Y'),
                ],
            ),
        ))
    }
}

#[test]
fn panel_scrolls_what_does_not_fit() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_log, window) = open_inspector(&mut cx, |this| this.rows = 60);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let scroll = super::shared::named(
            &super::shared::id_name(&ElementId::Name("panel".into())),
            "-scroll",
        );
        let before = top(window, "n-x");
        window.scroll(scroll, ScrollDelta::Pixels(point(px(0.0), px(-90.0))), cx);
        frames(window, cx);
        assert!(
            close(top(window, "n-x") - px(-90.0), before),
            "滚了 90 像素：{before:?} 到 {:?}",
            top(window, "n-x")
        );
    })
    .expect("渲染属性面板");
}

#[test]
fn expand_all_opens_every_section() {
    let mut sections = PropertySections::collapsed(["a", "b"]);
    assert!(sections.expand_all());
    assert!(sections.is_open("a") && sections.is_open("b"));
    assert!(!sections.expand_all(), "都开着的时候不算变");
}

/// 各种控件各放一行的面板：拖数值、拖表盘、色盘、图标选项、勾选框。
struct Controls {
    log: Rc<RefCell<Log>>,
    /// 色盘是不是一画出来就展开。
    picker_open: bool,
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let log = Rc::clone(&self.log);
        div().size_full().child(
            PropertyPanel::new(p, PropertyStyle::inspector(), "panel")
                .section("sec", "控件", true, |_, _, _| {})
                .row(
                    "数值",
                    number_field(p, "s-x", "", 10.0, 0.0, 100.0, 1.0, None, {
                        let log = Rc::clone(&log);
                        move |value, _, _| log.borrow_mut().numbers.push(("x", value))
                    }),
                )
                .row(
                    "角度",
                    angle_field(p, "a", 0.0, {
                        let log = Rc::clone(&log);
                        move |value, _, _| log.borrow_mut().angles.push(value)
                    }),
                )
                .row(
                    "颜色",
                    color_field(p, "c", rgb(0x2c70e6), {
                        let log = Rc::clone(&log);
                        move |color, _, _| log.borrow_mut().colors.push(color)
                    })
                    .picker([rgb(0xffffff), rgb(0x000000)])
                    .default_open(self.picker_open),
                )
                .row(
                    "图标",
                    icon_choice(
                        p,
                        "i",
                        vec![
                            (1, "icons/a.svg".into(), "甲".into()),
                            (2, "icons/b.svg".into(), "乙".into()),
                        ],
                        Some(1),
                        {
                            let log = Rc::clone(&log);
                            move |value, _, _| log.borrow_mut().choices.push(value)
                        },
                    ),
                )
                .row(
                    "勾选",
                    property_check("k", false, {
                        let log = Rc::clone(&log);
                        move |next, _, _| log.borrow_mut().toggles.push(next)
                    }),
                ),
        )
    }
}

fn open_controls(
    cx: &mut TestAppContext,
    picker_open: bool,
) -> (Rc<RefCell<Log>>, gpui_kit::AnyWindowHandle) {
    let log = Rc::new(RefCell::new(Log::default()));
    let page_log = Rc::clone(&log);
    let window = cx.open_window(size(px(420.0), px(600.0)), move |_, _| Controls {
        log: page_log,
        picker_open,
    });
    (log, window.into())
}

/// 按下、挪过去、松开：一步一步走，每步之间让窗口重画。
fn drag(
    window: &mut Window,
    from: gpui_kit::Point<Pixels>,
    to: gpui_kit::Point<Pixels>,
    cx: &mut App,
) {
    use gpui_kit::test::TestEventExt as _;
    window.pointer_move(from, None, cx);
    window.pointer_down(from, MouseButton::Left, cx);
    window.pointer_move(from + point(px(4.0), px(0.0)), Some(MouseButton::Left), cx);
    window.pointer_move(to, Some(MouseButton::Left), cx);
    window.pointer_up(to, MouseButton::Left, cx);
    frames(window, cx);
}

/// 一个元素的中心点。
fn center(window: &Window, id: &'static str) -> gpui_kit::Point<Pixels> {
    window.find(id).bounds().center()
}

#[test]
fn number_scrubs_by_dragging_and_opens_for_typing_by_clicking() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_controls(&mut cx, false);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let from = center(window, "s-x-scrub");
        // 在数值上左右拖：往右 30 像素加 30。
        window.drag(from, from + point(px(30.0), px(0.0)), cx);
        let dragged = log
            .borrow()
            .numbers
            .last()
            .map(|(_, value)| *value)
            .unwrap_or(f32::NAN);
        assert!(
            (30.0..=40.0).contains(&dragged),
            "从 10 往右拖 30 像素，报上来 {dragged}"
        );
        assert_eq!(log.borrow().toggles.len(), 0);

        // 点一下：盖着的那层让开，输入框拿到焦点，上下键加减。
        window.click("s-x-scrub", cx);
        frames(window, cx);
        assert!(window.try_find("s-x-scrub").is_none(), "输入的时候不盖着");
        let before = log.borrow().numbers.len();
        window.press("up", cx);
        frames(window, cx);
        assert_eq!(
            log.borrow().numbers.len(),
            before + 1,
            "焦点在输入框里，上键加一步"
        );
    })
    .expect("渲染控件");
}

#[test]
fn dial_points_where_the_pointer_is_and_snips_with_shift() {
    let origin = point(px(0.0), px(0.0));
    assert_eq!(
        dial_angle(point(px(0.0), px(-10.0)), origin, Modifiers::default()),
        0.0,
        "朝上是 0 度"
    );
    assert_eq!(
        dial_angle(point(px(10.0), px(0.0)), origin, Modifiers::default()),
        90.0,
        "顺时针增加"
    );
    assert_eq!(
        dial_angle(point(px(0.0), px(10.0)), origin, Modifiers::default()),
        180.0
    );
    assert!(
        (dial_angle(point(px(-3.0), px(-10.0)), origin, Modifiers::default()) - 343.3).abs() < 0.05
    );
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    assert_eq!(
        dial_angle(point(px(10.0), px(-1.0)), origin, shift),
        90.0,
        "Shift 吸到 15 度"
    );
    assert_eq!(dial_angle(point(px(10.0), px(3.0)), origin, shift), 105.0);
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_controls(&mut cx, false);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let from = center(window, "a-dial");
        drag(window, from, from + point(px(9.0), px(0.0)), cx);
        let last = log.borrow().angles.last().copied().unwrap_or(f32::NAN);
        assert!(
            (85.0..=90.0).contains(&last),
            "从中心往右拖是 90 度上下，报上来 {last}"
        );
    })
    .expect("渲染控件");
}

#[test]
fn colour_field_opens_its_picker_on_the_swatch() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_controls(&mut cx, false);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        assert!(window.try_find("c-wheel").is_none(), "没点色盘不展开");
        window.click("c-swatch", cx);
        frames(window, cx);
        assert!(window.try_find("c-wheel").is_some(), "点色块展开色盘");
        assert!(
            window.try_find("c-alpha-input").is_some(),
            "色盘里带着透明度"
        );
        // 点一个常用的颜色。
        window.click("c-swatch-1", cx);
        frames(window, cx);
        assert_eq!(log.borrow().colors, [rgb(0x000000)]);
        // 再点一下色块收起来。
        window.click("c-swatch", cx);
        frames(window, cx);
        assert!(window.try_find("c-wheel").is_none());
    })
    .expect("渲染控件");
}

#[test]
fn icon_choice_and_checkbox_report_what_was_picked() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_controls(&mut cx, false);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        assert!(
            close(left(window, "i-1"), right(window, "i-0") + px(1.0)),
            "两段挨着"
        );
        window.click("i-1", cx);
        frames(window, cx);
        assert_eq!(log.borrow().choices, [2]);
        window.click("k", cx);
        frames(window, cx);
        assert_eq!(log.borrow().toggles, [true]);
    })
    .expect("渲染控件");
}

/// 一张出了错的表单：几行必填的，「电话」填错了、说明写得很长；后面再接多少行把内容撑出滚动区。
#[derive(Default)]
struct Form {
    style: PropertyStyle,
    log: Rc<RefCell<Log>>,
    rows: usize,
    footer: Option<Footer>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Footer {
    /// 三个按钮加一行小字。
    Plain,
    /// 只给了保存。
    SubmitOnly,
    Busy,
    Disabled,
}

/// 长得一行放不下的名称。
const LONG_NAME: &str = "负责跟进这笔订单的客户的联系人的姓名（填营业执照上的全称）";
/// 长得要换行的出错说明。
const LONG_ERROR: &str = "电话填得不对：手机号是 11 位数字，区号用短横线隔开，别带空格和别的符号。填错了收不到发货通知。";

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let log = Rc::clone(&self.log);
        // 控件自己描红框，行上再标必填、写说明。
        let text = |id: &'static str, value: &'static str| {
            text_field(p, id, "", "", value, |_, _, _| {})
                .bare()
                .invalid(true)
        };
        // 提交栏要在开第一节之前挂上：和 `header`、`search` 一样，从行回不到面板。
        let footer = self.footer.map(|footer| {
            let press = |name: &'static str| {
                let log = Rc::clone(&log);
                move |_: &mut Window, _: &mut App| log.borrow_mut().clicks.push(name)
            };
            let actions = FormFooter::new(p, "actions");
            let actions = match footer {
                Footer::SubmitOnly => actions.submit("保存", press("submit")),
                _ => actions
                    .note("还有 2 项没填对")
                    .reset("重置", press("reset"))
                    .cancel("取消", press("cancel"))
                    .submit("保存", press("submit")),
            };
            match footer {
                Footer::Busy => actions.busy(true),
                Footer::Disabled => actions.disabled(true),
                _ => actions,
            }
        });
        let mut panel = PropertyPanel::new(p, self.style.clone(), "panel");
        if let Some(footer) = footer {
            panel = panel.footer(footer);
        }
        let mut rows = panel
            .section("sec", "订单", true, |_, _, _| {})
            .row("客户名称", text("name", "张三"))
            .required()
            .row(LONG_NAME, text("contact", "李四"))
            .key("contact")
            .required()
            .row("电话", text("phone", "138"))
            .required()
            .invalid(Some(LONG_ERROR))
            .row("备注", div())
            .row("同意条款", text("terms", ""))
            .leading(property_check("agree", false, |_, _, _| {}))
            .required()
            .invalid(Some("要同意条款才能保存"))
            .row("其他", div());
        for ix in 0..self.rows {
            rows = rows.row(format!("第 {ix} 行"), div());
        }
        div().size_full().child(rows)
    }
}

fn open_form(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut Form),
) -> (Rc<RefCell<Log>>, gpui_kit::AnyWindowHandle) {
    let log = Rc::new(RefCell::new(Log::default()));
    let mut form = Form {
        log: Rc::clone(&log),
        ..Form::default()
    };
    edit(&mut form);
    let window = cx.open_window(size(px(420.0), px(600.0)), move |_, _| form);
    (log, window.into())
}

/// 表单行上各个部件的 id：`-label`、`-required`、`-error`。
fn part_id(key: &str, part: &str) -> ElementId {
    row_id("sec", &format!("{key}-{part}"))
}

fn panel_part(part: &str) -> ElementId {
    super::shared::named(
        &super::shared::id_name(&ElementId::Name("panel".into())),
        part,
    )
}

#[test]
fn required_marks_and_error_notes_land_right_in_every_layout() {
    let layouts = [
        ("名称在上", PropertyStyle::form()),
        ("名称在左", PropertyStyle::inspector()),
        ("卡片", PropertyStyle::settings()),
    ];
    for (name, style) in layouts {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        let (_log, window) = open_form(&mut cx, |form| form.style = style.clone());
        cx.update_window(window, |_, window, cx| {
            frames(window, cx);
            // 必填的标记在名称前面，名称在行里；不必填的没有标记，没错的没有说明。
            for key in ["客户名称", "contact", "电话", "同意条款"] {
                let row = window.find(row_id("sec", key)).bounds();
                let mark = window.find(part_id(key, "required")).bounds();
                let label = window.find(part_id(key, "label")).bounds();
                assert!(row.left() <= mark.left(), "{name}：{key} 的标记在行里");
                assert!(
                    mark.right() <= label.left(),
                    "{name}：{key} 的标记在名称前面"
                );
                assert!(
                    label.right() <= row.right() + px(0.5),
                    "{name}：{key} 的名称不出行"
                );
            }
            for key in ["备注", "其他"] {
                assert!(window.try_find(part_id(key, "required")).is_none());
            }
            assert!(window.try_find(part_id("客户名称", "error")).is_none());
            assert!(window.try_find(part_id("contact", "error")).is_none());

            // 名称再长，让地方的是名称自己的尾巴：标记不挪。
            let row = window.find(row_id("sec", "contact")).bounds();
            let (mark, label) = (
                window.find(part_id("contact", "required")).bounds(),
                window.find(part_id("contact", "label")).bounds(),
            );
            assert!(mark.right() <= row.right(), "{name}：标记还在行里");
            assert!(label.left() >= mark.right(), "{name}：名称接在标记后面");
            assert!(label.size.width < px(400.0), "{name}：名称截断了");

            // 出错说明在控件下面、和控件左对齐；长了换行，不出面板，也不压到下一行。
            let panel = window.find("panel").bounds();
            for (key, field) in [("电话", "phone"), ("同意条款", "terms")] {
                let error = window.find(part_id(key, "error")).bounds();
                let control = window.find(format!("{field}-input")).bounds();
                assert!(
                    error.top() >= control.bottom(),
                    "{name}：{key} 的说明在控件下面"
                );
                assert!(
                    close(error.left(), control.left()),
                    "{name}：{key} 的说明左对齐"
                );
                assert!(
                    error.right() <= panel.right() + px(0.5),
                    "{name}：{key} 的说明不出面板"
                );
            }
            let error = window.find(part_id("电话", "error")).bounds();
            assert!(error.size.height > px(24.0), "{name}：长说明换行了");
            let after = window.find(row_id("sec", "备注")).bounds();
            assert!(
                after.top() >= error.bottom() - px(0.5),
                "{name}：说明压到了下一行"
            );

            // 名称在左的排法里，出了错行改成顶对齐：行首的勾选框还对着控件，没跑到整行的正中。
            // （名称在上的排法里，行首的东西跟着名称，本来就不在控件旁边。）
            if style.rows == RowLayout::Inline {
                let (check, control) = (center(window, "agree"), center(window, "terms-input"));
                assert!(
                    (check.y - control.y).abs() <= px(0.5),
                    "{name}：行首的勾选框在 {check:?}，控件在 {control:?}"
                );
            }
        })
        .expect("渲染表单");
    }
}

#[test]
fn footer_stays_at_the_bottom_while_the_form_scrolls() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_form(&mut cx, |form| {
        form.style = PropertyStyle::form();
        form.rows = 60;
        form.footer = Some(Footer::Plain);
    });
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (panel, footer) = (
            window.find("panel").bounds(),
            window.find(panel_part("-footer")).bounds(),
        );
        // 滚动区停在提交栏上面；提交栏贴着面板的底。
        assert!(bottom(window, panel_part("-scroll")) <= footer.top());
        assert!(close(footer.bottom(), panel.bottom()));
        for id in [
            "actions-note",
            "actions-reset",
            "actions-cancel",
            "actions-submit",
        ] {
            let button = window.find(id).bounds();
            assert!(button.top() >= footer.top() && button.bottom() <= footer.bottom());
        }
        let first = top(window, row_id("sec", "客户名称"));

        window.scroll(
            panel_part("-scroll"),
            ScrollDelta::Pixels(point(px(0.0), px(-90.0))),
            cx,
        );
        frames(window, cx);
        assert!(close(
            top(window, row_id("sec", "客户名称")),
            first - px(90.0)
        ));
        assert!(
            close(top(window, panel_part("-footer")), footer.top()),
            "内容滚走了，提交栏没动"
        );
        // 鼠标停在提交栏上滚滚轮，内容不动：滚动区和滚动条都没伸到它底下。
        let scrolled = top(window, row_id("sec", "第 2 行"));
        window.scroll(
            panel_part("-footer"),
            ScrollDelta::Pixels(point(px(0.0), px(-60.0))),
            cx,
        );
        frames(window, cx);
        assert!(
            close(top(window, row_id("sec", "第 2 行")), scrolled),
            "滚轮落在提交栏上，不该带着内容滚"
        );
        // 内容滚走以后，按钮还是点得着。
        window.click("actions-submit", cx);
        frames(window, cx);
        assert_eq!(log.borrow().clicks, ["submit"]);
    })
    .expect("渲染表单");
}

#[test]
fn footer_buttons_report_their_own_clicks() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (log, window) = open_form(&mut cx, |form| form.footer = Some(Footer::Plain));
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        // 小字在左，按钮从左到右是重置、取消、保存。
        assert!(right(window, "actions-note") <= left(window, "actions-reset"));
        assert!(right(window, "actions-reset") < left(window, "actions-cancel"));
        assert!(right(window, "actions-cancel") < left(window, "actions-submit"));
        for id in ["actions-submit", "actions-reset", "actions-cancel"] {
            window.click(id, cx);
            frames(window, cx);
        }
        assert_eq!(log.borrow().clicks, ["submit", "reset", "cancel"]);
    })
    .expect("渲染表单");
}

#[test]
fn footer_draws_only_the_buttons_it_was_given() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (_log, window) = open_form(&mut cx, |form| form.footer = Some(Footer::SubmitOnly));
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        assert!(window.try_find("actions-submit").is_some());
        for id in ["actions-reset", "actions-cancel"] {
            assert!(window.try_find(id).is_none(), "没给的按钮不画");
        }
    })
    .expect("渲染表单");
}

#[test]
fn busy_and_disabled_footers_ignore_clicks() {
    for footer in [Footer::Busy, Footer::Disabled] {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        let (log, window) = open_form(&mut cx, |form| form.footer = Some(footer));
        cx.update_window(window, |_, window, cx| {
            frames(window, cx);
            for id in ["actions-reset", "actions-cancel", "actions-submit"] {
                assert_eq!(window.find(id).disabled(), Some(true));
                window.click(id, cx);
                frames(window, cx);
            }
            assert!(log.borrow().clicks.is_empty(), "{footer:?}：点不动");
        })
        .expect("渲染表单");
    }
}
