//! 状态标签：业务状态的一枚小标签，「已完成」「待付款」。列表页状态那一列、页头标题旁边、别处枚举出来的
//! 几种状态都用它。
//!
//! 字是这种状态的颜色，底是它掺淡的；字对底色的对比度不低于 4.5，不够的字色用 [`Palette::ensure_contrast`]
//! 调到达标。文字长了收缩、省略号截断，待在底色块的正中，不把旁边的东西挤走。
//!
//! [`StatusTag::solid`] 是实底的小牌（「输出」「预览」）：底是状态色的实色，字是黑白里对底色对比度高的那个，
//! 压在深浅画面上都看得清。小牌摆在画面上、要跟着 HUD 的样式走的时候再调 [`StatusTag::hud`]：
//! 形状、字重、字体、发光照样式来，颜色还是状态色的。
//!
//! ```no_run
//! use anycms_gpui::{Palette, StatusTag};
//! use gpui_kit::IntoElement as _;
//!
//! fn tags(p: Palette) -> Vec<gpui_kit::AnyElement> {
//!     vec![
//!         StatusTag::new(p, "已完成").ok().into_any_element(),
//!         StatusTag::new(p, "待付款").warn().dot().into_any_element(),
//!         StatusTag::new(p, "输出").solid().danger().into_any_element(),
//!     ]
//! }
//! ```

use gpui_kit::base::TestTextExt as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Rgba,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, px,
};

use crate::fields::{here, part};
use crate::palette::Palette;
use crate::stage::{HudShape, HudSkin, HudStyle, Lettering, lettered};

/// 标签的高。
const HEIGHT: f32 = 20.0;
/// 底色掺淡多少。
const TINT: f32 = 0.16;
/// 字对自己底色至少要有的对比度，和 [`Palette::text_faint`] 是同一条线。
const MIN_CONTRAST: f32 = 4.5;
/// 圆点的直径。
const DOT: f32 = 6.0;

/// 状态的五种深浅。各有同名的写法（[`StatusTag::neutral`]、[`StatusTag::info`] …）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Severity {
    /// 中性：灰。「已取消」「草稿」这类。
    #[default]
    Neutral,
    /// 信息：强调色。「已发货」「进行中」。
    Info,
    /// 成功。
    Ok,
    /// 警告：「待付款」「即将到期」。
    Warn,
    /// 危险：「已作废」「出错」。
    Danger,
}

impl Severity {
    /// 这种状态在调色板里的颜色。
    pub fn color(self, p: Palette) -> Rgba {
        match self {
            Self::Neutral => p.text_muted,
            Self::Info => p.accent_bg,
            Self::Ok => p.ok,
            Self::Warn => p.warn,
            Self::Danger => p.danger,
        }
    }

    /// 全部五种，按淡到浓排。
    pub fn all() -> [Severity; 5] {
        [
            Severity::Neutral,
            Severity::Info,
            Severity::Ok,
            Severity::Warn,
            Severity::Danger,
        ]
    }
}

/// 一枚状态标签。自己不带状态，不用 `id`；要在无头测试里找它就给一个（[`StatusTag::id`]）。
/// 字是个 `Label` 节点，读屏软件念得到；没给 `id` 的话节点的 id 取自调用处，循环里画好几个的要给。
#[derive(IntoElement)]
pub struct StatusTag {
    id: Option<ElementId>,
    /// 没给 `id` 时文字的节点 id 从它派生：取自调用处。
    caller: ElementId,
    palette: Palette,
    text: SharedString,
    severity: Severity,
    /// 五种以外自己给的颜色；给了它就不看 `severity`。
    color: Option<Rgba>,
    /// 实底的小牌：底是状态色的实色，不是掺淡的。
    solid: bool,
    dot: bool,
    /// 压在画面上的时候跟着走的 HUD 样式。
    hud: Option<HudStyle>,
}

