//! 属性面板：参考 IDE 和游戏引擎的检查器——顶上一块选中对象的标题和搜索框，下面一节一节可折叠的分节，
//! 每节里是「名称 + 控件」的行。这里只有排版和开合状态；各节放什么、值怎么存由应用决定，输入控件在 `fields`。
//!
//! 新的做法是一块 [`PropertyPanel`]，带着一份 [`PropertyStyle`]，一节一节往上加；
//! 样式定了分节标题行长什么样、名称和控件怎么排，四套现成的在它上面。老的自由函数
//! （[`property_panel`]、[`property_section`]、[`property_row`] 那一套）照旧能用。
//!
//! 当业务表单用的时候：行上 `required` 标出必填，`invalid` 写上出错的说明；面板 `footer` 里放一条
//! [`FormFooter`]（重置、取消、保存），固定在底部不跟着滚。校验本身是应用的事。
//!
//! ```no_run
//! use anycms_gpui::{Palette, PropertyPanel, PropertyStyle};
//! use gpui_kit::IntoElement;
//!
//! fn inspector(p: Palette) -> impl IntoElement {
//!     PropertyPanel::new(p, PropertyStyle::inspector(), "inspector")
//!         .section("transform", "变换", true, |_, _, _| {})
//!         .row("位置", gpui_kit::div())
//!         .section("color", "颜色", true, |_, _, _| {})
//!         .row("填充", gpui_kit::div())
//! }
//! ```

mod footer;
mod panel;
mod row;
mod search;
mod section;
mod shared;
mod style;

use std::collections::HashSet;

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, Stateful, StatefulInteractiveElement as _, Styled,
    TestSupportExt as _, Window, div, px,
};

use crate::fields::{FIELD_GAP, FIELD_HEIGHT, FIELD_LABEL_WIDTH, here, part};
use crate::palette::Palette;

pub use footer::FormFooter;
pub use panel::{PropertyEmpty, PropertyHeader, PropertyPanel};
pub use row::{PropertyGroup, PropertyRow, property_check, property_group, property_switch};
pub use search::{PropertyFilter, PropertySearch};
pub use section::PropertySection;
pub use style::{Density, PropertyIcons, PropertyStyle, RowLayout, SectionLook, Side};

/// 属性面板里各分节开没开：记着收起的那些，没记下的都算展开。
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct PropertySections {
    collapsed: HashSet<&'static str>,
}

impl PropertySections {
    /// 一开始就收起的几节。
    pub fn collapsed(keys: impl IntoIterator<Item = &'static str>) -> Self {
        Self {
            collapsed: keys.into_iter().collect(),
        }
    }

    pub fn is_open(&self, key: &str) -> bool {
        !self.collapsed.contains(key)
    }

    /// 把几节收起来。
    pub fn collapse(&mut self, keys: impl IntoIterator<Item = &'static str>) {
        self.collapsed.extend(keys);
    }

    /// 全部展开；返回有没有因此变了。
    pub fn expand_all(&mut self) -> bool {
        if self.collapsed.is_empty() {
            return false;
        }
        self.collapsed.clear();
        true
    }

    /// 把一节设成展开或收起；返回有没有因此变了。
    pub fn set_open(&mut self, key: &'static str, open: bool) -> bool {
        if open {
            self.collapsed.remove(key)
        } else {
            self.collapsed.insert(key)
        }
    }

    /// 点一下标题行；返回现在开没开。
    pub fn toggle(&mut self, key: &'static str) -> bool {
        if self.collapsed.insert(key) {
            false
        } else {
            self.collapsed.remove(key);
            true
        }
    }
}

/// 属性面板的滚动列：标题行放在最前，后面一节一节排下去，放不下时纵向滚动。
pub fn property_panel(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .size_full()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .px(px(2.0))
        .overflow_y_scroll()
}

/// 可折叠分节的标题行：一个表单行高，折角箭头在标题前面，悬停有底色；分节之间画一条细线。
/// 点一下调 `on_toggle`，开合存在应用那里（见 `PropertySections`）。
pub fn property_section(
    palette: Palette,
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .mt(px(2.0))
        .pt(px(2.0))
        .border_t_1()
        .border_color(palette.border)
        .child(
            PropertySection::new(
                palette,
                PropertyStyle::classic(),
                id,
                title,
                open,
                on_toggle,
            )
            .into_header(),
        )
}

/// 分节的正文，接在 `property_section` 后面；收起时不渲染。
pub fn property_section_body(open: bool, body: impl IntoElement) -> Option<Div> {
    open.then(|| div().flex().flex_col().gap(px(2.0)).pb(px(4.0)).child(body))
}

