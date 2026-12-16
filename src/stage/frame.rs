//! 预览舞台：一块深色的画框，画面摆在中间，遮罩和 HUD 一层层往上叠。

use std::rc::Rc;

use gpui_kit::base::{RoundedFrameCover, TestTextExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, canvas, container_query, div, point, px,
};

use crate::fields::part;
use crate::palette::Palette;

use super::skin::{HudSkin, Lettering, brackets, lettered, paint_polygon, snapped, stroke_cut};
use super::style::{HudLine, HudShape, HudStyle};
use super::{Scrim, edge::Edge};

/// HUD 离画框的边这么多。
pub const HUD_INSET: f32 = 6.0;
/// 画框一圈边的宽。
const BORDER: f32 = 1.0;
/// 画框切角时切多大；切了角的画框上 HUD 离边也这么远，不让切掉的角压着。
pub(crate) const FRAME_CUT: f32 = 16.0;
/// 画框四个角上括号的臂多长。
const FRAME_ARM: f32 = 18.0;
/// 没有画面时中间那段话：标题和提示之间的间距、左右各留的空白、提示最多几行。
const MESSAGE_GAP: f32 = 4.0;
const MESSAGE_PAD: f32 = 12.0;
const MESSAGE_HINT_LINES: usize = 3;

/// 在可用区域 `(avail_w, avail_h)` 里，保持宽高比 `aspect`（宽比高）能放下的最大尺寸。
/// 舞台按它给画面算尺寸；别处要摆一块按比例缩放的东西也能用。
///
/// 宽、高不到 1 的（0、负数）当成 1；比例不到 0.05 的当成 0.05；不是有限数的（NaN、无穷）也照下限算。
/// 给出来的是小数，不取整。
///
/// ```
/// use anycms_gpui::fit_aspect_size;
///
/// // 横的画面放进偏高的框：宽占满，上下留空。
/// let (w, h) = fit_aspect_size(800.0, 600.0, 16.0 / 9.0);
/// assert!((w - 800.0).abs() < 1e-3 && (h - 450.0).abs() < 1e-3);
/// // 竖的画面放进横框：高占满，左右留空。
/// let (w, h) = fit_aspect_size(800.0, 600.0, 9.0 / 16.0);
/// assert!((h - 600.0).abs() < 1e-3 && (w - 337.5).abs() < 1e-2);
/// ```
pub fn fit_aspect_size(avail_w: f32, avail_h: f32, aspect: f32) -> (f32, f32) {
    let floor = |value: f32, floor: f32| if value.is_finite() { value } else { floor }.max(floor);
    let w = floor(avail_w, 1.0);
    let h = floor(avail_h, 1.0);
    let aspect = floor(aspect, 0.05);
    if w / h > aspect {
        (h * aspect, h)
    } else {
        (w, w / aspect)
    }
}

/// 画画面：给画面的宽、高（已经按比例算好），给出这一帧的画面。
type PictureRenderer = Rc<dyn Fn(Pixels, Pixels, &mut Window, &mut App) -> AnyElement>;

/// 预览舞台：一块圆角带边的画框，底色是调色板的 `stage_bg`，里面的东西出不了框。占满外层给的地方：
/// 弹性容器（`div().flex().flex_col()`）里是剩下的那一块，定高的容器里是整个容器，和 [`crate::LogConsole`] 一样。
///
/// 从下往上：画面（或者没有画面时中间的那段话）、遮罩、HUD。舞台自己在窗口里什么都不记。
#[derive(IntoElement)]
pub struct Stage {
    id: ElementId,
    palette: Palette,
    fit: Option<f32>,
    picture: Option<PictureRenderer>,
    message: Option<(SharedString, SharedString)>,
    scrim: Option<Scrim>,
    /// 舞台底下那块的颜色，盖圆角外面那一小块用。
    backdrop: Rgba,
    style: Option<HudStyle>,
    top: Edge,
    bottom: Edge,
}

