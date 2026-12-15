//! 一套样式配上调色板算出来的颜色，和按它画底的几个函数。圆角矩形的底、边还是普通的 `div`；
//! 切角、括号这两种形状和发光 `div` 画不出来，用 gpui 的路径和色块自己画（底下是 `canvas`）。

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{
    AnyElement, App, BorderStyle, Bounds, Div, FontWeight, Hsla, IntoElement, ParentElement as _,
    PathBuilder, Pixels, Point, Rgba, SharedString, Styled, Window, canvas, div, fill, point, px,
    quad, transparent_black,
};

use super::style::{HudFont, HudLine, HudMarker, HudShape, HudStyle};
use crate::palette::Palette;

/// 发光：贴着底色块往外一圈一圈地铺，每圈 1 像素宽、留这么多颜色，越往外越淡。几圈一共的宽就是给它留的地方。
const GLOW_STEP: f32 = 1.0;
const GLOW_ALPHAS: [f32; 4] = [0.5, 0.3, 0.14, 0.04];
pub(crate) const GLOW_PAD: f32 = GLOW_STEP * GLOW_ALPHAS.len() as f32;
/// 切角按短边的比例，和它的上下限。
const CUT: f32 = 0.28;
const CUT_RANGE: (f32, f32) = (4.0, 12.0);
/// 括号的臂按短边的比例，和它的上下限。
const ARM: f32 = 0.25;
const ARM_RANGE: (f32, f32) = (5.0, 14.0);
/// 选中时描的那圈边多粗。
const RING: f32 = 2.0;
/// 一截短线的宽和高、一条竖线的宽；括号的形状上竖线离括号多远。
const TICK: (f32, f32) = (2.0, 10.0);
const STRIPE: f32 = 3.0;
const STRIPE_INSET: f32 = 2.0;
/// 切了角的轮廓往外扩（往里缩）的时候，切口跟着变的比例：二减根号二（根号二减一）。
const FLARE_OUT: f32 = 2.0 - std::f32::consts::SQRT_2;
const FLARE_IN: f32 = std::f32::consts::SQRT_2 - 1.0;

/// 一套样式配上调色板算出来的、画的时候直接用的颜色。
#[derive(Clone, Copy)]
pub(crate) struct HudSkin {
    pub style: HudStyle,
    /// 底色。
    pub fill: Rgba,
    /// 边线的颜色；不描边是全透明的。
    pub line: Rgba,
    /// 强调色：边线、括号、记号用的。
    pub accent: Rgba,
    /// 发光的颜色。
    pub halo: Rgba,
}

impl HudSkin {
    pub fn new(style: HudStyle, p: Palette) -> Self {
        let accent = style.accent.unwrap_or(p.accent_bg);
        // 底色多不透明：不给、或者给的不是一个数，就照调色板的 `hud_bg`，它带多少透明就多少。
        let fill = match style.opacity {
            Some(opacity) if opacity.is_finite() => Rgba {
                a: opacity.clamp(0.0, 1.0),
                ..p.hud_bg
            },
            _ => p.hud_bg,
        };
        let line = match style.line {
            HudLine::Hairline => p.hud_line(),
            HudLine::Accent => accent,
            HudLine::None => CLEAR,
        };
        Self {
            style,
            fill,
            line,
            accent,
            halo: accent,
        }
    }

    /// 实底的小牌：底是状态色，不描边，括号用字色画，发光也是状态色。
    pub fn badge(style: HudStyle, p: Palette, fill: Rgba, text: Rgba) -> Self {
        Self {
            fill,
            line: CLEAR,
            accent: text,
            halo: fill,
            ..Self::new(style, p)
        }
    }

    /// 形状是 `div` 画得出的圆角矩形。
    pub fn is_rect(self) -> bool {
        !matches!(self.style.shape, HudShape::Cut | HudShape::Bracket)
    }

    /// 圆角。`tall` 是这块的高：胶囊两头全圆；画框（`frame`）上的胶囊是大圆角。
    pub fn radius(self, p: Palette, tall: f32, frame: bool) -> Pixels {
        match self.style.shape {
            HudShape::Rounded => p.r_md,
            HudShape::Capsule if frame => p.r_lg,
            HudShape::Capsule => px(tall / 2.0),
            _ => px(0.0),
        }
    }