/// 属性面板的名称列：固定宽，和表单行的名称列（`field_label`）在同一条竖线上。
/// 字是个 `Label` 节点，id 取自调用处。
#[track_caller]
fn property_label(palette: Palette, label: &str) -> impl IntoElement {
    let text = label.to_owned();
    div()
        .id(here())
        .test_support()
        .w(px(FIELD_LABEL_WIDTH))
        .flex_shrink_0()
        .truncate()
        .text_sm()
        .text_color(palette.text_muted)
        .role(Role::Label)
        .aria_value(text.clone())
        .child(text.clone().test_text(text))
}

/// 属性面板的一行：名称列，然后是占满余下宽度的控件。名称列的 id 取自调用处。
#[track_caller]
pub fn property_row(palette: Palette, label: &str, control: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(FIELD_GAP))
        .min_h(px(FIELD_HEIGHT))
        .child(property_label(palette, label))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_row()
                .items_center()
                .child(control),
        )
}

/// 控件区的三个格位：等宽的两格，加行尾一个正方形的按钮位；空着的格位留白。
pub fn property_cells(cells: [Option<AnyElement>; 3]) -> Div {
    let [first, second, slot] = cells;
    let cell = |content: Option<AnyElement>| {
        div()
            .flex_1()
            .min_w(px(0.0))
            .h(px(FIELD_HEIGHT))
            .flex()
            .items_center()
            .child(content.unwrap_or_else(|| div().into_any_element()))
    };
    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(FIELD_GAP))
        .child(cell(first))
        .child(cell(second))
        .child(
            div()
                .flex_shrink_0()
                .w(px(FIELD_HEIGHT))
                .h(px(FIELD_HEIGHT))
                .flex()
                .items_center()
                .justify_center()
                .children(slot),
        )
}

/// 两个等宽的控件，行尾的按钮位空着或放一个小按钮。
pub fn property_pair(
    first: impl IntoElement,
    second: impl IntoElement,
    slot: Option<AnyElement>,
) -> Div {
    property_cells([
        Some(first.into_any_element()),
        Some(second.into_any_element()),
        slot,
    ])
}

/// 一个占满两格的控件，行尾的按钮位空着或放一个小按钮。
pub fn property_span(control: impl IntoElement, slot: Option<AnyElement>) -> Div {
    div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(FIELD_GAP))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h(px(FIELD_HEIGHT))
                .flex()
                .items_center()
                .child(control),
        )
        .child(
            div()
                .flex_shrink_0()
                .w(px(FIELD_HEIGHT))
                .h(px(FIELD_HEIGHT))
                .flex()
                .items_center()
                .justify_center()
                .children(slot),
        )
}

/// 并排的几个等宽文字按钮，合起来占满控件区；点了就做事，不保持选中。
/// `is_disabled` 判定的那一段只显示淡字，没有悬停底色也不响应点击。
/// 每一段是个按钮，文字就是它的无障碍名称。
pub fn property_segments<V: Copy + 'static, const N: usize>(
    palette: Palette,
    id: &'static str,
    segments: [(&'static str, &'static str, V); N],
    is_disabled: impl Fn(V) -> bool,
    on_pick: impl Fn(V, &mut Window, &mut App) + 'static,
) -> Div {
    let on_pick = std::rc::Rc::new(on_pick);
    let mut row = div()
        .flex_1()
        .min_w(px(0.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(palette.r_md)
        .bg(palette.button_bg);
    for (key, label, value) in segments {
        let disabled = is_disabled(value);
        let on_pick = on_pick.clone();
        let segment_id = ElementId::Name(format!("{id}-{key}").into());
        let mut segment = div()
            .id(segment_id.clone())
            .test_support()
            .role(Role::Button)
            .aria_label(label)
            .flex_1()
            .min_w(px(0.0))
            .h(px(FIELD_HEIGHT - 4.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(palette.r_sm)
            .text_sm()
            .text_color(if disabled {
                palette.text_faint
            } else {
                palette.text_muted
            });
        if !disabled {
            segment = segment
                .cursor_pointer()
                .hover(move |s| s.bg(palette.button_hover_bg))
                .on_click(move |_, window, cx| on_pick(value, window, cx));
        }
        // 段是个按钮，名字已经有了；字自己再挂一个 `Label` 节点，规矩统一。
        row = row.child(
            segment.child(
                div()
                    .id(ElementId::Name(part(&segment_id, "-label")))
                    .test_support()
                    .role(Role::Label)
                    .aria_value(label)
                    .child(label.test_text(label)),
            ),
        );
    }
    row
}

/// 属性面板的开关行：名称列，开关靠右，和别的行同高。开关的无障碍名称就是名称列的文字。
#[track_caller]
pub fn property_toggle(
    palette: Palette,
    label: &str,
    checked: bool,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Div {
    let switch = Switch::new(ElementId::Name(format!("toggle-{label}").into()))
        .accessibility_label(label.to_owned())
        .checked(checked)
        .color(Hsla::from(palette.accent_bg))
        .on_click(move |next: &bool, window, cx| on_toggle(*next, window, cx));
    property_row(
        palette,
        label,
        div().flex_1().flex().justify_end().child(switch),
    )
}

#[cfg(test)]
mod tests;
