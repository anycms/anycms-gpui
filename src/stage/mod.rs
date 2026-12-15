//! 预览舞台和压在画面上的东西（HUD）：预览画面、缩略图、拖动中的画面这类「一块深色的画框，画面摆在中间，
//! 上面压着几样东西」，一个构件一个文件。
//!
//! 舞台 [`Stage`] 是圆角带边的画框，底色 `stage_bg`：画面按比例缩放、居中，遮罩和 HUD 一层层往上叠。
//! 压在上面的几样：[`Scrim`] 遮罩、[`HudPill`] 一枚提示、[`HudBar`] 一条横栏、[`HudCard`] 还没出画面时的占位块；
//! 实底的小牌（「输出」「预览」）是 [`crate::StatusTag`] 的 `.solid()`。它们都不带状态，颜色只取调色板的
//! `hud_bg`、`hud_text`；次要文字和细线是 `hud_text` 掺淡的两档（[`Palette::hud_muted`]、[`Palette::hud_line`]）。
//!
//! ```no_run
//! use anycms_gpui::{HudBar, Palette, Scrim, Stage, StatusTag};
//! use gpui_kit::{ParentElement as _, Styled as _};
//!
//! fn program(p: Palette, frame: gpui_kit::SharedString) -> impl gpui_kit::IntoElement {
//!     Stage::new(p, "program")
//!         .fit(16.0 / 9.0)
//!         // 闭包拿到画面的宽、高（已经按比例算好），给出这一帧的画面。
//!         .picture(move |w, h, _, _| gpui_kit::div().w(w).h(h).bg(p.accent_bg).child(frame.clone()))
//!         // 给了画面就不画这段；画面没了才在中间写。
//!         .message("预览已暂停", "点击下方视图栏的「恢复预览」重新启动画面渲染")
//!         .top_left(StatusTag::new(p, "输出").solid().danger())
//!         .top_right(StatusTag::new(p, "直播中").solid().ok().dot())
//!         .bottom(HudBar::new(p).child("1920×1080").child("60 fps"))
//! }
//!
//! fn confirm(p: Palette) -> impl gpui_kit::IntoElement {
//!     Scrim::new(p).id("stop-scrim")
//!         .on_click(|_, cx| { /* 点了遮罩本身：收起 */ })
//!         .child(gpui_kit::div().child("确定停止推流吗？"))
//! }
//! ```
//!
//! 要点：
//!
//! - 画框多大由外层定，舞台占满外层给的地方；`.fit(比例)` 只管画面：按比例缩放、居中，放不下的地方露出
//!   舞台的底色。缩放的换算 [`fit_aspect_size`] 是公开的。
//! - 画面是布局之后才知道尺寸的：`.picture` 的闭包在布局后调，拿到画面的宽、高，同一帧画出来的就是准的。
//!   舞台自己在窗口里什么都不记。
//! - HUD 钉在画框的四个角和上下两条边上，离边 [`HUD_INSET`] 像素（切了角的画框上是 16，见 [`Stage::style`]）。同一个位置可以放几样，横着排；放不下时
//!   本来长的先省略号截断，短的不动，左右两半互不相压，中间那份居中。什么都不挤出画框。
//! - 里面的东西出不了框。gpui 裁东西只认直角，画面铺到角上时圆弧外头会露出画面的方角，舞台拿舞台底下的颜色
//!   把那一小块盖掉（[`Stage::backdrop`]，默认是 `panel_bg`）；舞台摆在别的底色上就告诉它。
//! - 元素 id：画框是 `id`，画面是 `{id}-picture`，没有画面时中间那段话是 `{id}-message`（标题加 `-title`、
//!   提示加 `-hint`），上下两条 HUD 是 `{id}-hud-top`、`{id}-hud-bottom`；压在上面的东西用它自己的 `id`。
//!   无头测试里按这个找。
//!
//! # 样式
//!
//! 压在画面上的东西有好几套样子，由 [`HudStyle`] 说：边角的形状、边线、底色铺多厚、发不发光、字前面的记号、
//! 字体。五套现成的：默认的 [`HudStyle::plain`]、胶囊 [`HudStyle::capsule`]、导播 [`HudStyle::broadcast`]、
//! 科幻 [`HudStyle::sci_fi`]、取景器 [`HudStyle::viewfinder`]，也能拿一套来改几个字段。
//! 提示、横栏、占位块调 `.style(..)`，实底的小牌调 [`crate::StatusTag::hud`]，舞台调 [`Stage::style`]
//! 连画框一起换；颜色还是都从调色板取，强调色可以另给。
//!
//! ```no_run
//! use anycms_gpui::{HudBar, HudPill, HudStyle, Palette, Stage, StatusTag};
//! use gpui_kit::{ParentElement as _, Styled as _};
//!
//! fn program(p: Palette, frame: gpui_kit::SharedString) -> impl gpui_kit::IntoElement {
//!     let hud = HudStyle {
//!         opacity: Some(0.4),
//!         accent: Some(gpui_kit::rgb(0x22d3ee)),
//!         ..HudStyle::sci_fi()
//!     };
//!     Stage::new(p, "program").style(hud).fit(16.0 / 9.0)
//!         .picture(move |w, h, _, _| gpui_kit::div().w(w).h(h).bg(p.accent_bg).child(frame.clone()))
//!         .top_left(StatusTag::new(p, "输出").solid().danger().hud(hud))
//!         .top(HudPill::new(p, "按 Esc 或 F 退出全屏").style(hud))
//!         .bottom(HudBar::new(p).style(hud).child("1920×1080").child("60 fps"))
//! }
//! ```

mod bar;
mod card;
mod edge;
mod frame;
mod pill;
mod scrim;
mod skin;
mod style;

pub use bar::HudBar;
pub use card::HudCard;
pub use frame::{HUD_INSET, Stage, fit_aspect_size};
pub use pill::HudPill;
pub use scrim::Scrim;
pub use style::{HudFont, HudLine, HudMarker, HudShape, HudStyle};

pub(crate) use skin::{HudSkin, Lettering, lettered};

#[cfg(test)]
mod tests;
