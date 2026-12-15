use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, Entity,
    FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Rgba,
    ScaledPixels, Styled as _, TestAppContext, TestSupportExt as _, Window, div, point, px, rgb,
    size,
};

use super::frame::FRAME_CUT;
use super::skin::{GLOW_PAD, HudSkin, chamfer};
use super::{edge::share, *};
use crate::StatusTag;
use crate::palette::{Palette, test_palette};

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

/// 画出来的那段文字所在的元素的位置：按带着 id 的那个元素找。
fn painted(window: &Window, id: &str) -> Bounds<Pixels> {
    let name = ElementId::Name(id.into());
    gpui_kit::base::test_support::texts(window)
        .into_iter()
        .rev()
        .find(|text| text.path().contains(&name))
        .unwrap_or_else(|| panic!("没画出 {id} 里的文字"))
        .bounds()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.5
}

fn pxs(value: Pixels) -> f32 {
    f32::from(value)
}

/// `inner` 整个在 `outer` 里。
fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left() - px(0.5)
        && inner.right() <= outer.right() + px(0.5)
        && inner.top() >= outer.top() - px(0.5)
        && inner.bottom() <= outer.bottom() + px(0.5)
}

/// 两块地方不叠。
fn apart(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    a.right() <= b.left() + px(0.5)
        || b.right() <= a.left() + px(0.5)
        || a.bottom() <= b.top() + px(0.5)
        || b.bottom() <= a.top() + px(0.5)
}

const LONG: &str = "这是一段特别长的提示，用来看压在画面上的文字放不下的时候怎么样";
/// 一句长短正好的提示。
const HINT: &str = "按 Esc 或 F 退出全屏";

// ---------------------------------------------------------------- 算尺寸、分地方

/// 画面按比例缩放后不出可用区域：横的、竖的、方的、正好一样的。
#[test]
fn fit_aspect_size_keeps_the_ratio_and_stays_inside() {
    // 横的画面放进偏高的框：宽占满，上下留空。
    let (w, h) = fit_aspect_size(800.0, 600.0, 16.0 / 9.0);
    assert!(close(w, 800.0) && close(h, 450.0), "{w}×{h}");
    // 竖的画面放进横框：高占满，左右留空。
    let (w, h) = fit_aspect_size(800.0, 600.0, 9.0 / 16.0);
    assert!(close(w, 337.5) && close(h, 600.0), "{w}×{h}");
    // 方的。
    let (w, h) = fit_aspect_size(800.0, 600.0, 1.0);
    assert!(close(w, 600.0) && close(h, 600.0), "{w}×{h}");
    // 正好一样的比例：整个占满。
    let (w, h) = fit_aspect_size(1920.0, 1080.0, 16.0 / 9.0);
    assert!(close(w, 1920.0) && close(h, 1080.0), "{w}×{h}");
    // 各种零碎的尺寸都保比例、不出框。
    for (avail_w, avail_h, aspect) in [
        (100.3, 77.7, 4.0 / 3.0),
        (13.0, 999.0, 0.5625),
        (333.0, 17.0, 2.39),
        (1.0, 1.0, 1.0),
    ] {
        let (w, h) = fit_aspect_size(avail_w, avail_h, aspect);
        assert!(
            w <= avail_w + 1e-2 && h <= avail_h + 1e-2,
            "不出框：{w}×{h}"
        );
        assert!(close(w / h, aspect), "保比例：{w}×{h}");
        assert!(
            close(w, avail_w) || close(h, avail_h),
            "总有一边占满：{w}×{h} 放进 {avail_w}×{avail_h}"
        );
    }
}

/// 宽、高不到 1 的当成 1，比例不到 0.05 的当成 0.05；NaN、无穷也一样当下限算，不 panic、不出 NaN。
#[test]
fn fit_aspect_size_treats_unusable_numbers_as_the_floor() {
    let fits =
        |got: (f32, f32), wanted: (f32, f32)| close(got.0, wanted.0) && close(got.1, wanted.1);
    // 宽、高不到 1 的当成 1：成了 1×1 的地方里放 16:9 的画面。
    for bad in [0.0, -5.0, f32::NAN, f32::NEG_INFINITY] {
        let got = fit_aspect_size(bad, bad, 16.0 / 9.0);
        assert!(fits(got, (1.0, 9.0 / 16.0)), "宽高 {bad}：{got:?}");
    }
    let got = fit_aspect_size(f32::NAN, 600.0, 9.0 / 16.0);
    assert!(fits(got, (1.0, 16.0 / 9.0)), "宽是 NaN：{got:?}");
    let got = fit_aspect_size(800.0, f32::NAN, 9.0 / 16.0);
    assert!(fits(got, (9.0 / 16.0, 1.0)), "高是 NaN：{got:?}");
    let got = fit_aspect_size(f32::NEG_INFINITY, 600.0, 9.0 / 16.0);
    assert!(fits(got, (1.0, 16.0 / 9.0)), "宽是负无穷：{got:?}");
    // 比例不到 0.05 的当成 0.05。
    for bad in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let got = fit_aspect_size(800.0, 600.0, bad);
        assert!(fits(got, (30.0, 600.0)), "比例 {bad}：{got:?}");
    }
    for (avail_w, avail_h, aspect) in [
        (f32::NAN, f32::NAN, f32::NAN),
        (f32::INFINITY, 0.0, -1.0),
        (f32::NEG_INFINITY, f32::INFINITY, f32::NAN),
    ] {
        let (w, h) = fit_aspect_size(avail_w, avail_h, aspect);
        assert!(
            w.is_finite() && h.is_finite() && w >= 0.0 && h >= 0.0,
            "不出 NaN、无穷：{w}×{h}"
        );
    }
}

/// 一排东西放不下时本来最长的先让，让到和次长的一样再一起让；短的不动；带权重的（左右两份算两份地方）也一样。
#[test]
fn sharing_a_row_lets_the_widest_yield_first() {
    fn same(got: Vec<f32>, wanted: &[f32]) -> bool {
        got.len() == wanted.len() && got.iter().zip(wanted).all(|(a, b)| close(*a, *b))
    }
    // 放得下：都照本来。
    assert!(same(
        share(&[50.0, 300.0], &[1.0, 1.0], 400.0),
        &[50.0, 300.0]
    ));
    assert!(same(share(&[], &[], 100.0), &[]));
    // 放不下：长的先让，短的不动。
    assert!(same(
        share(&[50.0, 300.0], &[1.0, 1.0], 254.0),
        &[50.0, 204.0]
    ));
    assert!(same(
        share(&[300.0, 50.0], &[1.0, 1.0], 254.0),
        &[204.0, 50.0]
    ));
    assert!(same(
        share(&[300.0, 100.0, 40.0], &[1.0, 1.0, 1.0], 254.0),
        &[114.0, 100.0, 40.0]
    ));
    // 长的让到和次长的一样，再一起让。
    assert!(same(
        share(&[300.0, 100.0, 40.0], &[1.0, 1.0, 1.0], 180.0),
        &[70.0, 70.0, 40.0]
    ));
    assert!(same(
        share(&[120.0; 3], &[1.0; 3], 254.0),
        &[254.0 / 3.0; 3]
    ));
    // 地方比谁都不够、或者压根没有：平分、都是 0。
    assert!(same(share(&[50.0, 50.0], &[1.0, 1.0], 10.0), &[5.0, 5.0]));
    assert!(same(share(&[50.0, 50.0], &[1.0, 1.0], -4.0), &[0.0, 0.0]));
    // 带权重：占两份地方的一方让起来也按两份算。
    assert!(same(
        share(&[50.0, 300.0], &[2.0, 1.0], 254.0),
        &[50.0, 154.0]
    ));
    assert!(same(
        share(&[300.0, 40.0], &[2.0, 1.0], 254.0),
        &[107.0, 40.0]
    ));
    assert!(same(
        share(&[300.0, 100.0], &[2.0, 1.0], 254.0),
        &[254.0 / 3.0; 2]
    ));
    // 分到的地方比本来只差一点点的照本来那么宽：差出来的从差得多的那几方里扣。
    assert!(same(
        share(&[150.0, 56.0], &[1.0, 1.0], 100.0),
        &[44.0, 56.0]
    ));
    assert!(same(
        share(&[227.0, 76.0], &[1.0, 2.0], 226.0),
        &[74.0, 76.0]
    ));
    // 扣得差得多的一方剩得太少就不扣了，照平分的来。
    assert!(same(
        share(&[120.0, 26.0], &[1.0, 1.0], 42.0),
        &[21.0, 21.0]
    ));
    // 差得多的几方扣完按份分剩下的。
    assert!(same(
        share(&[300.0, 200.0, 56.0], &[1.0, 1.0, 1.0], 160.0),
        &[52.0, 52.0, 56.0]
    ));
}

// ---------------------------------------------------------------- 摆什么

/// 应用一方的状态：舞台每帧照着它画，回调往它里面写。
#[derive(Default)]
struct State {
    /// 每一帧画画面时拿到的尺寸。
    sizes: RefCell<Vec<(f32, f32)>>,
    /// 点了几回遮罩。
    clicks: Rc<Cell<u32>>,
}

/// 舞台上压着什么。
#[derive(Clone, Copy, PartialEq)]
enum Hud {
    None,
    /// 四个角和上下两条边都压了东西。
    All,
    /// 角上又是一段长提示又是一枚小牌：看放不下的时候谁让。
    LongCorner,
    /// 中间一份长提示，两角是短的：看中间的是不是先让。
    LongCentre,
    /// 只在下边压了一条横栏。
    Low,
    /// 角上先一枚长提示再一个按钮，另一角也是一个按钮：看点得动的东西点不点得中。
    Buttons,
}

/// 窗口里摆什么。
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Stage {
        fit: Option<f32>,
        picture: bool,
        message: Option<(&'static str, &'static str)>,
        scrim: bool,
        hud: Hud,
        /// 外层给画框定多大；`None` 是弹性容器的剩余空间。
        frame: Option<(f32, f32)>,
    },
    /// 一块 300×200 的面板，上面盖着遮罩。
    Scrim,
    /// 几块占位块。
    Cards,
    /// 几枚提示、几条横栏，宽的窄的都有。
    Pieces,
    /// 提示、横栏、实底的小牌、占位块各几样：看每套样式画出来什么样。
    Styles,
}

fn stage(
    fit: Option<f32>,
    picture: bool,
    message: Option<(&'static str, &'static str)>,
    scrim: bool,
    hud: Hud,
    frame: Option<(f32, f32)>,
) -> Show {
    Show::Stage {
        fit,
        picture,
        message,
        scrim,
        hud,
        frame,
    }
}

