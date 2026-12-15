use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::breadcrumb::BreadcrumbItem;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, ClickEvent, Context, ElementId, Entity,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Rgba, SharedString,
    Styled as _, TestAppContext, TestSupportExt as _, Window, div, point, px, rgb, size,
};

use super::*;
use crate::RecordEmpty;
use crate::palette::{Palette, test_palette};
use crate::select_field;

fn hex(c: Rgba) -> u32 {
    let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (channel(c.r) << 16) | (channel(c.g) << 8) | channel(c.b)
}

/// 窗口里画的文字，按带 id 的那个元素找：它自己或者它的祖先里有这个 id 的。取最新一帧的那条
/// （测试窗口没有 Root，上一帧的快照不会清）。
fn text_in(window: &Window, id: &str) -> Option<String> {
    let id = ElementId::Name(id.into());
    gpui_kit::base::test_support::texts(window)
        .into_iter()
        .rev()
        .find(|text| text.path().contains(&id))
        .map(|text| text.text().to_string())
}

fn close(a: impl Into<f32>, b: impl Into<f32>) -> bool {
    (a.into() - b.into()).abs() <= 0.5
}

// ---------------------------------------------------------------- 状态标签

const LONG: &str = "这是一个特别长的状态名字，用来标签里放不下的时候怎么样";

/// 五种的样子各不相同，深浅两套调色板下都是；同名的写法对得上五种。
#[test]
fn the_five_severities_look_different_in_both_themes() {
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        let looks: Vec<_> = Severity::all()
            .into_iter()
            .map(|severity| {
                let (text, bg) = StatusTag::new(p, "x").severity(severity).colors();
                (severity, hex(text), hex(bg))
            })
            .collect();
        for (ix, (a, text_a, bg_a)) in looks.iter().enumerate() {
            for (b, text_b, bg_b) in &looks[ix + 1..] {
                assert_ne!(text_a, text_b, "{which}：{a:?} 和 {b:?} 的字色要分得开");
                assert_ne!(bg_a, bg_b, "{which}：{a:?} 和 {b:?} 的底色要分得开");
            }
        }
        for (tag, severity) in [
            (StatusTag::new(p, "x").neutral(), Severity::Neutral),
            (StatusTag::new(p, "x").info(), Severity::Info),
            (StatusTag::new(p, "x").ok(), Severity::Ok),
            (StatusTag::new(p, "x").warn(), Severity::Warn),
            (StatusTag::new(p, "x").danger(), Severity::Danger),
        ] {
            let (text, bg) = StatusTag::new(p, "x").severity(severity).colors();
            assert_eq!(tag.colors(), (text, bg), "{which}：同名的写法对得上");
        }
        // 底色是状态色掺淡的，字色是调过对比度的状态色：透明度都还是各自的。
        let (text, bg) = StatusTag::new(p, "x").ok().colors();
        assert_eq!((hex(bg), bg.a), (hex(p.ok), 0.16));
        assert_eq!(text.a, 1.0);
    }
}

/// 深浅两套调色板下，五种的字对自己底色的对比度都不低于 4.5；自己给颜色的也一样。
/// 参考色板里本来就不够的那几个（浅色的绿、橙，深色的强调色、红）确实被调过了。
#[test]
fn text_on_its_own_tint_reads_at_least_4_5_in_both_themes() {
    let light = test_palette(false);
    let deep = test_palette(true);
    let short = [
        (false, light.ok),
        (false, light.warn),
        (false, light.danger),
        (false, light.accent_bg),
        (true, deep.accent_bg),
        (true, deep.danger),
    ];
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        let tags = Severity::all().into_iter().map(|severity| {
            let tag = StatusTag::new(p, "x").severity(severity);
            (format!("{severity:?}"), tag.colors(), severity.color(p))
        });
        for (what, (text, bg), raw) in tags {
            let flat = Palette::over(bg, p.panel_bg);
            let ratio = Palette::contrast(text, flat);
            assert!(ratio >= 4.5, "{which}的{what}：字对底色只有 {ratio:.2}");
            let was_short = short.contains(&(dark, raw));
            assert_eq!(
                hex(text) != hex(raw),
                was_short,
                "{which}的{what}：{}",
                match was_short {
                    true => "本来不够 4.5，字色该被调过",
                    false => "本来就够，字色不该动",
                }
            );
        }
        // 自己给颜色的也一样够。
        for color in [
            rgb(0x6b7280),
            rgb(0xffffff),
            rgb(0x000000),
            rgb(0xff00ff),
            rgb(0x7c3aed),
        ] {
            let (text, bg) = StatusTag::new(p, "x").color(color).colors();
            let ratio = Palette::contrast(text, Palette::over(bg, p.panel_bg));
            assert!(
                ratio >= 4.5,
                "{which}的自定颜色 {:06x}：{ratio:.2}",
                hex(color)
            );
        }
    }
}

/// 实底的小牌：底是状态色的实色，字对它的对比度深浅两套调色板下都不低于 4.5——五种的、自己给颜色的都是。
/// 字是黑白里对底色对比度高的那个，本来不够 4.5 的才再调；`.solid()` 写在颜色前头还是后头都一样。
#[test]
fn a_solid_tag_reads_at_least_4_5_on_its_own_colour_in_both_themes() {
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        let severities = Severity::all().into_iter().map(|severity| {
            (
                format!("{severity:?}"),
                StatusTag::new(p, "x").severity(severity).solid().colors(),
                severity.color(p),
            )
        });
        let own = [
            rgb(0x6b7280),
            rgb(0xffffff),
            rgb(0x000000),
            rgb(0xff00ff),
            rgb(0x7c3aed),
            rgb(0x767676),
        ]
        .into_iter()
        .map(|color| {
            (
                format!("自定的 {:06x}", hex(color)),
                StatusTag::new(p, "x").color(color).solid().colors(),
                color,
            )
        });
        for (what, (text, bg), raw) in severities.chain(own) {
            // 底就是这种状态的实色，不透明。
            assert_eq!(bg, Rgba { a: 1.0, ..raw }, "{which}的{what}：底色");
            let ratio = Palette::contrast(text, bg);
            assert!(ratio >= 4.5, "{which}的{what}：字对底色只有 {ratio:.2}");
            // 字是黑白里对底色对比度高的那个；够 4.5 就原样用，不够才往远处调。
            let best = match Palette::contrast(rgb(0xffffff), bg)
                >= Palette::contrast(rgb(0x000000), bg)
            {
                true => rgb(0xffffff),
                false => rgb(0x000000),
            };
            assert_eq!(
                hex(text),
                hex(Palette::ensure_contrast(best, bg, 4.5)),
                "{which}的{what}：从黑白里挑，不够再调"
            );
            // 淡底的小牌底是同一个颜色掺淡的，实底的是不掺的。
            let (_, tinted) = super::status::status_colors(p, raw);
            assert_eq!(
                (hex(tinted), tinted.a),
                (hex(bg), 0.16),
                "{which}的{what}：淡底是同一个颜色掺到 16%"
            );
        }
        // 顺序随便，换颜色之后还是实底；圆点用的是字色。
        assert_eq!(
            StatusTag::new(p, "x").solid().danger().colors(),
            StatusTag::new(p, "x").danger().solid().colors()
        );
        assert_eq!(
            StatusTag::new(p, "x").solid().ok().color(p.warn).colors(),
            StatusTag::new(p, "x").color(p.warn).solid().colors()
        );
        assert_eq!(
            StatusTag::new(p, "x").ok().dot().solid().colors(),
            StatusTag::new(p, "x").ok().solid().colors(),
            "带不带圆点，颜色一样"
        );
    }
}

