//! 属性值的输入构件：数值框、角度框、滑杆、文字框、下拉、分段、图标选项、开关、颜色框、色盘。
//! 每个构件靠 `id` 在窗口里记自己的输入状态，同一个窗口里别重名。
//! 自带名称列的（滑杆、文字框、下拉、开关）是完整的一行；不带的（数值框、颜色框、分段）放进面板的行里。
//! 带框的几个（文字框、数值框、下拉、滑杆的数值框、分段）能标成出错的：`invalid(true)` 把框描成警示色，
//! 表单里靠它和 [`crate::PropertyRow::invalid`] 的说明一起告诉用户哪里填错了。
//!
//! 带名称的控件（文字框、数值框、下拉、开关、滑杆）的无障碍名称就是它的名称，`label` 空着就没有；
//! 无头测试里按名称找得到。名称列的字和分段、图标选项的文字登记成测试文字。
//!
//! 画的字都是一个 `Label` 节点（带 `id`、角色 `Label`、值是那句话，和 gpui-kit 的 `Label` 一个写法）：
//! gpui 0.3.0 里光秃秃的一行字不在无障碍树里，读屏软件念不到。构件有 `id` 的从它派生，没有的取自调用处（[`here`]）。

pub mod angle;
pub mod choice;
pub mod color;
pub mod color_wheel;
pub mod number;
pub mod segmented;
pub mod select;
pub mod slider;
pub mod text;
pub mod toggle;

pub use angle::{DIAL_SIZE, angle_field, dial_angle};
pub use choice::{IconOption, icon_choice};
pub use color::{ColorField, color_field, format_hex_color, parse_hex_color};
pub use color_wheel::{
    COLOR_WHEEL_RING, COLOR_WHEEL_SIZE, COLOR_WHEEL_SQUARE, ColorWheel, ColorWheelHit,
    ColorWheelZone, color_wheel, color_wheel_color, color_wheel_drag_hit, color_wheel_hit,
    hsv_to_rgb, rgb_to_hsv,
};
pub use number::{
    NumberField, axis_color, clamp_to_step, number_field, parse_field_value, resolve_field_value,
};
pub use segmented::{Segmented, segmented, segmented_index, segmented_prefixed};
pub use select::{SelectField, select_field};
pub use slider::{SliderField, slider_field};
pub use text::{TextField, secret_field, text_field};
pub use toggle::toggle_field;

use std::panic::Location;

use gpui_kit::base::TestTextExt as _;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Rgba, Role, SharedString, StatefulInteractiveElement as _, Styled, TestSupportExt as _, div,
    px,
};

use crate::palette::Palette;

/// 从构件的 id 派生出它部件的 id（名称、输入框）。字符串的 id 原样接后缀：`x` 的输入框是 `x-input`，
/// 测试里好写；别的写法的 id 只能把整个写法写进去。
pub(crate) fn part(id: &ElementId, suffix: &str) -> SharedString {
    match id {
        ElementId::Name(name) => format!("{name}{suffix}").into(),
        id => format!("{id:?}{suffix}").into(),
    }
}

/// 没有 `id` 的构件画的字用的元素 id：取自调用处，和 gpui-kit 的 `Label` 一样。
/// 一行只画一个的地方够用；循环里在同一个父节点下画好几个的要给 `id`，不然重名。
#[track_caller]
pub(crate) fn here() -> ElementId {
    ElementId::CodeLocation(*Location::caller())
}

/// 出错时的红框：盖在控件自己的框上，和它一样大、一样的圆角，看着是边框换了颜色，不是多出来一圈。
/// 绝对定位，不占地方；自己没有事件，不挡底下的控件。
pub(crate) fn invalid_ring(
    id: impl Into<ElementId>,
    radius: Pixels,
    color: Rgba,
) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .absolute()
        .inset_0()
        .rounded(radius)
        .border_1()
        .border_color(color)
}

/// 出错的控件拿到焦点时外面包的那一圈：大小、位置照 gpui-kit 的焦点环，颜色跟着红框走。
/// gpui-kit 自己那圈要先关掉（`focus_ring(false)`），不然红框外面又套一圈主题色的。
/// 主题里关了焦点环的话这里也不画。
pub(crate) fn invalid_focus(
    id: impl Into<ElementId>,
    radius: Pixels,
    color: Rgba,
    cx: &App,
) -> Option<impl IntoElement> {
    gpui_kit::component::theme::Theme::global(cx)
        .focus_ring
        .then(|| {
            div()
                .id(id)
                .test_support()
                .flex_none()
                .absolute()
                .top(px(-4.0))
                .left(px(-4.0))
                .right(px(-4.0))
                .bottom(px(-4.0))
                .border(px(3.0))
                .border_color(Palette::tint(color, 0.5))
                .rounded(radius + px(3.0))
        })
}

/// gpui-kit 输入框、下拉框的圆角。盖在它们上面的红框要照这个来，才对得上角。
pub(crate) fn kit_radius(cx: &App) -> Pixels {
    gpui_kit::component::theme::Theme::global(cx).radius
}

/// 表单行的栅格：名称列固定这么宽，后面的控件从同一条竖线开始。
pub const FIELD_LABEL_WIDTH: f32 = 52.0;
/// 名称列和控件之间的间距。
pub const FIELD_GAP: f32 = 6.0;
/// 一行表单控件的高度。
pub const FIELD_HEIGHT: f32 = 26.0;
/// 滑杆右边数值框的宽度。
pub const FIELD_NUMBER_WIDTH: f32 = 56.0;

/// 名称列。文字登记成测试文字，是个 `Label` 节点；这一行控件的无障碍名称也是它。
/// 节点的 id 取自调用处：一行只画一个名称的地方够用，循环里画好几个的用带 `id` 的构件。
#[track_caller]
pub fn field_label(palette: Palette, label: SharedString) -> impl IntoElement {
    field_label_in(palette, here(), label)
}

/// 带指定 id 的名称列：有 `id` 的构件（文字框、下拉、滑杆）从自己的 id 派生，同一个父节点下放几个也不重名。
pub(crate) fn field_label_in(
    palette: Palette,
    id: ElementId,
    label: SharedString,
) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .w(px(FIELD_LABEL_WIDTH))
        .flex_shrink_0()
        .truncate()
        .text_sm()
        .text_color(palette.text_muted)
        .role(Role::Label)
        .aria_value(label.clone())
        .child(label.clone().test_text(label))
}

/// 表单行：名称列，然后是控件。名称列的 id 取自调用处。
#[track_caller]
pub fn field_row(palette: Palette, label: SharedString, control: AnyElement) -> gpui_kit::Div {
    field_row_in(palette, here(), label, control)
}

/// 名称列带指定 id 的表单行，给有 `id` 的构件用。
pub(crate) fn field_row_in(
    palette: Palette,
    label_id: ElementId,
    label: SharedString,
    control: AnyElement,
) -> gpui_kit::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(FIELD_GAP))
        .min_h(px(FIELD_HEIGHT))
        .child(field_label_in(palette, label_id, label))
        .child(control)
}

#[cfg(test)]
mod tests;
