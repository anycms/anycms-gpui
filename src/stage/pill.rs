//! HUD 的一枚提示：压在画面上的一句短话，可以带一个图标。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, TestSupportExt as _, Window, div, px, svg,
};

use crate::fields::part;
use crate::palette::Palette;

/// 一枚提示的高。
const HEIGHT: f32 = 22.0;
/// 左右各留的空白、图标和字之间的间距。
const PAD_X: f32 = 8.0;
const GAP: f32 = 5.0;
/// 图标的边长、一行字的高。
const ICON: f32 = 12.0;
const LINE_HEIGHT: f32 = 16.0;

/// 压在画面上的一枚提示（「按 Esc 或 F 退出全屏」）：深色的底 `hud_bg`、一圈细边、`hud_text` 的字。
/// 自己不带状态；要在无头测试里找它就给一个 [`HudPill::id`]。文字长了省略号截断，待在底色块的正中。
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
    palette: Palette,
    icon: Option<SharedString>,
    text: SharedString,
}

impl HudPill {
    /// 一枚提示。界面文字由应用给。
    pub fn new(palette: Palette, text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            palette,
            icon: None,
            text: text.into(),
        }
    }

    /// 字前面的图标，svg 路径。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 给它一个 `id`：它自己（图标加 `-icon`、文字加 `-text`）就能在无头测试里按 id 找到。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl RenderOnce for HudPill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            icon,
            text,
        } = self;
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
                .min_w_0()
                .truncate()
                .child(text.clone().test_text(text));
            match named("-text") {
                Some(id) => label.id(id).test_support().into_any_element(),
                None => label.into_any_element(),
            }
        };
        // 底色块：放得下就只有内容那么大；放不下先收缩，文字省略号截断，不把旁边的东西挤走。
        let pill = div()
            .min_w_0()
            .h(px(HEIGHT))
            .px(px(PAD_X))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(GAP))
            .rounded(p.r_md)
            .bg(p.hud_bg)
            .border_1()
            .border_color(p.hud_line())
            .text_xs()
            .line_height(px(LINE_HEIGHT))
            .text_color(p.hud_text)
            .children(icon)
            .child(label);
        let pill = match id {
            Some(id) => pill.id(id).test_support().into_any_element(),
            None => pill.into_any_element(),
        };
        // 外面这层是为了放进弹性的一排里也收得动（和 `StatusTag` 一样）。
        div()
            .flex()
            .flex_row()
            .items_center()
            .min_w(px(0.0))
            .max_w_full()
            .child(pill)
    }
}