/// 带圆点的：圆点在字前面，和字一个颜色；字在底色块里上下居中。
#[test]
fn a_dot_sits_before_the_text_and_the_text_stays_centred() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(400.0), px(120.0)), |_, _| Tags {
        slots: vec![Slot::Dot, Slot::Plain],
        stacked: false,
        crossed: Rc::new(Cell::new(0)),
    });
    let window: AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (tag, plain) = (window.find("tag").bounds(), window.find("plain").bounds());
        let (dot, text) = (
            window.find("tag-dot").bounds(),
            window.find("tag-text").bounds(),
        );
        assert!(dot.right() <= text.left(), "圆点在字前面");
        assert_eq!(dot.size.width, px(6.0));
        assert_eq!(dot.size.height, px(6.0));
        assert!(close(dot.center().y, tag.center().y), "圆点上下居中");
        assert_eq!(tag.size.height, px(20.0));
        assert!(
            tag.size.width > plain.size.width,
            "带圆点的比不带的宽：{} vs {}",
            tag.size.width,
            plain.size.width
        );
        assert!(window.try_find("plain-dot").is_none(), "不带的没有圆点");
        assert_eq!(text_in(window, "tag-text").as_deref(), Some("待付款"));
        // 字画出来的位置在底色块的正中。
        let ink = painted(window, "tag-text");
        assert!(close(ink.center().y, tag.center().y));
        assert!(ink.left() >= tag.left());
        assert!(ink.right() <= tag.right());
    })
    .expect("渲染标签");
}

/// 画出来的那段文字的位置：按带着 id 的那个元素找。
fn painted(window: &Window, id: &str) -> gpui_kit::Bounds<gpui_kit::Pixels> {
    let name = ElementId::Name(id.into());
    gpui_kit::base::test_support::texts(window)
        .into_iter()
        .rev()
        .find(|text| text.path().contains(&name))
        .unwrap_or_else(|| panic!("没画出 {id} 里的文字"))
        .bounds()
}

/// 一排样例里的哪几种，每帧照着重新画。
#[derive(Clone, Copy)]
enum Slot {
    Dot,
    Plain,
    Row,
    Block,
    Short,
    Fits,
    ChipPlain,
    ChipRemove,
    SolidShort,
    SolidLong,
}

/// 一排标签，或者一块块容器里的标签。
struct Tags {
    slots: Vec<Slot>,
    stacked: bool,
    /// 点过几回叉。
    crossed: Rc<Cell<u32>>,
}

impl Render for Tags {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = test_palette(true);
        let tags: Vec<_> = self
            .slots
            .iter()
            .copied()
            .map(|slot| match slot {
                Slot::Dot => StatusTag::new(p, "待付款")
                    .warn()
                    .dot()
                    .id("tag")
                    .into_any_element(),
                Slot::Plain => StatusTag::new(p, "待付款")
                    .warn()
                    .id("plain")
                    .into_any_element(),
                Slot::Row => div()
                    .id("row")
                    .test_support()
                    .w(px(160.0))
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(StatusTag::new(p, LONG).ok().id("row-tag"))
                    .child(
                        div()
                            .id("next")
                            .test_support()
                            .flex_shrink_0()
                            .w(px(40.0))
                            .h(px(20.0)),
                    )
                    .into_any_element(),
                Slot::Block => div()
                    .w(px(100.0))
                    .child(StatusTag::new(p, LONG).info().id("block-tag"))
                    .into_any_element(),
                Slot::Short => div()
                    .w(px(100.0))
                    .child(StatusTag::new(p, "短").info().id("short"))
                    .into_any_element(),
                Slot::Fits => div()
                    .id("fits")
                    .test_support()
                    .w(px(400.0))
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(StatusTag::new(p, "已完成").ok().id("fits-tag"))
                    .child(
                        div()
                            .id("fits-next")
                            .test_support()
                            .flex_shrink_0()
                            .w(px(40.0))
                            .h(px(20.0)),
                    )
                    .into_any_element(),
                Slot::ChipPlain => FilterChip::new(p, "plain", "状态：待付款").into_any_element(),
                Slot::ChipRemove => {
                    let crossed = Rc::clone(&self.crossed);
                    FilterChip::new(p, "removable", "状态：待付款")
                        .on_remove(move |_, _| crossed.set(crossed.get() + 1))
                        .into_any_element()
                }
                Slot::SolidShort => div()
                    .w(px(100.0))
                    .child(
                        StatusTag::new(p, "输出")
                            .solid()
                            .danger()
                            .dot()
                            .id("solid-short"),
                    )
                    .into_any_element(),
                Slot::SolidLong => div()
                    .id("solid-row")
                    .test_support()
                    .w(px(160.0))
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        StatusTag::new(p, LONG)
                            .solid()
                            .danger()
                            .dot()
                            .id("solid-long"),
                    )
                    .child(
                        div()
                            .id("solid-next")
                            .test_support()
                            .flex_shrink_0()
                            .w(px(40.0))
                            .h(px(20.0)),
                    )
                    .into_any_element(),
            })
            .collect();
        let host = div().size_full().p(px(16.0));
        match self.stacked {
            true => host.children(tags),
            false => host.flex().flex_row().gap(px(8.0)).children(tags),
        }
    }
}

/// 文字长了：标签收缩、文字省略号截断，待在底色块正中；弹性的一排里不把旁边的挤走，块容器里
/// 不撑满、也不溢出。放得下的标签在块容器里也只有文字那么大。
#[test]
fn long_text_shrinks_inside_its_block_and_never_pushes_its_neighbours() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(400.0), px(200.0)), |_, _| Tags {
        slots: vec![Slot::Row, Slot::Block, Slot::Short, Slot::Fits],
        stacked: true,
        crossed: Rc::new(Cell::new(0)),
    });
    let window: AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (row, tag, next) = (
            window.find("row").bounds(),
            window.find("row-tag").bounds(),
            window.find("next").bounds(),
        );
        assert!(
            tag.right() <= next.left() - px(8.0) + px(0.5),
            "不挤走旁边的：{tag:?} {next:?}"
        );
        assert!(next.right() <= row.right() + px(0.5), "旁边的还在这一排里");
        assert!(next.size.width == px(40.0), "旁边的没被压窄");
        assert_eq!(
            text_in(window, "row-tag-text").as_deref(),
            Some(LONG),
            "文字还是原文，截断只在画的时候"
        );
        let ink = painted(window, "row-tag-text");
        assert!(ink.left() >= tag.left());
        assert!(ink.right() <= tag.right() + px(0.5));
        assert!(close(ink.center().y, tag.center().y), "上下居中");
        assert_eq!(tag.size.height, px(20.0), "高度不变");

        // 块容器里：长的被裁到容器的宽度，短的不撑满。
        let (block, short) = (
            window.find("block-tag").bounds(),
            window.find("short").bounds(),
        );
        assert!(block.size.width <= px(100.0), "不出块容器：{block:?}");
        assert!(
            short.size.width < px(100.0),
            "短的只有文字那么大：{short:?}"
        );
        assert!(close(short.left(), block.left()), "都靠容器的左边");
        let ink = painted(window, "short-text");
        assert!(close(ink.center().x, short.center().x), "短的：字在正中");

        // 放得下的时候什么都和原来一样。
        let (fits, tag, next) = (
            window.find("fits").bounds(),
            window.find("fits-tag").bounds(),
            window.find("fits-next").bounds(),
        );
        assert_eq!(text_in(window, "fits-tag-text").as_deref(), Some("已完成"));
        assert!(close(tag.left(), fits.left()), "放得下时还是靠左");
        assert!(
            close(next.left() - tag.right(), 8.0_f32),
            "和旁边的隔着间距"
        );
        assert!(next.right() <= fits.right(), "旁边的还在这一排里");
    })
    .expect("渲染标签");
}

