use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::component::button::Button;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, ElementId, Entity, IntoElement, Pixels, Render,
    ScrollDelta, TestAppContext, Window, div, point, px, size,
};

use super::*;
use crate::palette::test_palette;

fn hex(c: Rgba) -> u32 {
    let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (channel(c.r) << 16) | (channel(c.g) << 8) | channel(c.b)
}

/// 窗口里画的文字，按带 id 的那个元素找。取最新一帧的那条（测试窗口没有 Root，上一帧的快照不会清）。
fn text_in(window: &Window, id: &str) -> Option<String> {
    let id = ElementId::Name(id.into());
    gpui_kit::base::test_support::texts(window)
        .into_iter()
        .rev()
        .find(|text| text.path().contains(&id))
        .map(|text| text.text().to_string())
}

/// 画出来的那段文字的位置：按带着 id 的那个元素找。
fn painted(window: &Window, id: &str) -> gpui_kit::Bounds<Pixels> {
    let name = ElementId::Name(id.into());
    gpui_kit::base::test_support::texts(window)
        .into_iter()
        .rev()
        .find(|text| text.path().contains(&name))
        .unwrap_or_else(|| panic!("没画出 {id} 里的文字"))
        .bounds()
}

fn close(a: impl Into<f32>, b: impl Into<f32>) -> bool {
    (a.into() - b.into()).abs() <= 0.5
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Add(usize),
    Clear,
}

/// 应用一方的状态：控制台每帧照着它画，工具栏的回调往它里面写。
#[derive(Default)]
struct State {
    lines: RefCell<Vec<LogLine>>,
    follow: Cell<bool>,
    /// 第几批数据。
    batch: Cell<usize>,
    empty: Cell<bool>,
    toolbar: Cell<bool>,
    /// 取行的闭包被调了几次。
    calls: Cell<usize>,
    events: RefCell<Vec<Event>>,
}

struct Host {
    state: Rc<State>,
    /// 外层是不是弹性容器。
    flex: bool,
    /// 控制台限定的宽度；`None` 是占满窗口。
    width: Option<f32>,
}

impl Host {
    fn console(&self, cx: &mut Context<Self>) -> LogConsole {
        let p = test_palette(true);
        let state = Rc::clone(&self.state);
        let view = cx.entity();
        let for_lines = Rc::clone(&state);
        let mut console = LogConsole::new(p, "log")
            .rows(state.lines.borrow().len())
            .follow(state.follow.get())
            .batch(state.batch.get())
            .line(move |ix| {
                for_lines.calls.set(for_lines.calls.get() + 1);
                for_lines.lines.borrow()[ix].clone()
            });
        if state.empty.get() {
            console = console.empty("暂无运行日志");
        }
        if state.toolbar.get() {
            let add = {
                let view = view.clone();
                move |_: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut App| {
                    view.update(cx, |host, cx| {
                        host.add(1);
                        host.state.events.borrow_mut().push(Event::Add(1));
                        cx.notify();
                    })
                }
            };
            let clear = {
                let view = view.clone();
                move |_: &gpui_kit::ClickEvent, _: &mut Window, cx: &mut App| {
                    view.update(cx, |host, cx| {
                        host.state.lines.borrow_mut().clear();
                        host.state.events.borrow_mut().push(Event::Clear);
                        cx.notify();
                    })
                }
            };
            console = console.actions([
                Button::new("add")
                    .small()
                    .outline()
                    .label("来一条")
                    .on_click(add),
                Button::new("clear")
                    .small()
                    .outline()
                    .label("清空")
                    .on_click(clear),
            ]);
        }
        console
    }

