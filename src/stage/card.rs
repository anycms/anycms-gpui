//! HUD 的占位块：画面还没出来的时候，摆在画面的位置上。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Rgba,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, px, svg,
};

use crate::fields::{here, part};
use crate::palette::Palette;

use super::skin::{HudSkin, lettered};
use super::style::HudStyle;

/// 四周的留白、图标和两行字之间的间距；图标的边长、一行字的高。
const PAD: f32 = 8.0;
const GAP: f32 = 4.0;
const ICON: f32 = 18.0;
const LINE_HEIGHT: f32 = 16.0;
/// 没选中时一圈细边的宽，选中时描边的宽。
const BORDER: f32 = 1.0;
const RING: f32 = 2.0;

/// 画面还没出来时的占位块：一个图标、一句话、一行提示，摆在画面的位置上。深色的底 `hud_bg`；没选中时
/// 一圈细边，选中了描一圈强调色的边（[`HudCard::selected`]）。多大由外层定，占满外层给的地方。
/// 自己不带状态；要在无头测试里找它就给一个 [`HudCard::id`]。两行字长了都省略号截断，不出块。
/// 两行字都是 `Label` 节点，读屏软件念得到；没给 `id` 的话节点的 id 取自调用处。
/// 样式跟着 [`HudStyle`] 走（[`HudCard::style`]）：形状、边线、底色、记号里的竖线、字体；
/// 占位块一排排贴着摆，不发光。
///
/// ```no_run
/// use anycms_gpui::{HudCard, Palette};
///
/// fn waiting(p: Palette) -> impl gpui_kit::IntoElement {
///     HudCard::new(p, "摄像头").icon("icons/camera.svg").hint("正在等待画面帧…")
/// }
/// ```
#[derive(IntoElement)]
pub struct HudCard {
    id: Option<ElementId>,
    /// 没给 `id` 时两行字的节点 id 从它派生：取自调用处。
    caller: ElementId,
    palette: Palette,
    icon: Option<SharedString>,
    title: SharedString,
    hint: Option<(SharedString, Option<Rgba>)>,
    selected: bool,
    style: HudStyle,
}

impl HudCard {
    /// 一块占位：一句话。自己不带状态，不用 `id`。
    #[track_caller]
    pub fn new(palette: Palette, title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            caller: here(),
            palette,
            icon: None,
            title: title.into(),
            hint: None,
            selected: false,
            style: HudStyle::default(),
        }
    }

    /// 图标，svg 路径，强调色。不给就没有图标。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 一行小字：在等什么、为什么没出来。次要文字的颜色，要用别的颜色接着调 [`HudCard::hint_color`]。
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some((hint.into(), None));
        self
    }

    /// 提示的颜色：出错的用调色板的 `warn`、`danger`。
    pub fn hint_color(mut self, color: Rgba) -> Self {
        self.hint = self.hint.map(|(hint, _)| (hint, Some(color)));
        self
    }

    /// 选中了：描一圈强调色的边。选没选中肉眼分得开，块的大小不跟着变。
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// 换一套样式：形状、边线、底色、记号里的竖线、字体都照它来。不发光。
    pub fn style(mut self, style: HudStyle) -> Self {
        self.style = style;
        self
    }

    /// 给它一个 `id`：它自己、图标（加 `-icon`）、两行字（加 `-title`、`-hint`）和选中的那圈边（加 `-ring`，
    /// 形状要自己画的样式下这圈边是画出来的，没有这个元素）就能在无头测试里按 id 找到。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// 没选中时那圈细边的颜色。
    #[cfg(test)]
    pub(crate) fn border(&self) -> Rgba {
        HudSkin::new(self.style, self.palette).line
    }

    /// 选中时描边的颜色。
    #[cfg(test)]
    pub(crate) fn ring(&self) -> Rgba {
        HudSkin::new(self.style, self.palette).accent
    }
}

impl RenderOnce for HudCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            icon,
            title,
            hint,
            selected,
            style,
            caller,
        } = self;
        let mut skin = HudSkin::new(style, p);
        // 占位块一排排贴着摆，发光会压到隔壁：不发光。
        skin.style.glow = false;
        let lettering = skin.lettering(cx);
        let radius = skin.radius(p, 0.0, false);
        // 字的节点总要有 id：给了就从它派生，没给就从调用处。
        let text_id = id.clone().unwrap_or(caller);
        let named = |suffix: &str| id.as_ref().map(|id| part(id, suffix));
        // 内容一层：圆角、裁切都在这一层上，长了的字截断在里头。
        // 形状要自己画的样式下，底、边（选中时是那圈粗边）、竖线由 `skin.layer` 画在它的下面。
        let body = div()
            .absolute()
            .inset_0()
            .when(skin.is_rect(), |body| body.rounded(radius).bg(skin.fill))
            .overflow_hidden()
            .p(px(PAD))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(GAP))
            .text_center()
            .text_color(p.hud_text)
            .children(skin.stripe(BORDER))
            .children(icon.map(|path| {
                let icon = svg()
                    .path(path)
                    .flex_shrink_0()
                    .size(px(ICON))
                    .text_color(skin.accent);
                match named("-icon") {
                    Some(id) => icon.id(id).test_support().into_any_element(),
                    None => icon.into_any_element(),
                }
            }))
            .child({
                let line = div()
                    .id(part(&text_id, "-title"))
                    .test_support()
                    .w_full()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .line_height(px(LINE_HEIGHT))
                    .role(Role::Label)
                    .aria_value(title.clone())
                    .child(title.clone().test_text(title));
                line.into_any_element()
            })
            .children(hint.map(|(hint, color)| {
                let line = div()
                    .id(part(&text_id, "-hint"))
                    .test_support()
                    .w_full()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .line_height(px(LINE_HEIGHT))
                    .text_color(color.unwrap_or_else(|| p.hud_muted()))
                    .role(Role::Label)
                    .aria_value(hint.clone())
                    .child(hint.clone().test_text(hint));
                line.into_any_element()
            }));
        let body = lettered(body, &lettering);
        let card = div()
            .relative()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .children(skin.layer(None, radius, selected))
            .child(body);
        // 圆角矩形上边画在内容上面：没选中是一圈细边；选中了再压一圈强调色的粗边，盖在细边上。
        let card = match skin.is_rect() {
            false => card,
            true => card.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border(px(BORDER))
                    .border_color(skin.line),
            ),
        };
        let card = match (skin.is_rect(), selected) {
            (true, true) => {
                let ring = div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border(px(RING))
                    .border_color(skin.accent);
                match named("-ring") {
                    Some(id) => card.child(ring.id(id).test_support()),
                    None => card.child(ring),
                }
            }
            _ => card,
        };
        match id {
            Some(id) => card.id(id).test_support().into_any_element(),
            None => card.into_any_element(),
        }
    }
}