/// 一块遮罩：点了本身记一笔，正中摆一块 120×40 的内容。
fn scrim(p: Palette, clicks: Rc<Cell<u32>>) -> Scrim {
    Scrim::new(p)
        .id("scrim")
        .on_click(move |_, _| clicks.set(clicks.get() + 1))
        .child(
            div()
                .id("scrim-box")
                .test_support()
                .w(px(120.0))
                .h(px(40.0))
                .child("内容"),
        )
}

/// 定大小的一块，里面摆 `item`。
fn boxed(w: f32, h: f32, item: impl IntoElement) -> AnyElement {
    div()
        .w(px(w))
        .h(px(h))
        .flex()
        .flex_col()
        .child(item)
        .into_any_element()
}

struct Host {
    state: Rc<State>,
    dark: bool,
    show: Show,
    /// 压在画面上的东西用哪套 HUD 的样式。
    style: HudStyle,
}

impl Host {
    fn stage(&self) -> Stage {
        let p = test_palette(self.dark);
        let Show::Stage {
            fit,
            picture,
            message,
            scrim: with_scrim,
            hud,
            frame: _,
        } = self.show
        else {
            unreachable!("只有舞台用得上")
        };
        let (look, p) = (self.style, p);
        let mut stage = Stage::new(p, "stage").style(look);
        if let Some(aspect) = fit {
            stage = stage.fit(aspect);
        }
        if picture {
            let state = Rc::clone(&self.state);
            stage = stage.picture(move |w, h, _, _| {
                state.sizes.borrow_mut().push((f32::from(w), f32::from(h)));
                div().id("pic").test_support().w(w).h(h).bg(rgb(0xffffff))
            });
        }
        if let Some((title, hint)) = message {
            stage = stage.message(title, hint);
        }
        if with_scrim {
            stage = stage.scrim(scrim(p, Rc::clone(&self.state.clicks)));
        }
        match hud {
            Hud::None => {}
            Hud::All => {
                stage = stage
                    .top_left(tag(p, "输出", look).danger().id("hud-tl"))
                    .top(
                        HudPill::new(p, "按 Esc 或 F 退出全屏")
                            .style(look)
                            .id("hud-tc"),
                    )
                    .top_right(tag(p, "预览", look).info().id("hud-tr"))
                    .bottom_left(HudPill::new(p, "00:12:34").style(look).id("hud-bl"))
                    // 左下角两样：多调几次是从左到右排。
                    .bottom_left(HudPill::new(p, "1080p").style(look).id("hud-bl2"))
                    .bottom(
                        HudBar::new(p)
                            .style(look)
                            .child("1920×1080")
                            .child("60 fps")
                            .id("hud-bc"),
                    )
                    .bottom_right(tag(p, "直播中", look).ok().dot().id("hud-br"));
            }
            Hud::LongCorner => {
                stage = stage
                    .top_left(HudPill::new(p, LONG).style(look).id("hud-long"))
                    .top_left(tag(p, "输出", look).danger().id("hud-badge"))
                    .top_right(HudPill::new(p, "00:12:34").style(look).id("hud-clock"))
                    .bottom(
                        HudBar::new(p)
                            .style(look)
                            .child(LONG)
                            .child("60 fps")
                            .id("hud-stats"),
                    );
            }
            Hud::LongCentre => {
                stage = stage
                    .top_left(tag(p, "输出", look).danger().id("hud-badge"))
                    .top_right(HudPill::new(p, "00:12:34").style(look).id("hud-clock"))
                    .top(HudPill::new(p, LONG).style(look).id("hud-center"));
            }
            Hud::Low => {
                stage = stage.bottom(
                    HudBar::new(p)
                        .style(look)
                        .child("1920×1080")
                        .child("60 fps")
                        .id("hud-low"),
                );
            }
            Hud::Buttons => {
                let count = |id: &'static str| {
                    let clicks = Rc::clone(&self.state.clicks);
                    Button::new(id)
                        .small()
                        .outline()
                        .label("恢复预览")
                        .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                };
                stage = stage
                    .top_left(HudPill::new(p, LONG).style(look).id("hud-long"))
                    .top_left(count("hud-button"))
                    .bottom_right(count("hud-button-low"));
            }
        }
        stage
    }

    fn sizes(&self) -> Vec<(f32, f32)> {
        self.state.sizes.borrow().clone()
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = test_palette(self.dark);
        let host = div().size_full().p(px(16.0)).text_color(p.text_primary);
        match self.show {
            Show::Stage { frame, .. } => {
                let stage = self.stage().into_any_element();
                match frame {
                    Some((w, h)) => host.child(div().w(px(w)).h(px(h)).child(stage)),
                    None => host.flex().flex_col().child(stage),
                }
            }
            Show::Scrim => host.child(
                div()
                    .relative()
                    .w(px(300.0))
                    .h(px(200.0))
                    .rounded(p.r_md)
                    .bg(p.panel_bg)
                    .child(div().p(px(12.0)).child("遮罩底下的内容"))
                    .child(scrim(p, Rc::clone(&self.state.clicks))),
            ),
            Show::Cards => host.child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(12.0))
                    .child(boxed(
                        150.0,
                        110.0,
                        HudCard::new(p, "摄像头")
                            .icon("icons/camera.svg")
                            .hint("正在等待画面帧…")
                            .style(self.style)
                            .id("card-plain"),
                    ))
                    .child(boxed(
                        150.0,
                        110.0,
                        HudCard::new(p, "桌面采集")
                            .icon("icons/monitor.svg")
                            .hint("正在等待画面帧…")
                            .selected(true)
                            .style(self.style)
                            .id("card-picked"),
                    ))
                    .child(boxed(
                        96.0,
                        66.0,
                        HudCard::new(p, LONG)
                            .hint(LONG)
                            .style(self.style)
                            .id("card-small"),
                    )),
            ),
            Show::Pieces => host.child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(8.0))
                    .child(boxed(90.0, 30.0, HudPill::new(p, HINT).id("pill-narrow")))
                    .child(boxed(400.0, 30.0, HudPill::new(p, HINT).id("pill-wide")))
                    .child(boxed(
                        110.0,
                        30.0,
                        HudPill::new(p, "已锁定")
                            .icon("icons/lock.svg")
                            .id("pill-icon"),
                    ))
                    .child(boxed(
                        150.0,
                        30.0,
                        HudBar::new(p).child(LONG).child("60 fps").id("bar-narrow"),
                    ))
                    .child(boxed(
                        400.0,
                        30.0,
                        HudBar::new(p)
                            .child("1920×1080")
                            .child("60 fps")
                            .id("bar-wide"),
                    )),
            ),
            Show::Styles => host.child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(8.0))
                            .child(boxed(
                                400.0,
                                30.0,
                                HudPill::new(p, HINT).style(self.style).id("pill-wide"),
                            ))
                            .child(boxed(
                                90.0,
                                30.0,
                                HudPill::new(p, HINT).style(self.style).id("pill-narrow"),
                            ))
                            .child(boxed(
                                150.0,
                                30.0,
                                HudBar::new(p)
                                    .style(self.style)
                                    .child(LONG)
                                    .child("60 fps")
                                    .id("bar-narrow"),
                            ))
                            .child(boxed(
                                400.0,
                                30.0,
                                HudBar::new(p)
                                    .style(self.style)
                                    .child("1920×1080")
                                    .child("60 fps")
                                    .id("bar-wide"),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(8.0))
                            .child(boxed(
                                90.0,
                                30.0,
                                tag(p, "输出", self.style).danger().id("tag"),
                            ))
                            .child(boxed(
                                90.0,
                                30.0,
                                tag(p, "直播中", self.style).ok().dot().id("tag-dot"),
                            ))
                            .child(boxed(60.0, 30.0, tag(p, LONG, self.style).id("tag-long"))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(8.0))
                            .child(boxed(
                                150.0,
                                110.0,
                                HudCard::new(p, "摄像头")
                                    .icon("icons/camera.svg")
                                    .hint("正在等待画面帧…")
                                    .style(self.style)
                                    .id("card-plain"),
                            ))
                            .child(boxed(
                                96.0,
                                66.0,
                                HudCard::new(p, LONG)
                                    .hint(LONG)
                                    .selected(true)
                                    .style(self.style)
                                    .id("card-picked"),
                            )),
                    ),
            ),
        }
    }
}

/// 实底的小牌：压在画面上的样子（给了样式的话跟着它走）。
fn tag(p: Palette, text: &'static str, look: HudStyle) -> StatusTag {
    StatusTag::new(p, text).solid().hud(look)
}

struct Fixture {
    window: AnyWindowHandle,
    host: Entity<Host>,
}

/// 开一扇窗口（默认 400×240），里面按 `show` 摆。
fn open(cx: &mut TestAppContext, dark: bool, show: Show, window: Option<(f32, f32)>) -> Fixture {
    styled(cx, dark, show, window, HudStyle::default())
}