    /// 应用来了几行新的：编几句日志接在后面。
    fn add(&mut self, count: usize) {
        let mut lines = self.state.lines.borrow_mut();
        let first = lines.len();
        for n in 0..count {
            lines.push(LogLine::info(format!(
                "第 {} 行：推流正常，码率 6 Mbps",
                first + n + 1
            )));
        }
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let console = self.console(cx);
        let console = match self.width {
            // 限宽的样例：外层给定高，控制台才有地方占满。
            Some(width) => div()
                .w(px(width))
                .h_full()
                .flex()
                .flex_col()
                .child(console)
                .into_any_element(),
            None => console.into_any_element(),
        };
        let host = div().size_full().p(px(16.0));
        match self.flex {
            true => host.flex().flex_col().child(console),
            false => host.child(console),
        }
    }
}

struct Fixture {
    window: AnyWindowHandle,
    host: Entity<Host>,
}

/// 开一扇 400×240 的窗口，里面一个控制台。
fn open(cx: &mut TestAppContext, flex: bool, tune: impl FnOnce(&mut State)) -> Fixture {
    open_at(cx, flex, None, tune)
}

fn open_at(
    cx: &mut TestAppContext,
    flex: bool,
    width: Option<f32>,
    tune: impl FnOnce(&mut State),
) -> Fixture {
    let mut state = State::default();
    state.follow.set(true);
    tune(&mut state);
    let state = Rc::new(state);
    let window = cx.open_window(size(px(400.0), px(240.0)), move |_, _| Host {
        state,
        flex,
        width,
    });
    let host = window.root(cx).expect("根视图");
    Fixture {
        window: window.into(),
        host,
    }
}

fn with<T>(
    cx: &mut TestAppContext,
    f: &Fixture,
    run: impl FnOnce(&mut Window, &mut App) -> T,
) -> T {
    cx.update_window(f.window, |_, window, cx| run(window, cx))
        .expect("窗口还开着")
}

/// 画一帧。
fn frame(cx: &mut TestAppContext, f: &Fixture) {
    with(cx, f, |window, cx| window.render_frame(cx));
}

/// 画几帧，每帧单独一次更新：构件在一帧画完后补高度提示、报「回到最新」出没出，都是推到帧外的。
fn settle(cx: &mut TestAppContext, f: &Fixture) {
    for _ in 0..4 {
        frame(cx, f);
    }
}

/// 应用改了状态之后重画。
fn redraw(cx: &mut TestAppContext, f: &Fixture) {
    f.host.update(cx, |_, cx| cx.notify());
    settle(cx, f);
}

fn lines(f: &Fixture, cx: &mut TestAppContext, count: usize) {
    f.host.update(cx, |host, _| host.add(count));
}

fn row(ix: usize) -> ElementId {
    format!("log-row-{ix}").into()
}

/// 这一行在滚动区里露出来没有。
fn shown(window: &Window, ix: usize) -> bool {
    let list = window.find("log-list").bounds();
    window
        .try_find(row(ix))
        .is_some_and(|r| r.bounds().top() < list.bottom() && r.bounds().bottom() > list.top())
}

/// 滚动区顶上露出来的第一行是第几行。
fn top_row(window: &Window) -> usize {
    let top = window.find("log-list").bounds().top();
    (0..)
        .find(|ix| {
            window
                .try_find(row(*ix))
                .is_some_and(|r| r.bounds().bottom() > top)
        })
        .expect("总有一行在顶上")
}

/// 窗口里现在登记着的行：第几行到第几行。
fn drawn(window: &Window) -> Vec<usize> {
    let mut rows: Vec<_> = (0..20_000)
        .filter(|ix| window.try_find(row(*ix)).is_some())
        .collect();
    rows.sort();
    rows
}

fn many(count: usize) -> Vec<LogLine> {
    (0..count)
        .map(|n| LogLine::info(format!("第 {n} 行：推流正常")))
        .collect()
}