impl Stage {
    /// 一块空的画框。`id` 用给它里面的元素起名，同一个窗口里别重名。
    pub fn new(palette: Palette, id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            palette,
            fit: None,
            picture: None,
            message: None,
            scrim: None,
            backdrop: palette.panel_bg,
            style: None,
            top: Edge::new(),
            bottom: Edge::new(),
        }
    }

    /// 舞台底下那块的颜色，圆角外面那一小块拿它盖住。
    ///
    /// gpui 裁东西只认直角，画面铺到角上时，圆弧外面会露出画面的方角；舞台在四个角上拿这个颜色把那一小块盖掉，
    /// 看上去就是沿着圆弧裁的（切角的样式下盖掉的是切掉的那两个角）。默认是调色板的 `panel_bg`，也就是
    /// 页签页内容框的底色：舞台摆在页签页里不用调；摆在别的底色上（浮出的窗口是 `app_bg`，或者自己画的卡片）
    /// 就告诉它，不然四个角上会露一点别的颜色。
    pub fn backdrop(mut self, color: impl Into<Rgba>) -> Self {
        self.backdrop = color.into();
        self
    }

    /// 换一套 HUD 的样式（[`HudStyle`]），画框跟着走：圆角、切角，或者四个角上画括号；边线是强调色的时候
    /// 画框的细线也换成强调色。压在上面的东西是应用给的，要它们跟着换，各自再调 `.style(..)`。
    /// 切角的画框上 HUD 离边 16 像素（默认 6），不让切掉的角压着。不给就是小圆角的画框。
    pub fn style(mut self, style: HudStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// 画面按这个比例（宽比高）缩放、居中，放不下的地方露出舞台的底色。不给就铺满画框。
    pub fn fit(mut self, aspect: f32) -> Self {
        self.fit = Some(aspect);
        self
    }

    /// 画面：每一帧调一次，拿到画面的宽、高（已经按 [`Stage::fit`] 算好），给出这一帧的画面，
    /// 多半是 `img(..).w(w).h(h)`。画框多大要到布局之后才知道，所以这个闭包也是布局之后才调，
    /// 同一帧画出来的尺寸就是准的。不给画面（画面还没来的时候应用先不给）才画 [`Stage::message`] 那段话。
    pub fn picture<P>(
        mut self,
        picture: impl Fn(Pixels, Pixels, &mut Window, &mut App) -> P + 'static,
    ) -> Self
    where
        P: IntoElement + 'static,
    {
        self.picture = Some(Rc::new(move |w, h, window, cx| {
            picture(w, h, window, cx).into_any_element()
        }));
        self
    }

    /// 没有画面时在画框正中写的一段话：一行标题、一行提示（次要文字的颜色，长了换行，最多三行）。
    /// 提示不给就传空的。给了 [`Stage::picture`] 就不画这段。
    pub fn message(
        mut self,
        title: impl Into<SharedString>,
        hint: impl Into<SharedString>,
    ) -> Self {
        self.message = Some((title.into(), hint.into()));
        self
    }

    /// 盖在画面上的遮罩（[`Scrim`]），压在画面和中间那段话的上面、HUD 的下面。
    pub fn scrim(mut self, scrim: Scrim) -> Self {
        self.scrim = Some(scrim);
        self
    }

    /// HUD：左上角。多调几次就多几样，从左到右排。
    pub fn top_left(mut self, item: impl IntoElement) -> Self {
        self.top.left.push(item.into_any_element());
        self
    }

    /// HUD：上边正中。
    pub fn top(mut self, item: impl IntoElement) -> Self {
        self.top.center.push(item.into_any_element());
        self
    }

    /// HUD：右上角。多调几次就多几样，从左到右排。
    pub fn top_right(mut self, item: impl IntoElement) -> Self {
        self.top.right.push(item.into_any_element());
        self
    }

    /// HUD：左下角。多调几次就多几样，从左到右排。
    pub fn bottom_left(mut self, item: impl IntoElement) -> Self {
        self.bottom.left.push(item.into_any_element());
        self
    }

    /// HUD：下边正中。
    pub fn bottom(mut self, item: impl IntoElement) -> Self {
        self.bottom.center.push(item.into_any_element());
        self
    }

    /// HUD：右下角。多调几次就多几样，从左到右排。
    pub fn bottom_right(mut self, item: impl IntoElement) -> Self {
        self.bottom.right.push(item.into_any_element());
        self
    }
}

/// 切了角的画框：切掉的两个角拿舞台底下的颜色盖住（画面是按直角裁的），再沿着切了角的边描一圈。
fn paint_cut_frame(window: &mut Window, frame: Bounds<Pixels>, backdrop: Rgba, line: Rgba) {
    let frame = snapped(frame, window.scale_factor());
    // 多盖一点，描边压在它上面，接缝处不漏。
    let reach = FRAME_CUT + 0.75;
    for (x, y, dx, dy) in [
        (frame.left(), frame.top(), 1.0, 1.0),
        (frame.right(), frame.bottom(), -1.0, -1.0),
    ] {
        paint_polygon(
            window,
            &[
                point(x, y),
                point(x + px(reach * dx), y),
                point(x, y + px(reach * dy)),
            ],
            backdrop,
        );
    }
    stroke_cut(window, frame, FRAME_CUT, 1.0, line);
}