/// 实底的小牌样子和淡底的一样：一样高，圆点在字前面，字待在底色块正中；文字长了照样截断、不挤走旁边的。
#[test]
fn a_solid_tag_keeps_the_shape_of_a_tinted_one() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(400.0), px(120.0)), |_, _| Tags {
        slots: vec![Slot::SolidShort, Slot::SolidLong],
        stacked: true,
        crossed: Rc::new(Cell::new(0)),
    });
    let window: AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (tag, dot) = (
            window.find("solid-short").bounds(),
            window.find("solid-short-dot").bounds(),
        );
        let text = painted(window, "solid-short-text");
        assert_eq!(tag.size.height, px(20.0), "和淡底的一样高");
        assert!(dot.right() <= text.left(), "圆点在字前面：{dot:?} {text:?}");
        assert_eq!(dot.size, size(px(6.0), px(6.0)));
        assert!(
            close(pxs(dot.center().y), pxs(tag.center().y))
                && close(pxs(text.center().y), pxs(tag.center().y)),
            "圆点和字都待在底色块正中：{dot:?} {text:?} {tag:?}"
        );
        assert_eq!(text_in(window, "solid-short-text").as_deref(), Some("输出"));

        // 长文字：截断，不挤走旁边的，高度不变。
        let (row, tag, next) = (
            window.find("solid-row").bounds(),
            window.find("solid-long").bounds(),
            window.find("solid-next").bounds(),
        );
        assert!(
            tag.right() <= next.left() - px(8.0) + px(0.5),
            "不挤走旁边的：{tag:?} {next:?}"
        );
        assert!(next.right() <= row.right() + px(0.5), "旁边的还在这一排里");
        assert!(next.size.width == px(40.0), "旁边的没被压窄");
        assert_eq!(tag.size.height, px(20.0), "高度不变");
        let ink = painted(window, "solid-long-text");
        assert!(
            ink.left() >= tag.left() && ink.right() <= tag.right() + px(0.5),
            "字待在底色块里：{ink:?} {tag:?}"
        );
        assert!(close(pxs(ink.center().y), pxs(tag.center().y)), "上下居中");
        assert_eq!(
            text_in(window, "solid-long-text").as_deref(),
            Some(LONG),
            "文字还是原文，截断只在画的时候"
        );
    })
    .expect("渲染标签");
}

// ---------------------------------------------------------------- 筛选条

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Unpaid,
    Shipped,
    Done,
}

impl Status {
    fn name(self) -> &'static str {
        match self {
            Self::Unpaid => "待付款",
            Self::Shipped => "已发货",
            Self::Done => "已完成",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Event {
    Search(String),
    Picked(Option<Status>),
    Clear(usize),
    Reset,
}

/// 应用一方的状态：筛选条每帧照着它画，回调往它里面写。
#[derive(Default)]
struct State {
    query: RefCell<String>,
    status: Cell<Option<Status>>,
    range: Cell<Option<&'static str>>,
    events: RefCell<Vec<Event>>,
}

struct Host {
    state: Rc<State>,
    /// 筛选条限定的宽度；`None` 是占满窗口。
    width: Option<f32>,
    /// 摆几个筛选项。
    filters: usize,
}

fn note(state: &Rc<State>, event: Event, cx: &mut Context<Host>) {
    state.events.borrow_mut().push(event);
    cx.notify();
}

impl Host {
    fn bar(&self, cx: &mut Context<Self>) -> FilterBar {
        let p = test_palette(true);
        let state = Rc::clone(&self.state);
        let view = cx.entity();
        let bar = FilterBar::new(p, "bar")
            .search(
                "搜索",
                "订单号或客户",
                state.query.borrow().clone(),
                {
                    let view = view.clone();
                    move |text: SharedString, _, cx| {
                        let text = text.to_string();
                        view.update(cx, |host, cx| {
                            host.state.query.replace(text.clone());
                            note(&host.state, Event::Search(text), cx);
                        })
                    }
                },
            )
            .filter(
                "状态",
                select_field(
                    p,
                    "status",
                    "",
                    vec![
                        (None, "全部状态".into()),
                        (Some(Status::Unpaid), "待付款".into()),
                        (Some(Status::Shipped), "已发货".into()),
                        (Some(Status::Done), "已完成".into()),
                    ],
                    Some(state.status.get()),
                    {
                        let view = view.clone();
                        move |picked: Option<Status>, _, cx| {
                            view.update(cx, |host, cx| {
                                host.state.status.set(picked);
                                note(&host.state, Event::Picked(picked), cx);
                            })
                        }
                    },
                )
                .bare(),
                state.status.get().map(Status::name),
                {
                    let view = view.clone();
                    move |_, cx| {
                        view.update(cx, |host, cx| {
                            host.state.status.set(None);
                            note(&host.state, Event::Clear(0), cx);
                        })
                    }
                },
            );
        let bar = if self.filters > 1 {
            bar.filter(
                "时间",
                div().id("range-control").test_support(),
                state.range.get(),
                {
                    let view = view.clone();
                    move |_, cx| {
                        view.update(cx, |host, cx| {
                            host.state.range.set(None);
                            note(&host.state, Event::Clear(1), cx);
                        })
                    }
                },
            )
        } else {
            bar
        };
        bar.actions([
            Button::new("refresh")
                .small()
                .outline()
                .label("刷新")
                .on_click(|_, _, _| {}),
            Button::new("new")
                .small()
                .primary()
                .label("新建订单")
                .on_click(|_, _, _| {}),
        ])
        .on_reset("清空筛选", {
            let view = view.clone();
            move |_, cx| {
                view.update(cx, |host, cx| {
                    host.state.query.replace(String::new());
                    host.state.status.set(None);
                    host.state.range.set(None);
                    note(&host.state, Event::Reset, cx);
                })
            }
        })
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = self.bar(cx);
        let bar = match self.width {
            Some(width) => div()
                .w(px(width))
                .flex()
                .flex_col()
                .child(bar)
                .into_any_element(),
            None => bar.into_any_element(),
        };
        div()
            .size_full()
            .p(px(16.0))
            .flex()
            .flex_col()
            .child(bar)
            .child(div().id("below").test_support().h(px(10.0)).w_full())
    }
}

struct Fixture {
    window: AnyWindowHandle,
    host: Entity<Host>,
}

fn open(
    cx: &mut TestAppContext,
    width: Option<f32>,
    filters: usize,
    tune: impl FnOnce(&mut State),
) -> Fixture {
    open_at(cx, 640.0, width, filters, tune)
}

fn open_at(
    cx: &mut TestAppContext,
    window_width: f32,
    width: Option<f32>,
    filters: usize,
    tune: impl FnOnce(&mut State),
) -> Fixture {
    let mut state = State::default();
    tune(&mut state);
    let state = Rc::new(state);
    let window = cx.open_window(size(px(window_width), px(240.0)), move |_, _| Host {
        state,
        width,
        filters,
    });
    let host = window.root(cx).expect("根视图");
    Fixture {
        window: window.into(),
        host,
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

fn events(f: &Fixture, cx: &mut TestAppContext) -> Vec<Event> {
    f.host
        .read_with(cx, |host, _| host.state.events.borrow().clone())
}

fn redraw(cx: &mut TestAppContext, f: &Fixture) {
    f.host.update(cx, |_, cx| cx.notify());
    with(cx, f, frames);
}

fn right(edge: impl Into<f32>, of: impl Into<f32>) -> bool {
    (edge.into() - of.into()).abs() <= 0.5
}

fn pxs(value: gpui_kit::Pixels) -> f32 {
    f32::from(value)
}

/// 每敲一个字报一次；条件条跟着搜索词出来，写的是「搜索：词」。
#[test]
fn typing_in_the_search_reports_each_change_and_shows_a_chip() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, None, 2, |_| {});
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(
            window.try_find("bar-chip-search").is_none(),
            "没词就没这一条"
        );
        window.click("bar-search-input", cx);
        frames(window, cx);
        window.input("云岫", cx);
        frames(window, cx);
        assert_eq!(
            window.find("bar-search-input").value(),
            Some("云岫"),
            "框里是敲进去的"
        );
    });
    let last = events(&f, &mut cx).last().cloned();
    assert_eq!(last, Some(Event::Search("云岫".into())));
    let count = events(&f, &mut cx).len();
    assert!(count >= 2, "每敲一个字报一次，报了 {count} 次");
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert_eq!(
            text_in(window, "bar-chip-search-text").as_deref(),
            Some("搜索：云岫")
        );
        assert!(
            window.try_find("bar-reset").is_some(),
            "有条件就有「清空筛选」"
        );
    });
}

