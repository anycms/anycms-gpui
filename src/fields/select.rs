//! 下拉选择：名称列加一个下拉框，选定了报一次。

use std::rc::Rc;

use gpui_kit::base::FocusableExt as _;
use gpui_kit::component::IndexPath;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::Size;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, Focusable as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled, Subscription, Window, div, px,
};

use super::{
    FIELD_HEIGHT, field_row_in, invalid_focus, invalid_ring, kit_radius, part,
    segmented::segmented_index,
};
use crate::palette::Palette;

pub type OnChange<V> = Rc<dyn Fn(V, &mut Window, &mut App)>;

/// 下拉选择；`id` 要在窗口里唯一。
#[derive(IntoElement)]
pub struct SelectField<V: Copy + PartialEq + 'static> {
    id: ElementId,
    palette: Palette,
    label: SharedString,
    options: Vec<(V, SharedString)>,
    selected: Option<V>,
    bare: bool,
    invalid: bool,
    on_change: OnChange<V>,
}

/// 下拉选择。
pub fn select_field<V: Copy + PartialEq + 'static>(
    palette: Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    options: Vec<(V, SharedString)>,
    selected: Option<V>,
    on_change: impl Fn(V, &mut Window, &mut App) + 'static,
) -> SelectField<V> {
    SelectField {
        id: id.into(),
        palette,
        label: label.into(),
        options,
        selected,
        bare: false,
        invalid: false,
        on_change: Rc::new(on_change),
    }
}

impl<V: Copy + PartialEq + 'static> SelectField<V> {
    /// 只有下拉框，不带名称列：放进属性面板的行里（`PropertyRow`），名称由那一行写。
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// 没选或者选错了：框描成警示色。说明文字由外面的行写（`PropertyRow::invalid`）。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

struct SelectFieldState {
    select: Entity<SelectState<SearchableVec<String>>>,
    _subscription: Subscription,
}

impl<V: Copy + PartialEq + 'static> RenderOnce for SelectField<V> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let labels: Vec<String> = self.options.iter().map(|(_, l)| l.to_string()).collect();
        let wanted = segmented_index(&self.options, self.selected);
        let wanted_ix = wanted.map(IndexPath::new);
        let lookup: Vec<V> = self.options.iter().map(|(v, _)| *v).collect();
        let on_change = self.on_change.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, move |window, cx| {
            let delegate = SearchableVec::new(labels.clone());
            let select = cx.new(|cx| SelectState::new(delegate, wanted_ix, window, cx));
            let subscription =
                cx.subscribe_in(&select, window, move |_, state, event, window, cx| {
                    if let SelectEvent::Confirm(Some(_)) = event {
                        let ix = state.read(cx).selected_index(cx).map(|ix| ix.row);
                        if let Some(value) = ix.and_then(|ix| lookup.get(ix)).copied() {
                            on_change(value, window, cx);
                        }
                    }
                });
            SelectFieldState {
                select,
                _subscription: subscription,
            }
        });
        let select = state.read(cx).select.clone();
        // 下拉框打开着的时候焦点在它的列表上，也算：菜单开着也画焦点环。
        let focused = select.focus_handle(cx).is_focused(window);
        select.update(cx, |select, cx| {
            let current = select.selected_index(cx).map(|ix| ix.row);
            if current != wanted {
                select.set_selected_index(wanted_ix, window, cx);
            }
        });
        // 外面包一层定成下拉框自己的高度：它的框贴着这一层的边，红框正好盖在上面。
        // 下拉框默认撑满给它的地方，直接盖会比它的框高出一截。
        let mut control = div()
            .relative()
            .h(px(FIELD_HEIGHT - 2.0))
            .flex()
            .flex_row()
            .child(
                Select::new(&select)
                    .with_size(Size::Small)
                    .when(!self.label.is_empty(), |select| {
                        select.accessibility_label(self.label.clone())
                    })
                    // gpui-kit 的焦点环是主题色的，套在红框外面像两圈；换成自己的。
                    .when(self.invalid, |select| select.focus_ring(false)),
            )
            .when(self.invalid, |control| {
                control.child(invalid_ring(
                    part(&self.id, "-invalid"),
                    kit_radius(cx),
                    self.palette.danger,
                ))
            })
            .when(self.invalid && focused, |control| {
                control.children(invalid_focus(
                    part(&self.id, "-focus"),
                    kit_radius(cx),
                    self.palette.danger,
                    cx,
                ))
            });
        if self.bare {
            control = control.flex_1().min_w(px(0.0));
            return control.into_any_element();
        }
        field_row_in(
            self.palette,
            ElementId::Name(part(&self.id, "-label")),
            self.label.clone(),
            control.w(px(240.0)).into_any_element(),
        )
        .into_any_element()
    }
}
