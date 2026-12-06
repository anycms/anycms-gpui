//! 角度框：一个能拖着转的小表盘，加一个带度数的数值框。0 度朝上，顺时针增加，过了 359 绕回 0。

use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    App, AppContext as _, Bounds, CursorStyle, ElementId, InteractiveElement as _, IntoElement,
    Modifiers, ParentElement as _, Pixels, Point, Render, RenderOnce,
    StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, canvas, div, px,
};

use super::{
    FIELD_HEIGHT,
    number::{NumberField, NumberHandler, resolve_field_value},
    number_field, part,
};
use crate::palette::Palette;

/// 表盘的直径。
pub const DIAL_SIZE: f32 = 18.0;

/// 指针相对表盘中心所指的角度：0 度朝上，顺时针增加。按着 Shift 时吸到 15 度的倍数上。
pub fn dial_angle(position: Point<Pixels>, center: Point<Pixels>, modifiers: Modifiers) -> f32 {
    let (dx, dy) = (
        f32::from(position.x - center.x),
        f32::from(position.y - center.y),
    );
    let degrees = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
    match modifiers.shift {
        true => (degrees / 15.0).round() * 15.0,
        false => degrees,
    }
}

/// 角度框；`id` 要在窗口里唯一。
#[derive(IntoElement)]
pub struct AngleField {
    id: ElementId,
    palette: Palette,
    value: f32,
    on_change: NumberHandler,
}

/// 角度框：拖着表盘转就改角度（Shift 吸到 15 度的倍数，拖出表盘也照着中心算）；
/// 数值框照常能打字、上下键加减、左右拖，过了 359 绕回 0，双击数值回到 0。
pub fn angle_field(
    palette: Palette,
    id: impl Into<ElementId>,
    value: f32,
    on_change: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> AngleField {
    AngleField {
        id: id.into(),
        palette,
        value,
        on_change: Rc::new(on_change),
    }
}

/// 这一次拖动：表盘开始时在哪，上一次报出去的角度。
struct DialDrag {
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    last: Rc<Cell<f32>>,
}

struct DragGhost;

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        div()
    }
}

impl RenderOnce for AngleField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        let value = resolve_field_value(self.value, 0.0, 360.0, 1.0, true);
        let bounds = Rc::new(Cell::new(None));
        let theta = value.to_radians();
        let (dot, radius) = (px(5.0), DIAL_SIZE / 2.0 - 4.5);
        let middle = px(DIAL_SIZE / 2.0);
        let on_change = self.on_change.clone();
        let dial = div()
            .id(ElementId::Name(part(&self.id.clone(), "-dial")))
            .test_support()
            .flex_shrink_0()
            .size(px(DIAL_SIZE))
            .rounded_full()
            .border_1()
            .border_color(p.border_strong)
            .cursor(CursorStyle::OpenHand)
            .relative()
            .on_drag(
                DialDrag {
                    bounds: Rc::clone(&bounds),
                    last: Rc::new(Cell::new(value)),
                },
                |_, _, _, cx| cx.new(|_| DragGhost),
            )
            .on_drag_move(
                move |event: &gpui_kit::DragMoveEvent<DialDrag>, window, cx| {
                    let drag = event.drag(cx);
                    let Some(bounds) = drag.bounds.get() else {
                        return;
                    };
                    let next =
                        dial_angle(event.event.position, bounds.center(), event.event.modifiers);
                    if next != drag.last.replace(next) {
                        on_change(next, window, cx);
                    }
                },
            )
            .child(
                div()
                    .absolute()
                    .left(middle + px(radius * theta.sin()) - dot / 2.0)
                    .top(middle - px(radius * theta.cos()) - dot / 2.0)
                    .size(dot)
                    .rounded_full()
                    .bg(p.text_primary),
            )
            .child(
                div()
                    .absolute()
                    .left(middle - px(1.0))
                    .top(middle - px(1.0))
                    .size(px(2.0))
                    .rounded_full()
                    .bg(p.text_faint),
            )
            .child(
                canvas(|_, _, _| {}, {
                    let bounds = Rc::clone(&bounds);
                    move |painted, _, _, _| bounds.set(Some(painted))
                })
                .absolute()
                .inset_0(),
            );
        let number: NumberField = number_field(
            p,
            self.id.clone(),
            "",
            value,
            0.0,
            360.0,
            1.0,
            Some("°".into()),
            {
                let on_change = Rc::clone(&self.on_change);
                move |value, window, cx| on_change(value, window, cx)
            },
        )
        .wraps()
        .default_value(0.0);
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .h(px(FIELD_HEIGHT))
            .flex_1()
            .min_w(px(0.0))
            .child(dial)
            .child(number)
    }
}
