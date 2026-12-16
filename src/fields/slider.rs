//! 滑杆：滑块加数值框，回车或失焦时把数值夹进范围并应用。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::{FocusableExt as _, TestTextExt as _};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{
    Sizable as _, Size,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Subscription, TestSupportExt as _, Window, div, px,
};

use super::number::{clamp_to_step, format_field_value, parse_field_value};
use super::{FIELD_NUMBER_WIDTH, field_row_in, invalid_focus, invalid_ring, kit_radius, part};
use crate::palette::Palette;

pub type SliderHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// 滑杆加数值框；`id` 要在窗口里唯一，输入框和滑块的状态按它保存。
#[derive(IntoElement)]
pub struct SliderField {
    id: ElementId,
    palette: Palette,
    label: SharedString,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    suffix: Option<SharedString>,
    disabled: bool,
    bare: bool,
    sync_while_focused: bool,
    invalid: bool,
    on_change: SliderHandler,
}

/// 滑杆加数值框。
#[allow(clippy::too_many_arguments)]
pub fn slider_field(
    palette: Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    suffix: Option<SharedString>,
    on_change: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> SliderField {
    SliderField {
        id: id.into(),
        palette,
        label: label.into(),
        value: clamp_to_step(value, min, max, step),
        min,
        max,
        step,
        suffix,
        disabled: false,
        bare: false,
        sync_while_focused: false,
        invalid: false,
        on_change: Rc::new(on_change),
    }
}

impl SliderField {
    /// 置灰并不响应；数值照旧显示。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 输入框带着焦点时，外部改了值也写进来。默认关着：打字的时候外部写进来的值会把
    /// 没敲完的字盖掉、把光标挪走。要撤销、联动、远程同步这类面板外的改动即时反映到
    /// 正编辑的框里，就打开。
    pub fn sync_while_focused(mut self, sync: bool) -> Self {
        self.sync_while_focused = sync;
        self
    }

    /// 只有滑杆和数值框，不带名称列：放进属性面板的行里（`PropertyRow`），名称由那一行写。
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// 数值填错了：右边的数值框描成警示色，滑杆本身不动。说明文字由外面的行写（`PropertyRow::invalid`）。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

struct SliderFieldState {
    slider: Entity<SliderState>,
    input: Entity<InputState>,
    disabled: Rc<Cell<bool>>,
    _subscriptions: Vec<Subscription>,
}

impl RenderOnce for SliderField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (min, max, step, value) = (self.min, self.max, self.step, self.value);
        let on_change = self.on_change.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, move |window, cx| {
            let slider = cx.new(|_| {
                SliderState::new()
                    .min(min)
                    .max(max)
                    .step(step)
                    .default_value(value)
            });
            let input = cx.new(|cx| {
                InputState::new(window, cx).default_value(format_field_value(value, step))
            });
            let disabled = Rc::new(Cell::new(false));
            let on_slider_change = on_change.clone();
            let slider_disabled = Rc::clone(&disabled);
            let on_slider = cx.subscribe_in(&slider, window, move |_, _, event, window, cx| {
                if slider_disabled.get() {
                    return;
                }
                let (SliderEvent::Release(v) | SliderEvent::Change(v)) = event;
                on_slider_change(clamp_to_step(v.end(), min, max, step), window, cx);
            });
            let input_disabled = Rc::clone(&disabled);
            let on_input =
                cx.subscribe_in(
                    &input,
                    window,
                    move |_, state, event, window, cx| match event {
                        InputEvent::Change => {}
                        InputEvent::PressEnter { .. } | InputEvent::Blur => {
                            if input_disabled.get() {
                                return;
                            }
                            if let Some(v) =
                                parse_field_value(&state.read(cx).value(), min, max, step)
                            {
                                on_change(v, window, cx);
                            }
                        }
                        InputEvent::Focus => {}
                    },
                );
            SliderFieldState {
                slider,
                input,
                disabled,
                _subscriptions: vec![on_slider, on_input],
            }
        });
        state.read(cx).disabled.set(self.disabled);
        let input = state.read(cx).input.clone();
        let focused = input.focus_handle(cx).is_focused(window);
        input.update(cx, |input, cx| {
            let current = input.value();
            let wanted = SharedString::from(format_field_value(value, step));
            if current != wanted && (!focused || self.sync_while_focused) {
                input.set_value(wanted, window, cx);
            }
        });
        state.read(cx).slider.clone().update(cx, |slider, cx| {
            if (slider.value().end() - value).abs() > f32::EPSILON {
                slider.set_value(value, window, cx);
            }
        });
        let slider = state.read(cx).slider.clone();
        let input = state.read(cx).input.clone();
        let control = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(self.palette.gap_sm)
            .flex_1()
            .min_w(px(0.0))
            .child(
                Slider::new(&slider)
                    .when(!self.label.is_empty(), |slider| {
                        slider.accessibility_label(self.label.clone())
                    })
                    .flex_1()
                    .disabled(self.disabled)
                    .bg(self.palette.accent_bg)
                    .text_color(self.palette.accent_bg),
            )
            // 数值框外面包一层来放红框：这一层和输入框一样大，红框正好盖在输入框自己的边框上。
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .w(px(FIELD_NUMBER_WIDTH))
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(
                        Input::new(&input)
                            .id(ElementId::Name(part(&self.id.clone(), "-input")))
                            .with_size(Size::Small)
                            .flex_1()
                            .min_w(px(0.0))
                            // gpui-kit 的焦点环是主题色的，套在红框外面像两圈；换成自己的。
                            .when(self.invalid, |input| input.focus_ring(false))
                            .disabled(self.disabled),
                    )
                    .when(self.invalid, |slot| {
                        slot.child(invalid_ring(
                            part(&self.id, "-invalid"),
                            kit_radius(cx),
                            self.palette.danger,
                        ))
                    })
                    .when(self.invalid && focused, |slot| {
                        slot.children(invalid_focus(
                            part(&self.id, "-focus"),
                            kit_radius(cx),
                            self.palette.danger,
                            cx,
                        ))
                    }),
            )
            .when_some(self.suffix.clone(), |d, suffix| {
                d.child(
                    div()
                        .id(ElementId::Name(part(&self.id.clone(), "-suffix")))
                        .test_support()
                        .text_sm()
                        .text_color(self.palette.text_muted)
                        .role(Role::Label)
                        .aria_value(suffix.clone())
                        .child(suffix.clone().test_text(suffix)),
                )
            });
        let control = control.into_any_element();
        div()
            .id(self.id.clone())
            .test_support()
            .when(self.bare, |this| this.flex_1().min_w(px(0.0)))
            .child(if self.bare {
                control
            } else {
                field_row_in(
                    self.palette,
                    ElementId::Name(part(&self.id, "-label")),
                    self.label.clone(),
                    control,
                )
                .into_any_element()
            })
            .into_any_element()
    }
}