/// 应用从外面把搜索词换掉，框跟着换；框里自己的那枚叉把词清空、报给应用，条件条收回去。
#[test]
fn the_search_box_follows_the_app_and_its_own_cross_clears_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, None, 2, |state| {
        state.query.replace("云岫".into());
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(window.find("bar-search-input").value(), Some("云岫"));
    });
    // 应用从外面写回去一个词：框里跟着出现。
    f.host.update(&mut cx, |host, _| {
        host.state.query.replace("南屿".into());
    });
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        assert_eq!(window.find("bar-search-input").value(), Some("南屿"));
        assert_eq!(
            text_in(window, "bar-chip-search-text").as_deref(),
            Some("搜索：南屿")
        );
        // 框里 kit 自带的清空按钮。
        window.within("bar-search-input").click("clean", cx);
        frames(window, cx);
        assert_eq!(window.find("bar-search-input").value(), Some(""));
    });
    assert_eq!(
        events(&f, &mut cx).last(),
        Some(&Event::Search(String::new())),
        "清空也报一次"
    );
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        assert!(
            window.try_find("bar-chip-search").is_none(),
            "词没了，条也没了"
        );
        assert!(
            window.try_find("bar-chips").is_none(),
            "没有别的条件，整行收回去"
        );
        // 清空之后焦点还在框里，接着敲字照常报。
        window.input("甲", cx);
        frames(window, cx);
        assert_eq!(window.find("bar-search-input").value(), Some("甲"));
    });
    assert_eq!(
        events(&f, &mut cx).last(),
        Some(&Event::Search("甲".into()))
    );
}

/// 条件条的条数和文字跟着值走；点哪一条的叉就清哪一项，「清空筛选」把全部清掉，都是经应用的手。
#[test]
fn chips_follow_the_values_and_each_cross_reaches_its_own_filter() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, None, 2, |state| {
        state.query.replace("云岫".into());
        state.status.set(Some(Status::Unpaid));
        state.range.set(Some("本月"));
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(window.try_find("bar-chips").is_some());
        for (id, text) in [
            ("bar-chip-search-text", "搜索：云岫"),
            ("bar-chip-0-text", "状态：待付款"),
            ("bar-chip-1-text", "时间：本月"),
        ] {
            assert_eq!(text_in(window, id).as_deref(), Some(text), "{id}");
        }
        // 点搜索那一条的叉：框还带着焦点，也要当场清掉。
        window.click("bar-search-input", cx);
        frames(window, cx);
        window.click("bar-chip-search-remove", cx);
        frames(window, cx);
        assert_eq!(window.find("bar-search-input").value(), Some(""));
        assert!(window.try_find("bar-chip-search").is_none(), "这一条收回去");
        assert!(window.try_find("bar-chip-0").is_some(), "别的还在");
        // 点状态的叉：只清状态。
        window.click("bar-chip-0-remove", cx);
        frames(window, cx);
        assert!(window.try_find("bar-chip-0").is_none());
        assert!(window.try_find("bar-chip-1").is_some());
    });
    assert_eq!(
        events(&f, &mut cx),
        [Event::Search(String::new()), Event::Clear(0),]
    );
    with(&mut cx, &f, |window, cx| {
        // 最后一条的叉：条全没了，整行连「清空筛选」一起收回去。
        window.click("bar-chip-1-remove", cx);
        frames(window, cx);
        assert!(window.try_find("bar-chips").is_none());
        assert!(window.try_find("bar-reset").is_none());
    });
    assert_eq!(events(&f, &mut cx).last(), Some(&Event::Clear(1)));

    // 再来一轮，这回点「清空筛选」。
    f.host.update(&mut cx, |host, _| {
        host.state.query.replace("云岫".into());
        host.state.status.set(Some(Status::Done));
    });
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(
            text_in(window, "bar-chip-0-text").as_deref(),
            Some("状态：已完成"),
            "换了值，条上的字跟着换"
        );
        window.click("bar-reset", cx);
        frames(window, cx);
        assert_eq!(
            window.find("bar-search-input").value(),
            Some(""),
            "搜索框一起清掉"
        );
        assert!(window.try_find("bar-chips").is_none());
    });
    assert_eq!(events(&f, &mut cx).last(), Some(&Event::Reset));
    let state = f.host.read_with(&cx, |host, _| {
        (host.state.query.clone(), host.state.status.get())
    });
    assert_eq!(state.0.borrow().as_str(), "", "应用那边真的清掉了");
    assert_eq!(state.1, None);
}

/// 没有条件就不画条件条；空字符串的值也算没选。
#[test]
fn no_conditions_draw_no_chip_row() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, None, 2, |state| {
        state.query.replace("  ".into());
        state.range.set(Some(""));
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(
            window.try_find("bar-chips").is_none(),
            "只有空格的搜索词、空的值都不算条件"
        );
        assert!(window.try_find("bar-reset").is_none());
    });
    assert!(events(&f, &mut cx).is_empty());
}

/// 从下拉里选一项，报给应用；应用把值传回来，条件条跟着出。
#[test]
fn picking_from_the_select_reports_the_new_value() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, None, 2, |_| {});
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert_eq!(
            window.find("bar-filter-0").bounds().size.width,
            px(132.0),
            "下拉至少 132 宽"
        );
        window.within("bar-filter-0").click("input", cx);
        frames(window, cx);
        // 菜单项是 kit 列表自己的 id：list-item- 加上它的 IndexPath。
        window.click(
            format!("list-item-{}", gpui_kit::component::IndexPath::new(2)),
            cx,
        );
        frames(window, cx);
    });
    assert_eq!(events(&f, &mut cx), [Event::Picked(Some(Status::Shipped))]);
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert_eq!(
            text_in(window, "bar-chip-0-text").as_deref(),
            Some("状态：已发货")
        );
    });
}

