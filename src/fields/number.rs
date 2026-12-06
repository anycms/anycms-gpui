//! 数值框：可键入，回车或失焦提交；上下键加减一步，在名称上左右拖动改值。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    App, AppContext as _, Context, CursorStyle, ElementId, Entity, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Point, Render, RenderOnce,
    SharedString, StatefulInteractiveElement as _, Styled, Subscription, TestSupportExt as _,
    Window, div, px,
};

use super::FIELD_HEIGHT;
use crate::palette::Palette;

pub type NumberHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// 数值框；`id` 要在窗口里唯一。
#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    palette: Palette,
    label: SharedString,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    suffix: Option<SharedString>,
    default: Option<f32>,
    wraps: bool,
    on_change: NumberHandler,
}

/// 数值框。
#[allow(clippy::too_many_arguments)]
pub fn number_field(
    palette: Palette,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    suffix: Option<SharedString>,
    on_change: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> NumberField {
    NumberField {
        id: id.into(),
        palette,
        label: label.into(),
        value,
        min,
        max,
        step,
        suffix,
        default: None,
        wraps: false,
        on_change: Rc::new(on_change),
    }
}

impl NumberField {
    /// 双击名称回到这个值。
    pub fn default_value(mut self, value: f32) -> Self {
        self.default = Some(value);
        self
    }

    /// 到了上限绕回下限，比如角度。
    pub fn wraps(mut self) -> Self {
        self.wraps = true;
        self
    }
}

/// 把数值吸附到步长并夹在范围内。
pub fn clamp_to_step(value: f32, min: f32, max: f32, step: f32) -> f32 {
    let clamped = if value.is_finite() { value } else { min }.clamp(min, max);
    if step > 0.0 {
        ((clamped - min) / step).round() * step + min
    } else {
        clamped
    }
    .clamp(min, max)
}

/// 解析输入框里的数值（可带后缀），吸附步长并夹在范围内；解析不了返回 `None`。
pub fn parse_field_value(text: &str, min: f32, max: f32, step: f32) -> Option<f32> {
    parse_field_number(text).map(|v| clamp_to_step(v, min, max, step))
}

fn parse_field_number(text: &str) -> Option<f32> {
    let digits: String = text
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+')
        .collect();
    digits.trim().parse::<f32>().ok()
}

/// 数值框收下的最终值：吸附步长；循环的框超出上限就绕回下限（上限本身算下限，360 度就是 0 度）。
pub fn resolve_field_value(value: f32, min: f32, max: f32, step: f32, wraps: bool) -> f32 {
    let next = if wraps {
        wrap_value(value, min, max)
    } else {
        value
    };
    let next = clamp_to_step(next, min, max, step);
    if wraps {
        wrap_value(next, min, max)
    } else {
        next
    }
}

fn wrap_value(value: f32, min: f32, max: f32) -> f32 {
    let span = max - min;
    if span > 0.0 && value.is_finite() {
        min + (value - min).rem_euclid(span)
    } else {
        value
    }
}

pub(super) fn format_field_value(value: f32, step: f32) -> String {
    if step >= 1.0 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.1}")
    }
}

struct DragStart {
    /// 是哪个数值框开始的拖动：指针带着它经过别的数值框时，别人不该跟着改。
    owner: ElementId,
    value: f32,
    origin: Rc<Cell<Option<Point<Pixels>>>>,
}