    /// 切角切多大、括号的臂多长：按短边 `short` 算，对齐到半像素。
    pub fn notch(self, short: f32) -> f32 {
        let (ratio, (least, most)) = match self.style.shape {
            HudShape::Cut => (CUT, CUT_RANGE),
            HudShape::Bracket => (ARM, ARM_RANGE),
            _ => return 0.0,
        };
        let notch = (short * ratio).clamp(least, most).min(short / 2.0);
        (notch * 2.0).round() / 2.0
    }

    /// 发光要占的地方：底色块四周各留这么多，那一圈才放得下、也不会被裁掉。
    pub fn pad(self) -> Pixels {
        px(if self.style.glow { GLOW_PAD } else { 0.0 })
    }

    /// 字的字体和字重。
    pub fn lettering(self, cx: &App) -> Lettering {
        use gpui_kit::component::ActiveTheme as _;

        Lettering {
            mono: matches!(self.style.font, HudFont::Mono)
                .then(|| cx.theme().mono_font_family.clone()),
            weight: (self.style.weight != FontWeight::NORMAL).then_some(self.style.weight),
        }
    }

    /// 把一块底色块（连同它的字和图标）包起来，外面这层是为了放进弹性的一排、普通的块容器里都收得动
    /// （和 `StatusTag` 一样）。要发光的话给发光留出地方 [`Self::pad`]；形状要自己画、或者要发光的时候
    /// 再紧贴着底色块包一层，画的那一层摆在这层里、盖满它——外层在块容器里会被拉宽，不能摆在它里头。
    /// `tall` 是底色块的高。
    pub fn wrapped(self, p: Palette, piece: impl IntoElement, tall: f32) -> Div {
        let layer = self.layer(Some(tall), self.radius(p, tall, false), false);
        let wrap = |pad: Pixels| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .min_w(px(0.0))
                .max_w_full()
                .p(pad)
        };
        match layer {
            None => wrap(self.pad()).child(piece),
            Some(layer) => wrap(px(0.0)).child(
                div()
                    .relative()
                    .flex()
                    .flex_row()
                    .items_center()
                    .min_w(px(0.0))
                    .p(self.pad())
                    .child(layer)
                    .child(piece),
            ),
        }
    }

    /// 底色块：圆角、底色、边。发光和要自己画的形状不在这儿，由 [`Self::layer`] 画。
    pub fn plate(self, p: Palette, tall: f32) -> Div {
        if !self.is_rect() {
            return div();
        }
        let radius = self.radius(p, tall, false);
        let stripe = self.is_stripe();
        div()
            .rounded(radius)
            .bg(self.fill)
            .border_1()
            .border_color(self.line)
            .when(stripe, |plate| plate.relative())
            .when(stripe && radius > px(0.0), |plate| plate.overflow_hidden())
    }

    /// 画在底色块下面的一层：发光，和要自己画的形状（切角、括号）的底、边、竖条，摆在字和图标的下面。
    /// 发光只画在底色块外头，所以不管底色多透明都用得上它。它盖满紧贴着底色块的那一层，
    /// 底色块是它去掉四周留白的那一块。没有要画的东西就没有这一层。
    pub(super) fn layer(
        self,
        short: Option<f32>,
        radius: Pixels,
        ring: bool,
    ) -> Option<AnyElement> {
        if self.is_rect() && !self.style.glow {
            return None;
        }
        Some(
            canvas(
                |_, _, _| (),
                move |outer, (), window, _| paint_shape(window, outer, short, radius, self, ring),
            )
            .absolute()
            .inset_0()
            .into_any_element(),
        )
    }

    /// 是不是贴着左边的那条竖线。
    pub fn is_stripe(self) -> bool {
        self.style.marker == HudMarker::Stripe
    }

    /// 字前面的一截短线；样式没有记号、记号是竖线时没有。
    pub fn tick(self) -> Option<AnyElement> {
        (self.style.marker == HudMarker::Tick).then(|| {
            div()
                .flex_shrink_0()
                .w(px(TICK.0))
                .h(px(TICK.1))
                .bg(self.accent)
                .into_any_element()
        })
    }

    /// 贴着左边的一整条竖线，圆角矩形上它是底色块里的一层；切角和括号上由 [`Self::layer`] 画。
    /// `inset` 是它离底色块的四边多远：带边的底色块上边自己会让开，给 0；边画在上面的（占位块）给边的宽。
    pub fn stripe(self, inset: f32) -> Option<AnyElement> {
        (self.is_stripe() && self.is_rect()).then(|| {
            div()
                .absolute()
                .top(px(inset))
                .bottom(px(inset))
                .left(px(inset))
                .w(px(STRIPE))
                .bg(self.accent)
                .into_any_element()
        })
    }
}