/// 宽的时候都在一行：余下的宽度搜索框分到一部分（最宽 320），按钮贴着右沿，和输入框一样高。
#[test]
fn a_wide_bar_keeps_everything_on_one_line_with_the_actions_on_the_right() {
    for (window_width, capped) in [(640.0, false), (1000.0, true)] {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        let f = open_at(&mut cx, window_width, None, 2, |_| {});
        with(&mut cx, &f, |window, cx| {
            frames(window, cx);
            let bar = window.find("bar").bounds();
            let (search, filter, last, refresh, new) = (
                window.find("bar-search").bounds(),
                window.find("bar-filter-0").bounds(),
                window.find("bar-filter-1").bounds(),
                window.find("refresh").bounds(),
                window.find("new").bounds(),
            );
            assert_eq!(bar.size.height, px(24.0), "只有一行");
            assert!(close(search.center().y, refresh.center().y), "都在一行");
            assert!(refresh.left() > last.right(), "操作按钮在筛选项后面");
            assert_eq!(pxs(filter.size.width), 132.0);
            for (what, height) in [
                ("搜索框", search.size.height),
                ("筛选项", filter.size.height),
                ("刷新", refresh.size.height),
                ("新建", new.size.height),
            ] {
                assert_eq!(height, px(24.0), "{what}和输入框一样高");
            }
            assert!(
                right(new.right(), bar.right()),
                "操作按钮贴着右边：{new:?} vs {bar:?}"
            );
            if capped {
                assert_eq!(
                    pxs(search.size.width),
                    320.0,
                    "窗口 {window_width} 宽：搜索框长到最宽"
                );
            } else {
                assert!(
                    pxs(search.size.width) > 120.0 && pxs(search.size.width) < 320.0,
                    "窗口 {window_width} 宽：余下的宽度搜索框分到一部分，{}",
                    search.size.width
                );
            }
            // 条件条那一行画在工具栏下面，不出界。
            let below = window.find("below").bounds();
            assert!(below.top() >= bar.bottom());
        });
    }
}

/// 两个方块不挨着、不压着。
fn apart(a: gpui_kit::Bounds<gpui_kit::Pixels>, b: gpui_kit::Bounds<gpui_kit::Pixels>) -> bool {
    a.right() <= b.left() + px(0.5)
        || b.right() <= a.left() + px(0.5)
        || a.bottom() <= b.top() + px(0.5)
        || b.bottom() <= a.top() + px(0.5)
}

/// 窄的时候换行：搜索框先收缩到最窄，筛选项不缩，放不下的整组换到下一行；什么都不出界、不重叠。
#[test]
fn a_narrow_bar_wraps_instead_of_overflowing() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    // 窗口 640 宽，四周留 16：筛选条限成 340 宽。
    let f = open(&mut cx, Some(340.0), 1, |state| {
        state.status.set(Some(Status::Unpaid))
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        let bar = window.find("bar").bounds();
        let (search, filter, refresh, new, chips, reset, chip) = (
            window.find("bar-search").bounds(),
            window.find("bar-filter-0").bounds(),
            window.find("refresh").bounds(),
            window.find("new").bounds(),
            window.find("bar-chips").bounds(),
            window.find("bar-reset").bounds(),
            window.find("bar-chip-0").bounds(),
        );
        assert_eq!(pxs(bar.size.width), 340.0);
        assert!(
            close(search.center().y, filter.center().y),
            "搜索框和筛选项还在第一行"
        );
        assert!(
            pxs(search.size.width) < 240.0 && pxs(search.size.width) >= 120.0,
            "搜索框不比 240 宽：{:?}",
            search
        );
        assert!(refresh.top() >= search.bottom(), "操作按钮换到下一行");
        assert!(
            right(new.right(), bar.right()),
            "换下去还是靠右：{new:?} vs {bar:?}"
        );
        assert_eq!(pxs(filter.size.width), 132.0, "筛选项不缩");
        for (what, bounds) in [
            ("搜索框", search),
            ("筛选项", filter),
            ("刷新", refresh),
            ("新建", new),
            ("条件条那一行", chips),
            ("清空筛选", reset),
            ("条件条", chip),
        ] {
            assert!(
                bounds.right() <= bar.right() + px(0.5),
                "{what}不出界：{bounds:?}"
            );
            assert!(
                bounds.left() >= bar.left() - px(0.5),
                "{what}不出界：{bounds:?}"
            );
        }
        for (a, b) in [
            (search, filter),
            (search, refresh),
            (filter, refresh),
            (refresh, new),
            (chip, reset),
        ] {
            assert!(apart(a, b), "压在一起了：{a:?} {b:?}");
        }
        assert!(chips.top() >= refresh.bottom(), "条件条在最后");
        assert_eq!(pxs(chips.size.height), 22.0, "条件条放得下，就一行");
    });
    // 再窄一点：筛选项也换下去，和操作按钮同一行。
    let f = open(&mut cx, Some(240.0), 1, |_| {});
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        let bar = window.find("bar").bounds();
        let (search, filter, refresh, new) = (
            window.find("bar-search").bounds(),
            window.find("bar-filter-0").bounds(),
            window.find("refresh").bounds(),
            window.find("new").bounds(),
        );
        assert!(
            search.bottom() <= filter.top() + px(0.5),
            "放不下的筛选项换到下一行"
        );
        assert!(apart(filter, refresh), "筛选项和操作按钮不压着");
        assert!(right(new.right(), bar.right()));
        for (what, bounds) in [
            ("搜索框", search),
            ("筛选项", filter),
            ("刷新", refresh),
            ("新建", new),
        ] {
            assert!(
                bounds.right() <= bar.right() + px(0.5),
                "{what}不出界：{bounds:?}"
            );
        }
    });
}

/// 单独拿一枚条件条用：不给回调就没有叉；给了，点叉调它。
#[test]
fn a_chip_on_its_own_crosses_only_when_asked() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(400.0), px(120.0)), |_, _| Tags {
        slots: vec![Slot::ChipPlain, Slot::ChipRemove],
        stacked: false,
        crossed: Rc::new(Cell::new(0)),
    });
    let crossed = window.root(&mut cx).expect("根视图");
    let window: AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        assert_eq!(
            text_in(window, "plain-text").as_deref(),
            Some("状态：待付款")
        );
        assert!(
            window.try_find("plain-remove").is_none(),
            "没给回调就没有叉"
        );
        assert!(window.try_find("removable-remove").is_some());
        let (plain, removable) = (
            window.find("plain").bounds(),
            window.find("removable").bounds(),
        );
        assert!(removable.size.width > plain.size.width, "有叉的宽一点");
        assert_eq!(removable.size.height, plain.size.height);
        assert_eq!(removable.size.height, px(22.0));
        assert!(
            text_in(window, "removable-text")
                .as_deref()
                .is_some_and(|text| !text.contains('…')),
            "放得下的字不截断"
        );
        window.click("removable-remove", cx);
        frames(window, cx);
    })
    .expect("渲染条件条");
    assert_eq!(
        crossed.read_with(&cx, |tags, _| tags.crossed.get()),
        1,
        "点叉调它"
    );
}

// ---------------------------------------------------------------- 页头

/// 点面包屑那一行里从左数第 `x` 像素的地方。面包屑的一项是 gpui-kit 自己的元素，登记不出来，
/// 它上面的字也不记，只能按位置点：第一项贴着行的左边，最后一项在「销售」和一枚箭头之后。
fn click_crumb_at(window: &mut Window, scope: &'static str, x: f32, cx: &mut App) {
    let row = window.find(scope).bounds();
    window.click_at(scope, point(px(x), row.size.height / 2.0), cx);
}

