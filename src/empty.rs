//! 空状态的那一块：属性面板没选中东西、表格一行都没有，画的都是它。
//! 公开的是各自的 [`crate::PropertyEmpty`]、[`crate::RecordEmpty`]，这里只是两个共用的一份画法。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::{
    AnyElement, IntoElement, ParentElement as _, SharedString, Styled as _, div, px, svg,
};

use crate::palette::Palette;

/// 一个图标、一句话、一行提示，底下可以再接一样东西：表格的空状态带一个按钮，属性面板的不带。
/// 标题和提示登记成测试文字。
pub(crate) fn empty_block(
    p: Palette,
    icon: Option<SharedString>,
    title: SharedString,
    hint: Option<SharedString>,
    foot: Option<AnyElement>,
) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .p(px(16.0))
        .text_center()
        .children(icon.map(|icon| {
            svg()
                .path(icon)
                .flex_shrink_0()
                .size(px(28.0))
                .text_color(p.text_faint)
        }))
        .child(
            div()
                .text_sm()
                .text_color(p.text_primary)
                .child(title.clone().test_text(title)),
        )
        .children(hint.map(|hint| {
            div()
                .text_xs()
                .text_color(p.text_faint)
                .child(hint.clone().test_text(hint))
        }))
        .children(foot.map(|foot| div().mt(px(6.0)).child(foot)))
        .into_any_element()
}
