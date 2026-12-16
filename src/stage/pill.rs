//! HUD 的一枚提示：压在画面上的一句短话，可以带一个图标。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    px, svg,
};

use crate::fields::{here, part};
use crate::palette::Palette;

use super::skin::{HudSkin, lettered};
use super::style::HudStyle;

/// 一枚提示的高。
const HEIGHT: f32 = 22.0;
/// 左右各留的空白、图标和字之间的间距。
const PAD_X: f32 = 8.0;
const GAP: f32 = 5.0;
/// 图标的边长、一行字的高、圆角矩形上那圈边的宽。
const ICON: f32 = 12.0;
const LINE_HEIGHT: f32 = 16.0;
const BORDER: f32 = 1.0;

/// 压在画面上的一枚提示（「按 Esc 或 F 退出全屏」）：深色的底 `hud_bg`、一圈细边、`hud_text` 的字。
/// 自己不带状态；要在无头测试里找它就给一个 [`HudPill::id`]。文字长了省略号截断，待在底色块的正中。
/// 字是个 `Label` 节点，读屏软件念得到；没给 `id` 的话节点的 id 取自调用处。
/// 样式跟着 [`HudStyle`] 走（[`HudPill::style`]），不给就是上面这个样子。
///
/// ```no_run
/// use anycms_gpui::{HudPill, Palette};
///
/// fn hint(p: Palette) -> impl gpui_kit::IntoElement {
///     HudPill::new(p, "按 Esc 或 F 退出全屏")
/// }
/// ```
#[derive(IntoElement)]
pub struct HudPill {
    id: Option<ElementId>,
    /// 没给 `id` 时文字的节点 id 从它派生：取自调用处。
    caller: ElementId,
    palette: Palette,
    icon: Option<SharedString>,
    text: SharedString,
    style: HudStyle,
}

impl HudPill {
    /// 一枚提示。界面文字由应用给。
    #[track_caller]
    pub fn new(palette: Palette, text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            caller: here(),
            palette,
            icon: None,
            text: text.into(),
            style: HudStyle::default(),
        }
    }

    /// 字前面的图标，svg 路径。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 换一套样式：形状、边线、底色、发光、记号、字体都照它来。
    pub fn style(mut self, style: HudStyle) -> Self {
        self.style = style;
        self
    }

    /// 给它一个 `id`：它自己（图标加 `-icon`、文字加 `-text`）就能在无头测试里按 id 找到。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl RenderOnce for HudPill {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            icon,
            text,
            style,
            caller,
        } = self;
        let skin = HudSkin::new(style, p);
        let lettering = skin.lettering(cx);
        // 字的节点总要有 id：给了就从它派生，没给就从调用处。
        let text_id = id.clone().unwrap_or(caller);
        let named = |suffix: &str| id.as_ref().map(|id| part(id, suffix));
        let icon = icon.map(|path| {
            let icon = svg()
                .path(path)
                .flex_shrink_0()
                .size(px(ICON))
                .text_color(p.hud_text);
            match named("-icon") {
                Some(id) => icon.id(id).test_support().into_any_element(),
                None => icon.into_any_element(),
            }
        });
        let label = {
            let label = div()
                .id(part(&text_id, "-text"))
                .test_support()
                .min_w_0()
                .truncate()
                .role(Role::Label)
                .aria_value(text.clone())
                .child(text.clone().test_text(text));
            label.into_any_element()
        };
        // 字离两头的空白：圆角矩形上那一圈边占了 1 像素，自己画的形状没有边，留得一样宽。
        let inset = PAD_X
            + match skin.is_rect() {
                true => 0.0,
                false => BORDER,
            };
        // 底色块：放得下就只有内容那么大；放不下先收缩，文字省略号截断，不把旁边的东西挤走。
        let pill = skin
            .plate(p, HEIGHT)
            .min_w_0()
            .h(px(HEIGHT))
            .px(px(inset))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(GAP))
            .text_xs()
            .line_height(px(LINE_HEIGHT))
            .text_color(p.hud_text)
            .children(skin.tick())
            .children(icon)
            .child(label)
            .children(skin.stripe(0.0));
        let pill = lettered(pill, &lettering);
        let pill = match id {
            Some(id) => pill.id(id).test_support().into_any_element(),
            None => pill.into_any_element(),
        };
        skin.wrapped(p, pill, HEIGHT)
    }
}