/// 行里的时间、级别、文字都画出来，从左到右；没有时间的行也照着留出时间那一格，文字对得齐。
#[test]
fn rows_show_time_level_and_text_in_order_and_the_columns_line_up() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        *state.lines.borrow_mut() = vec![
            LogLine::info("推流开始，目标 rtmp://example/live").time("12:00:00"),
            LogLine::warn("码率偏高，已降到 6 Mbps").time("12:00:01"),
            LogLine::error("连接断开，5 秒后重试"),
        ];
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert_eq!(
            text_in(window, "log-row-0-time").as_deref(),
            Some("12:00:00")
        );
        assert_eq!(text_in(window, "log-row-0-level").as_deref(), Some("INFO"));
        assert_eq!(
            text_in(window, "log-row-0-text").as_deref(),
            Some("推流开始，目标 rtmp://example/live")
        );
        assert_eq!(text_in(window, "log-row-1-level").as_deref(), Some("WARN"));
        assert_eq!(text_in(window, "log-row-2-level").as_deref(), Some("ERROR"));
        // 第三行没有时间：那一格留空，字还是从别行文字的地方起。
        assert_eq!(text_in(window, "log-row-2-time"), None);
        let list = window.find("log-list").bounds();
        let cells = |ix: usize| {
            (
                window.find(format!("log-row-{ix}-time")).bounds(),
                window.find(format!("log-row-{ix}-level")).bounds(),
                window.find(format!("log-row-{ix}-text")).bounds(),
            )
        };
        for ix in 0..3 {
            let (time, level, text) = cells(ix);
            assert!(time.left() >= list.left(), "第 {ix} 行的时间不出界");
            assert!(level.left() >= time.right(), "第 {ix} 行：级别在时间后面");
            assert!(text.left() >= level.right(), "第 {ix} 行：文字在级别后面");
            assert!(text.right() <= list.right(), "第 {ix} 行：文字不出界");
        }
        for ix in [1, 2] {
            let (time, level, text) = cells(ix);
            let (time0, level0, text0) = cells(0);
            assert!(close(time.left(), time0.left()) && close(time.right(), time0.right()));
            assert!(close(level.left(), level0.left()) && close(level.right(), level0.right()));
            assert!(
                close(text.left(), text0.left()),
                "第 {ix} 行的文字和第 0 行对齐"
            );
        }
        // 一行的三格一样高，上下两行挨着。
        let (r0, r1, r2) = (
            window.find(row(0)).bounds(),
            window.find(row(1)).bounds(),
            window.find(row(2)).bounds(),
        );
        assert_eq!(r0.size.height, r1.size.height);
        assert_eq!(r1.size.height, r2.size.height);
        assert!(close(r0.bottom(), r1.top()) && close(r1.bottom(), r2.top()));
        assert!(
            close(r0.top(), list.top()),
            "内容短的时候从滚动区顶上起：{r0:?} {list:?}"
        );
        let (_, _, text) = cells(0);
        assert!(
            close(text.right(), list.right() - px(14.0)),
            "文字右边留着滚动条的地方"
        );
    });
}

/// 五种级别各不相同：深浅两套调色板下，字色铺在 log_bg 上两两分得开；画出来的名字也对得上。
#[test]
fn the_five_levels_differ_in_both_themes() {
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        let looks: Vec<_> = LogLevel::all()
            .into_iter()
            .map(|level| (level, hex(Palette::over(level.color(p), p.log_bg))))
            .collect();
        for (ix, (a, color_a)) in looks.iter().enumerate() {
            for (b, color_b) in &looks[ix + 1..] {
                assert_ne!(color_a, color_b, "{which}：{a:?} 和 {b:?} 的字色要分得开");
            }
        }
        // 灰的那三档从淡到浓：跟踪、调试、信息。
        let ratios: Vec<_> = LogLevel::all()
            .into_iter()
            .map(|level| Palette::contrast(Palette::over(level.color(p), p.log_bg), p.log_bg))
            .collect();
        assert!(
            ratios[0] < ratios[1] && ratios[1] < ratios[2],
            "{which}：{ratios:?}"
        );
    }
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        *state.lines.borrow_mut() = LogLevel::all()
            .into_iter()
            .map(|level| LogLine::new(level, format!("{level:?} 的一行")))
            .collect();
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        for (ix, level) in LogLevel::all().into_iter().enumerate() {
            assert_eq!(
                text_in(window, &format!("log-row-{ix}-level")).as_deref(),
                Some(level.name()),
                "第 {ix} 行画的是这种级别的名字"
            );
        }
    });
}