impl RenderOnce for Stage {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            fit,
            picture,
            message,
            scrim,
            backdrop,
            style,
            top,
            bottom,
        } = self;
        let skin = style.map(|style| HudSkin::new(style, p));
        let shape = style.map_or(HudShape::Rounded, |style| style.shape);
        // 画框的圆角：胶囊在画框上是大圆角；直角、切角、括号都是直角的。
        let radius = match shape {
            HudShape::Rounded => p.r_md,
            HudShape::Capsule => p.r_lg,
            _ => px(0.0),
        };
        let cut = matches!(shape, HudShape::Cut);
        // 画框总有一圈细线：样式的边线是强调色的时候换成强调色。
        let line = match style.map(|style| style.line) {
            Some(HudLine::Accent) => skin.map_or(p.border, |skin| skin.accent),
            _ => p.border,
        };
        // 切了角的画框上 HUD 离边远一些，不让切掉的角压着。
        let inset = match cut {
            true => FRAME_CUT,
            false => HUD_INSET,
        };
        let inner = (f32::from(radius) - BORDER).max(0.0);
        let cover = RoundedFrameCover::uniform(radius)
            .frame_border(px(BORDER))
            .backdrop(backdrop.into());
        let lettering = skin.map_or_else(Lettering::default, |skin| skin.lettering(cx));
        // 有画面：等布局完，知道画框多大了，再按比例算出画面的尺寸去画。
        // 底下是 gpui 自己的 `container_query`：内容到布局之后才建，所以同一帧就是准的。
        let content: AnyElement = match picture {
            Some(draw) => {
                let inner_id = id.clone();
                container_query(move |size, window, cx| {
                    let (w, h) = match fit {
                        Some(aspect) => {
                            fit_aspect_size(f32::from(size.width), f32::from(size.height), aspect)
                        }
                        None => (f32::from(size.width), f32::from(size.height)),
                    };
                    div()
                        .id(part(&inner_id, "-picture"))
                        .test_support()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        // 画面的框就是算出来的那么大，应用给的东西再大也裁在这里头。
                        .child(
                            div()
                                .flex_shrink_0()
                                .w(px(w))
                                .h(px(h))
                                .overflow_hidden()
                                .child(draw(px(w), px(h), window, cx)),
                        )
                })
                .rounded(px(inner))
                .overflow_hidden()
                .into_any_element()
            }
            None => match message {
                Some((title, hint)) => lettered(
                    div()
                        .id(part(&id, "-message"))
                        .test_support()
                        .absolute()
                        .inset_0()
                        .px(px(MESSAGE_PAD))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(MESSAGE_GAP))
                        .child(
                            div()
                                .id(part(&id, "-title"))
                                .test_support()
                                .min_w_0()
                                .max_w_full()
                                .truncate()
                                .text_sm()
                                .text_color(p.hud_text)
                                .role(Role::Label)
                                .aria_value(title.clone())
                                .child(title.clone().test_text(title)),
                        )
                        .when(!hint.is_empty(), |block| {
                            block.child(
                                div()
                                    .id(part(&id, "-hint"))
                                    .test_support()
                                    .min_w_0()
                                    .max_w_full()
                                    .line_clamp(MESSAGE_HINT_LINES)
                                    .text_center()
                                    .text_xs()
                                    .text_color(p.hud_muted())
                                    .role(Role::Label)
                                    .aria_value(hint.clone())
                                    .child(hint.clone().test_text(hint)),
                            )
                        }),
                    &lettering,
                )
                .into_any_element(),
                None => div().into_any_element(),
            },
        };
        // 画框上要自己画的那一层，盖在最上面：切角是盖掉两个角、描一圈边；括号是四个角上的括号。
        let decor = match shape {
            HudShape::Cut => Some(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| paint_cut_frame(window, bounds, backdrop, line),
                )
                .absolute()
                .inset_0()
                .into_any_element(),
            ),
            HudShape::Bracket => {
                let accent = skin.map_or(p.accent_bg, |skin| skin.accent);
                Some(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            brackets(
                                window,
                                snapped(bounds, window.scale_factor()),
                                FRAME_ARM,
                                1.0,
                                accent,
                            )
                        },
                    )
                    .absolute()
                    .inset_0()
                    .into_any_element(),
                )
            }
            _ => None,
        };
        div()
            .id(id.clone())
            .test_support()
            .size_full()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .relative()
            .flex()
            .flex_col()
            .bg(p.stage_bg)
            .rounded(radius)
            // 切了角的画框边是自己描的，不占地方：画面铺满整个画框。
            .when(!cut, |frame| frame.border_1().border_color(line))
            .overflow_hidden()
            .text_color(p.hud_text)
            .child(content)
            .children(scrim)
            .when(!top.is_empty(), |frame| {
                frame.child(top.render(&id, p, "top", true, inset))
            })
            .when(!bottom.is_empty(), |frame| {
                frame.child(bottom.render(&id, p, "bottom", false, inset))
            })
            // 最后盖圆角：底下是 gpui-kit 的 `RoundedFrameCover`。带边框的元素里，子元素本来就画不到边框那一圈，
            // 所以要盖的只有边框里头、圆弧外头那一小块。盖板靠「往上挪一个自己的高」回到框的顶上，
            // 前面得先摆一块和它一样高的占位（gpui-kit 自己也这么摆）。直角的画框上它什么都不画。
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .child(div().size_full())
                    .child(cover),
            )
            .children(decor)
    }
}
