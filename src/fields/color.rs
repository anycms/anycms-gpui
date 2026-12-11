//! 颜色框：色块加十六进制文字输入，回车或失焦提交；点色块弹出一只色盘（色盘、透明度、常用的颜色）。

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::component::popover::Popover;
use gpui_kit::component::{
    Selectable, Sizable as _, Size,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, ElementId, Entity, Focusable as _,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, RenderOnce, Rgba,
    SharedString, StatefulInteractiveElement as _, Styled, Subscription, TestSupportExt as _,
    Window, div, px,
};

use super::{
    FIELD_HEIGHT, FIELD_HEIGHT as CONTROL,
    color_wheel::{COLOR_WHEEL_SIZE, color_wheel},
    number_field, part,
};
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
    bare: bool,
    sync_while_focused: bool,
    /// 给了就是点色块弹出一只色盘，弹出来的那排常用的颜色是它。
    picker: Option<Vec<Rgba>>,
    default_open: bool,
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
        bare: false,
        sync_while_focused: false,
        picker: None,
        default_open: false,
        on_change: Rc::new(on_change),
    }
}

impl ColorField {
    /// 不画自己的框：放进 `property_group`，和别的框拼成一组。
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// 输入框带着焦点时，外部改了颜色也把十六进制写进来。默认关着：打字的时候外部
    /// 写进来的值会把没敲完的字盖掉、把光标挪走。要撤销、联动这类面板外的改动即时
    /// 反映到正编辑的框里，就打开。
    pub fn sync_while_focused(mut self, sync: bool) -> Self {
        self.sync_while_focused = sync;
        self
    }

    /// 点色块弹出一只色盘：色盘、十六进制、透明度，底下再排一排常用的颜色。
    pub fn picker(mut self, swatches: impl IntoIterator<Item = Rgba>) -> Self {
        self.picker = Some(swatches.into_iter().collect());
        self
    }

    /// 一画出来色盘就展开着。默认要点一下色块才出来。
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
}

type Repaint = Rc<dyn Fn(&mut Window, &mut App)>;

/// 色块弹出来的那块：色盘，拼在一起的两个框（十六进制、透明度），一排常用的颜色。
struct ColorPicker {
    id: ElementId,
    palette: Palette,
    /// 现在的颜色，和外面的颜色框共用一份。
    colors: Rc<RefCell<Rgba>>,
    swatches: Vec<Rgba>,
    on_change: ColorHandler,
}

impl ColorPicker {
    fn new(
        palette: Palette,
        id: ElementId,
        colors: Rc<RefCell<Rgba>>,
        swatches: Vec<Rgba>,
        on_change: ColorHandler,
    ) -> Self {
        Self {
            id,
            palette,
            colors,
            swatches,
            on_change,
        }
    }
}

impl Render for ColorPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let color = *self.colors.borrow();
        let colors = Rc::clone(&self.colors);
        // 改一下就重画：色盘是按传进去的颜色画的。
        let changed: Repaint = {
            let view = cx.entity().downgrade();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if let Some(view) = view.upgrade() {
                    view.update(cx, |_, cx| cx.notify());
                }
                window.refresh();
            })
        };
        let set: ColorHandler = {
            let colors = Rc::clone(&colors);
            let on_change = self.on_change.clone();
            let changed = Rc::clone(&changed);
            Rc::new(move |next: Rgba, window: &mut Window, cx: &mut App| {
                colors.replace(next);
                on_change(next, window, cx);
                changed(window, cx);
            })
        };
        let wheel = {
            let set = set.clone();
            let wheel_colors = Rc::clone(&colors);
            color_wheel(p, part(&self.id, "-wheel"), [color.r, color.g, color.b]).on_change(
                move |rgb, window, cx| {
                    let alpha = wheel_colors.borrow().a;
                    set(
                        Rgba {
                            r: rgb[0],
                            g: rgb[1],
                            b: rgb[2],
                            a: alpha,
                        },
                        window,
                        cx,
                    );
                },
            )
        };
        let hex = color_field(p, part(&self.id, "-hex"), color, {
            let set = set.clone();
            move |next, window, cx| set(next, window, cx)
        })
        .bare();
        let alpha = number_field(
            p,
            part(&self.id, "-alpha"),
            "A",
            color.a * 100.0,
            0.0,
            100.0,
            1.0,
            Some("%".into()),
            {
                let set = set.clone();
                move |percent, window, cx| {
                    let Rgba { r, g, b, .. } = *colors.borrow();
                    set(
                        Rgba {
                            r,
                            g,
                            b,
                            a: percent / 100.0,
                        },
                        window,
                        cx,
                    );
                }
            },
        )
        .bare();
        div()
            .w(px(COLOR_WHEEL_SIZE + 16.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .text_color(p.text_primary)
            .child(wheel)
            .child(joined(
                p,
                [hex.into_any_element(), alpha.into_any_element()],
            ))
            .when(!self.swatches.is_empty(), |this| {
                this.child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(self.swatches.iter().enumerate().map(|(ix, swatch)| {
                            let on_click = {
                                let set = set.clone();
                                let swatch = *swatch;
                                move |_: &gpui_kit::ClickEvent,
                                      window: &mut Window,
                                      cx: &mut App| {
                                    set(swatch, window, cx)
                                }
                            };
                            div()
                                .id(ElementId::Name(part(&self.id, &format!("-swatch-{ix}"))))
                                .test_support()
                                .size(px(18.0))
                                .rounded(p.r_sm)
                                .border_1()
                                .border_color(match *swatch == color {
                                    true => p.accent_bg,
                                    false => p.border_strong,
                                })
                                .bg(*swatch)
                                .cursor_pointer()
                                .on_click(on_click)
                        })),
                )
            })
    }
}

