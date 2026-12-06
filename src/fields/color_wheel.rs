//! 色盘：外圈色相环加中间的饱和度亮度方块，点或拖动选色。
//! 拖出盘外还在拖时，由外层按窗口坐标继续算颜色（`color_wheel_drag_hit` 加 `color_wheel_color`）。

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Bounds, CursorStyle, ElementId, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    ObjectFit, ParentElement as _, Pixels, Point, RenderImage, RenderOnce, Rgba, Styled,
    StyledImage as _, TestSupportExt as _, Window, canvas, div, img, linear_color_stop,
    linear_gradient, px, rgb,
};

use crate::palette::Palette;

/// sRGB 转 HSV：色相 0 到 360 度，饱和度和明度 0 到 1；灰色和黑色的色相记为 0。
pub fn rgb_to_hsv(rgb: [f32; 3]) -> (f32, f32, f32) {
    let [r, g, b] = rgb;
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let delta = max - min;
    let h = if delta <= f32::EPSILON {
        0.0
    } else if (max - r).abs() <= f32::EPSILON {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if (max - g).abs() <= f32::EPSILON {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let s = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), max.clamp(0.0, 1.0))
}

/// HSV 转 sRGB。
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let (s, v) = (s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
    let c = v * s;
    let hp = (h.rem_euclid(360.0) / 60.0) % 6.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    [r1 + m, g1 + m, b1 + m]
}

/// 色盘的边长、色相环的宽度和中间饱和度亮度方块的边长，逻辑像素。
pub const COLOR_WHEEL_SIZE: f32 = 160.0;
pub const COLOR_WHEEL_RING: f32 = 16.0;
pub const COLOR_WHEEL_SQUARE: f32 = 88.0;
// 位图按两倍生成，高分屏上不糊。
const COLOR_WHEEL_SCALE: u32 = 2;

/// 色相环位图，BGRA 字节序；只在色盘第一次出现时生成一次。
pub fn hue_ring_image() -> Option<Arc<RenderImage>> {
    let size = (COLOR_WHEEL_SIZE * COLOR_WHEEL_SCALE as f32).round() as u32;
    let radius = size as f32 / 2.0;
    let ring = COLOR_WHEEL_RING * COLOR_WHEEL_SCALE as f32;
    let (outer, inner) = (radius - 1.0, radius - ring);
    let mut bytes = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (dx, dy) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
            let dist = (dx * dx + dy * dy).sqrt();
            let coverage = (outer - dist)
                .clamp(0.0, 1.0)
                .min((dist - inner).clamp(0.0, 1.0));
            let hue = dy.atan2(dx).to_degrees().rem_euclid(360.0);
            let [r, g, b] = hsv_to_rgb(hue, 1.0, 1.0);
            bytes.extend_from_slice(&[
                (b * 255.0).round() as u8,
                (g * 255.0).round() as u8,
                (r * 255.0).round() as u8,
                (coverage * 255.0).round() as u8,
            ]);
        }
    }
    let rgba = image::RgbaImage::from_raw(size, size, bytes)?;
    Some(Arc::new(RenderImage::new([image::Frame::new(rgba)])))
}

/// 色盘上一点落在哪：外圈是色相，中间方块是饱和度和亮度。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorWheelHit {
    Hue(f32),
    SatVal { s: f32, v: f32 },
}

