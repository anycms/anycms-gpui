//! 数值框：可键入，回车或失焦提交；上下键加减一步，在名称上左右拖动改值。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::{FocusableExt as _, TestTextExt as _};
use gpui_kit::component::{
    Sizable as _, Size,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, AppContext as _, Context, CursorStyle, ElementId, Entity, Focusable as _,
    InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent, ParentElement as _, Pixels,
    Point, Render, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _, Styled,
    Subscription, TestSupportExt as _, Window, div, px,
};

use super::{FIELD_HEIGHT, invalid_focus, invalid_ring, kit_radius, part};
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
    bare: bool,
    sync_while_focused: bool,
    invalid: bool,
    axis: Option<char>,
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
        bare: false,
        sync_while_focused: false,
        invalid: false,
        axis: None,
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

    /// 不画自己的框，名称还留着：放进 `property_group`，和别的框拼成一组。
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// 名称按坐标轴上色：X 红、Y 绿、Z 蓝、W 黄，取调色板里的语义色。
    pub fn axis(mut self, axis: char) -> Self {
        self.axis = Some(axis);
        self
    }

    /// 输入框带着焦点时，外部改了值也写进来。默认关着：打字的时候外部写进来的值会把
    /// 没敲完的字盖掉、把光标挪走。要撤销、联动、远程同步这类面板外的改动即时反映到
    /// 正编辑的框里，就打开。
    pub fn sync_while_focused(mut self, sync: bool) -> Self {
        self.sync_while_focused = sync;
        self
    }

    /// 填错了：框描成警示色。带框的描在输入框上；`bare` 的没有框，描在整个数值框（名称和数值）外面。
    /// 说明文字由外面的行写（`PropertyRow::invalid`）。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

