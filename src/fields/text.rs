//! 文字框：单行输入，每敲一个字就报一次；带掩码的版本给密钥用。

use std::rc::Rc;

use gpui_kit::component::{
    Sizable as _, Size,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, Focusable as _, IntoElement, RenderOnce, SharedString,
    Styled, Subscription, Window, px,
};

use super::{field_row, part};
use crate::palette::Palette;

pub type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// 单行输入框；`id` 要在窗口里唯一。
#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    palette: Palette,
    label: SharedString,
    placeholder: SharedString,
    value: SharedString,
    secret: bool,
    bare: bool,
    sync_while_focused: bool,
    on_change: ChangeHandler,
}

/// 单行输入框。
#[allow(clippy::too_many_arguments)]
pub fn text_field(
    palette: Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    placeholder: impl Into<SharedString>,
    value: impl Into<SharedString>,
    on_change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
) -> TextField {
    TextField {
        id: id.into(),
        palette,
        label: label.into(),
        placeholder: placeholder.into(),
        value: value.into(),
        secret: false,
        bare: false,
        sync_while_focused: false,
        on_change: Rc::new(on_change),
    }
}

/// 掩码输入框，给推流码这类密钥用。
#[allow(clippy::too_many_arguments)]
pub fn secret_field(
    palette: Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    placeholder: impl Into<SharedString>,
    value: impl Into<SharedString>,
    on_change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
) -> TextField {
    TextField {
        secret: true,
        ..text_field(palette, id, label, placeholder, value, on_change)
    }
}

impl TextField {
    /// 只有输入框，不带名称列：放进属性面板的行里（`PropertyRow`），名称由那一行写。
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// 输入框带着焦点时，外部改了 `value` 也写进来。默认关着：打字的时候外部写进来的
    /// 值会把没敲完的字盖掉、把光标挪走。要撤销、联动、远程同步这类面板外的改动
    /// 即时反映到正编辑的框里，就打开。
    pub fn sync_while_focused(mut self, sync: bool) -> Self {
        self.sync_while_focused = sync;
        self
    }
}

struct TextFieldState {
    input: Entity<InputState>,
    _subscription: Subscription,
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (placeholder, value, secret) =
            (self.placeholder.clone(), self.value.clone(), self.secret);
        let on_change = self.on_change.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, move |window, cx| {
            let input = cx.new(|cx| {
                let mut state = InputState::new(window, cx)
                    .placeholder(placeholder)
                    .default_value(value);
                if secret {
                    state = state.masked(true);
                }
                state
            });
            let subscription =
                cx.subscribe_in(&input, window, move |_, input, event, window, cx| {
                    if let InputEvent::Change = event {
                        on_change(input.read(cx).value(), window, cx);
                    }
                });
            TextFieldState {
                input,
                _subscription: subscription,
            }
        });
        let input = state.read(cx).input.clone();
        input.update(cx, |input, cx| {
            let focused = input.focus_handle(cx).is_focused(window);
            if input.value() != self.value && (!focused || self.sync_while_focused) {
                input.set_value(self.value.clone(), window, cx);
            }
        });
        let mut element = Input::new(&input)
            .id(ElementId::Name(part(&self.id, "-input")))
            .appearance(true);
        if self.bare {
            // 不带名称的那种放进属性面板的行里，矮一档才装得进一行。
            element = element.with_size(Size::Small);
        }
        if secret {
            element = element.mask_toggle();
        }
        let element = element.flex_1().min_w(px(0.0));
        if self.bare {
            return element.into_any_element();
        }
        field_row(
            self.palette,
            self.label.clone(),
            element.max_w(px(360.0)).into_any_element(),
        )
        .into_any_element()
    }
}
