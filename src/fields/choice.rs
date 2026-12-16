//! 图标里选一个：一排图标按钮拼在同一个框里，选中的那个有底色。对齐方式、排布方向这种一目了然的选项用它。

use std::rc::Rc;

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, accesskit, div, px, svg,
};

use super::{FIELD_HEIGHT, part};
use crate::palette::Palette;

/// 一个图标选项：值、svg 的路径、悬停时的提示。
pub type IconOption<V> = (V, SharedString, SharedString);

/// 图标里选一个。每一段的 id 是 `id-0`、`id-1`；没选中返回 `None`。
/// 每一段是个单选项，无障碍名称是它的提示。
pub fn icon_choice<V: Copy + PartialEq + 'static>(
    palette: Palette,
    id: impl Into<ElementId>,
    options: Vec<IconOption<V>>,
    selected: Option<V>,
    on_change: impl Fn(V, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: ElementId = id.into();
    let on_change = Rc::new(on_change);
    let mut row = div()
        .flex_shrink_0()
        .h(px(FIELD_HEIGHT))
        .flex()
        .flex_row()
        .items_stretch()
        .rounded(palette.r_sm)
        .border_1()
        .border_color(palette.border)
        .bg(palette.field_bg)
        .overflow_hidden();
    for (ix, (value, icon, tip)) in options.into_iter().enumerate() {
        let is_selected = selected == Some(value);
        let on_change = on_change.clone();
        let name = tip.clone();
        let button =
            div()
                .id(ElementId::Name(part(&id, &format!("-{ix}"))))
                .test_support()
                .role(Role::RadioButton)
                .aria_toggled(if is_selected {
                    accesskit::Toggled::True
                } else {
                    accesskit::Toggled::False
                })
                .aria_label(name)
                .w(px(28.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .bg(match is_selected {
                    true => palette.button_active_bg,
                    false => palette.field_bg,
                })
                .hover(move |style| style.bg(palette.button_hover_bg))
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .on_click(move |_, window, cx| on_change(value, window, cx))
                .child(svg().path(icon).flex_shrink_0().size(px(12.0)).text_color(
                    match is_selected {
                        true => palette.text_primary,
                        false => palette.text_muted,
                    },
                ))
                .into_any_element();
        if ix > 0 {
            row = row.child(
                div()
                    .flex_shrink_0()
                    .w(px(1.0))
                    .my(px(7.0))
                    .bg(palette.border_strong),
            );
        }
        row = row.child(button);
    }
    // 外面包一层，免得在纵向布局里被拉满整行。
    div().flex().flex_row().items_center().child(row)
}
