//! HUD 的样式：压在画面上的东西长什么样——边角的形状、边线、底色多不透明、外面发不发光、字前面的记号、
//! 用哪套字体，外加五套现成的。颜色还是都从 `Palette` 取（`hud_bg`、`hud_text`、强调色），这里只说形状；
//! 强调色和底色的透明度可以另给。
//!
//! 压在画面上的东西都认它：提示、横栏、占位块调 `.style(..)`，实底的小牌调 [`crate::StatusTag::hud`]，
//! 舞台调 [`crate::Stage::style`] 连画框一起换。切角和括号这两种形状 `div` 画不出来，底下是 gpui 的路径。

use gpui_kit::{FontWeight, Rgba};

/// 边角的形状。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HudShape {
    /// 小圆角（调色板的 `r_md`）。
    #[default]
    Rounded,
    /// 两头全圆的胶囊；画框上是大圆角（`r_lg`）。
    Capsule,
    /// 直角。
    Square,
    /// 切角：左上、右下各切掉一个 45° 的角。
    Cut,
    /// 括号：不描整圈的边，只画四个角的 L 形括号（强调色）。
    Bracket,
}

/// 边线。括号的形状下不起作用（括号永远是强调色的）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HudLine {
    /// 一圈细线（`hud_text` 掺淡的）。
    #[default]
    Hairline,
    /// 一圈强调色的线。
    Accent,
    /// 不描边。
    None,
}

/// 字前面的记号。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HudMarker {
    /// 没有。
    #[default]
    None,
    /// 一截短线（2×10，强调色）。
    Tick,
    /// 贴着左边的一整条竖线（3 像素宽，强调色）。
    Stripe,
}

/// 字用哪套字体。横栏里是数字，永远是等宽的，不看它。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HudFont {
    /// gpui-kit 主题的界面字体。
    #[default]
    Ui,
    /// gpui-kit 主题的等宽字体。
    Mono,
}

/// HUD 的样式。五套现成的在 [`HudStyle`](self#implementations) 上，也能拿一套来改：
///
/// ```no_run
/// use anycms_gpui::{HudBar, HudPill, HudStyle, Palette, Stage, StatusTag};
///
/// fn program(p: Palette) -> impl gpui_kit::IntoElement {
///     // 科幻那套：底色调到四成透明，强调色换成青色。
///     let hud = HudStyle {
///         opacity: Some(0.4),
///         accent: Some(gpui_kit::rgb(0x22d3ee)),
///         ..HudStyle::sci_fi()
///     };
///     Stage::new(p, "program").style(hud)
///         .top_left(StatusTag::new(p, "输出").solid().danger().hud(hud))
///         .top(HudPill::new(p, "按 Esc 或 F 退出全屏").style(hud))
///         .bottom(HudBar::new(p).style(hud).child("1920×1080").child("60 fps"))
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HudStyle {
    pub shape: HudShape,
    pub line: HudLine,
    /// 底色多不透明：0 全透明（一点底都不铺，只有边线、括号和字压在画面上），1 不透明，中间是小数。
    /// 不给就照调色板的 `hud_bg`，它自带多少透明就多少（参考色板的深色主题里留九成）。
    /// 底越透明字越依赖画面：压在亮画面上要自己掂量，全透明的配暗画面最好看。
    pub opacity: Option<f32>,
    /// 外面一圈发光，强调色的；小牌上是状态色。发光占的地方算在底色块外头：
    /// HUD 离画框的边上、相邻两样之间，各多让出 4 像素。
    pub glow: bool,
    pub marker: HudMarker,
    pub font: HudFont,
    pub weight: FontWeight,
    /// 强调色：边线、括号、记号、发光用的。不给就用调色板的 `accent_bg`。
    pub accent: Option<Rgba>,
}

impl HudStyle {
    /// 默认的那一套：小圆角、一圈细线、调色板给的那个底。
    pub fn plain() -> Self {
        Self::default()
    }

    /// 胶囊：两头全圆、不描边。播放器、手机上那类柔和的样子。
    pub fn capsule() -> Self {
        Self {
            shape: HudShape::Capsule,
            line: HudLine::None,
            ..Self::default()
        }
    }

    /// 导播：直角、不透明的深底、左边一条强调色的竖线。信号标签、字幕条那类。
    pub fn broadcast() -> Self {
        Self {
            shape: HudShape::Square,
            opacity: Some(1.0),
            line: HudLine::None,
            marker: HudMarker::Stripe,
            weight: FontWeight::MEDIUM,
            ..Self::default()
        }
    }

    /// 科幻：切角、强调色的描边、外面一圈发光、字前一截短线。
    pub fn sci_fi() -> Self {
        Self {
            shape: HudShape::Cut,
            line: HudLine::Accent,
            glow: true,
            marker: HudMarker::Tick,
            weight: FontWeight::MEDIUM,
            ..Self::default()
        }
    }

    /// 取景器：只画四个角的括号、一层淡一些的底（留七成多）、等宽字体。相机录制界面那类。
    pub fn viewfinder() -> Self {
        Self {
            shape: HudShape::Bracket,
            opacity: Some(0.75),
            line: HudLine::None,
            marker: HudMarker::Tick,
            font: HudFont::Mono,
            weight: FontWeight::MEDIUM,
            ..Self::default()
        }
    }
}