impl ColorWheelHit {
    /// 按下的那一下落在环上还是方块里；拖动期间保持不变。
    pub fn zone(self) -> ColorWheelZone {
        match self {
            Self::Hue(_) => ColorWheelZone::Hue,
            Self::SatVal { .. } => ColorWheelZone::Square,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorWheelZone {
    Hue,
    Square,
}

/// 拖动中的位置换算：环上只看角度，方块里钳在方块内，拖出去也不换区。
pub fn color_wheel_drag_hit(
    bounds: Bounds<Pixels>,
    pos: Point<Pixels>,
    zone: ColorWheelZone,
) -> ColorWheelHit {
    let origin = bounds.origin;
    let (x, y) = (f32::from(pos.x - origin.x), f32::from(pos.y - origin.y));
    let center = COLOR_WHEEL_SIZE / 2.0;
    match zone {
        ColorWheelZone::Hue => {
            let hue = (y - center)
                .atan2(x - center)
                .to_degrees()
                .rem_euclid(360.0);
            ColorWheelHit::Hue(hue)
        }
        ColorWheelZone::Square => {
            let side = COLOR_WHEEL_SQUARE;
            let left = center - side / 2.0;
            let top = center - side / 2.0;
            ColorWheelHit::SatVal {
                s: ((x - left) / side).clamp(0.0, 1.0),
                v: (1.0 - (y - top) / side).clamp(0.0, 1.0),
            }
        }
    }
}

/// 窗口坐标换算成色盘上的命中；方块用色盘自己的边长，不随缩放变。
pub fn color_wheel_hit(bounds: Bounds<Pixels>, pos: Point<Pixels>) -> Option<ColorWheelHit> {
    let origin = bounds.origin;
    let (x, y) = (f32::from(pos.x - origin.x), f32::from(pos.y - origin.y));
    let center = COLOR_WHEEL_SIZE / 2.0;
    let (dx, dy) = (x - center, y - center);
    let dist = (dx * dx + dy * dy).sqrt();
    if dist <= center && dist >= center - COLOR_WHEEL_RING {
        return Some(ColorWheelHit::Hue(
            dy.atan2(dx).to_degrees().rem_euclid(360.0),
        ));
    }
    let side = COLOR_WHEEL_SQUARE;
    let left = center - side / 2.0;
    let top = center - side / 2.0;
    if x < left || x > left + side || y < top || y > top + side {
        return None;
    }
    Some(ColorWheelHit::SatVal {
        s: (x - left) / side,
        v: 1.0 - (y - top) / side,
    })
}

/// 色盘上的命中换算成颜色：拖色相保留原来的饱和度和亮度，拖方块用给定的色相。
pub fn color_wheel_color(hit: ColorWheelHit, current: [f32; 3], hue: f32) -> [f32; 3] {
    let (_, s, v) = rgb_to_hsv(current);
    match hit {
        ColorWheelHit::Hue(h) => hsv_to_rgb(h, s, v),
        ColorWheelHit::SatVal { s, v } => hsv_to_rgb(hue, s, v),
    }
}

pub type WheelColorHandler = Rc<dyn Fn([f32; 3], &mut Window, &mut App)>;
pub type WheelDragHandler = Rc<dyn Fn(Bounds<Pixels>, f32, ColorWheelZone, &mut Window, &mut App)>;

/// 色盘；`id` 要在窗口里唯一。
#[derive(IntoElement)]
pub struct ColorWheel {
    id: ElementId,
    palette: Palette,
    color: [f32; 3],
    enabled: bool,
    on_change: WheelColorHandler,
    on_drag_start: WheelDragHandler,
}

struct ColorWheelState {
    ring: Option<Arc<RenderImage>>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    /// 当前颜色的饱和度接近 0 时方块仍按这个色相画。
    hue: Rc<Cell<f32>>,
}

impl ColorWheel {
    /// 置灰并不响应。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }

    pub fn on_change(
        mut self,
        on_change: impl Fn([f32; 3], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Rc::new(on_change);
        self
    }

    /// 按下后开始拖动；之后由外层按窗口坐标继续算颜色。
    pub fn on_drag_start(
        mut self,
        on_drag_start: impl Fn(Bounds<Pixels>, f32, ColorWheelZone, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_drag_start = Rc::new(on_drag_start);
        self
    }
}

/// 色盘。
pub fn color_wheel(palette: Palette, id: impl Into<ElementId>, color: [f32; 3]) -> ColorWheel {
    ColorWheel {
        id: id.into(),
        palette,
        color,
        enabled: true,
        on_change: Rc::new(|_, _, _| {}),
        on_drag_start: Rc::new(|_, _, _, _, _| {}),
    }
}

impl RenderOnce for ColorWheel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ColorWheelState {
            ring: hue_ring_image(),
            bounds: Rc::new(Cell::new(Bounds::default())),
            hue: Rc::new(Cell::new(0.0)),
        });
        let state = state.read(cx);
        let (hue_cell, bounds) = (Rc::clone(&state.hue), Rc::clone(&state.bounds));
        let (color_hue, s, v) = rgb_to_hsv(self.color);
        // 灰色没有色相：记下上一次的有彩色的色相，方块不会跳回红色。
        if s > 1e-3 {
            hue_cell.set(color_hue);
        }
        let hue = hue_cell.get();
        let size = px(COLOR_WHEEL_SIZE);
        let side = COLOR_WHEEL_SQUARE;
        let center = COLOR_WHEEL_SIZE / 2.0;
        let (left, top) = (center - side / 2.0, center - side / 2.0);
        let theta = hue.to_radians();
        let ring_radius = center - COLOR_WHEEL_RING / 2.0;

        let (on_change, on_drag_start) =
            (Rc::clone(&self.on_change), Rc::clone(&self.on_drag_start));
        let bounds_for_down = Rc::clone(&bounds);
        let hue_for_down = Rc::clone(&hue_cell);
        let current = self.color;
        let probe = canvas(
            move |paint_bounds, _, _| bounds.set(paint_bounds),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let [hr, hg, hb] = hsv_to_rgb(hue, 1.0, 1.0);
        let square = div()
            .absolute()
            .left(px(left))
            .top(px(top))
            .size(px(side))
            .rounded(self.palette.r_sm)
            .overflow_hidden()
            .bg(Rgba {
                r: hr,
                g: hg,
                b: hb,
                a: 1.0,
            })
            .child(div().size_full().absolute().inset_0().bg(linear_gradient(
                90.0,
                linear_color_stop(
                    Hsla {
                        h: 0.0,
                        s: 0.0,
                        l: 1.0,
                        a: 1.0,
                    },
                    0.0,
                ),
                linear_color_stop(
                    Hsla {
                        h: 0.0,
                        s: 0.0,
                        l: 1.0,
                        a: 0.0,
                    },
                    1.0,
                ),
            )))
            // 渐变角度同 CSS：180 度是从上到下，上面透明、下面压黑。
            .child(div().size_full().absolute().inset_0().bg(linear_gradient(
                180.0,
                linear_color_stop(
                    Hsla {
                        h: 0.0,
                        s: 0.0,
                        l: 0.0,
                        a: 0.0,
                    },
                    0.0,
                ),
                linear_color_stop(
                    Hsla {
                        h: 0.0,
                        s: 0.0,
                        l: 0.0,
                        a: 1.0,
                    },
                    1.0,
                ),
            )));
        let thumb = |x: f32, y: f32, fill: Rgba| {
            div()
                .absolute()
                .left(px(x - 6.0))
                .top(px(y - 6.0))
                .size(px(12.0))
                .rounded_full()
                .bg(fill)
                .border_2()
                .border_color(rgb(0xffffff))
                .shadow_sm()
        };
        let color_rgba = Rgba {
            r: current[0].clamp(0.0, 1.0),
            g: current[1].clamp(0.0, 1.0),
            b: current[2].clamp(0.0, 1.0),
            a: 1.0,
        };

        div()
            .id(self.id.clone())
            .test_support()
            .flex_shrink_0()
            .size(size)
            .relative()
            .when(self.enabled, |d| {
                d.cursor(CursorStyle::Crosshair).on_mouse_down(
                    MouseButton::Left,
                    move |event, window, cx| {
                        let Some(hit) = color_wheel_hit(bounds_for_down.get(), event.position)
                        else {
                            return;
                        };
                        cx.stop_propagation();
                        on_change(
                            color_wheel_color(hit, current, hue_for_down.get()),
                            window,
                            cx,
                        );
                        on_drag_start(
                            bounds_for_down.get(),
                            hue_for_down.get(),
                            hit.zone(),
                            window,
                            cx,
                        );
                    },
                )
            })
            .child(probe)
            .when_some(state.ring.clone(), |d, ring| {
                d.child(
                    img(ring)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Fill),
                )
            })
            .child(square)
            .child(thumb(
                center + ring_radius * theta.cos(),
                center + ring_radius * theta.sin(),
                color_rgba,
            ))
            .child(thumb(left + s * side, top + (1.0 - v) * side, color_rgba))
    }
}