/// 同上，压在画面上的东西用 `look` 这套样式。
fn styled(
    cx: &mut TestAppContext,
    dark: bool,
    show: Show,
    window: Option<(f32, f32)>,
    look: HudStyle,
) -> Fixture {
    let host = cx.open_window(
        size(
            px(window.map_or(400.0, |s| s.0)),
            px(window.map_or(240.0, |s| s.1)),
        ),
        move |_, _| Host {
            state: Rc::default(),
            dark,
            show,
            style: look,
        },
    );
    let host_v = host.root(cx).expect("根视图");
    Fixture {
        window: host.into(),
        host: host_v,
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

/// 画几帧，每帧单独一次更新。
fn settle(cx: &mut TestAppContext, f: &Fixture) {
    for _ in 0..4 {
        frame(cx, f);
    }
}

fn find(window: &Window, id: &str) -> Bounds<Pixels> {
    window.find(ElementId::Name(id.into())).bounds()
}

// ---------------------------------------------------------------- 舞台

/// 画面按比例缩放、居中，不出框；不给比例就铺满。深浅主题下都一样，闭包拿到的尺寸和画出来的一致。
#[test]
fn the_picture_is_scaled_to_its_ratio_and_centred_in_the_frame() {
    // 窗口 400×240，四周留 16：画框 368×208，边里头 366×206。
    for dark in [true, false] {
        for (fit, wanted) in [
            (Some(16.0 / 9.0), (206.0 * 16.0 / 9.0, 206.0)),
            (Some(9.0 / 16.0), (206.0 * 9.0 / 16.0, 206.0)),
            (Some(1.0), (206.0, 206.0)),
            (None, (366.0, 206.0)),
        ] {
            let mut cx = TestAppContext::single();
            cx.update(gpui_kit::init);
            let f = open(
                &mut cx,
                dark,
                stage(fit, true, None, false, Hud::None, None),
                None,
            );
            settle(&mut cx, &f);
            with(&mut cx, &f, |window, _| {
                let frame = find(window, "stage");
                assert_eq!(frame.size, size(px(368.0), px(208.0)));
                let pic = find(window, "pic");
                assert!(
                    close(pxs(pic.size.width), wanted.0) && close(pxs(pic.size.height), wanted.1),
                    "画面 {pic:?}，该是 {wanted:?}"
                );
                assert!(
                    close(pxs(pic.center().x), pxs(frame.center().x))
                        && close(pxs(pic.center().y), pxs(frame.center().y)),
                    "画面居中：{pic:?} {frame:?}"
                );
                assert!(inside(pic, frame), "画面不出框：{pic:?} {frame:?}");
                assert!(
                    inside(find(window, "stage-picture"), frame),
                    "画面那一层铺满边里头、不出框"
                );
            });
            let sizes = f.host.read_with(&cx, |host, _| host.sizes());
            let last = sizes.last().copied().expect("画过画面");
            assert!(
                close(last.0, wanted.0) && close(last.1, wanted.1),
                "闭包拿到的尺寸 {last:?}，该是 {wanted:?}"
            );
        }
    }
}

/// 占满外层给的地方：弹性容器里是剩下的那一块，定高的容器里是整个容器。
#[test]
fn the_stage_fills_the_space_it_is_given() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for (frame_size, wanted) in [
        (None, (368.0, 208.0)),
        (Some((300.0, 150.0)), (300.0, 150.0)),
    ] {
        let f = open(
            &mut cx,
            true,
            stage(Some(16.0 / 9.0), true, None, false, Hud::None, frame_size),
            None,
        );
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            assert_eq!(
                find(window, "stage").size,
                size(px(wanted.0), px(wanted.1)),
                "外层给多大就多大"
            );
        });
    }
}

/// 画框的大小变了：只画一帧，画面就是按新尺寸算的，不用等下一帧。
#[test]
fn a_resized_frame_gets_its_new_picture_size_in_the_same_frame() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(
        &mut cx,
        true,
        stage(Some(16.0 / 9.0), true, None, false, Hud::None, None),
        None,
    );
    settle(&mut cx, &f);
    f.host
        .update(&mut cx, |host, _| host.state.sizes.borrow_mut().clear());
    // 应用把外层改成 300×150：边里头 298×148，16:9 的画面是 148×16/9 宽、148 高。
    f.host.update(&mut cx, |host, cx| {
        if let Show::Stage { frame, .. } = &mut host.show {
            *frame = Some((300.0, 150.0));
        }
        cx.notify();
    });
    frame(&mut cx, &f);
    // 这一次更新里画的每一遍，闭包拿到的都已经是新尺寸。
    let sizes = f.host.read_with(&cx, |host, _| host.sizes());
    assert!(!sizes.is_empty(), "画过画面");
    for size in sizes {
        assert!(
            close(size.0, 148.0 * 16.0 / 9.0) && close(size.1, 148.0),
            "闭包拿到的是新尺寸：{size:?}"
        );
    }
    with(&mut cx, &f, |window, _| {
        let (frame, pic) = (find(window, "stage"), find(window, "pic"));
        assert_eq!(frame.size, size(px(300.0), px(150.0)));
        assert!(
            inside(pic, frame),
            "按新尺寸画的，不出框：{pic:?} {frame:?}"
        );
        assert!(close(pxs(pic.center().x), pxs(frame.center().x)));
    });
}

/// 没有画面时中间写一段话：标题、提示都画出来，横着竖着都居中；窄了提示换行、不出框。
/// 提示不给就只画标题；给了画面就不画这段；都不给就什么都不画。
#[test]
fn without_a_picture_the_message_sits_in_the_middle_of_the_frame() {
    let hint = "点击下方视图栏的「恢复预览」重新启动画面渲染";
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for (frame_size, what) in [(None, "宽的"), (Some((120.0, 170.0)), "窄的")] {
        let f = open(
            &mut cx,
            true,
            stage(
                None,
                false,
                Some(("预览已暂停", hint)),
                false,
                Hud::None,
                frame_size,
            ),
            None,
        );
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            let frame = find(window, "stage");
            let block = find(window, "stage-message");
            assert!(
                close(pxs(block.left()), pxs(frame.left()) + 1.0)
                    && close(pxs(block.size.width), pxs(frame.size.width) - 2.0)
                    && close(pxs(block.size.height), pxs(frame.size.height) - 2.0),
                "那段话的那一层铺满边里头：{block:?} {frame:?}"
            );
            assert_eq!(
                text_in(window, "stage-title").as_deref(),
                Some("预览已暂停")
            );
            assert_eq!(text_in(window, "stage-hint").as_deref(), Some(hint));
            let (title, hint) = (
                painted(window, "stage-title"),
                painted(window, "stage-hint"),
            );
            assert!(
                close(pxs(title.center().x), pxs(frame.center().x)),
                "标题横着居中"
            );
            assert!(
                close(pxs(hint.center().x), pxs(frame.center().x)),
                "提示横着居中"
            );
            assert!(title.bottom() <= hint.top(), "标题在上、提示在下");
            assert!(
                close(
                    (pxs(title.top()) + pxs(hint.bottom())) / 2.0,
                    pxs(frame.center().y)
                ),
                "{what}：整块竖着居中：{title:?} {hint:?} {frame:?}"
            );
            assert!(
                inside(title, frame) && inside(hint, frame),
                "{what}：不出框"
            );
            if what == "窄的" {
                assert!(
                    hint.size.height > px(30.0) && hint.size.width <= px(120.0 - 2.0 - 24.0),
                    "窄了提示换行，左右留着空白：{hint:?}"
                );
            } else {
                assert!(
                    hint.size.height < px(30.0),
                    "宽的时候提示一行就够：{hint:?}"
                );
            }
        });
    }
    // 提示不给（空的）：只画标题。
    let bare = open(
        &mut cx,
        true,
        stage(None, false, Some(("已暂停", "")), false, Hud::None, None),
        None,
    );
    settle(&mut cx, &bare);
    with(&mut cx, &bare, |window, _| {
        assert_eq!(text_in(window, "stage-title").as_deref(), Some("已暂停"));
        assert!(window.try_find("stage-hint").is_none(), "没有提示那一行");
    });
    // 给了画面：不画这段。
    let shown = open(
        &mut cx,
        true,
        stage(
            None,
            true,
            Some(("预览已暂停", hint)),
            false,
            Hud::None,
            None,
        ),
        None,
    );
    settle(&mut cx, &shown);
    with(&mut cx, &shown, |window, _| {
        assert!(
            window.try_find("stage-message").is_none(),
            "有画面就不写这段"
        );
        assert!(window.try_find("pic").is_some());
    });
    // 都不给：什么都不画，画框还在。
    let empty = open(
        &mut cx,
        true,
        stage(None, false, None, false, Hud::None, None),
        None,
    );
    settle(&mut cx, &empty);
    with(&mut cx, &empty, |window, _| {
        assert!(window.try_find("stage").is_some());
        assert!(window.try_find("stage-message").is_none());
        assert!(window.try_find("stage-picture").is_none());
    });
}

// ---------------------------------------------------------------- HUD

/// HUD 钉在四个角和上下两条边上，离边 6 像素；中间的居中；同一个位置两样从左到右排。深浅主题下都一样。
/// 没给的位置不画那一条。
#[test]
fn hud_items_are_pinned_to_the_corners_and_edges() {
    for dark in [true, false] {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        let f = open(
            &mut cx,
            dark,
            stage(Some(16.0 / 9.0), true, None, false, Hud::All, None),
            None,
        );
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            let frame = find(window, "stage");
            // 画框 368×208：一圈 1 像素的边里头是 (17,17) 到 (383,223)。
            let (edge, inset) = (px(1.0), px(HUD_INSET));
            let top = frame.top() + edge + inset + px(12.0);
            let bottom = frame.bottom() - edge - inset - px(12.0);
            let left = frame.left() + edge + inset;
            let right = frame.right() - edge - inset;
            let (tl, tc, tr) = (
                find(window, "hud-tl"),
                find(window, "hud-tc"),
                find(window, "hud-tr"),
            );
            let (bl, bl2, bc, br) = (
                find(window, "hud-bl"),
                find(window, "hud-bl2"),
                find(window, "hud-bc"),
                find(window, "hud-br"),
            );
            // 左边的贴左、右边的贴右。
            assert!(close(pxs(tl.left()), pxs(left)) && close(pxs(bl.left()), pxs(left)));
            assert!(close(pxs(bl2.left()), pxs(left) + pxs(bl.size.width) + 6.0));
            assert!(close(pxs(tr.right()), pxs(right)) && close(pxs(br.right()), pxs(right)));
            // 上边的在上、下边的在下：每样都上下居中在离边 6 像素、高 24 的那一条上。
            assert!(close(pxs(tl.center().y), pxs(top)) && close(pxs(tc.center().y), pxs(top)));
            assert!(close(pxs(tr.center().y), pxs(top)));
            assert!(
                close(pxs(bl.center().y), pxs(bottom)) && close(pxs(bl2.center().y), pxs(bottom))
            );
            assert!(
                close(pxs(bc.center().y), pxs(bottom)) && close(pxs(br.center().y), pxs(bottom))
            );
            // 正中的那两样在画框的正中。
            assert!(close(pxs(tc.center().x), pxs(frame.center().x)));
            assert!(close(pxs(bc.center().x), pxs(frame.center().x)));
            // 都在画框里。
            for (what, at) in [
                ("左上", tl),
                ("上中", tc),
                ("右上", tr),
                ("左下", bl),
                ("左下第二样", bl2),
                ("下中", bc),
                ("右下", br),
            ] {
                assert!(inside(at, frame), "{what}不出框：{at:?}");
            }
            // 两条 HUD 都在；文字是应用给的。
            assert!(window.try_find("stage-hud-top").is_some());
            assert!(window.try_find("stage-hud-bottom").is_some());
            assert_eq!(
                text_in(window, "hud-tc-text").as_deref(),
                Some("按 Esc 或 F 退出全屏")
            );
            assert_eq!(
                text_in(window, "hud-bc-cell-0").as_deref(),
                Some("1920×1080")
            );
        });
    }
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    // 只给了下边：上边那一条不画。
    let low = open(
        &mut cx,
        true,
        stage(None, true, None, false, Hud::Low, None),
        None,
    );
    settle(&mut cx, &low);
    with(&mut cx, &low, |window, _| {
        assert!(
            window.try_find("stage-hud-top").is_none(),
            "没给上边就不画那一条"
        );
        assert!(window.try_find("stage-hud-bottom").is_some());
        assert!(window.try_find("hud-low").is_some());
    });
}