/// 宽的时候放得下、限成 300 宽就放不下的标题。
const LONG_TITLE: &str =
    "新疆维吾尔自治区伊犁哈萨克自治州霍尔果斯市经济开发区天山雪莲国际贸易物流仓储有限公司";

#[derive(Default)]
struct HeaderState {
    /// 点过面包屑的「销售」几回。
    sales: Cell<u32>,
    /// 点过面包屑的「订单明细」几回（只有点得动的那一版才会计数）。
    orders: Cell<u32>,
    /// 点过操作按钮几回。
    actions: Cell<u32>,
}

#[derive(Clone, Copy, PartialEq)]
enum HeaderSlot {
    /// 带全了的页头，占满窗口；面包屑两项都点得。
    Full,
    /// 同上，面包屑最后一项是点不动的当前页。
    Inert,
    /// 只有标题的页头，给了 id：没有面包屑、说明。
    Plain,
    /// 长标题、状态标签、两个按钮，不给 id，占满窗口。
    LongWide,
    /// 同上，限成 300 宽。
    LongNarrow,
    /// 只有标题、不给 id 的页头。
    Bare,
}

struct Headers {
    state: Rc<HeaderState>,
    slots: Vec<HeaderSlot>,
}

/// 面包屑最后一项点不点得。
#[derive(Clone, Copy, PartialEq)]
enum Last {
    Clickable,
    Inert,
}

impl Headers {
    /// 页头的操作按钮：点了记一笔。
    fn buttons(&self, cx: &Context<Self>, id: &'static str) -> Vec<AnyElement> {
        let view = cx.entity();
        let count = move |_: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.state.actions.set(this.state.actions.get() + 1);
                cx.notify();
            })
        };
        vec![
            Button::new(format!("{id}-refresh"))
                .small()
                .outline()
                .label("刷新")
                .on_click({
                    let count = count.clone();
                    move |_, window, cx| count(window, cx)
                })
                .into_any_element(),
            Button::new(format!("{id}-new"))
                .small()
                .primary()
                .label("新建订单")
                .on_click({
                    let count = count.clone();
                    move |_, window, cx| count(window, cx)
                })
                .into_any_element(),
        ]
    }

    /// 同一个页头：面包屑、标题、状态标签、说明、两个按钮。`last` 决定面包屑最后一项点不点得。
    fn header(&self, cx: &Context<Self>, id: &'static str, last: Last) -> PageHeader {
        let p = test_palette(true);
        let view = cx.entity();
        let bump = |counter: fn(&HeaderState)| {
            let view = view.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| {
                    counter(&this.state);
                    cx.notify();
                })
            }
        };
        let last = match last {
            Last::Clickable => BreadcrumbItem::new("订单明细")
                .on_click(bump(|state| state.orders.set(state.orders.get() + 1))),
            Last::Inert => BreadcrumbItem::new("订单明细"),
        };
        PageHeader::new(p, "订单")
            .id(id)
            .crumb(
                BreadcrumbItem::new("销售")
                    .on_click(bump(|state| state.sales.set(state.sales.get() + 1))),
            )
            .crumb(last)
            .status(
                StatusTag::new(p, "进行中")
                    .warn()
                    .dot()
                    .id(format!("{id}-tag")),
            )
            .description("一共 57 张，待付款 12 张")
            .actions(self.buttons(cx, id))
    }

    /// 长标题、状态标签、两个按钮的页头：给了 `id` 才登记得上。
    fn long_header(&self, cx: &Context<Self>, id: Option<&'static str>) -> PageHeader {
        let p = test_palette(true);
        let buttons = self.buttons(cx, id.unwrap_or("long"));
        let tag = StatusTag::new(p, "进行中").warn().dot();
        let mut header = PageHeader::new(p, LONG_TITLE);
        if let Some(id) = id {
            header = header.id(id);
        }
        header
            .status(match id {
                Some(id) => tag.id(format!("{id}-tag")),
                None => tag,
            })
            .actions(buttons)
    }
}

impl Render for Headers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = test_palette(true);
        let in_box = |id: &'static str, header: PageHeader| {
            div()
                .id(id)
                .test_support()
                .w(px(300.0))
                .flex()
                .flex_col()
                .child(header)
                .into_any_element()
        };
        let headers: Vec<_> = self
            .slots
            .iter()
            .copied()
            .map(|slot| match slot {
                HeaderSlot::Full => self.header(cx, "full", Last::Clickable).into_any_element(),
                HeaderSlot::Inert => self.header(cx, "inert", Last::Inert).into_any_element(),
                HeaderSlot::Plain => PageHeader::new(p, "订单").id("plain").into_any_element(),
                HeaderSlot::LongWide => self.long_header(cx, Some("wide")).into_any_element(),
                HeaderSlot::LongNarrow => in_box("long-box", self.long_header(cx, Some("long"))),
                HeaderSlot::Bare => PageHeader::new(p, "只要标题").into_any_element(),
            })
            .collect();
        div()
            .size_full()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(headers)
    }
}

fn open_headers(
    cx: &mut TestAppContext,
    slots: &[HeaderSlot],
) -> (AnyWindowHandle, Entity<Headers>) {
    let window = cx.open_window(size(px(640.0), px(320.0)), |_, _| Headers {
        state: Rc::new(HeaderState::default()),
        slots: slots.to_vec(),
    });
    let host = window.root(cx).expect("根视图");
    (window.into(), host)
}

/// 三行从上到下：面包屑、标题行、说明；标题和状态标签在左，操作按钮贴着右边，都在标题行里。
/// 不给 `id` 的页头照常画，只是没有登记的 id。
#[test]
fn a_header_stacks_its_rows_and_keeps_the_actions_on_the_right() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (window, _) = open_headers(
        &mut cx,
        &[HeaderSlot::Full, HeaderSlot::Plain, HeaderSlot::Bare],
    );
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (header, crumbs, title, tag, refresh, new, description) = (
            window.find("full").bounds(),
            window.find("full-crumbs").bounds(),
            window.find("full-title").bounds(),
            window.find("full-tag").bounds(),
            window.find("full-refresh").bounds(),
            window.find("full-new").bounds(),
            window.find("full-description").bounds(),
        );
        assert_eq!(pxs(header.size.width), 608.0, "占满外层给的地方");
        assert!(crumbs.bottom() <= title.top(), "面包屑在标题上面");
        assert!(title.bottom() <= description.top(), "说明在标题下面");
        for (what, bounds) in [
            ("面包屑", crumbs),
            ("标题", title),
            ("状态标签", tag),
            ("刷新", refresh),
            ("新建订单", new),
            ("说明", description),
        ] {
            assert!(bounds.left() >= header.left() - px(0.5), "{what}不出界");
            assert!(bounds.right() <= header.right() + px(0.5), "{what}不出界");
        }
        // 标题、面包屑、说明都从页头的左边起。
        for (what, bounds) in [("面包屑", crumbs), ("标题", title), ("说明", description)] {
            assert!(
                close(bounds.left(), header.left()),
                "{what}靠左：{bounds:?}"
            );
        }
        // 状态标签在标题右边，和标题、按钮在同一行里上下居中。
        assert!(tag.left() >= title.right(), "标签在标题右边");
        assert!(
            close(tag.center().y, title.center().y),
            "标签和标题上下居中"
        );
        assert!(apart(title, tag), "标签不压着标题");
        assert!(close(refresh.center().y, title.center().y));
        assert!(close(new.center().y, title.center().y));
        assert!(refresh.left() > tag.right(), "操作按钮在标签后面");
        assert!(
            right(new.right(), header.right()),
            "操作按钮贴着页头的右边：{new:?} vs {header:?}"
        );
        assert!(apart(refresh, new));
        assert_eq!(refresh.size.height, px(24.0));
        // 文字都画出来了；面包屑那一行是一行小字的高。
        assert_eq!(text_in(window, "full-title").as_deref(), Some("订单"));
        assert_eq!(
            text_in(window, "full-description").as_deref(),
            Some("一共 57 张，待付款 12 张")
        );
        assert!(crumbs.size.height > px(0.0) && crumbs.size.height <= px(24.0));
        assert!(
            close(ink_center_y(window, "full-title"), title.center().y),
            "标题的字在它那一行里上下居中"
        );

        // 只有标题的页头：没有面包屑那一行，标题就贴着页头的顶上，底下也没有说明。
        let (plain, plain_title) = (
            window.find("plain").bounds(),
            window.find("plain-title").bounds(),
        );
        assert!(
            window.try_find("plain-crumbs").is_none(),
            "没给面包屑就没有那一行"
        );
        assert!(
            window.try_find("plain-description").is_none(),
            "没给说明就没有那一行"
        );
        assert!(close(plain_title.top(), plain.top()));
        assert!(plain.top() >= description.bottom(), "排在第一个页头下面");

        // 不给 id 的页头照常画：标题只有一行那么高，排在第二个页头下面。
        assert!(window.try_find("bare-title").is_none(), "没有登记的 id");
        let bare_ink = gpui_kit::base::test_support::texts(window)
            .into_iter()
            .rev()
            .find(|text| text.text() == "只要标题")
            .expect("不给 id 的页头也画出标题")
            .bounds();
        assert!(bare_ink.top() >= plain.bottom());
        assert!(close(bare_ink.left(), header.left()));
    })
    .expect("渲染页头");
}

