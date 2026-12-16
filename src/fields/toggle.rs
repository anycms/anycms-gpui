//! 开关：文字在左，开关在右。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::{
    App, ElementId, Hsla, InteractiveElement as _, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, div, px,
};

use super::{FIELD_GAP, FIELD_HEIGHT, part};
use crate::palette::Palette;

/// 开关行。开关的无障碍名称就是 `label`。
/// 开关和名称列的 id 都从 `label` 派生（`toggle-{label}`、加 `-label`），同一个父节点下名称别重复。
pub fn toggle_field(
    palette: Palette,
    label: impl Into<SharedString>,
    checked: bool,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> gpui_kit::Div {
    let label: SharedString = label.into();
    let id = ElementId::Name(format!("toggle-{label}").into());
    let switch = Switch::new(id.clone())
        .accessibility_label(label.clone())
        .checked(checked)
        .color(Hsla::from(palette.accent_bg))
        .on_click(move |next: &bool, window, cx| on_toggle(*next, window, cx));
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(FIELD_GAP))
        .min_h(px(FIELD_HEIGHT))
        .child(
            div()
                .id(ElementId::Name(part(&id, "-label")))
                .test_support()
                .text_sm()
                .text_color(palette.text_muted)
                .role(Role::Label)
                .aria_value(label.clone())
                .child(label.clone().test_text(label)),
        )
        .child(switch)
}