/// 拼在一起的两个框：外面一个框，中间一条细线。
fn joined(p: Palette, fields: [AnyElement; 2]) -> gpui_kit::Div {
    let [hex, alpha] = fields;
    div()
        .w_full()
        .h(px(CONTROL))
        .flex()
        .flex_row()
        .items_stretch()
        .rounded(p.r_sm)
        .border_1()
        .border_color(p.border)
        .bg(p.field_bg)
        .overflow_hidden()
        .child(hex)
        .child(
            div()
                .flex_shrink_0()
                .w(px(1.0))
                .my(px(7.0))
                .bg(p.border_strong),
        )
        .child(alpha)
}

/// 颜色框上的色块；带色盘的时候它是弹出色盘的那一下。
#[derive(IntoElement)]
struct Swatch {
    key: SharedString,
    palette: Palette,
    color: Rgba,
    size: Pixels,
    open: bool,
}

impl Selectable for Swatch {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.open
    }
}

impl RenderOnce for Swatch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        let translucent = self.color.a < 1.0;
        div()
            .id(ElementId::Name(format!("{}-swatch", self.key).into()))
            .test_support()
            .size(self.size)
            .flex_shrink_0()
            .rounded(p.r_sm)
            .border_1()
            .border_color(match self.open {
                true => p.accent_bg,
                false => p.border_strong,
            })
            .cursor_pointer()
            // 带透明度的颜色下面衬一层浅格子，看得出它是透的。
            .when(translucent, |swatch| swatch.bg(p.border_strong))
            .child(div().size_full().rounded(px(3.0)).bg(self.color))
    }
}

struct ColorFieldState {
    input: Entity<InputState>,
    committed: Rc<Cell<Rgba>>,
    /// 现在的颜色：色盘和颜色框共用。
    colors: Rc<RefCell<Rgba>>,
    picker: Option<Entity<ColorPicker>>,
    _subscription: Subscription,
}

impl RenderOnce for ColorField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = format_hex_color(self.color);
        let state = window.use_keyed_state(self.id.clone(), cx, {
            let text = text.clone();
            let (palette, id, color, on_change) = (
                self.palette,
                self.id.clone(),
                self.color,
                self.on_change.clone(),
            );
            move |window, cx| {
                let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
                let committed = Rc::new(Cell::new(color));
                let colors = Rc::new(RefCell::new(color));
                let picker = self.picker.clone().map(|swatches| {
                    let on_change = on_change.clone();
                    cx.new(|_| {
                        ColorPicker::new(palette, id, Rc::clone(&colors), swatches, on_change)
                    })
                });
                let committed_for_blur = Rc::clone(&committed);
                let subscription =
                    cx.subscribe_in(&input, window, move |_, input, event, window, cx| {
                        match event {
                            // 不带框的颜色框靠底色标出焦点，焦点变了要重画。
                            InputEvent::Focus => window.refresh(),
                            InputEvent::PressEnter { .. } | InputEvent::Blur => {}
                            InputEvent::Change => return,
                        }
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
                    colors,
                    picker,
                    _subscription: subscription,
                }
            }
        });
        state.read(cx).committed.set(self.color);
        state.read(cx).input.clone().update(cx, |input, cx| {
            let wanted = SharedString::from(text.clone());
            let focused = input.focus_handle(cx).is_focused(window);
            if input.value() != wanted && (!focused || self.sync_while_focused) {
                input.set_value(wanted, window, cx);
            }
        });
        // 外面换了颜色：告诉色盘。
        let (colors, picker) = {
            let state = state.read(cx);
            (Rc::clone(&state.colors), state.picker.clone())
        };
        if *colors.borrow() != self.color {
            colors.replace(self.color);
            if let Some(picker) = picker.as_ref() {
                picker.update(cx, |_, cx| cx.notify());
            }
        }
        let focused = state.read(cx).input.focus_handle(cx).is_focused(window);
        let input_key = part(&self.id.clone(), "-input");
        let mut input = Input::new(&state.read(cx).input)
            .id(ElementId::Name(input_key))
            .with_size(Size::Small)
            .appearance(!self.bare)
            .flex_1()
            .min_w(px(0.0));
        if self.bare {
            input = input.px(px(4.0));
        }
        let size = px(if self.bare { 14.0 } else { 20.0 });
        let swatch = Swatch {
            key: part(&self.id.clone(), ""),
            palette: self.palette,
            color: self.color,
            size,
            open: false,
        };
        // 带色盘的，色块是弹出它的那一下。
        let swatch: AnyElement = match picker {
            Some(picker) => Popover::new(ElementId::Name(part(&self.id.clone(), "-popover")))
                .trigger(swatch)
                .default_open(self.default_open)
                .content(move |_, _, _| picker.clone())
                .into_any_element(),
            None => swatch.into_any_element(),
        };
        div()
            .id(self.id.clone())
            .test_support()
            .h(px(FIELD_HEIGHT))
            .when(self.bare, |field| {
                field
                    .pl(px(6.0))
                    .rounded(self.palette.r_sm)
                    .when(focused, |field| {
                        field.bg(Palette::tint(self.palette.accent_bg, 0.14))
                    })
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(self.palette.gap_sm)
            .flex_1()
            .min_w(px(0.0))
            .child(swatch)
            .child(input)
    }
}
