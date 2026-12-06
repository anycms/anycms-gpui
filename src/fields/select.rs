//! 下拉选择：名称列加一个下拉框，选定了报一次。

use std::rc::Rc;

use gpui_kit::component::IndexPath;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::Size;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, IntoElement, RenderOnce, SharedString, Styled,
    Subscription, Window, px,
};

use super::field_row;
use super::segmented::segmented_index;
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
        on_change: Rc::new(on_change),
    }
}

impl<V: Copy + PartialEq + 'static> SelectField<V> {
    /// 只有下拉框，不带名称列：放进属性面板的行里（`PropertyRow`），名称由那一行写。
    pub fn bare(mut self) -> Self {
        self.bare = true;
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
        select.update(cx, |select, cx| {
            let current = select.selected_index(cx).map(|ix| ix.row);
            if current != wanted {
                select.set_selected_index(wanted_ix, window, cx);
            }
        });
        let control = Select::new(&select);
        if self.bare {
            return control.with_size(Size::Small).into_any_element();
        }
        field_row(
            self.palette,
            self.label.clone(),
            control.w(px(240.0)).into_any_element(),
        )
        .into_any_element()
    }
}