/// 长的行换行：行跟着变高，下一行接在它下面，不出界；窄的控制台里也一样。
#[test]
fn a_long_line_wraps_and_stays_inside() {
    let long =
        "这是一条特别长的日志行，写的是推流过程中编码器协商的细节，放不下的时候就换行、不出界。"
            .repeat(6);
    for (width, what) in [(None, "宽的"), (Some(220.0), "窄的")] {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        let f = open_at(&mut cx, true, width, |state| {
            *state.lines.borrow_mut() = vec![
                LogLine::info("短的一行").time("12:00:00"),
                LogLine::warn(long.clone()).time("12:00:01"),
                LogLine::error("后面还有一行").time("12:00:02"),
            ];
        });
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            let list = window.find("log-list").bounds();
            let (r1, r2) = (window.find(row(1)).bounds(), window.find(row(2)).bounds());
            assert_eq!(
                text_in(window, "log-row-1-text").as_deref(),
                Some(long.as_str()),
                "文字还是原文"
            );
            assert!(
                r1.size.height > r2.size.height * 3.0,
                "{what}：长行换行后高出来：{r1:?} vs {r2:?}"
            );
            // 长行顶上还有一行的话，它紧挨着长行。
            if let Some(above) = window.try_find(row(0)) {
                assert!(
                    close(above.bounds().bottom(), r1.top()),
                    "{what}：行挨着行，不叠"
                );
            }
            assert!(close(r1.bottom(), r2.top()), "{what}：行挨着行，不叠");
            for (what, bounds) in [
                ("长行", r1),
                ("文字", window.find("log-row-1-text").bounds()),
            ] {
                assert!(
                    bounds.right() <= list.right() + px(0.5),
                    "{what}：不出界 {bounds:?} {list:?}"
                );
                assert!(bounds.left() >= list.left() - px(0.5), "{what}：不出界");
            }
            // 换行后的每一行字都在行里。
            let ink = painted(window, "log-row-1-text");
            assert!(ink.right() <= list.right() && ink.bottom() <= r1.bottom() + px(0.5));
            // 时间和级别待在第一行上，不跟着居中。
            assert!(close(
                window.find("log-row-1-time").bounds().top(),
                r1.top() + px(2.0)
            ));
        });
    }
}

/// 一万行只画看得见的那些：一帧里取行的闭包只调了视野里那几十次；贴着最新，最后一行在眼前。
#[test]
fn ten_thousand_rows_only_draw_the_visible_ones() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        *state.lines.borrow_mut() = many(10_000);
    });
    settle(&mut cx, &f);
    let before = f.host.read_with(&cx, |host, _| host.state.calls.replace(0));
    assert!(before > 0, "画过了");
    frame(&mut cx, &f);
    let calls = f.host.read_with(&cx, |host, _| host.state.calls.replace(0));
    assert!(calls <= 40, "一帧只取看得见的行，取了 {calls} 次");
    with(&mut cx, &f, |window, _| {
        let drawn = drawn(window);
        assert!(
            drawn.len() <= 40,
            "登记着的行只有看得见的那些：{}",
            drawn.len()
        );
        assert!(shown(window, 9_999), "贴着最新，最后一行在眼前");
        assert!(!shown(window, 0), "第一行不在眼前");
        assert_eq!(
            text_in(window, "log-row-9999-text").as_deref(),
            Some("第 9999 行：推流正常")
        );
    });
    // 再来 100 行，还是跟着，还是只画看得见的。
    lines(&f, &mut cx, 100);
    redraw(&mut cx, &f);
    let _ = f.host.read_with(&cx, |host, _| host.state.calls.replace(0));
    frame(&mut cx, &f);
    let calls = f.host.read_with(&cx, |host, _| host.state.calls.replace(0));
    assert!(calls <= 40, "加了 100 行之后一帧还是只取 {calls} 次");
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 10_099), "跟着到了新的最后一行");
        assert!(
            window.try_find("log-latest").is_none(),
            "在最底下，没有「回到最新」"
        );
    });
}