/// 坐标轴字母对应的颜色。
pub fn axis_color(palette: Palette, axis: char) -> Option<Rgba> {
    match axis {
        'x' | 'X' => Some(palette.danger),
        'y' | 'Y' => Some(palette.ok),
        'z' | 'Z' => Some(palette.accent_bg),
        'w' | 'W' => Some(palette.warn),
        _ => None,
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

/// 拖动改值时跟着指针走的东西：从哪个值开始、按下去时指针在哪。
struct DragStart {
    /// 是哪个数值框开始的拖动：指针带着它经过别的数值框时，别人不该跟着改。
    owner: ElementId,
    value: f32,
    /// 按下那一下的位置；拖动的距离从它量起，刚开始动的那几像素也算进去。
    origin: Rc<Cell<Option<Point<Pixels>>>>,
}

type DragMove = Rc<dyn Fn(&gpui_kit::DragMoveEvent<DragStart>, &mut Window, &mut App)>;

/// 记下按下那一下的位置。
fn remember_press(
    origin: &Rc<Cell<Option<Point<Pixels>>>>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let origin = Rc::clone(origin);
    move |event: &MouseDownEvent, _: &mut Window, _: &mut App| origin.set(Some(event.position))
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
    /// 点了一下数值，输入框接管：盖在上面那层让开，失焦以后再回来。
    editing: Rc<Cell<bool>>,
    /// 按下那一下指针在哪。每帧都重新画，位置得记在帧外面，拖起来的那一帧才找得到。
    press: Rc<Cell<Option<Point<Pixels>>>>,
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
            let editing = Rc::new(Cell::new(false));
            let press = Rc::new(Cell::new(None));
            let on_commit = on_change.clone();
            let committed_for_blur = Rc::clone(&committed);
            let editing_for_blur = Rc::clone(&editing);
            let subscription = cx.subscribe_in(
                &input,
                window,
                move |_, input, event, window, cx| match event {
                    InputEvent::Change => {}
                    // 不带框的数值框靠底色标出焦点，焦点变了要重画。
                    InputEvent::Focus => window.refresh(),
                    InputEvent::PressEnter { .. } => {
                        let text = input.read(cx).value();
                        match parse_field_number(&text).map(resolve) {
                            Some(next) => on_commit(next, window, cx),
                            None => {
                                let back = format_field_value(committed_for_blur.get(), step);
                                input.update(cx, |input, cx| input.set_value(back, window, cx));
                            }
                        }
                        window.refresh();
                    }
                    InputEvent::Blur => {
                        editing_for_blur.set(false);
                        let text = input.read(cx).value();
                        match parse_field_number(&text).map(resolve) {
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
                editing,
                press,
                _subscription: subscription,
            }
        });
        let committed = Rc::clone(&state.read(cx).committed);
        let editing = Rc::clone(&state.read(cx).editing);
        committed.set(value);
        let input = state.read(cx).input.clone();
        input.update(cx, |input, cx| {
            let current = input.value();
            let wanted = SharedString::from(format_field_value(value, step));
            let focused = input.focus_handle(cx).is_focused(window);
            if current != wanted && (!focused || self.sync_while_focused) {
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

        // 左右拖：一格一步，Shift 一格十步。名称上和数值上都是这一套。
        let on_drag_move: DragMove = {
            let committed = Rc::clone(&committed);
            let apply = Rc::clone(&apply);
            let owner = self.id.clone();
            Rc::new(move |event, window, cx| {
                let drag = event.drag(cx);
                // 同时只认自己开始的那一次拖动：指针带着它经过别的数值框，别人不跟着改。
                if drag.owner != owner {
                    return;
                }
                let Some(origin) = drag.origin.get() else {
                    return;
                };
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
            })
        };
        // 按下的位置名称和数值共用一份：从哪个上按下去就记在同一个地方。
        let press = Rc::clone(&state.read(cx).press);
        let reset: NumberHandler = {
            let apply = Rc::clone(&apply);
            Rc::new(move |default, window, cx| apply(default, window, cx))
        };

        let label_key = part(&self.id.clone(), "-label");
        // 单个字母 22 宽；两个字的标签（旋转、圆角）按字数放宽，不折行。
        // 不带框时收紧：拼在一组里，名称只占字本身的宽度。
        let label_width = if self.label.is_empty() {
            0.0
        } else if self.bare {
            self.label
                .chars()
                .map(|c| if c.is_ascii() { 8.0 } else { 14.0 })
                .sum::<f32>()
                .max(10.0)
        } else {
            (self.label.chars().count() as f32 * 14.0).max(22.0)
        };
        let label = div()
            .id(ElementId::Name(label_key))
            .test_support()
            .flex_shrink_0()
            .w(px(label_width))
            .whitespace_nowrap()
            .text_sm()
            .text_color(
                self.axis
                    .and_then(|axis| axis_color(self.palette, axis))
                    .unwrap_or(self.palette.text_muted),
            )
            .role(Role::Label)
            .aria_value(self.label.clone())
            .cursor(CursorStyle::ResizeLeftRight)
            .on_mouse_down(MouseButton::Left, remember_press(&press))
            .on_drag(
                DragStart {
                    owner: self.id.clone(),
                    value,
                    origin: Rc::clone(&press),
                },
                |_, _, _, cx| cx.new(|_| DragGhost),
            )
            .on_click({
                let reset = Rc::clone(&reset);
                let default = self.default;
                move |event, window, cx| {
                    if let Some(default) = default
                        && event.click_count() == 2
                    {
                        cx.stop_propagation();
                        reset(default, window, cx);
                    }
                }
            })
            .on_drag_move({
                let on_drag_move = Rc::clone(&on_drag_move);
                move |event, window, cx| on_drag_move(event, window, cx)
            })
            .child(self.label.clone().test_text(self.label.clone()));

        // 高度只认尺寸档：gpui-kit 的输入框不吃 `.h()`，默认档 32，比一行还高。
        let input_key = part(&self.id.clone(), "-input");
        let mut input_element = Input::new(&input)
            .id(ElementId::Name(input_key))
            .when(!self.label.is_empty(), |input| {
                input.aria_label(self.label.clone())
            })
            .with_size(Size::Small)
            .appearance(!self.bare)
            .text_right();
        if let Some(suffix) = self.suffix.clone() {
            input_element = input_element.suffix(
                div()
                    .id(ElementId::Name(part(&self.id.clone(), "-suffix")))
                    .test_support()
                    .text_sm()
                    .text_color(self.palette.text_muted)
                    .role(Role::Label)
                    .aria_value(suffix.clone())
                    .child(suffix.clone().test_text(suffix)),
            );
        }
        if self.bare {
            input_element = input_element.px(px(4.0));
        }
        if self.invalid && !self.bare {
            // gpui-kit 的焦点环是主题色的，套在红框外面像两圈；换成自己的。
            input_element = input_element.focus_ring(false);
        }
        let focused = input.focus_handle(cx).is_focused(window);

        // 数值上盖一层：不在输入的时候指针左右拖就改值，光标是双向箭头；
        // 点一下才交给输入框（全选，直接打字就替掉），双击回到默认值。
        let scrub = div()
            .id(ElementId::Name(part(&self.id.clone(), "-scrub")))
            .test_support()
            // 挡住底下的输入框：不然一按下去它就抢到焦点，这层也就让开了。
            .occlude()
            .absolute()
            .inset_0()
            .cursor(CursorStyle::ResizeLeftRight)
            .on_mouse_down(MouseButton::Left, remember_press(&press))
            .on_drag(
                DragStart {
                    owner: self.id.clone(),
                    value,
                    origin: Rc::clone(&press),
                },
                |_, _, _, cx| cx.new(|_| DragGhost),
            )
            .on_click({
                let reset = Rc::clone(&reset);
                let input = input.clone();
                let editing = Rc::clone(&editing);
                let default = self.default;
                move |event, window, cx| {
                    if let Some(default) = default
                        && event.click_count() == 2
                    {
                        cx.stop_propagation();
                        reset(default, window, cx);
                        return;
                    }
                    editing.set(true);
                    input.update(cx, |input, cx| {
                        input.focus(window, cx);
                        input.select_all(window, cx);
                    });
                }
            })
            .on_drag_move({
                let on_drag_move = Rc::clone(&on_drag_move);
                move |event, window, cx| on_drag_move(event, window, cx)
            });

        let (bare, invalid) = (self.bare, self.invalid);
        div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .h(px(FIELD_HEIGHT))
            .when(bare, |field| {
                field
                    .pl(px(6.0))
                    .rounded(self.palette.r_sm)
                    .when(focused, |field| {
                        field.bg(Palette::tint(self.palette.accent_bg, 0.14))
                    })
            })
            // 不带框的没有输入框的边可描，红框围着整个数值框。
            .when(invalid && bare, |field| {
                field.child(invalid_ring(
                    part(&self.id, "-invalid"),
                    self.palette.r_sm,
                    self.palette.danger,
                ))
            })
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
            // 名称是空的就什么都不占：行已经写了名称。
            .when(!self.label.is_empty(), |field| field.child(label))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_row()
                    .child(input_element.flex_1().min_w(px(0.0)))
                    // 带框的：这一格和输入框一样大，红框正好盖在输入框自己的边框上。
                    .when(invalid && !bare, |slot| {
                        slot.child(invalid_ring(
                            part(&self.id, "-invalid"),
                            kit_radius(cx),
                            self.palette.danger,
                        ))
                    })
                    .when(invalid && !bare && focused, |slot| {
                        slot.children(invalid_focus(
                            part(&self.id, "-focus"),
                            kit_radius(cx),
                            self.palette.danger,
                            cx,
                        ))
                    })
                    .when(!focused && !editing.get(), |slot| slot.child(scrub)),
            )
    }
}
