#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::print_stdout,
        clippy::print_stderr
    )
)]

//! 给 GPUI 桌面应用用的通用界面组件，不依赖任何一个应用的业务。
//! 一个组件一个模块，从这里再导出：`palette` 是构件读的调色板，`fields` 是属性值的输入构件，
//! `props` 是属性面板（排版、样式、分节开合、搜索，表单用的必填标记、出错说明和提交栏），`floating` 是可浮出的面板，
//! `portal` 是可以自由划分的区域（里面的面板也能浮出去），`tabset` 是页签组，
//! `table` 是列表表格（底下是 gpui-kit 的表格，加载、没数据、排序、选中都包好了），
//! `page` 是页面骨架（页头、状态标签、筛选条、页面状态），`console` 是日志控制台（只画看得见的行、贴着最新、长的行换行），
//! `stage` 是预览舞台和压在画面上的东西（画面按比例缩放居中、遮罩、HUD，五套现成的 HUD 样式 `HudStyle`）。
//!
//! 一个属性面板（[`PropertyPanel`]）：顶上是选中对象的标题和搜索框，下面一节一节可折叠的分节，
//! 每节里是「名称 + 控件」的行；样子由 [`PropertyStyle`] 定，四套现成的（游戏引擎的检查器、设计工具、
//! 分组的设置、名称在上的表单）。值存在应用自己的视图里，构件只负责报出新值。
//!
//! ```no_run
//! use anycms_gpui::{
//!     Palette, PropertyHeader, PropertyPanel, PropertySections, PropertyStyle, angle_field,
//!     number_field, property_group,
//! };
//! use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Window, div};
//!
//! struct Inspector {
//!     palette: Palette,
//!     x: f32,
//!     rotation: f32,
//!     sections: PropertySections,
//! }
//!
//! impl Render for Inspector {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         let p = self.palette;
//!         PropertyPanel::new(p, PropertyStyle::inspector(), "inspector")
//!             .header(PropertyHeader::new(p, "矩形").subtitle("位图图层 · 640 × 480"))
//!             .section("transform", "变换", self.sections.is_open("transform"), {
//!                 cx.listener(|this, _: &gpui_kit::ClickEvent, _, cx| {
//!                     this.sections.toggle("transform");
//!                     cx.notify();
//!                 })
//!             })
//!             .row(
//!                 "位置",
//!                 property_group(p, [
//!                     number_field(p, "x", "X", self.x, 0.0, 1920.0, 1.0, None, |_, _, _| {})
//!                         .bare()
//!                         .axis('X'),
//!                     number_field(p, "y", "Y", 0.0, 0.0, 1080.0, 1.0, None, |_, _, _| {})
//!                         .bare()
//!                         .axis('Y'),
//!                 ]),
//!             )
//!             .row("旋转", angle_field(p, "rotation", self.rotation, |_, _, _| {}))
//!             .section("color", "颜色", self.sections.is_open("color"), |_, _, _| {})
//!             .row("填充", div())
//!     }
//! }
//! ```
//!
//! 提示（toast）不另包：直接用 gpui-kit 的 `Notification`，底色给调色板的 `toast_bg`，字色跟着给
//! （参考色板的 `toast_bg` 深浅主题都是深色，字色不给就是 gpui-kit 主题的正文色，浅色主题下会深字压深底）。
//! 提示画在窗口根上带着的一层里：开窗口之前调 `gpui_kit::init(cx)`，窗口用 `gpui_kit::open_window(..)` 开
//! （它给内容套上了 gpui-kit 的 `Root`），之后 `window.push_notification(..)` 往里加：
//!
//! ```no_run
//! use anycms_gpui::Palette;
//! use gpui_kit::component::Sizable as _;
//! use gpui_kit::component::WindowExt as _;
//! use gpui_kit::component::button::{Button, ButtonVariants as _};
//! use gpui_kit::component::notification::Notification;
//! use gpui_kit::{Anchor, App, Styled as _, Window};
//!
//! fn order_saved(p: Palette, window: &mut Window, cx: &mut App) {
//!     window.push_notification(
//!         Notification::success("订单 SO-2026-0057 已保存")
//!             .title("已保存")
//!             .placement(Anchor::BottomRight)
//!             .bg(p.toast_bg)
//!             .text_color(Palette::on_color(p.toast_bg))
//!             .action(|_, _, _| Button::new("view-order").small().outline().label("查看")),
//!         cx,
//!     );
//! }
//! ```

pub mod console;
mod empty;
pub mod fields;
pub mod floating;
pub mod page;
pub mod palette;
pub mod portal;
pub mod props;
pub mod stage;
pub mod table;
pub mod tabset;

#[cfg(test)]
mod a11y;
#[cfg(test)]
mod registered;

pub use console::{LogConsole, LogLevel, LogLine};
pub use fields::{
    COLOR_WHEEL_RING, COLOR_WHEEL_SIZE, COLOR_WHEEL_SQUARE, ColorField, ColorWheel, ColorWheelHit,
    ColorWheelZone, DIAL_SIZE, FIELD_GAP, FIELD_HEIGHT, FIELD_LABEL_WIDTH, FIELD_NUMBER_WIDTH,
    IconOption, NumberField, Segmented, SelectField, SliderField, TextField, angle_field,
    axis_color, clamp_to_step, color_field, color_wheel, color_wheel_color, color_wheel_drag_hit,
    color_wheel_hit, dial_angle, field_label, field_row, format_hex_color, hsv_to_rgb, icon_choice,
    number_field, parse_field_value, parse_hex_color, resolve_field_value, rgb_to_hsv,
    secret_field, segmented, segmented_index, segmented_prefixed, select_field, slider_field,
    text_field, toggle_field,
};
pub use floating::{
    FloatablePanel, FloatingContent, FloatingEvent, FloatingTitlebar, FloatingWindow,
    beside_main_window, place_floating,
};
pub use page::{FilterBar, FilterChip, LoadState, PageHeader, Severity, StateView, StatusTag};
pub use palette::Palette;
pub use palette::apply_kit_theme;
pub use portal::{
    AnyDrag, DockArea, DockAreaState, DockPlacement, NodeId, PERCENT_BASIS, PanelId, PanelInfo,
    PanelState, Portal, PortalDock, PortalDockState, PortalGroup, PortalIcons, PortalLayout,
    PortalOptions, PortalPanel, PortalPanelView, PortalTarget,
};
pub use props::{
    Density, FormFooter, PropertyEmpty, PropertyFilter, PropertyGroup, PropertyHeader,
    PropertyIcons, PropertyPanel, PropertyRow, PropertySearch, PropertySection, PropertySections,
    PropertyStyle, RowLayout, SectionLook, Side, property_cells, property_check, property_group,
    property_pair, property_panel, property_row, property_section, property_section_body,
    property_segments, property_span, property_switch, property_toggle,
};
pub use stage::{
    HUD_INSET, HudBar, HudCard, HudFont, HudLine, HudMarker, HudPill, HudShape, HudStyle, Scrim,
    Stage, fit_aspect_size,
};
pub use table::{CellRenderer, RecordEmpty, RecordTable, TextRenderer};
pub use tabset::{
    Band, BarAnchor, BarStyle, Fillet, FrameStyle, Indicator, IndicatorAnchor, SIDE_WIDTH, TabItem,
    TabLook, TabPlacement, TabSet, TabStyle, TabVariant, tabset,
};