/// 在最底下时来了新行就跟着滚到底。
#[test]
fn new_rows_are_followed_while_at_the_bottom() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        *state.lines.borrow_mut() = many(40);
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 39), "一打开就停在最底下");
        assert!(!shown(window, 0));
    });
    for count in [1, 5, 100] {
        lines(&f, &mut cx, count);
        redraw(&mut cx, &f);
    }
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 145), "来了 106 行，还是贴着最后一行");
        assert!(!shown(window, 39));
    });
}

/// 往上翻了就不跟，右下角出「回到最新」；点了它滚回最底下并继续跟。
#[test]
fn scrolling_up_stops_following_and_the_button_brings_it_back() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        *state.lines.borrow_mut() = many(40);
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        assert!(
            window.try_find("log-latest").is_none(),
            "在最底下时没有那颗按钮"
        );
        window.scroll(
            "log-list",
            ScrollDelta::Pixels(point(px(0.0), px(66.0))),
            cx,
        );
    });
    settle(&mut cx, &f);
    let top_before = with(&mut cx, &f, |window, _| {
        assert!(
            window.try_find("log-latest").is_some(),
            "翻上去了，右下角出「回到最新」"
        );
        assert_eq!(
            window.find("log-latest").label(),
            Some("回到最新"),
            "按钮上的字"
        );
        assert!(!shown(window, 39), "最后一行滚出去了");
        // 按钮在滚动区的右下角。
        let (list, button) = (
            window.find("log-list").bounds(),
            window.find("log-latest").bounds(),
        );
        assert!(
            button.right() <= list.right() && button.bottom() <= list.bottom(),
            "{button:?} {list:?}"
        );
        assert!(
            button.right() >= list.right() - px(60.0)
                && button.bottom() >= list.bottom() - px(40.0)
        );
        top_row(window)
    });
    // 来了新行也不动。
    lines(&f, &mut cx, 3);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert_eq!(top_row(window), top_before, "翻上去了，来了新行也不跟");
        assert!(!shown(window, 42));
        assert!(window.try_find("log-latest").is_some());
    });
    // 点了它：滚回最底下，按钮收回去，再来了新行继续跟。
    with(&mut cx, &f, |window, cx| window.click("log-latest", cx));
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 42), "点了「回到最新」，最底下的一行回来了");
        assert!(
            window.try_find("log-latest").is_none(),
            "回到底下，按钮收回去"
        );
    });
    lines(&f, &mut cx, 2);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 44), "继续跟")
    });
}

/// 自己翻回最底下也一样继续跟。
#[test]
fn scrolling_back_to_the_bottom_resumes_following() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        *state.lines.borrow_mut() = many(40);
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        window.scroll(
            "log-list",
            ScrollDelta::Pixels(point(px(0.0), px(66.0))),
            cx,
        );
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find("log-latest").is_some())
    });
    with(&mut cx, &f, |window, cx| {
        window.scroll(
            "log-list",
            ScrollDelta::Pixels(point(px(0.0), px(-10_000.0))),
            cx,
        );
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 39), "翻回最底下");
        assert!(window.try_find("log-latest").is_none(), "按钮收回去");
    });
    lines(&f, &mut cx, 4);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 43), "又跟着了")
    });
}