/// 某个带 id 的元素里画的文字的中心 y。
fn ink_center_y(window: &Window, id: &str) -> gpui_kit::Pixels {
    painted(window, id).center().y
}

/// 标题长了截断：标题自己收缩、省略号截断，状态标签和操作按钮一点不让，按钮照旧贴着右边；
/// 放得下的时候标题就是文字那么宽。
#[test]
fn a_long_title_truncates_and_never_pushes_the_tag_or_the_actions_away() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (window, _) = open_headers(&mut cx, &[HeaderSlot::LongWide, HeaderSlot::LongNarrow]);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (wide, narrow, box_) = (
            window.find("wide").bounds(),
            window.find("long").bounds(),
            window.find("long-box").bounds(),
        );
        assert_eq!(pxs(box_.size.width), 300.0);
        assert_eq!(pxs(narrow.size.width), 300.0, "窄的页头也只有 300 宽");
        let (wide_title, narrow_title) = (
            window.find("wide-title").bounds(),
            window.find("long-title").bounds(),
        );
        let (wide_tag, narrow_tag) = (
            window.find("wide-tag").bounds(),
            window.find("long-tag").bounds(),
        );
        let (wide_new, narrow_new) = (
            window.find("wide-new").bounds(),
            window.find("long-new").bounds(),
        );
        let (wide_refresh, narrow_refresh) = (
            window.find("wide-refresh").bounds(),
            window.find("long-refresh").bounds(),
        );
        // 宽的时候放得下：标题就是文字那么宽，后面依次是标签、按钮。
        let ink = painted(window, "wide-title");
        assert!(
            close(ink.right(), wide_title.right()) && close(ink.left(), wide_title.left()),
            "放得下时标题只有文字那么大：{ink:?} {wide_title:?}"
        );
        assert!(close(wide_tag.left() - wide_title.right(), 8.0_f32));
        assert!(right(wide_new.right(), wide.right()));
        // 窄的时候：标题截短，标签、按钮一个不缩，按钮照旧贴着右边。
        assert!(
            narrow_title.size.width < wide_title.size.width / 2.0,
            "标题被截短了：{:?} vs {:?}",
            narrow_title,
            wide_title
        );
        let ink = painted(window, "long-title");
        assert!(ink.left() >= narrow_title.left() && ink.right() <= narrow_title.right() + px(0.5));
        assert!(
            text_in(window, "long-title").as_deref() == Some(LONG_TITLE),
            "文字还是原文，截断只在画的时候"
        );
        assert_eq!(narrow_tag.size, wide_tag.size, "状态标签没被压窄");
        assert_eq!(narrow_new.size, wide_new.size, "按钮没被压窄");
        assert_eq!(narrow_refresh.size, wide_refresh.size, "按钮没被压窄");
        assert!(narrow_tag.left() >= narrow_title.right(), "标签在标题后面");
        assert!(
            narrow_refresh.left() >= narrow_tag.right(),
            "按钮在标签后面"
        );
        assert!(apart(narrow_tag, narrow_refresh));
        assert!(
            right(narrow_new.right(), narrow.right()),
            "按钮贴着页头的右边：{narrow_new:?} vs {narrow:?}"
        );
        assert!(
            close(narrow_tag.center().y, narrow_title.center().y),
            "还是上下居中"
        );
    })
    .expect("渲染页头");
}

/// 面包屑给了回调的那项点得、调它的回调；没给的是点不动的当前页；操作按钮各报各的。
#[test]
fn a_clickable_crumb_reports_and_a_plain_one_is_inert() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let (window, host) = open_headers(&mut cx, &[HeaderSlot::Full, HeaderSlot::Inert]);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        // 两个页头的面包屑一模一样：第一项「销售」贴着行的左边，最后一项「订单明细」在它和一枚箭头之后。
        click_crumb_at(window, "full-crumbs", 4.0, cx);
        frames(window, cx);
        click_crumb_at(window, "full-crumbs", 65.0, cx);
        frames(window, cx);
        click_crumb_at(window, "inert-crumbs", 4.0, cx);
        frames(window, cx);
        click_crumb_at(window, "inert-crumbs", 65.0, cx);
        frames(window, cx);
        window.click("full-new", cx);
        frames(window, cx);
        window.click("full-refresh", cx);
        frames(window, cx);
    })
    .expect("渲染页头");
    host.read_with(&cx, |host, _| {
        let state = &host.state;
        assert_eq!(state.sales.get(), 2, "两个页头的「销售」都点得");
        assert_eq!(
            state.orders.get(),
            1,
            "给了回调的「订单明细」点得，没给的不调"
        );
        assert_eq!(state.actions.get(), 2, "两个按钮各报各的");
    });
}

// ---------------------------------------------------------------- 页面状态

#[derive(Clone, Copy, Debug, PartialEq)]
enum LoadEvent {
    Retry,
}

/// 一个样例里给了哪几块。
#[derive(Clone, Copy, PartialEq)]
enum Given {
    /// 四块都给。
    All,
    /// 一块都不给。
    None,
    /// 只给骨架。
    Skeleton,
}

#[derive(Clone, Copy, PartialEq)]
enum Fit {
    /// 摆在定高的卡片里。
    Fixed,
    /// 外层不定高。
    Loose,
}