/// 全透明：不铺的底、不描的边。
const CLEAR: Rgba = Rgba {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

/// 样式里管字的两样。
#[derive(Clone, Default)]
pub(crate) struct Lettering {
    /// 等宽字体的名字；`None` 是界面字体。
    pub mono: Option<SharedString>,
    /// 字重；平常的不用给。
    pub weight: Option<FontWeight>,
}

/// 把样式里管字的两样套上去。
pub(crate) fn lettered<S: Styled + FluentBuilder>(target: S, lettering: &Lettering) -> S {
    target
        .when_some(lettering.mono.clone(), |target, mono| {
            target.font_family(mono)
        })
        .when_some(lettering.weight, |target, weight| {
            target.font_weight(weight)
        })
}

/// 按样式画底色块底下、外头的东西：`outer` 是盖满紧贴着底色块那一层的地方，去掉四周留白是底色块。
fn paint_shape(
    window: &mut Window,
    outer: Bounds<Pixels>,
    short: Option<f32>,
    radius: Pixels,
    skin: HudSkin,
    ring: bool,
) {
    let b = snapped(outer.dilate(-skin.pad()), window.scale_factor());
    let short = short.unwrap_or_else(|| f32::from(b.size.width.min(b.size.height)));
    let notch = skin.notch(short);
    if skin.style.glow {
        glow_rings(
            window,
            b,
            skin.style.shape,
            f32::from(radius),
            notch,
            skin.halo,
        );
    }
    let stripe = skin.is_stripe();
    match skin.style.shape {
        HudShape::Cut => {
            paint_polygon(window, &chamfer(b, notch), skin.fill);
            // 左边一条：上头让开切掉的角。
            if stripe {
                let top = b.top() + px(notch);
                window.paint_quad(fill(
                    Bounds::from_corners(
                        point(b.left(), top),
                        point(b.left() + px(STRIPE), b.bottom()),
                    ),
                    skin.accent,
                ));
            }
            let (width, color) = match ring {
                true => (RING, skin.accent),
                false => (1.0, skin.line),
            };
            if color.a > 0.0 {
                stroke_cut(window, b, notch, width, color);
            }
        }
        HudShape::Bracket => {
            if skin.fill.a > 0.0 {
                window.paint_quad(fill(b, skin.fill));
            }
            // 竖线缩进到括号里头，不压着臂。
            if stripe {
                let inset = px(notch + STRIPE_INSET);
                window.paint_quad(fill(
                    Bounds::from_corners(
                        point(b.left(), b.top() + inset),
                        point(b.left() + px(STRIPE), b.bottom() - inset),
                    ),
                    skin.accent,
                ));
            }
            brackets(
                window,
                b,
                notch,
                match ring {
                    true => RING,
                    false => 1.0,
                },
                skin.accent,
            );
        }
        _ => {}
    }
}

/// 外面那圈发光：贴着底色块 `b` 往外一圈一圈地铺，越往外越淡。只画在底色块外头——底色调得再透明，
/// 也不会被它染上一层。圆角矩形是几圈只有边的色块；切角是几圈垫在切了角的轮廓外头的环。
fn glow_rings(
    window: &mut Window,
    b: Bounds<Pixels>,
    shape: HudShape,
    radius: f32,
    notch: f32,
    color: Rgba,
) {
    let mut from = 0.0;
    for alpha in GLOW_ALPHAS {
        let to = from + GLOW_STEP;
        let ink = Rgba {
            a: color.a * alpha,
            ..color
        };
        if matches!(shape, HudShape::Cut) {
            let outer = chamfer(b.dilate(px(to)), notch + to * FLARE_OUT);
            let inner = chamfer(b.dilate(px(from)), notch + from * FLARE_OUT);
            paint_ring(window, &outer, &inner, ink);
        } else {
            // 色块的边画在它自己的里头：拿这一圈的外沿当色块，边正好是这一圈。
            window.paint_quad(quad(
                b.dilate(px(to)),
                px(radius + to),
                transparent_black(),
                px(GLOW_STEP),
                Hsla::from(ink),
                BorderStyle::default(),
            ));
        }
        from = to;
    }
}

/// 对齐到设备的像素上：细线才不糊。
pub(super) fn snapped(b: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let snap = |v: Pixels| px((f32::from(v) * scale).round() / scale);
    Bounds::from_corners(
        point(snap(b.left()), snap(b.top())),
        point(snap(b.right()), snap(b.bottom())),
    )
}

/// 切了角的矩形 `b`：左上、右下各切掉 `notch`（超不过短边的一半）。六个顶点，
/// 从左上切口的一头起顺时针绕一圈。
pub(crate) fn chamfer(b: Bounds<Pixels>, notch: f32) -> [Point<Pixels>; 6] {
    let half = f32::from(b.size.width.min(b.size.height)) / 2.0;
    let cut = px(notch.min(half));
    [
        point(b.left() + cut, b.top()),
        point(b.right(), b.top()),
        point(b.right(), b.bottom() - cut),
        point(b.right() - cut, b.bottom()),
        point(b.left(), b.bottom()),
        point(b.left(), b.top() + cut),
    ]
}

/// 填一块多边形。
pub(super) fn paint_polygon(window: &mut Window, points: &[Point<Pixels>], color: Rgba) {
    if color.a <= 0.0 {
        return;
    }
    let mut path = PathBuilder::fill();
    trace(&mut path, points);
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// 填一圈环：外轮廓 `outer`、里头挖掉 `inner`（两个都是切了角的矩形）。
fn paint_ring(window: &mut Window, outer: &[Point<Pixels>], inner: &[Point<Pixels>], color: Rgba) {
    if color.a <= 0.0 {
        return;
    }
    let mut path = PathBuilder::fill();
    trace(&mut path, outer);
    path.close();
    trace(&mut path, inner);
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// 沿着 `points` 走一遍（不闭合）。
fn trace(path: &mut PathBuilder, points: &[Point<Pixels>]) {
    path.move_to(points[0]);
    for point in &points[1..] {
        path.line_to(*point);
    }
}

/// 沿着切了角的矩形 `b` 的边描一圈，`width` 粗的线整个落在矩形里头：往里缩半个线宽再描。
/// 斜的切口往里缩的时候切口变长：半个线宽的（根号二减一）倍。
pub(super) fn stroke_cut(
    window: &mut Window,
    b: Bounds<Pixels>,
    notch: f32,
    width: f32,
    color: Rgba,
) {
    let half = width / 2.0;
    let inner = b.dilate(-px(half));
    let points = chamfer(inner, notch + half * FLARE_IN);
    let mut path = PathBuilder::stroke(px(width));
    trace(&mut path, &points);
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// 四个角的括号：每个角一横一竖两条 `notch` 长、`width` 粗的线，贴着矩形 `b` 的边。
pub(super) fn brackets(
    window: &mut Window,
    b: Bounds<Pixels>,
    notch: f32,
    width: f32,
    color: Rgba,
) {
    let (thick, arm) = (px(width), px(notch));
    // 每个角：横的那条从 `x` 起、竖的那条从 `y` 起，朝着框里头（`dx`、`dy`）伸出去。
    for (x, y, dx, dy) in [
        (b.left(), b.top(), 1.0, 1.0),
        (b.right() - thick, b.top(), -1.0, 1.0),
        (b.left(), b.bottom() - thick, 1.0, -1.0),
        (b.right() - thick, b.bottom() - thick, -1.0, -1.0),
    ] {
        let start = |from: Pixels, way: f32| match way < 0.0 {
            true => from - arm + thick,
            false => from,
        };
        window.paint_quad(fill(
            Bounds::from_corners(point(start(x, dx), y), point(start(x, dx) + arm, y + thick)),
            color,
        ));
        window.paint_quad(fill(
            Bounds::from_corners(point(x, start(y, dy)), point(x + thick, start(y, dy) + arm)),
            color,
        ));
    }
}
