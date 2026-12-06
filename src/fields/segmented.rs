//! 分段选择：并排的几段文字，选中的一段有底色。

use std::rc::Rc;

use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Rgba, SharedString,
    StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, div, px,
};

use crate::palette::Palette;

/// 选中项序号；没选中返回 `None`。
pub fn segmented_index<V: PartialEq>(
    options: &[(V, SharedString)],
    selected: Option<V>,
) -> Option<usize> {
    let selected = selected?;
    options.iter().position(|(value, _)| *value == selected)
}

/// 分段控件：选中项是中性底色加高亮文字；每一段的 id 是 `segment-0`、`segment-1`。
pub fn segmented<V: Copy + PartialEq + 'static>(
    palette: Palette,
    id: impl Into<ElementId>,
    options: Vec<(V, SharedString)>,
    selected: Option<V>,
    on_change: impl Fn(V, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    segmented_prefixed(palette, id, "", options, selected, on_change)
}

/// 同 `segmented`，每一段的 id 前加 `prefix-`，页面上有几个分段控件时测试才点得准。
pub fn segmented_prefixed<V: Copy + PartialEq + 'static>(
    palette: Palette,
    id: impl Into<ElementId>,
    prefix: &str,
    options: Vec<(V, SharedString)>,
    selected: Option<V>,
    on_change: impl Fn(V, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let on_change = Rc::new(on_change);
    let selected_ix = segmented_index(&options, selected);
    let mut row = div()
        .id(id.into())
        .test_support()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(palette.r_md)
        .bg(palette.button_bg);
    for (ix, (value, label)) in options.into_iter().enumerate() {
        let is_selected = Some(ix) == selected_ix;
        let mut segment = div()
            .id(ElementId::Name(
                if prefix.is_empty() {
                    format!("segment-{ix}")
                } else {
                    format!("{prefix}-segment-{ix}")
                }
                .into(),
            ))
            .test_support()
            .px(px(12.0))
            .h(px(24.0))
            .flex()
            .flex_row()
            .items_center()
            .rounded(palette.r_sm)
            .text_sm()
            .bg(if is_selected {
                palette.button_active_bg
            } else {
                transparent()
            })
            .text_color(if is_selected {
                palette.text_primary
            } else {
                palette.text_muted
            })
            .hover(move |s| s.bg(palette.button_hover_bg))
            .child(label);
        let on_change = on_change.clone();
        segment = segment.on_click(move |_, window, cx| on_change(value, window, cx));
        row = row.child(segment);
    }
    // 外面包一层，免得在纵向布局里被拉满整行。
    div().flex().flex_row().items_center().child(row)
}

fn transparent() -> Rgba {
    Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    }
}