/// 关着贴底：一打开在最上面，来了新行不动，翻到哪儿都不出「回到最新」；应用再打开就滚到底并继续跟。
#[test]
fn with_following_off_nothing_scrolls_on_its_own() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        state.follow.set(false);
        *state.lines.borrow_mut() = many(40);
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 0), "关着贴底，一打开在最上面");
        assert!(!shown(window, 39));
    });
    lines(&f, &mut cx, 5);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        assert!(shown(window, 0), "来了新行也不动");
        window.scroll(
            "log-list",
            ScrollDelta::Pixels(point(px(0.0), px(66.0))),
            cx,
        );
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(
            window.try_find("log-latest").is_none(),
            "关着贴底就没有那颗按钮"
        );
    });
    f.host
        .update(&mut cx, |host, _| host.state.follow.set(true));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 44), "打开了就滚到最底下")
    });
    lines(&f, &mut cx, 1);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| assert!(shown(window, 45)));
    // 贴着的时候应用把它关掉：停在原地，不出按钮，来了新行也不动。
    f.host
        .update(&mut cx, |host, _| host.state.follow.set(false));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 45), "停在原地");
        assert!(window.try_find("log-latest").is_none());
    });
    lines(&f, &mut cx, 3);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(!shown(window, 48), "关了贴底，新行不跟");
    });
}

/// 清空之后再来行，又从最底下跟着；换了一批数据，贴底的回到最底下。
#[test]
fn clearing_or_a_new_batch_rearms_following() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        *state.lines.borrow_mut() = many(40);
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        window.scroll(
            "log-list",
            ScrollDelta::Pixels(point(px(0.0), px(66.0))),
            cx,
        );
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find("log-latest").is_some())
    });
    // 清空，再来 40 行：贴着新的最后一行，按钮收回去。
    f.host
        .update(&mut cx, |host, _| host.state.lines.borrow_mut().clear());
    redraw(&mut cx, &f);
    lines(&f, &mut cx, 40);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 39), "清空之后再来行，又贴着最后一行");
        assert!(window.try_find("log-latest").is_none());
    });
    // 翻上去，换一批：回到最底下。
    with(&mut cx, &f, |window, cx| {
        window.scroll(
            "log-list",
            ScrollDelta::Pixels(point(px(0.0), px(66.0))),
            cx,
        );
    });
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find("log-latest").is_some())
    });
    f.host.update(&mut cx, |host, _| host.state.batch.set(1));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(shown(window, 39), "换了一批，回到最底下");
        assert!(window.try_find("log-latest").is_none());
    });
}

/// 一行都没有：给了那句话就居中写，没给就什么都不画，控制台自己还在；来了行就换回来。
#[test]
fn no_rows_shows_the_empty_text_only_when_given() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.empty.set(true));
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find("log").is_some(), "控制台自己还在");
        assert!(window.try_find("log-list").is_some());
        assert_eq!(
            text_in(window, "log-empty").as_deref(),
            Some("暂无运行日志")
        );
        let (list, ink) = (
            window.find("log-list").bounds(),
            painted(window, "log-empty"),
        );
        assert!(
            close(ink.center().y, list.center().y),
            "居中：{ink:?} {list:?}"
        );
        assert!(window.try_find(row(0)).is_none());
    });
    lines(&f, &mut cx, 2);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find("log-empty").is_none());
        assert!(shown(window, 1));
    });
    // 没给那句话：什么都不画。
    let bare = open(&mut cx, true, |_| {});
    settle(&mut cx, &bare);
    with(&mut cx, &bare, |window, _| {
        assert!(window.try_find("log").is_some());
        assert!(window.try_find("log-empty").is_none());
    });
}