type LoadSlot = (&'static str, LoadState, Given, Fit);

struct States {
    events: Rc<RefCell<Vec<LoadEvent>>>,
    slots: Vec<LoadSlot>,
}

impl States {
    fn view(&self, name: &'static str, state: LoadState, given: Given) -> StateView {
        let p = test_palette(true);
        let view = StateView::new(p, name, state);
        if given == Given::None {
            return view;
        }
        if given == Given::Skeleton {
            return view.loading(
                div()
                    .id(format!("{name}-skel"))
                    .test_support()
                    .size_full()
                    .child("骨架".test_text("骨架")),
            );
        }
        let events = Rc::clone(&self.events);
        view.empty(RecordEmpty::new(p, format!("{name}-empty"), "还没有数据"))
            .failed(
                RecordEmpty::new(p, format!("{name}-failed"), "加载失败").action("重试", {
                    move |_, _| events.borrow_mut().push(LoadEvent::Retry)
                }),
            )
            .content(
                div()
                    .id(format!("{name}-content"))
                    .test_support()
                    .size_full()
                    .child("内容".test_text("内容")),
            )
    }
}

impl Render for States {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let cards: Vec<_> = self
            .slots
            .iter()
            .map(|(name, state, given, fit)| {
                let view = self.view(name, *state, *given);
                let card = div()
                    .id(format!("{name}-card"))
                    .test_support()
                    .w(px(120.0))
                    .flex()
                    .flex_col()
                    .child(view);
                match fit {
                    Fit::Fixed => card.h(px(160.0)).into_any_element(),
                    Fit::Loose => card.into_any_element(),
                }
            })
            .collect();
        div()
            .size_full()
            .p(px(16.0))
            .flex()
            .flex_row()
            .items_start()
            .gap(px(8.0))
            .children(cards)
    }
}

fn open_states(cx: &mut TestAppContext, slots: &[LoadSlot]) -> (AnyWindowHandle, Entity<States>) {
    let window = cx.open_window(size(px(760.0), px(240.0)), |_, _| States {
        events: Rc::new(RefCell::new(Vec::new())),
        slots: slots.to_vec(),
    });
    let host = window.root(cx).expect("根视图");
    (window.into(), host)
}

/// `block` 占满 `view`。
fn fills(window: &Window, view: &'static str, block: &'static str) {
    let (view, block) = (window.find(view).bounds(), window.find(block).bounds());
    assert_eq!(
        pxs(block.size.height),
        pxs(view.size.height),
        "{block:?} 占满 {view:?}"
    );
    assert!(
        close(block.left(), view.left())
            && right(block.right(), view.right())
            && close(block.top(), view.top())
            && right(block.bottom(), view.bottom()),
        "{block:?} 占满 {view:?}"
    );
}

/// 四种各画各的：正常只有内容，加载中只有那一块（自己给的骨架在里面），没数据、出错是各自的 RecordEmpty；
/// 每一块都占满 StateView。出错那块上的「重试」点了调回调。
#[test]
fn each_state_draws_its_own_block_and_the_retry_button_reports() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let slots = [
        ("ready", LoadState::Ready, Given::All, Fit::Fixed),
        ("loading", LoadState::Loading, Given::All, Fit::Fixed),
        ("empty", LoadState::Empty, Given::All, Fit::Fixed),
        ("failed", LoadState::Failed, Given::All, Fit::Fixed),
        ("skel", LoadState::Loading, Given::Skeleton, Fit::Fixed),
    ];
    let (window, host) = open_states(&mut cx, &slots);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        assert_eq!(
            pxs(window.find("ready").bounds().size.height),
            160.0,
            "占满定高的卡片"
        );
        // 正常：只有内容。
        fills(window, "ready", "ready-content");
        for absent in ["ready-loading", "ready-empty", "ready-failed"] {
            assert!(window.try_find(absent).is_none(), "正常时不画 {absent}");
        }
        assert_eq!(text_in(window, "ready-content").as_deref(), Some("内容"));
        // 加载中（默认）：只有转圈那一块。
        fills(window, "loading", "loading-loading");
        for absent in ["loading-empty", "loading-failed", "loading-content"] {
            assert!(window.try_find(absent).is_none(), "加载中时不画 {absent}");
        }
        // 加载中（自己给骨架）：骨架在那一块里。
        fills(window, "skel", "skel-loading");
        fills(window, "skel", "skel-skel");
        assert_eq!(text_in(window, "skel-skel").as_deref(), Some("骨架"));
        // 没数据、出错：各自的 RecordEmpty 占满。
        fills(window, "empty", "empty-empty");
        assert!(
            window.try_find("empty-empty-action").is_none(),
            "没给按钮就没有"
        );
        fills(window, "failed", "failed-failed");
        assert!(
            window.try_find("failed-failed-action").is_some(),
            "出错那块带着「重试」"
        );
    })
    .expect("渲染页面状态");
    assert!(host.read_with(&cx, |host, _| host.events.borrow().is_empty()));
    cx.update_window(window, |_, window, cx| {
        window.click("failed-failed-action", cx);
        frames(window, cx);
    })
    .expect("点重试");
    assert_eq!(
        host.read_with(&cx, |host, _| host.events.borrow().clone()),
        [LoadEvent::Retry]
    );
}

/// 没给对应的那一块就什么都不画：连外层都不占地方。加载中例外：没给骨架也有默认的转圈。
#[test]
fn a_missing_block_draws_nothing_at_all() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let slots = [
        ("none-ready", LoadState::Ready, Given::None, Fit::Fixed),
        ("none-empty", LoadState::Empty, Given::None, Fit::Fixed),
        ("none-failed", LoadState::Failed, Given::None, Fit::Fixed),
        ("none-loading", LoadState::Loading, Given::None, Fit::Fixed),
    ];
    let (window, _) = open_states(&mut cx, &slots);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        for absent in ["none-ready", "none-empty", "none-failed"] {
            assert!(window.try_find(absent).is_none(), "{absent} 什么都不画");
        }
        assert!(
            window.try_find("none-loading-loading").is_some(),
            "加载中没给骨架也有默认的转圈"
        );
    })
    .expect("渲染页面状态");

    // 弹性的一列里夹着两个什么都不画的 StateView：上下的两块只隔着间距。
    struct Column;
    impl Render for Column {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let p = test_palette(true);
            div()
                .size_full()
                .p(px(16.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(div().id("above").test_support().h(px(20.0)))
                .child(StateView::new(p, "silent", LoadState::Ready))
                .child(StateView::new(p, "silent-empty", LoadState::Empty))
                .child(div().id("below").test_support().h(px(20.0)))
        }
    }
    let window = cx.open_window(size(px(400.0), px(200.0)), |_, _| Column);
    let window: AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        let (above, below) = (window.find("above").bounds(), window.find("below").bounds());
        assert!(
            close(below.top() - above.bottom(), 8.0_f32),
            "中间那两个不占地方：{above:?} {below:?}"
        );
        assert!(window.try_find("silent").is_none());
        assert!(window.try_find("silent-empty").is_none());
    })
    .expect("渲染");
}

/// 加载中那一块：外层定高就占满；外层不定高（摆在会滚的页面里）时至少 120 高，转圈才有地方居中。
#[test]
fn the_default_loading_block_fills_a_fixed_box_and_keeps_a_minimum_when_loose() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let slots = [
        ("fix", LoadState::Loading, Given::None, Fit::Fixed),
        ("loose", LoadState::Loading, Given::None, Fit::Loose),
    ];
    let (window, _) = open_states(&mut cx, &slots);
    cx.update_window(window, |_, window, cx| {
        frames(window, cx);
        fills(window, "fix", "fix-loading");
        assert_eq!(pxs(window.find("fix-loading").bounds().size.height), 160.0);
        fills(window, "loose", "loose-loading");
        assert_eq!(
            pxs(window.find("loose").bounds().size.height),
            120.0,
            "不定高时至少 120"
        );
        assert!(apart(
            window.find("fix").bounds(),
            window.find("loose").bounds()
        ));
    })
    .expect("渲染页面状态");
}