/// 角上又是一段长提示又是一枚小牌，画框窄了：长的省略号截断，小牌和另一角照本来那么宽；
/// 同一个位置的两样不叠、都在画框里；横栏里也是长的那格先让。
#[test]
fn long_hud_text_truncates_first_and_short_items_keep_their_size() {
    // 先在一块宽的画框里量出本来多宽。
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let wide = open(
        &mut cx,
        true,
        stage(None, true, None, false, Hud::LongCorner, None),
        Some((900.0, 260.0)),
    );
    settle(&mut cx, &wide);
    let (long_wide, badge_wide, clock_wide, first_wide, last_wide) =
        with(&mut cx, &wide, |window, _| {
            (
                find(window, "hud-long").size.width,
                find(window, "hud-badge").size.width,
                find(window, "hud-clock").size.width,
                find(window, "hud-stats-cell-0").size.width,
                find(window, "hud-stats-cell-1").size.width,
            )
        });
    for dark in [true, false] {
        // 窄画框 240×140：一条边只有 226 宽，左右两半各 113。
        let narrow = open(
            &mut cx,
            dark,
            stage(
                None,
                true,
                None,
                false,
                Hud::LongCorner,
                Some((240.0, 140.0)),
            ),
            Some((280.0, 180.0)),
        );
        settle(&mut cx, &narrow);
        with(&mut cx, &narrow, |window, _| {
            let frame = find(window, "stage");
            let (long, badge, clock) = (
                find(window, "hud-long"),
                find(window, "hud-badge"),
                find(window, "hud-clock"),
            );
            assert!(
                long.size.width < long_wide - px(40.0),
                "长的截断了：{}，本来 {}",
                pxs(long.size.width),
                pxs(long_wide)
            );
            assert_eq!(
                text_in(window, "hud-long-text").as_deref(),
                Some(LONG),
                "文字还是原文"
            );
            // 字待在底色块里。
            assert!(inside(painted(window, "hud-long-text"), long));
            assert_eq!(badge.size.width, badge_wide, "短的小牌没被挤");
            assert_eq!(clock.size.width, clock_wide, "另一角的照本来那么宽");
            // 同一个位置的两样隔着间距、不叠；左右两半互不相压；都在画框里。
            assert!(
                close(pxs(badge.left()) - pxs(long.right()), 6.0),
                "隔着间距：{long:?} {badge:?}"
            );
            assert!(apart(badge, clock), "左右两半互不相压：{badge:?} {clock:?}");
            for (what, at) in [("长提示", long), ("小牌", badge), ("另一角", clock)] {
                assert!(inside(at, frame), "{what}不出框：{at:?}");
            }
            // 横栏：长的那格截断，「60 fps」不动，都在横栏里，横栏在下边正中。
            let (bar, first, last) = (
                find(window, "hud-stats"),
                find(window, "hud-stats-cell-0"),
                find(window, "hud-stats-cell-1"),
            );
            assert!(first.size.width < first_wide - px(20.0), "长的那格截断了");
            assert_eq!(last.size.width, last_wide, "短的那格不动");
            assert!(inside(first, bar) && inside(last, bar), "都在横栏里");
            assert!(first.right() < last.left(), "格还是从左到右");
            assert!(
                close(pxs(bar.center().x), pxs(frame.center().x)),
                "横栏在下边正中"
            );
            assert_eq!(
                text_in(window, "hud-stats-cell-1").as_deref(),
                Some("60 fps")
            );
        });
    }
}

/// 中间那份长、两角短：中间的先让，两角照本来那么宽，中间的还是居中。
#[test]
fn a_long_centre_item_yields_before_the_corners() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let wide = open(
        &mut cx,
        true,
        stage(None, true, None, false, Hud::LongCentre, None),
        Some((900.0, 224.0)),
    );
    settle(&mut cx, &wide);
    let (badge_wide, clock_wide, centre_wide) = with(&mut cx, &wide, |window, _| {
        (
            find(window, "hud-badge").size.width,
            find(window, "hud-clock").size.width,
            find(window, "hud-center").size.width,
        )
    });
    for dark in [true, false] {
        let narrow = open(
            &mut cx,
            dark,
            stage(
                None,
                true,
                None,
                false,
                Hud::LongCentre,
                Some((240.0, 140.0)),
            ),
            Some((280.0, 180.0)),
        );
        settle(&mut cx, &narrow);
        with(&mut cx, &narrow, |window, _| {
            let frame = find(window, "stage");
            let (badge, clock, centre) = (
                find(window, "hud-badge"),
                find(window, "hud-clock"),
                find(window, "hud-center"),
            );
            assert_eq!(badge.size.width, badge_wide, "左角的小牌没被挤");
            assert_eq!(clock.size.width, clock_wide, "右角的照本来那么宽");
            assert!(centre.size.width < centre_wide - px(40.0), "中间那份截断了");
            assert!(
                apart(centre, badge) && apart(centre, clock),
                "中间的不压两角"
            );
            assert!(
                close(pxs(centre.center().x), pxs(frame.center().x)),
                "还是居中"
            );
            assert!(inside(centre, frame));
        });
    }
}

/// HUD 上放点得动的东西（gpui-kit 的按钮）：排到哪儿，点击就落在哪儿。深浅主题下都一样。
#[test]
fn a_button_in_a_hud_slot_is_clicked_where_it_is_drawn() {
    for dark in [true, false] {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        // 画框 240×140，窄：左上角的长提示先让，按钮排在它后面，不在这一格的开头。
        let f = open(
            &mut cx,
            dark,
            stage(None, true, None, false, Hud::Buttons, Some((240.0, 140.0))),
            Some((280.0, 180.0)),
        );
        settle(&mut cx, &f);
        let clicks = f
            .host
            .read_with(&cx, |host, _| Rc::clone(&host.state.clicks));
        with(&mut cx, &f, |window, _| {
            let (long, button) = (find(window, "hud-long"), find(window, "hud-button"));
            assert!(
                button.left() >= long.right() && inside(button, find(window, "stage")),
                "按钮排在长提示后面、在画框里：{button:?} {long:?}"
            );
        });
        with(&mut cx, &f, |window, cx| window.click("hud-button", cx));
        settle(&mut cx, &f);
        assert_eq!(clicks.get(), 1, "点了左上角的按钮");
        with(&mut cx, &f, |window, cx| window.click("hud-button-low", cx));
        settle(&mut cx, &f);
        assert_eq!(clicks.get(), 2, "点了右下角的按钮");
    }
}

// ---------------------------------------------------------------- 遮罩、占位块、提示、横栏

/// 遮罩盖满它压着的那一块，正中摆内容；点遮罩本身报回调，点正中的内容不报。深浅主题下都一样。
/// 压在舞台上时盖住画框的里面，画面还在它底下。
#[test]
fn a_scrim_covers_what_it_is_over_and_reports_only_its_own_clicks() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for dark in [true, false] {
        let f = open(&mut cx, dark, Show::Scrim, None);
        settle(&mut cx, &f);
        let clicks = f
            .host
            .read_with(&cx, |host, _| Rc::clone(&host.state.clicks));
        with(&mut cx, &f, |window, _| {
            // 这块面板在 (16,16)，300×200；遮罩盖满它，内容 120×40 在正中。
            let scrim = find(window, "scrim");
            assert_eq!(scrim.origin, point(px(16.0), px(16.0)));
            assert_eq!(scrim.size, size(px(300.0), px(200.0)));
            let content = find(window, "scrim-box");
            assert_eq!(content.size, size(px(120.0), px(40.0)));
            assert!(
                close(pxs(content.center().x), pxs(scrim.center().x))
                    && close(pxs(content.center().y), pxs(scrim.center().y)),
                "内容在正中：{content:?} {scrim:?}"
            );
        });
        with(&mut cx, &f, |window, cx| window.click("scrim-box", cx));
        settle(&mut cx, &f);
        assert_eq!(clicks.get(), 0, "点了正中的内容：不报");
        with(&mut cx, &f, |window, cx| {
            window.click_at("scrim", point(px(6.0), px(6.0)), cx)
        });
        settle(&mut cx, &f);
        assert_eq!(clicks.get(), 1, "点了遮罩本身：报一下");
        with(&mut cx, &f, |window, cx| window.click("scrim-box", cx));
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, cx| {
            window.click_at("scrim", point(px(294.0), px(194.0)), cx)
        });
        settle(&mut cx, &f);
        assert_eq!(clicks.get(), 2, "再点内容不报，点另一角又报一下");
    }
    // 压在舞台上。
    let f = open(
        &mut cx,
        true,
        stage(None, true, None, true, Hud::None, None),
        None,
    );
    settle(&mut cx, &f);
    let clicks = f
        .host
        .read_with(&cx, |host, _| Rc::clone(&host.state.clicks));
    with(&mut cx, &f, |window, _| {
        let (frame, scrim) = (find(window, "stage"), find(window, "scrim"));
        assert!(
            close(pxs(scrim.left()), pxs(frame.left()) + 1.0)
                && close(pxs(scrim.top()), pxs(frame.top()) + 1.0)
                && close(pxs(scrim.size.width), pxs(frame.size.width) - 2.0)
                && close(pxs(scrim.size.height), pxs(frame.size.height) - 2.0),
            "盖住画框的里面：{scrim:?} {frame:?}"
        );
        assert!(window.try_find("pic").is_some(), "画面还在它底下");
    });
    with(&mut cx, &f, |window, cx| {
        window.click_at("scrim", point(px(4.0), px(4.0)), cx)
    });
    settle(&mut cx, &f);
    assert_eq!(clicks.get(), 1);
}

