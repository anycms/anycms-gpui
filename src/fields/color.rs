//! 颜色框：色块加十六进制文字输入，回车或失焦提交。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Rgba, SharedString, Styled, Subscription, TestSupportExt as _,
    Window, div, px,
};

use super::FIELD_HEIGHT;
use crate::palette::Palette;

pub type ColorHandler = Rc<dyn Fn(Rgba, &mut Window, &mut App)>;

/// `Rgba` 写成 `#rrggbb`，带透明度时 `#rrggbbaa`。
pub fn format_hex_color(color: Rgba) -> String {
    let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    let (r, g, b, a) = (
        channel(color.r),
        channel(color.g),
        channel(color.b),
        channel(color.a),
    );
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

/// 解析 `#rrggbb`、`#rrggbbaa`（`#` 可省），其余返回 `None`。
pub fn parse_hex_color(text: &str) -> Option<Rgba> {
    let hex = text.trim().trim_start_matches('#').to_ascii_lowercase();
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    let unit = |v: u8| f32::from(v) / 255.0;
    match hex.len() {
        6 => Some(Rgba {
            r: unit(byte(0)?),
            g: unit(byte(2)?),
            b: unit(byte(4)?),
            a: 1.0,
        }),
        8 => Some(Rgba {
            r: unit(byte(0)?),
            g: unit(byte(2)?),
            b: unit(byte(4)?),
            a: unit(byte(6)?),
        }),
        _ => None,
    }
}

/// 颜色框；`id` 要在窗口里唯一。
#[derive(IntoElement)]
pub struct ColorField {
    id: ElementId,
    palette: Palette,
    color: Rgba,
    on_change: ColorHandler,
}

/// 颜色框；回车或失焦提交，非法输入恢复原值。
pub fn color_field(
    palette: Palette,
    id: impl Into<ElementId>,
    color: Rgba,
    on_change: impl Fn(Rgba, &mut Window, &mut App) + 'static,
) -> ColorField {
    ColorField {
        id: id.into(),
        palette,
        color,
        on_change: Rc::new(on_change),
    }
}

struct ColorFieldState {
    input: Entity<InputState>,
    committed: Rc<Cell<Rgba>>,
    _subscription: Subscription,
}

impl RenderOnce for ColorField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = format_hex_color(self.color);
        let on_change = self.on_change.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, {
            let text = text.clone();
            move |window, cx| {
                let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
                let committed = Rc::new(Cell::new(self.color));
                let committed_for_blur = Rc::clone(&committed);
                let subscription =
                    cx.subscribe_in(&input, window, move |_, input, event, window, cx| {
                        let (InputEvent::PressEnter { .. } | InputEvent::Blur) = event else {
                            return;
                        };
                        let current = input.read(cx).value();
                        match parse_hex_color(&current) {
                            Some(next) => {
                                committed_for_blur.set(next);
                                on_change(next, window, cx);
                            }
                            None => {
                                let back = format_hex_color(committed_for_blur.get());
                                input.update(cx, |input, cx| {
                                    input.set_value(SharedString::from(back), window, cx)
                                });
                            }
                        }
                        window.refresh();
                    });
                ColorFieldState {
                    input,
                    committed,
                    _subscription: subscription,
                }
            }
        });
        state.read(cx).committed.set(self.color);
        state.read(cx).input.clone().update(cx, |input, cx| {
            let wanted = SharedString::from(text.clone());
            if input.value() != wanted && !input.focus_handle(cx).is_focused(window) {
                input.set_value(wanted, window, cx);
            }
        });
        div()
            .id(self.id.clone())
            .test_support()
            .flex()
            .flex_row()
            .items_center()
            .gap(self.palette.gap_sm)
            .flex_1()
            .min_w(px(0.0))
            .child(
                div()
                    .size(px(20.0))
                    .flex_shrink_0()
                    .rounded(self.palette.r_sm)
                    .bg(self.color)
                    .border_1()
                    .border_color(self.palette.border_strong),
            )
            .child(
                Input::new(&state.read(cx).input)
                    .h(px(FIELD_HEIGHT))
                    .appearance(true)
                    .flex_1()
                    .min_w(px(0.0)),
            )
    }
}
