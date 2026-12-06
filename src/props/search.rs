//! 搜索：面板顶上的搜索框，和它写出来的搜索词。搜索词交给 `PropertySection::filter`，
//! 每一节只留名称对得上的行。

use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, Size};
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled, Subscription, TestSupportExt as _,
    Window, div, px, svg,
};

use crate::palette::Palette;

use super::{PropertyStyle, shared::CONTROL};

/// 搜索词：按空白拆开，每一项都得在名称里找得到才算匹配，不分大小写。
/// 空的搜索词什么都匹配。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PropertyFilter {
    terms: Vec<String>,
}

impl PropertyFilter {
    pub fn new(query: &str) -> Self {
        Self {
            terms: query.split_whitespace().map(str::to_lowercase).collect(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    /// `text` 带不带搜索词里的每一项。
    pub fn matches(&self, text: &str) -> bool {
        if self.terms.is_empty() {
            return true;
        }
        let text = text.to_lowercase();
        self.terms.iter().all(|term| text.contains(term))
    }
}

pub type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// 面板顶上的搜索框。值存在应用那里，改一次报一次；按 Esc 清空。
#[derive(IntoElement)]
pub struct PropertySearch {
    id: ElementId,
    palette: Palette,
    style: PropertyStyle,
    placeholder: SharedString,
    value: SharedString,
    on_change: ChangeHandler,
}

struct SearchState {
    input: Entity<InputState>,
    _subscription: Subscription,
}

impl PropertySearch {
    /// 搜索框。`id` 要在窗口里唯一，`value` 是现在的搜索词。
    pub fn new(
        palette: Palette,
        style: PropertyStyle,
        id: impl Into<ElementId>,
        value: impl Into<SharedString>,
        on_change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            palette,
            style,
            placeholder: "搜索属性".into(),
            value: value.into(),
            on_change: Rc::new(on_change),
        }
    }

    /// 还没输入时框里的提示文字。
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl RenderOnce for PropertySearch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let (placeholder, value) = (self.placeholder.clone(), self.value.clone());
        let on_change = self.on_change.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, move |window, cx| {
            let input = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(placeholder)
                    .default_value(value)
            });
            let subscription =
                cx.subscribe_in(&input, window, move |_, input, event, window, cx| {
                    match event {
                        InputEvent::Change => on_change(input.read(cx).value(), window, cx),
                        // 框的描色跟着焦点变。
                        InputEvent::Focus | InputEvent::Blur => window.refresh(),
                        InputEvent::PressEnter { .. } => {}
                    }
                });
            SearchState {
                input,
                _subscription: subscription,
            }
        });
        let input = state.read(cx).input.clone();
        input.update(cx, |input, cx| {
            if input.value() != self.value && !input.focus_handle(cx).is_focused(window) {
                input.set_value(self.value.clone(), window, cx);
            }
        });
        let focused = input.focus_handle(cx).is_focused(window);
        let on_escape = self.on_change.clone();
        div()
            .id(self.id.clone())
            .test_support()
            .flex_shrink_0()
            .p(px(8.0))
            .capture_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    on_escape(SharedString::default(), window, cx);
                }
            })
            .child(
                div()
                    .h(px(CONTROL))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .pl(px(8.0))
                    .pr(px(4.0))
                    .rounded(p.r_sm)
                    .border_1()
                    .border_color(match focused {
                        true => p.accent_bg,
                        false => p.border,
                    })
                    .bg(p.field_bg)
                    .text_color(p.text_primary)
                    .child(
                        svg()
                            .path(self.style.icons.search.clone())
                            .flex_shrink_0()
                            .size(px(12.0))
                            .text_color(match focused {
                                true => p.text_muted,
                                false => p.text_faint,
                            }),
                    )
                    .child(
                        Input::new(&input)
                            .with_size(Size::Small)
                            .appearance(false)
                            .cleanable(true)
                            .px(px(4.0))
                            .flex_1()
                            .min_w(px(0.0)),
                    ),
            )
    }
}