/// 占位块：没选中是一圈细边，选中了压一圈强调色的粗边，两种颜色分得开；选没选中块的大小不变。
/// 图标、一句话、一行提示都画出来、整块居中；块小了两行字截断、不出块。深浅主题下都一样。
#[test]
fn a_selected_card_wears_the_accent_ring_and_an_unselected_one_the_hairline() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        let hud = Palette::over(p.hud_bg, p.stage_bg);
        let plain = HudCard::new(p, "摄像头");
        let picked = HudCard::new(p, "摄像头").selected(true);
        assert_eq!(plain.border(), p.hud_line());
        assert_eq!(picked.ring(), p.accent_bg);
        assert_ne!(
            hex(plain.border()),
            hex(picked.ring()),
            "{which}：选前选后边色不同"
        );
        // 细边只是淡淡一圈，强调色那一圈看得清。
        let hairline = Palette::contrast(Palette::over(plain.border(), hud), hud);
        let ring = Palette::contrast(picked.ring(), hud);
        assert!(
            (1.2..2.5).contains(&hairline),
            "{which}：细边对底色 {hairline:.2}"
        );
        assert!(
            ring >= 3.0 && ring > hairline * 1.5,
            "{which}：强调色的边对底色 {ring:.2}，细边 {hairline:.2}"
        );

        let f = open(&mut cx, dark, Show::Cards, Some((560.0, 180.0)));
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            let (plain, picked, small) = (
                find(window, "card-plain"),
                find(window, "card-picked"),
                find(window, "card-small"),
            );
            assert_eq!(plain.size, size(px(150.0), px(110.0)));
            assert_eq!(picked.size, plain.size, "选没选中大小一样");
            assert!(
                window.try_find("card-plain-ring").is_none(),
                "没选中没有那圈粗边"
            );
            assert_eq!(
                find(window, "card-picked-ring"),
                picked,
                "选中的那圈边盖在整块边上"
            );
            for (card, id) in [(plain, "card-plain"), (picked, "card-picked")] {
                let icon = find(window, &format!("{id}-icon"));
                let (title, hint) = (
                    painted(window, &format!("{id}-title")),
                    painted(window, &format!("{id}-hint")),
                );
                assert_eq!(icon.size, size(px(18.0), px(18.0)));
                assert!(title.bottom() <= hint.top(), "{id}：一句话在上、提示在下");
                assert!(
                    close(
                        (pxs(icon.top()) + pxs(hint.bottom())) / 2.0,
                        pxs(card.center().y)
                    ),
                    "{id}：图标和两行字整块竖着居中：{icon:?} {hint:?} {card:?}"
                );
                assert!(
                    close(pxs(title.center().x), pxs(card.center().x))
                        && close(pxs(hint.center().x), pxs(card.center().x)),
                    "{id}：横着居中"
                );
                assert!(
                    inside(icon, card) && inside(title, card) && inside(hint, card),
                    "{id}：都不出块"
                );
            }
            assert_eq!(
                text_in(window, "card-plain-title").as_deref(),
                Some("摄像头")
            );
            assert_eq!(
                text_in(window, "card-plain-hint").as_deref(),
                Some("正在等待画面帧…")
            );
            // 块小了：两行字截断、不出块，块不变大。
            assert_eq!(small.size, size(px(96.0), px(66.0)));
            let (title, hint) = (
                painted(window, "card-small-title"),
                painted(window, "card-small-hint"),
            );
            assert!(
                inside(title, small) && inside(hint, small),
                "小的时候两行字不出块：{title:?} {hint:?} {small:?}"
            );
            assert!(
                title.size.width <= px(96.0 - 16.0 + 0.5),
                "左右留着空白：{title:?}"
            );
            assert_eq!(
                text_in(window, "card-small-title").as_deref(),
                Some(LONG),
                "文字还是原文，截断只在画的时候"
            );
        });
    }
}

/// 一枚提示、一条横栏：放得下只有内容那么大，高不变；窄了文字截断、待在底色块里。
/// 带图标的提示图标在字前面；横栏的格从左到右、中间一道细线，长的那格先截断、短的不动。深浅主题下都一样。
#[test]
fn a_pill_and_a_bar_keep_their_text_inside() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for dark in [true, false] {
        let f = open(&mut cx, dark, Show::Pieces, Some((440.0, 220.0)));
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            let (narrow, wide) = (find(window, "pill-narrow"), find(window, "pill-wide"));
            assert_eq!(narrow.size.height, px(22.0));
            assert_eq!(wide.size.height, px(22.0));
            assert!(
                wide.size.width > px(100.0) && wide.size.width < px(300.0),
                "放得下只有内容那么大：{wide:?}"
            );
            assert_eq!(narrow.size.width, px(90.0), "窄的时候压到外层那么宽");
            assert_eq!(
                text_in(window, "pill-narrow-text").as_deref(),
                Some(HINT),
                "文字还是原文，截断只在画的时候"
            );
            let ink = painted(window, "pill-narrow-text");
            assert!(inside(ink, narrow), "字待在底色块里：{ink:?} {narrow:?}");
            assert!(
                close(pxs(ink.center().y), pxs(narrow.center().y)),
                "上下居中：{ink:?} {narrow:?}"
            );
            assert!(
                ink.left() >= narrow.left() + px(9.0) - px(0.5)
                    && ink.right() <= narrow.right() - px(9.0) + px(0.5),
                "左右各留着空白：{ink:?} {narrow:?}"
            );
            // 带图标的：图标在字前面，和字一条心。
            let (pill, glyph) = (find(window, "pill-icon"), find(window, "pill-icon-icon"));
            let label = painted(window, "pill-icon-text");
            assert!(
                glyph.right() <= label.left(),
                "图标在字前面：{glyph:?} {label:?}"
            );
            assert_eq!(glyph.size, size(px(12.0), px(12.0)));
            assert!(
                close(pxs(glyph.center().y), pxs(pill.center().y))
                    && close(pxs(label.center().y), pxs(pill.center().y))
            );
            assert!(
                pill.size.width > px(40.0) && pill.size.width < px(90.0),
                "短的照本来那么宽：{pill:?}"
            );
            // 横栏，放得下：格从左到右，中间一道 1 像素的细线，两头留着空白。
            let (bar, roomy) = (find(window, "bar-narrow"), find(window, "bar-wide"));
            assert_eq!(bar.size.height, px(22.0));
            assert_eq!(bar.size.width, px(150.0));
            assert!(
                roomy.size.width > px(100.0) && roomy.size.width < px(300.0),
                "放得下只有内容那么大：{roomy:?}"
            );
            let (first, last) = (
                find(window, "bar-narrow-cell-0"),
                find(window, "bar-narrow-cell-1"),
            );
            let (first_roomy, last_roomy) = (
                find(window, "bar-wide-cell-0"),
                find(window, "bar-wide-cell-1"),
            );
            for (first, last, bar) in [(first, last, bar), (first_roomy, last_roomy, roomy)] {
                assert!(
                    first.left() >= bar.left() + px(9.0) - px(0.5)
                        && last.right() <= bar.right() - px(9.0) + px(0.5),
                    "两头留着空白、不出横栏：{first:?} {last:?} {bar:?}"
                );
                assert!(
                    close(pxs(last.left()) - pxs(first.right()), 8.0 + 1.0 + 8.0),
                    "两格之间是间距、一道 1 像素的细线、间距：{first:?} {last:?}"
                );
                assert!(close(pxs(first.center().y), pxs(bar.center().y)));
            }
            assert_eq!(
                text_in(window, "bar-narrow-cell-1").as_deref(),
                Some("60 fps")
            );
            // 窄了：长的那格截断，短的那格和放得下时一样宽。
            assert!(
                first.size.width < px(80.0),
                "长的那格截断了：{first:?}，本来 {LONG:?} 那么长"
            );
            assert_eq!(last.size.width, last_roomy.size.width, "短的那格不动");
        });
    }
}

/// `hud_text` 掺淡的两档：次要文字对 HUD 的底色够 4.5，直接写在舞台的底色上也够；细线看得见，但比次要文字淡。
/// 从正文到次要文字到细线一级比一级淡，深浅主题都这样。
#[test]
fn the_two_hud_tints_are_ordered_and_readable_in_both_themes() {
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        // HUD 的底色在深色主题里是半透明的，对着它铺在舞台底色上的实色算。
        let hud = Palette::over(p.hud_bg, p.stage_bg);
        let on = |color| Palette::contrast(Palette::over(color, hud), hud);
        let (full, muted, line) = (on(p.hud_text), on(p.hud_muted()), on(p.hud_line()));
        assert!(muted >= 4.5, "{which}：次要文字对底色只有 {muted:.2}");
        assert!(
            full > muted && muted > line && line >= 1.2,
            "{which}：正文 {full:.2}、次要文字 {muted:.2}、细线 {line:.2}，要一级比一级淡，细线又看得见"
        );
        let bare = Palette::over(p.hud_muted(), p.stage_bg);
        assert!(
            Palette::contrast(bare, p.stage_bg) >= 4.5,
            "{which}：次要文字直接写在舞台的底色上也要够 4.5"
        );
        // 颜色还是 `hud_text`，只是掺淡了。
        assert_eq!(
            (hex(p.hud_muted()), p.hud_muted().a),
            (hex(p.hud_text), 0.7)
        );
        assert_eq!((hex(p.hud_line()), p.hud_line().a), (hex(p.hud_text), 0.22));
    }
}

// ---------------------------------------------------------------- 样式

/// 五套现成的样式。
fn styles() -> [HudStyle; 5] {
    [
        HudStyle::plain(),
        HudStyle::capsule(),
        HudStyle::broadcast(),
        HudStyle::sci_fi(),
        HudStyle::viewfinder(),
    ]
}

/// 这一帧画的一块色块：位置、最后裁在哪儿（都是逻辑像素）、底色、边的颜色。
#[derive(Debug)]
struct Painted {
    bounds: Bounds<Pixels>,
    mask: Bounds<Pixels>,
    fill: Option<Rgba>,
    border: Rgba,
}

/// 这一帧画的全部色块。
fn painted_boxes(window: &Window) -> Vec<Painted> {
    let scale = window.scale_factor();
    let back = |v: ScaledPixels| px(v.0 / scale);
    window
        .painted_quads()
        .into_iter()
        .map(|quad| {
            let b = quad.bounds;
            let mask = quad.content_mask.bounds;
            Painted {
                bounds: Bounds::from_corners(
                    point(back(b.left()), back(b.top())),
                    point(back(b.right()), back(b.bottom())),
                ),
                mask: Bounds::from_corners(
                    point(back(mask.left()), back(mask.top())),
                    point(back(mask.right()), back(mask.bottom())),
                ),
                fill: quad.background.as_solid().map(Rgba::from),
                border: quad.border_color.into(),
            }
        })
        .collect()
}

/// 两块地方是同一块。
fn same_place(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    close(pxs(a.left()), pxs(b.left()))
        && close(pxs(a.top()), pxs(b.top()))
        && close(pxs(a.right()), pxs(b.right()))
        && close(pxs(a.bottom()), pxs(b.bottom()))
}

/// 两个颜色差不多：色块的颜色是换过一回色空间读回来的，会差一点点。
fn near(a: Rgba, b: Rgba) -> bool {
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(x, y)| (x - y).abs() <= 0.012)
}