struct DragGhost;

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct NumberFieldState {
    input: Entity<InputState>,
    committed: Rc<Cell<f32>>,
    _subscription: Subscription,
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (min, max, step, wraps) = (self.min, self.max, self.step, self.wraps);
        let resolve = move |next: f32| resolve_field_value(next, min, max, step, wraps);
        let value = resolve(self.value);
        let on_change = self.on_change.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, move |window, cx| {
            let input = cx.new(|cx| {
                InputState::new(window, cx).default_value(format_field_value(value, step))
            });
            let committed = Rc::new(Cell::new(value));
            let on_commit = on_change.clone();
            let committed_for_blur = Rc::clone(&committed);
            let subscription = cx.subscribe_in(
                &input,
                window,
                move |_, input, event, window, cx| match event {
                    InputEvent::Change | InputEvent::Focus => {}
                    InputEvent::PressEnter { .. } | InputEvent::Blur => {
                        let text = input.read(cx).value();
                        let parsed = parse_field_number(&text).map(resolve);
                        match parsed {
                            Some(next) => on_commit(next, window, cx),
                            None => {
                                let back = format_field_value(committed_for_blur.get(), step);
                                input.update(cx, |input, cx| input.set_value(back, window, cx));
                            }
                        }
                        window.refresh();
                    }
                },
            );
            NumberFieldState {
                input,
                committed,
                _subscription: subscription,
            }
        });
        let committed = Rc::clone(&state.read(cx).committed);
        committed.set(value);
        let input = state.read(cx).input.clone();
        input.update(cx, |input, cx| {
            let current = input.value();
            let wanted = SharedString::from(format_field_value(value, step));
            if current != wanted && !input.focus_handle(cx).is_focused(window) {
                input.set_value(wanted, window, cx);
            }
        });

        let apply: NumberHandler = {
            let input = input.clone();
            let committed = Rc::clone(&committed);
            let on_change = self.on_change.clone();
            Rc::new(move |next: f32, window: &mut Window, cx: &mut App| {
                let next = resolve(next);
                committed.set(next);
                let text = SharedString::from(format_field_value(next, step));
                input.update(cx, |input, cx| input.set_value(text, window, cx));
                on_change(next, window, cx);
            })
        };

        let label_key: SharedString = format!("{:?}-label", self.id.clone()).into();
        // 单个字母 22 宽；两个字的标签（旋转、圆角）按字数放宽，不折行。
        let label_width = (self.label.chars().count() as f32 * 14.0).max(22.0);
        let label = div()
            .id(ElementId::Name(label_key))
            .test_support()
            .flex_shrink_0()
            .w(px(label_width))
            .whitespace_nowrap()
            .text_sm()
            .text_color(self.palette.text_muted)
            .cursor(CursorStyle::ResizeLeftRight)
            .on_drag(
                DragStart {
                    owner: self.id.clone(),
                    value,
                    origin: Rc::new(Cell::new(None)),
                },
                |_, _, _, cx| cx.new(|_| DragGhost),
            )
            .on_click({
                let apply = Rc::clone(&apply);
                let default = self.default;
                move |event, window, cx| {
                    if let Some(default) = default
                        && event.click_count() == 2
                    {
                        cx.stop_propagation();
                        apply(default, window, cx);
                    }
                }
            })
            .on_drag_move({
                let committed = Rc::clone(&committed);
                let apply = Rc::clone(&apply);
                let owner = self.id.clone();
                move |event: &gpui_kit::DragMoveEvent<DragStart>, window, cx| {
                    let drag = event.drag(cx);
                    // 所有数值框的标签是同一种拖动：只认自己开始的那一次。
                    if drag.owner != owner {
                        return;
                    }
                    let position = event.event.position;
                    let origin = drag.origin.get().unwrap_or_else(|| {
                        drag.origin.set(Some(position));
                        position
                    });
                    let dx = f32::from(event.event.position.x - origin.x);
                    let scale = if event.event.modifiers.shift {
                        10.0
                    } else {
                        1.0
                    };
                    let next = drag.value + dx.round() * scale;
                    if (next - committed.get()).abs() > 1e-6 {
                        apply(next, window, cx);
                    }
                }
            })
            .child(self.label.clone());

        let mut input_element = Input::new(&input)
            .h(px(FIELD_HEIGHT))
            .appearance(true)
            .text_right();
        if let Some(suffix) = self.suffix.clone() {
            input_element = input_element.suffix(
                div()
                    .text_sm()
                    .text_color(self.palette.text_muted)
                    .child(suffix),
            );
        }

        div()
            .id(self.id.clone())
            .test_support()
            .h(px(FIELD_HEIGHT))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .flex_1()
            .min_w(px(0.0))
            .capture_key_down({
                let apply = Rc::clone(&apply);
                let committed = Rc::clone(&committed);
                move |event, window, cx| {
                    let direction = match event.keystroke.key.as_str() {
                        "up" => 1.0,
                        "down" => -1.0,
                        _ => return,
                    };
                    cx.stop_propagation();
                    let scale = if event.keystroke.modifiers.shift {
                        10.0
                    } else {
                        1.0
                    };
                    apply(committed.get() + direction * step * scale, window, cx);
                }
            })
            .child(label)
            .child(input_element.flex_1().min_w(px(0.0)))
    }
}