impl StatusTag {
    /// 一枚中性的标签；颜色用 [`StatusTag::severity`]、[`StatusTag::ok`] 这些换。
    #[track_caller]
    pub fn new(palette: Palette, text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            caller: here(),
            palette,
            text: text.into(),
            severity: Severity::Neutral,
            color: None,
            solid: false,
            dot: false,
            hud: None,
        }
    }

    /// 给它一个 `id`，同一个窗口里别重名：标签本身、圆点（加 `-dot`）和文字（加 `-text`）
    /// 就能在无头测试里按 id 找到。循环里在同一个父节点下画好几个的也要给，不然字的重名。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// 五种里的一种。
    pub fn severity(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self.color = None;
        self
    }

    /// 中性，灰。
    pub fn neutral(self) -> Self {
        self.severity(Severity::Neutral)
    }

    /// 信息，强调色。
    pub fn info(self) -> Self {
        self.severity(Severity::Info)
    }

    /// 成功。
    pub fn ok(self) -> Self {
        self.severity(Severity::Ok)
    }

    /// 警告。
    pub fn warn(self) -> Self {
        self.severity(Severity::Warn)
    }

    /// 危险。
    pub fn danger(self) -> Self {
        self.severity(Severity::Danger)
    }

    /// 五种以外自己给颜色：字是它，底是它掺淡的，字一样调到对底色够 4.5。
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// 字前面加一个实心的小圆点，和字一个颜色。
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }

    /// 实底的小牌（「输出」「预览」）：底是状态色的实色，字是黑白里对底色对比度高的那个（不够 4.5 再调）。
    /// 不透明，压在深浅画面上都看得清；形状、圆点和淡底的一样。
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }

    /// 摆在画面上、跟着 HUD 的样式走：形状、字重、字体、发光照 [`HudStyle`] 来，颜色还是状态色的（发光也是）；
    /// 括号的形状下四个角用字色画。样式里的边线、底色、记号对小牌不起作用，它有自己的（圆点是 `.dot()`）。
    pub fn hud(mut self, style: HudStyle) -> Self {
        self.hud = Some(style);
        self
    }

    /// 字色和底色：淡底的底是状态色掺淡的，字是状态色调到对底色够 4.5 的；实底的底是状态色的实色，
    /// 字是黑白里挑的。
    pub(crate) fn colors(&self) -> (Rgba, Rgba) {
        let color = self
            .color
            .unwrap_or_else(|| self.severity.color(self.palette));
        match self.solid {
            true => solid_colors(color),
            false => status_colors(self.palette, color),
        }
    }
}

/// 一种颜色当实底小牌用时的字色和底色：底是它自己（不透明），字从 [`Palette::on_color`] 挑出的黑或白出发，
/// 对底色不够 4.5 再用 [`Palette::ensure_contrast`] 调。
pub(crate) fn solid_colors(color: Rgba) -> (Rgba, Rgba) {
    let bg = Rgba { a: 1.0, ..color };
    let text = Palette::ensure_contrast(Palette::on_color(bg), bg, MIN_CONTRAST);
    (text, bg)
}

/// 一种颜色当标签用时的字色和底色。字对着「淡底压在 `panel_bg` 上」算对比度：标签平常就摆在面板、
/// 卡片、表格行上，都是这个底。
pub(crate) fn status_colors(p: Palette, color: Rgba) -> (Rgba, Rgba) {
    let bg = Palette::tint(color, TINT);
    let text = Palette::ensure_contrast(color, Palette::over(bg, p.panel_bg), MIN_CONTRAST);
    (text, bg)
}

impl RenderOnce for StatusTag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (text, bg) = self.colors();
        let p = self.palette;
        let id = self.id;
        let hud = self.hud.map(|style| HudSkin::badge(style, p, bg, text));
        let lettering = hud.map_or_else(Lettering::default, |hud| hud.lettering(cx));
        let named = |suffix: &str| id.as_ref().map(|id| part(id, suffix));
        let dot = || {
            let dot = div().flex_shrink_0().size(px(DOT)).rounded_full().bg(text);
            match named("-dot") {
                Some(id) => dot.id(id).test_support().into_any_element(),
                None => dot.into_any_element(),
            }
        };
        let label = {
            // 文字记一笔，无头测试里按 id 能读到；是个 `Label` 节点，读屏软件念得到。
            let label = div()
                .id(part(id.as_ref().unwrap_or(&self.caller), "-text"))
                .test_support()
                .min_w_0()
                .truncate()
                .role(Role::Label)
                .aria_value(self.text.clone())
                .child(self.text.clone().test_text(self.text.clone()));
            label.into_any_element()
        };
        // 底色块：放得下就只有文字那么大；放不下先收缩，文字省略号截断，不把旁边的东西挤走。
        // 给了 HUD 的样式：圆角跟着形状走（胶囊还是两头全圆），形状要自己画的样式下底和括号由外层那一层画。
        let tag = div()
            .min_w_0()
            .h(px(HEIGHT))
            .px(px(8.0))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(5.0));
        let tag = match hud {
            Some(hud) => {
                let radius = match hud.style.shape {
                    HudShape::Rounded => p.r_md,
                    HudShape::Capsule => px(HEIGHT / 2.0),
                    _ => px(0.0),
                };
                let tag = tag.rounded(radius);
                match hud.is_rect() {
                    true => tag.bg(bg),
                    false => tag,
                }
            }
            None => tag.rounded_full().bg(bg),
        };
        let tag = lettered(tag, &lettering)
            .text_xs()
            .text_color(text)
            .children(self.dot.then(dot))
            .child(label);
        let tag = match id {
            Some(id) => tag.id(id).test_support().into_any_element(),
            None => tag.into_any_element(),
        };
        // 外面这层是为了放进普通的块容器（表格的格子）里：块容器会把块级的子元素拉到自己那么宽，
        // 而弹性容器里的子元素只有内容那么大。标签自己永远是后一种；外层被拉高时标签居中。
        // 跟着 HUD 的样式走的时候，发光留的地方、要自己画的形状也包在这层里。
        hud.unwrap_or_else(|| HudSkin::new(HudStyle::default(), p))
            .wrapped(p, tag, HEIGHT)
    }
}