/// 五套现成的样式两两不同，形状也两两不同；默认的就是 `plain`，现成的都不另给强调色；
/// 拿一套来改只动写出来的那几项。
#[test]
fn the_five_ready_made_styles_are_each_their_own_look() {
    let all = styles();
    assert_eq!(HudStyle::default(), HudStyle::plain());
    for (ix, look) in all.iter().enumerate() {
        for other in &all[ix + 1..] {
            assert_ne!(look, other);
            assert_ne!(look.shape, other.shape, "每套一个形状");
        }
        assert!(look.accent.is_none(), "{look:?}：现成的用调色板的强调色");
    }
    assert!(HudStyle::sci_fi().glow);
    assert_eq!(HudStyle::sci_fi().marker, HudMarker::Tick);
    assert_eq!(HudStyle::sci_fi().line, HudLine::Accent);
    assert_eq!(HudStyle::broadcast().marker, HudMarker::Stripe);
    assert_eq!(HudStyle::broadcast().opacity, Some(1.0));
    assert_eq!(HudStyle::viewfinder().opacity, Some(0.75));
    assert!(
        HudStyle::plain().opacity.is_none() && HudStyle::sci_fi().opacity.is_none(),
        "别的几套照调色板给的底"
    );
    assert_eq!(HudStyle::viewfinder().font, HudFont::Mono);
    assert_eq!(HudStyle::capsule().line, HudLine::None);
    // 拿一套来改。
    let neon = HudStyle {
        opacity: Some(1.0),
        accent: Some(rgb(0xe879f9)),
        ..HudStyle::sci_fi()
    };
    assert_eq!(
        (neon.shape, neon.opacity, neon.accent),
        (HudShape::Cut, Some(1.0), Some(rgb(0xe879f9)))
    );
    assert!(neon.glow && neon.marker == HudMarker::Tick);
}

/// 切角的六个顶点：左上、右下各切掉一个角，另外两个角是直的；切口超不过短边的一半。
/// 切多大、括号的臂多长按短边算，对齐到半像素。
#[test]
fn a_chamfered_box_cuts_two_opposite_corners() {
    let b = Bounds::from_corners(point(px(10.0), px(20.0)), point(px(110.0), px(42.0)));
    assert_eq!(
        chamfer(b, 6.0),
        [
            point(px(16.0), px(20.0)),
            point(px(110.0), px(20.0)),
            point(px(110.0), px(36.0)),
            point(px(104.0), px(42.0)),
            point(px(10.0), px(42.0)),
            point(px(10.0), px(26.0)),
        ]
    );
    assert_eq!(
        chamfer(b, 100.0),
        [
            point(px(21.0), px(20.0)),
            point(px(110.0), px(20.0)),
            point(px(110.0), px(31.0)),
            point(px(99.0), px(42.0)),
            point(px(10.0), px(42.0)),
            point(px(10.0), px(31.0)),
        ]
    );
    let p = test_palette(true);
    assert_eq!(HudSkin::new(HudStyle::sci_fi(), p).notch(22.0), 6.0);
    assert_eq!(HudSkin::new(HudStyle::sci_fi(), p).notch(76.0), 12.0);
    assert_eq!(HudSkin::new(HudStyle::viewfinder(), p).notch(22.0), 5.5);
    assert_eq!(HudSkin::new(HudStyle::viewfinder(), p).notch(108.0), 14.0);
    assert_eq!(HudSkin::new(HudStyle::plain(), p).notch(22.0), 0.0);
}

/// 每套样式、深浅主题下：提示、横栏、小牌的高不变，字待在底色块里、上下居中；窄了截断、文字还是原文；
/// 横栏里长的那格先截断、短的不动；占位块的大小不变、字不出块。字体、字重、记号都一样、只差形状和边线的
/// 那几套（默认的和胶囊），同一句话一样宽。
#[test]
fn every_style_keeps_the_text_inside_and_the_size_steady() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    // 字体、字重、记号都一样、只差形状和边线的那几套，同一句话一样宽。
    let mut widths: Vec<(HudFont, FontWeight, HudMarker, f32)> = Vec::new();
    for dark in [true, false] {
        for look in styles() {
            let p = test_palette(dark);
            // 发光的那一圈占的地方在底色块外头。
            let pad = match look.glow {
                true => GLOW_PAD,
                false => 0.0,
            };
            let f = styled(&mut cx, dark, Show::Styles, Some((760.0, 200.0)), look);
            settle(&mut cx, &f);
            let mut wide_pill = 0.0;
            with(&mut cx, &f, |window, _| {
                // 提示：高不变；窄的压到外层那么宽（去掉发光留的地方），字截在里头。
                let (wide, narrow) = (find(window, "pill-wide"), find(window, "pill-narrow"));
                wide_pill = pxs(wide.size.width);
                assert_eq!(wide.size.height, px(22.0));
                assert_eq!(narrow.size.height, px(22.0));
                assert_eq!(
                    narrow.size.width,
                    px(90.0 - 2.0 * pad),
                    "放不下压到外层那么宽"
                );
                assert!(
                    wide.size.width > px(100.0) && wide.size.width < px(300.0),
                    "放得下只有内容那么大：{wide:?}"
                );
                let (ink, ink_wide) = (
                    painted(window, "pill-narrow-text"),
                    painted(window, "pill-wide-text"),
                );
                assert!(inside(ink, narrow) && inside(ink_wide, wide));
                assert!(
                    close(pxs(ink.center().y), pxs(narrow.center().y))
                        && close(pxs(ink_wide.center().y), pxs(wide.center().y)),
                    "上下居中"
                );
                assert!(
                    close(
                        pxs(ink.left() - narrow.left()),
                        pxs(ink_wide.left() - wide.left())
                    ),
                    "宽的窄的离字的空白一样"
                );
                assert_eq!(
                    text_in(window, "pill-narrow-text").as_deref(),
                    Some(HINT),
                    "文字还是原文，截断只在画的时候"
                );
                // 横栏：格从左到右，中间是间距、一道细线、间距；长的那格先截断、短的不动。
                let (bar, roomy) = (find(window, "bar-narrow"), find(window, "bar-wide"));
                assert_eq!(bar.size.height, px(22.0));
                assert_eq!(bar.size.width, px(150.0 - 2.0 * pad));
                assert!(roomy.size.width > px(100.0) && roomy.size.width < px(300.0));
                let (first, last) = (
                    find(window, "bar-narrow-cell-0"),
                    find(window, "bar-narrow-cell-1"),
                );
                let last_roomy = find(window, "bar-wide-cell-1");
                assert!(inside(first, bar) && inside(last, bar));
                assert!(
                    close(pxs(last.left() - first.right()), 8.0 + 1.0 + 8.0),
                    "两格之间是间距、一道 1 像素的细线、间距：{first:?} {last:?}"
                );
                assert!(first.size.width < px(80.0), "长的那格截断了：{first:?}");
                assert_eq!(last.size.width, last_roomy.size.width, "短的那格不动");
                // 小牌：高不变，字居中，圆点在字前面。
                let tag = find(window, "tag");
                assert_eq!(tag.size.height, px(20.0));
                let ink = painted(window, "tag-text");
                assert!(
                    inside(ink, tag) && close(pxs(ink.center().y), pxs(tag.center().y)),
                    "字待在小牌里、上下居中：{ink:?} {tag:?}"
                );
                let (dotted, ink) = (find(window, "tag-dot"), painted(window, "tag-dot-text"));
                let dot = find(window, "tag-dot-dot");
                assert!(
                    inside(dot, dotted) && dot.right() <= ink.left() && inside(ink, dotted),
                    "圆点在字前面：{dot:?} {ink:?}"
                );
                // 长的小牌：压到外层那么宽，字截在里头。
                let long = find(window, "tag-long");
                assert_eq!(long.size.width, px(60.0 - 2.0 * pad));
                let ink = painted(window, "tag-long-text");
                assert!(inside(ink, long), "字待在小牌里：{ink:?} {long:?}");
                // 占位块：大小不变，字不出块。
                let (plain, picked) = (find(window, "card-plain"), find(window, "card-picked"));
                assert_eq!(plain.size, size(px(150.0), px(110.0)));
                assert_eq!(picked.size, size(px(96.0), px(66.0)));
                for (card, id) in [(plain, "card-plain"), (picked, "card-picked")] {
                    let (title, hint) = (
                        painted(window, &format!("{id}-title")),
                        painted(window, &format!("{id}-hint")),
                    );
                    assert!(inside(title, card) && inside(hint, card), "{id}：字不出块");
                }
                assert_eq!(
                    text_in(window, "card-plain-title").as_deref(),
                    Some("摄像头")
                );
                assert_eq!(
                    window.try_find("card-picked-ring").is_some(),
                    HudSkin::new(look, p).is_rect(),
                    "形状要自己画的样式下那圈边是画出来的，没有这个元素"
                );
            });
            widths.push((look.font, look.weight, look.marker, wide_pill));
        }
    }
    for key in [
        (HudFont::Ui, FontWeight::NORMAL, HudMarker::None),
        (HudFont::Ui, FontWeight::MEDIUM, HudMarker::Stripe),
        (HudFont::Ui, FontWeight::MEDIUM, HudMarker::Tick),
        (HudFont::Mono, FontWeight::MEDIUM, HudMarker::Tick),
    ] {
        let alike: Vec<f32> = widths
            .iter()
            .filter(|(font, weight, marker, _)| (*font, *weight, *marker) == key)
            .map(|(.., width)| *width)
            .collect();
        assert!(
            !alike.is_empty() && alike.iter().all(|width| close(*width, alike[0])),
            "{key:?}：只差形状和边线的话不变宽：{alike:?}"
        );
    }
    assert_eq!(
        widths
            .iter()
            .filter(|(font, weight, marker, _)| (*font, *weight, *marker)
                == (HudFont::Ui, FontWeight::NORMAL, HudMarker::None))
            .count(),
        4,
        "默认的和胶囊只差形状和边线，深浅各两套"
    );
}