/// 给了操作，顶上出一条工具栏，按钮靠右，各报各的；没给就没有工具栏。
#[test]
fn actions_draw_a_toolbar_on_top_with_the_buttons_on_the_right() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.toolbar.set(true));
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        let (console, toolbar, list) = (
            window.find("log").bounds(),
            window.find("log-toolbar").bounds(),
            window.find("log-list").bounds(),
        );
        assert_eq!(toolbar.size.height, px(32.0));
        assert!(close(toolbar.bottom(), list.top()), "工具栏在滚动区上面");
        assert!(
            close(list.bottom(), console.bottom() - px(1.0)),
            "滚动区占满余下的"
        );
        let (add, clear) = (window.find("add").bounds(), window.find("clear").bounds());
        assert!(add.left() >= toolbar.left() && clear.right() <= toolbar.right());
        assert!(
            close(clear.right(), toolbar.right() - px(8.0)),
            "按钮靠右：{clear:?} {toolbar:?}"
        );
        assert!(add.right() < clear.left(), "从左到右");
        assert!(
            close(add.center().y, toolbar.center().y)
                && close(clear.center().y, toolbar.center().y)
        );
    });
    with(&mut cx, &f, |window, cx| window.click("add", cx));
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, cx| window.click("add", cx));
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, cx| window.click("clear", cx));
    settle(&mut cx, &f);
    let events = f
        .host
        .read_with(&cx, |host, _| host.state.events.borrow().clone());
    assert_eq!(events, [Event::Add(1), Event::Add(1), Event::Clear]);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find(row(0)).is_none(), "清空了");
    });
    // 没给操作：没有工具栏，滚动区从控制台顶上起。
    let bare = open(&mut cx, true, |_| {});
    settle(&mut cx, &bare);
    with(&mut cx, &bare, |window, _| {
        assert!(window.try_find("log-toolbar").is_none());
        let (console, list) = (
            window.find("log").bounds(),
            window.find("log-list").bounds(),
        );
        assert!(close(list.top(), console.top() + px(1.0)));
    });
}

/// 级别那一格写别的字、「回到最新」换句话、换一种等宽字体，都照着应用给的画。
#[test]
fn the_level_label_the_button_text_and_the_font_come_from_the_app() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(400.0), px(240.0)), |_, _| Custom);
    let window: AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        for _ in 0..4 {
            window.render_frame(cx);
        }
        assert_eq!(text_in(window, "log-row-28-level").as_deref(), Some("警告"));
        assert_eq!(text_in(window, "log-row-29-level").as_deref(), Some("info"));
        let (a, b) = (
            window.find("log-row-28-level").bounds(),
            window.find("log-row-29-level").bounds(),
        );
        assert_eq!(a.size.width, b.size.width, "级别那一格一样宽");
        window.scroll(
            "log-list",
            ScrollDelta::Pixels(point(px(0.0), px(66.0))),
            cx,
        );
    })
    .expect("渲染");
    cx.update_window(window, |_, window, cx| {
        for _ in 0..4 {
            window.render_frame(cx);
        }
        assert_eq!(
            window.find("log-latest").label(),
            Some("Back to latest"),
            "按钮上的字跟着应用给的"
        );
    })
    .expect("渲染");
}

struct Custom;

impl Render for Custom {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = test_palette(true);
        // 最后两行换了级别那一格的字：贴着最新，一打开看得见的就是它们；前面的行把列表撑到能滚。
        let mut lines: Vec<LogLine> = (0..30)
            .map(|n| LogLine::info(format!("第 {n} 行")).time("12:00:01"))
            .collect();
        lines[28] = LogLine::new(LogLevel::Warn, "倒数第二行")
            .label("警告")
            .time("12:00:00");
        lines[29] = LogLine::new(LogLevel::Info, "最后一行")
            .label("info")
            .time("12:00:01");
        let count = lines.len();
        let lines = Rc::new(lines);
        LogConsole::new(p, "log")
            .rows(count)
            .line(move |ix| lines[ix].clone())
            .back_to_latest("Back to latest")
            .font_family("Courier New")
    }
}

/// 占满外层给的地方：弹性容器里是剩下的那一块，定高的容器里是整个容器。
#[test]
fn it_fills_the_space_it_is_given() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    // 窗口 400×240，四周留 16。
    let wanted = size(px(368.0), px(208.0));
    for (flex, what) in [(true, "弹性容器"), (false, "定高的普通容器")] {
        let f = open(&mut cx, flex, |state| {
            *state.lines.borrow_mut() = many(3);
        });
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            assert_eq!(window.find("log").bounds().size, wanted, "外层是{what}");
            // 外框一圈 1 像素的边，滚动区是边里头的全部。
            assert_eq!(
                window.find("log-list").bounds().size,
                size(px(366.0), px(206.0)),
                "滚动区占满边里头"
            );
        });
    }
}
