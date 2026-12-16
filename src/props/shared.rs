//! 属性面板的几块共用的东西：回调的类型、从 id 派生名字、带提示的小图标按钮。

use std::rc::Rc;

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, div, px,
    svg,
};

use crate::palette::Palette;

/// 点一下的回调。
pub(crate) type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// 不带事件的回调。
pub(crate) type Run = Rc<dyn Fn(&mut Window, &mut App)>;

/// 鼠标停在行上才出现的按钮都归在这组里。
pub(crate) const ROW_GROUP: &str = "property-row";

/// 控件的高：属性面板里所有输入框都这么高，行至少也这么高。
pub(crate) const CONTROL: f32 = crate::fields::FIELD_HEIGHT;

/// 拿一个 id 当派生名字的前缀：行的 id、按钮的 id 都从所属分节的 id 派生。
pub(crate) fn id_name(id: &ElementId) -> SharedString {
    crate::fields::part(id, "")
}

pub(crate) fn named(prefix: &SharedString, suffix: &str) -> ElementId {
    ElementId::Name(format!("{prefix}{suffix}").into())
}

/// 标题行、行尾的小图标按钮：方的，悬停有底色，停一会儿出提示。
/// `shown` 是假的话要鼠标停在所在的那一行上才出来；位置一直留着，出来时别的控件不挪。
/// 它是个按钮，提示就是它的无障碍名称。
pub(crate) fn icon_button(
    id: ElementId,
    icon: SharedString,
    tip: SharedString,
    p: Palette,
    shown: bool,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let name = tip.clone();
    div()
        .id(id)
        .test_support()
        .role(Role::Button)
        .aria_label(name)
        .flex_shrink_0()
        .size(px(CONTROL - 4.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(p.r_sm)
        .cursor_pointer()
        .hover(move |style| style.bg(p.button_hover_bg))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .when(!shown, |button| {
            button
                .opacity(0.0)
                .group_hover(ROW_GROUP, |style| style.opacity(1.0))
        })
        .on_click(move |_, window, cx| {
            // 按钮自己点了就算点完，别再冒泡成分节标题行的点击。
            cx.stop_propagation();
            on_click(window, cx)
        })
        .child(
            svg()
                .path(icon)
                .flex_shrink_0()
                .size(px(12.0))
                .text_color(p.text_muted),
        )
}

/// 一小块圆角的短文字：分节标题后面的计数这类。是个 `Label` 节点，`id` 由调用方给。
pub(crate) fn pill(p: Palette, id: ElementId, text: SharedString) -> impl IntoElement {
    div()
        .id(id)
        .test_support()
        .flex_shrink_0()
        .h(px(16.0))
        .px(px(5.0))
        .flex()
        .items_center()
        .rounded(px(8.0))
        .bg(Palette::tint(p.accent_bg, 0.2))
        .text_xs()
        .text_color(p.text_primary)
        .role(Role::Label)
        .aria_value(text.clone())
        .child(text.clone().test_text(text))
}