/// 每套样式、深浅主题下画出来的底色、边线、记号：底按样式铺（调色板的、不透明的、更淡的一层），圆角矩形上
/// 边按样式描或者不描；括号是四个角上八条强调色的短线；短线在字前面，竖线贴着左边；小牌的底是状态色；
/// 切角的底和边是自己画的，不走色块。
#[test]
fn each_style_paints_its_own_fill_line_and_marker() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for dark in [true, false] {
        for look in styles() {
            let p = test_palette(dark);
            let skin = HudSkin::new(look, p);
            let f = styled(&mut cx, dark, Show::Styles, Some((760.0, 200.0)), look);
            settle(&mut cx, &f);
            with(&mut cx, &f, |window, _| {
                let quads = painted_boxes(window);
                let on = |b: Bounds<Pixels>| -> Vec<&Painted> {
                    quads.iter().filter(|q| same_place(q.bounds, b)).collect()
                };
                // 提示的底和边。
                let pill = find(window, "pill-wide");
                let on_pill = on(pill);
                if matches!(look.shape, HudShape::Cut) {
                    assert!(on_pill.is_empty(), "切角的底、边是自己画的，不走色块");
                } else {
                    assert!(
                        on_pill
                            .iter()
                            .any(|q| q.fill.is_some_and(|fill| near(fill, skin.fill))),
                        "底色按样式铺：{look:?}"
                    );
                    if skin.is_rect() {
                        // 圆角矩形上的边是四条（上下左右）；不描边就一条也没有。
                        let edges: Vec<&Painted> = on_pill
                            .iter()
                            .filter(|q| q.border.a > 0.012)
                            .copied()
                            .collect();
                        assert_eq!(
                            edges.len(),
                            match skin.line.a > 0.0 {
                                true => 4,
                                false => 0,
                            },
                            "边按样式描或者不描：{look:?}"
                        );
                        assert!(
                            edges.iter().all(|q| near(q.border, skin.line)),
                            "边线的颜色：{look:?}"
                        );
                    }
                }
                // 横栏、占位块铺的是同一种底。
                for id in ["bar-wide", "card-plain"] {
                    let on_it = on(find(window, id));
                    if matches!(look.shape, HudShape::Cut) {
                        assert!(on_it.is_empty(), "{id}：切角的底是自己画的");
                    } else {
                        assert!(
                            on_it
                                .iter()
                                .any(|q| q.fill.is_some_and(|fill| near(fill, skin.fill))),
                            "{id}：铺着底"
                        );
                    }
                }
                // 小牌的底是状态色（危险色的实色），不跟着样式的底走。
                let on_tag = on(find(window, "tag"));
                if matches!(look.shape, HudShape::Cut) {
                    assert!(on_tag.is_empty(), "小牌：切角的底是自己画的");
                } else {
                    let danger = Rgba { a: 1.0, ..p.danger };
                    assert!(
                        on_tag
                            .iter()
                            .any(|q| q.fill.is_some_and(|fill| near(fill, danger))),
                        "小牌的底是状态色"
                    );
                }
                // 强调色画出来的东西。
                let accented: Vec<Bounds<Pixels>> = quads
                    .iter()
                    .filter(|q| q.fill.is_some_and(|c| near(c, skin.accent)))
                    .map(|q| q.bounds)
                    .collect();
                let ink = painted(window, "pill-wide-text");
                match look.marker {
                    HudMarker::None => {
                        for piece in ["pill-wide", "bar-wide", "tag", "tag-dot", "tag-long"] {
                            let box_ = find(window, piece);
                            assert!(
                                !accented.iter().any(|b| inside(*b, box_)),
                                "{piece}：没有记号"
                            );
                        }
                    }
                    HudMarker::Tick => {
                        let ticks: Vec<Bounds<Pixels>> = accented
                            .iter()
                            .copied()
                            .filter(|b| inside(*b, pill) && b.size == size(px(2.0), px(10.0)))
                            .collect();
                        assert_eq!(ticks.len(), 1, "一枚提示一截短线");
                        let tick = ticks[0];
                        assert_eq!(tick.size, size(px(2.0), px(10.0)));
                        assert!(
                            tick.right() <= ink.left()
                                && close(pxs(tick.center().y), pxs(pill.center().y)),
                            "短线在字前面、上下居中：{tick:?} {ink:?} {pill:?}"
                        );
                    }
                    HudMarker::Stripe => {
                        for marked in ["pill-wide", "bar-wide", "card-plain"] {
                            let box_ = find(window, marked);
                            let stripes: Vec<Bounds<Pixels>> = accented
                                .iter()
                                .copied()
                                .filter(|b| inside(*b, box_))
                                .collect();
                            assert_eq!(stripes.len(), 1, "{marked}：贴着左边一整条竖线");
                            let stripe = stripes[0];
                            assert!(
                                close(pxs(stripe.size.width), 3.0)
                                    && close(pxs(stripe.size.height), pxs(box_.size.height) - 2.0)
                                    && close(pxs(stripe.left() - box_.left()), 1.0)
                                    && close(pxs(stripe.top() - box_.top()), 1.0),
                                "{marked}：竖线 3 像素宽、整条高、在边里头贴着左边：{stripe:?} {box_:?}"
                            );
                        }
                    }
                }
                // 括号的形状：四个角上各一横一竖，强调色，臂 5.5 长、1 粗。
                if matches!(look.shape, HudShape::Bracket) {
                    let notch = skin.notch(22.0);
                    let arms: Vec<Bounds<Pixels>> = accented
                        .iter()
                        .copied()
                        .filter(|b| inside(*b, pill))
                        .filter(|b| close(pxs(b.size.width), 1.0) || close(pxs(b.size.height), 1.0))
                        .collect();
                    assert_eq!(arms.len(), 8, "四个角各两条");
                    for arm in &arms {
                        let (w, h) = (pxs(arm.size.width), pxs(arm.size.height));
                        assert!(
                            (close(w, 1.0) && close(h, notch))
                                || (close(w, notch) && close(h, 1.0)),
                            "臂 {notch} 长、1 粗：{arm:?}"
                        );
                    }
                    for corner in [
                        (pill.left(), pill.top()),
                        (pill.right(), pill.top()),
                        (pill.left(), pill.bottom()),
                        (pill.right(), pill.bottom()),
                    ] {
                        let (x, y) = corner;
                        assert!(
                            arms.iter()
                                .filter(|arm| {
                                    (close(pxs(arm.left() - x), 0.0)
                                        || close(pxs(arm.right() - x), 0.0))
                                        && (close(pxs(arm.top() - y), 0.0)
                                            || close(pxs(arm.bottom() - y), 0.0))
                                })
                                .count()
                                == 2,
                            "角上两条：{corner:?}"
                        );
                    }
                }
            });
        }
    }
}

/// 发光的那一圈占的地方在底色块外头：开了发光，提示、横栏、小牌往里挪 4 像素，自己的大小不变。
#[test]
fn a_glowing_piece_reserves_room_around_itself() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for dark in [true, false] {
        let glowing = HudStyle::sci_fi();
        let flat = HudStyle {
            glow: false,
            ..HudStyle::sci_fi()
        };
        let mut seen = Vec::new();
        for look in [flat, glowing] {
            let f = styled(&mut cx, dark, Show::Styles, Some((760.0, 200.0)), look);
            settle(&mut cx, &f);
            let places = with(&mut cx, &f, |window, _| {
                ["pill-wide", "bar-wide", "tag"].map(|id| find(window, id))
            });
            seen.push(places);
        }
        let (flat, glowing) = (&seen[0], &seen[1]);
        for (name, flat, glowing) in [
            ("提示", flat[0], glowing[0]),
            ("横栏", flat[1], glowing[1]),
            ("小牌", flat[2], glowing[2]),
        ] {
            assert!(
                close(pxs(glowing.left() - flat.left()), GLOW_PAD)
                    && close(pxs(glowing.top() - flat.top()), GLOW_PAD)
                    && glowing.size == flat.size,
                "{name}：发光的四周各多留 {GLOW_PAD}，大小不变：{flat:?} {glowing:?}"
            );
        }
    }
}

/// 底色的透明度照 `opacity` 来：只动透明度、不动颜色；超出的截到 0、1，不是一个数的当作没给。
#[test]
fn the_fill_follows_the_opacity_option() {
    let p = test_palette(true);
    let fill = |opacity: Option<f32>| {
        HudSkin::new(
            HudStyle {
                opacity,
                ..HudStyle::plain()
            },
            p,
        )
        .fill
    };
    assert_eq!(fill(None), p.hud_bg, "不给就照调色板");
    for opacity in [0.0, 0.25, 0.4, 0.75, 1.0] {
        let got = fill(Some(opacity));
        assert!(
            (got.a - opacity).abs() < 1e-6 && hex(got) == hex(p.hud_bg),
            "{opacity}：只动透明度，得到 {got:?}"
        );
    }
    assert_eq!(fill(Some(1.7)).a, 1.0);
    assert_eq!(fill(Some(-3.0)).a, 0.0);
    assert_eq!(fill(Some(f32::NAN)), p.hud_bg, "不是一个数：当作没给");
    assert_eq!(fill(Some(f32::INFINITY)), p.hud_bg, "无穷：也当作没给");
}

/// 两个颜色的色相一样（不管透明度）。
fn same_hue(a: Rgba, b: Rgba) -> bool {
    (a.r - b.r).abs() <= 0.012 && (a.g - b.g).abs() <= 0.012 && (a.b - b.b).abs() <= 0.012
}

/// 全透明的底：圆角矩形上只有边线，括号的形状上只有括号，字照画。压在画面上就只有线和字。
#[test]
fn a_transparent_fill_paints_nothing_but_lines_and_text() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for look in [
        HudStyle {
            opacity: Some(0.0),
            ..HudStyle::plain()
        },
        HudStyle {
            opacity: Some(0.0),
            ..HudStyle::viewfinder()
        },
    ] {
        let f = styled(&mut cx, true, Show::Styles, Some((760.0, 200.0)), look);
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            let quads = painted_boxes(window);
            let pill = find(window, "pill-wide");
            let painted_fill = quads
                .iter()
                .filter(|q| same_place(q.bounds, pill))
                .filter_map(|q| q.fill)
                .any(|c| c.a > 0.012);
            assert!(!painted_fill, "{look:?}：底色块这块地方没有铺任何东西");
            let ink = painted(window, "pill-wide-text");
            assert!(inside(ink, pill), "字照画、待在底色块里：{ink:?} {pill:?}");
        });
    }
}

