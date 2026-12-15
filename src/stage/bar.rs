//! HUD 的一条横栏：放几个数字（分辨率、帧率）。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, TestSupportExt as _, Window, div, px,
};

use crate::fields::part;
use crate::palette::Palette;

use super::edge::SharedRow;

/// 一条横栏的高。
const HEIGHT: f32 = 22.0;
/// 左右各留的空白。
const PAD_X: f32 = 8.0;
/// 格和分隔线之间的间距。
const GAP: f32 = 8.0;
/// 分隔线的宽和高、一行字的高。
const RULE: f32 = 1.0;
const RULE_HEIGHT: f32 = 10.0;
const LINE_HEIGHT: f32 = 16.0;

/// 压在画面上的一条横栏，放几个数字：「1920×1080」「60 fps」。深色的底 `hud_bg`、一圈细边、`hud_text` 的字，
/// 格和格之间一道细线；数字用等宽字体，跳动时不左右晃。自己不带状态；要在无头测试里找它就给一个
/// [`HudBar::id`]。放不下时本来长的那格先省略号截断，短的不动；什么都不出横栏。
///
/// ```no_run
/// use anycms_gpui::{HudBar, Palette};
///
/// fn stats(p: Palette) -> impl gpui_kit::IntoElement {
///     HudBar::new(p).child("1920×1080").child("60 fps").child("6.0 Mbps")
/// }
/// ```
#[derive(IntoElement)]
pub struct HudBar {
    id: Option<ElementId>,
    palette: Palette,
    cells: Vec<SharedString>,
    font: Option<SharedString>,
}

impl HudBar {
    /// 一条空的横栏。
    pub fn new(palette: Palette) -> Self {
        Self {
            id: None,
            palette,
            cells: Vec::new(),
            font: None,
        }
    }

    /// 一格：一个数字、一段短文字。从左到右排。
    pub fn child(mut self, text: impl Into<SharedString>) -> Self {
        self.cells.push(text.into());
        self
    }

    /// 等宽字体的名字；默认取 gpui-kit 主题的 `mono_font_family`。
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font = Some(family.into());
        self
    }

    /// 给它一个 `id`：它自己和每一格（加 `-cell-序号`）就能在无头测试里按 id 找到。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl RenderOnce for HudBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            cells,
            font,
        } = self;
        let mono = font.unwrap_or_else(|| cx.theme().mono_font_family.clone());
        // 几格和中间的细线排成一排：细线只有 1 像素，永远是「短的」，放不下时让的都是长的格子。
        let mut items: Vec<AnyElement> = Vec::new();
        for (ix, text) in cells.into_iter().enumerate() {
            if ix > 0 {
                items.push(
                    div()
                        .flex_shrink_0()
                        .w(px(RULE))
                        .h(px(RULE_HEIGHT))
                        .bg(p.hud_line())
                        .into_any_element(),
                );
            }
            let cell = div()
                .min_w_0()
                .truncate()
                .child(text.clone().test_text(text));
            items.push(match id.as_ref() {
                Some(id) => cell
                    .id(part(id, &format!("-cell-{ix}")))
                    .test_support()
                    .into_any_element(),
                None => cell.into_any_element(),
            });
        }
        let bar = div()
            .min_w_0()
            .h(px(HEIGHT))
            .px(px(PAD_X))
            .rounded(p.r_md)
            .bg(p.hud_bg)
            .border_1()
            .border_color(p.hud_line())
            .text_xs()
            .line_height(px(LINE_HEIGHT))
            .text_color(p.hud_text)
            .font_family(mono)
            .child(SharedRow { items, gap: GAP });
        let bar = match id {
            Some(id) => bar.id(id).test_support().into_any_element(),
            None => bar.into_any_element(),
        };
        // 外面这层是为了放进弹性的一排里也收得动（和 `StatusTag` 一样）。
        div()
            .flex()
            .flex_row()
            .items_center()
            .min_w(px(0.0))
            .max_w_full()
            .child(bar)
    }
}