/// 发光只画在底色块外头：贴着往外一圈一圈，越往外越淡，底色块里头一点不被染色（底色调透明了也不怕）。
/// 要自己画的形状连着发光的时候，底、括号对着底色块本身画，不因为给发光留了地方而缩一圈。
#[test]
fn the_glow_stays_outside_the_piece_and_the_shape_matches_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let p = test_palette(true);
    // 圆角矩形、全透明的底：画出来的全是色块，每一圈都量得到。
    let look = HudStyle {
        shape: HudShape::Square,
        opacity: Some(0.0),
        ..HudStyle::sci_fi()
    };
    let skin = HudSkin::new(look, p);
    let f = styled(&mut cx, true, Show::Styles, Some((760.0, 200.0)), look);
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        let quads = painted_boxes(window);
        let pill = find(window, "pill-wide");
        // 底色块里头只有字前面那截短线。
        // （底色块自己那圈边不算。）
        let within: Vec<&Painted> = quads
            .iter()
            .filter(|q| q.fill.is_some_and(|c| c.a > 0.012))
            .filter(|q| inside(q.bounds, pill) && !same_place(q.bounds, pill))
            .collect();
        assert_eq!(
            within.len(),
            1,
            "里头除了短线什么都没铺：{:?}",
            within[0].bounds
        );
        assert_eq!(within[0].bounds.size, size(px(2.0), px(10.0)));
        // 外头五圈：从贴着底色块起，每圈 0.8 像素宽，一个比一个淡。
        // 一圈是一条边的色块，gpui 把它拆成上下左右四块记着。从贴着底色块数起四圈，一圈一个颜色。
        let mut rings: Vec<(f32, Bounds<Pixels>)> = Vec::new();
        for ix in 0..4 {
            let ring = pill.dilate(px(1.0 + ix as f32));
            let alphas: Vec<f32> = quads
                .iter()
                .filter(|q| same_place(q.bounds, ring))
                .filter(|q| q.border.a > 0.0 && same_hue(q.border, skin.accent))
                .map(|q| q.border.a)
                .collect();
            assert!(
                !alphas.is_empty() && alphas.iter().all(|alpha| close(*alpha, alphas[0])),
                "一圈一个颜色：{ring:?} {alphas:?}"
            );
            rings.push((alphas[0], ring));
        }
        // 越往外越淡：最浓的那圈贴着底色块，最淡的几乎看不见。
        rings.sort_by(|a, b| b.0.total_cmp(&a.0));
        let alphas: Vec<f32> = rings.iter().map(|(alpha, _)| *alpha).collect();
        assert!(
            alphas.iter().zip(alphas[1..].iter()).all(|(a, b)| a > b)
                && alphas[0] < 0.6
                && alphas[3] < 0.06,
            "一个比一个淡：{alphas:?}"
        );
        for (rank, (_, ring)) in rings.iter().enumerate() {
            assert!(
                close(pxs(pill.left() - ring.left()), 1.0 + rank as f32),
                "第 {rank} 浓的圈离底色块多远：{ring:?} {pill:?}"
            );
        }
    });

    // 括号连着发光：给发光留的地方在紧贴底色块的那一层里，底和括号要对着底色块本身。
    let look = HudStyle {
        glow: true,
        ..HudStyle::viewfinder()
    };
    let skin = HudSkin::new(look, p);
    let f = styled(&mut cx, true, Show::Styles, Some((760.0, 200.0)), look);
    settle(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        let quads = painted_boxes(window);
        let pill = find(window, "pill-wide");
        let on_pill: Vec<&Painted> = quads
            .iter()
            .filter(|q| same_place(q.bounds, pill))
            .collect();
        assert!(
            on_pill
                .iter()
                .any(|q| q.fill.is_some_and(|c| near(c, skin.fill))),
            "底盖满底色块：{on_pill:?}"
        );
        let arms: Vec<Bounds<Pixels>> = quads
            .iter()
            .filter(|q| q.fill.is_some_and(|c| near(c, skin.accent)))
            .map(|q| q.bounds)
            .filter(|b| inside(*b, pill))
            .filter(|b| close(pxs(b.size.width), 1.0) || close(pxs(b.size.height), 1.0))
            .collect();
        assert_eq!(arms.len(), 8, "四个角各一横一竖");
        for arm in &arms {
            assert!(
                inside(*arm, pill)
                    && (close(pxs(arm.left() - pill.left()), 0.0)
                        || close(pxs(arm.right() - pill.right()), 0.0))
                    && (close(pxs(arm.top() - pill.top()), 0.0)
                        || close(pxs(arm.bottom() - pill.bottom()), 0.0)),
                "括号贴着底色块的角：{arm:?} {pill:?}"
            );
        }
    });
}

/// 字压在每套样式的底上都够 4.5：对着舞台的底色算，也对着纯白的画面算（更淡的那层底就是为亮画面留的），
/// 次要文字那一档也够；强调色的边线对底色看得清。深浅主题都这样。
#[test]
fn text_stays_readable_on_every_fill_in_both_themes() {
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        for look in styles() {
            let skin = HudSkin::new(look, p);
            for (under, name) in [(p.stage_bg, "舞台上"), (rgb(0xffffff), "纯白的画面上")]
            {
                let bg = Palette::over(skin.fill, under);
                let on = |ink| Palette::contrast(Palette::over(ink, bg), bg);
                let (text, muted) = (on(p.hud_text), on(p.hud_muted()));
                assert!(
                    text >= 4.5 && muted >= 4.5,
                    "{which} {look:?} {name}：字 {text:.2}、次要文字 {muted:.2}"
                );
            }
            if look.line == HudLine::Accent {
                let on = |under| Palette::contrast(skin.line, Palette::over(skin.fill, under));
                assert!(
                    on(p.stage_bg) >= 3.0 && on(rgb(0xffffff)) >= 3.0,
                    "{which} {look:?}：强调色的边线对底色看得清"
                );
            }
        }
    }
}

/// 舞台跟着样式换画框：切角的画框没有那圈占地方的边，画面铺满整个画框，HUD 离边 16 像素、不让切掉的角压着；
/// 括号的画框四个角上各有一横一竖的强调色短线；边线是强调色的画框，那一圈细线换成强调色、画面的大小不变。
#[test]
fn a_styled_stage_follows_the_shape_and_keeps_hud_off_the_cut_corners() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    for dark in [true, false] {
        let p = test_palette(dark);
        // 切角的画框。
        let f = styled(
            &mut cx,
            dark,
            stage(None, true, None, false, Hud::All, None),
            None,
            HudStyle::sci_fi(),
        );
        settle(&mut cx, &f);
        let sizes = f.host.read_with(&cx, |host, _| host.sizes());
        let last = sizes.last().copied().unwrap();
        assert!(
            close(last.0, 368.0) && close(last.1, 208.0),
            "切角的画框不留边的位置，画面铺满：{last:?}"
        );
        with(&mut cx, &f, |window, _| {
            let frame = find(window, "stage");
            let far = |id: &'static str, gap: f32| {
                assert!(
                    gap >= FRAME_CUT - 0.5,
                    "{id}：离画框的边该有 {FRAME_CUT}，只有 {gap}"
                );
            };
            for id in ["hud-tl", "hud-tc", "hud-tr"] {
                let b = find(window, id);
                far(id, pxs(b.top() - frame.top()));
                assert!(inside(b, frame), "{id}：还在画框里");
            }
            for id in ["hud-bl", "hud-bl2", "hud-bc", "hud-br"] {
                let b = find(window, id);
                far(id, pxs(frame.bottom() - b.bottom()));
                assert!(inside(b, frame), "{id}：还在画框里");
            }
            for id in ["hud-tl", "hud-bl", "hud-bl2"] {
                far(id, pxs(find(window, id).left() - frame.left()));
            }
            for id in ["hud-tr", "hud-br"] {
                far(id, pxs(frame.right() - find(window, id).right()));
            }
        });
        // 括号的画框。
        let f = styled(
            &mut cx,
            dark,
            stage(None, true, None, false, Hud::None, None),
            None,
            HudStyle::viewfinder(),
        );
        settle(&mut cx, &f);
        with(&mut cx, &f, |window, _| {
            let frame = find(window, "stage");
            let arms: Vec<Bounds<Pixels>> = painted_boxes(window)
                .into_iter()
                .filter(|q| q.fill.is_some_and(|c| near(c, p.accent_bg)))
                .map(|q| q.bounds)
                .collect();
            assert_eq!(arms.len(), 8, "四个角各一横一竖");
            for arm in &arms {
                let (w, h) = (pxs(arm.size.width), pxs(arm.size.height));
                assert!(
                    inside(*arm, frame)
                        && ((close(w, 1.0) && close(h, 18.0)) || (close(w, 18.0) && close(h, 1.0))),
                    "臂 18 长、1 粗，在画框里：{arm:?}"
                );
            }
            for (x, y) in [
                (frame.left(), frame.top()),
                (frame.right(), frame.top()),
                (frame.left(), frame.bottom()),
                (frame.right(), frame.bottom()),
            ] {
                let at_corner = arms
                    .iter()
                    .filter(|arm| {
                        (close(pxs(arm.left() - x), 1.0) || close(pxs(arm.right() - x), -1.0))
                            && (close(pxs(arm.top() - y), 1.0)
                                || close(pxs(arm.bottom() - y), -1.0))
                    })
                    .count();
                assert_eq!(
                    at_corner, 2,
                    "角上两条，离边 1 像素（边线里头）：{x:?} {y:?}"
                );
            }
        });
        // 边线是强调色的画框。
        let accent_line = HudStyle {
            shape: HudShape::Square,
            line: HudLine::Accent,
            ..HudStyle::default()
        };
        let f = styled(
            &mut cx,
            dark,
            stage(None, true, None, false, Hud::None, None),
            None,
            accent_line,
        );
        settle(&mut cx, &f);
        let sizes = f.host.read_with(&cx, |host, _| host.sizes());
        let last = sizes.last().copied().unwrap();
        assert!(
            close(last.0, 366.0) && close(last.1, 206.0),
            "圆角矩形那一类的画框边照旧占 1 像素：{last:?}"
        );
        with(&mut cx, &f, |window, _| {
            let frame = find(window, "stage");
            let lines: Vec<Painted> = painted_boxes(window)
                .into_iter()
                .filter(|q| q.fill.is_some_and(|c| near(c, p.accent_bg)))
                .collect();
            // 画的边是四块，各裁在一条 1 像素宽的边上：上下两条横的、左右两条竖的。
            let across = pxs(frame.size.width);
            let down = pxs(frame.size.height);
            let masks: Vec<Bounds<Pixels>> = lines.iter().map(|line| line.mask).collect();
            assert!(
                masks
                    .iter()
                    .all(|mask| same_place(*mask, frame) || inside(*mask, frame)),
                "都裁在画框的边上：{masks:?}"
            );
            assert!(
                masks
                    .iter()
                    .filter(|mask| {
                        close(pxs(mask.size.height), 1.0) && close(pxs(mask.size.width), across)
                    })
                    .count()
                    == 2,
                "上下两条横的：{masks:?}"
            );
            assert!(
                masks
                    .iter()
                    .filter(|mask| {
                        close(pxs(mask.size.width), 1.0)
                            && close(pxs(mask.size.height), down - 2.0)
                            && (close(pxs(mask.left() - frame.left()), 0.0)
                                || close(pxs(mask.right() - frame.right()), 0.0))
                    })
                    .count()
                    == 2,
                "左右两条竖的：{masks:?}"
            );
        });
    }
}
