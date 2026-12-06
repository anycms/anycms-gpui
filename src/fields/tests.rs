use gpui_kit::{Bounds, SharedString, point, px, rgb, size};

use super::*;

#[test]
fn segmented_finds_selected_index() {
    let options = vec![
        (1, SharedString::from("一")),
        (2, SharedString::from("二")),
        (3, SharedString::from("三")),
    ];
    assert_eq!(segmented_index(&options, Some(2)), Some(1));
    assert_eq!(segmented_index(&options, Some(9)), None);
    assert_eq!(segmented_index(&options, None), None);
}

#[test]
fn numeric_input_clamps_and_snaps() {
    assert_eq!(parse_field_value("150", 0.0, 100.0, 5.0), Some(100.0));
    assert_eq!(parse_field_value("-3", 0.0, 100.0, 5.0), Some(0.0));
    assert_eq!(parse_field_value("42%", 0.0, 100.0, 1.0), Some(42.0));
    assert_eq!(parse_field_value("37.4", 0.0, 100.0, 0.5), Some(37.5));
    assert_eq!(parse_field_value("abc", 0.0, 100.0, 1.0), None);
    assert_eq!(clamp_to_step(f32::NAN, 0.0, 1.0, 0.1), 0.0);
    // 步长不整除范围时，贴着上限的那一格不越过上限。
    assert_eq!(clamp_to_step(100.0, 0.0, 100.0, 30.0), 90.0);
}

#[test]
fn wrapping_number_field_cycles_instead_of_clamping() {
    let resolve = |value: f32| resolve_field_value(value, 0.0, 360.0, 1.0, true);
    assert_eq!(resolve(359.0), 359.0);
    assert_eq!(resolve(360.0), 0.0, "一整圈回到 0");
    assert_eq!(resolve(370.0), 10.0);
    assert_eq!(resolve(-10.0), 350.0);
    assert_eq!(resolve(725.4), 5.0);
    assert_eq!(resolve(-90.0), 270.0, "以前存的负角度照样能显示");
    assert_eq!(
        resolve_field_value(370.0, 0.0, 360.0, 1.0, false),
        360.0,
        "别的数值框照旧夹住"
    );
    assert_eq!(resolve_field_value(f32::NAN, 0.0, 360.0, 1.0, true), 0.0);
}

#[test]
fn hex_color_goes_both_ways() {
    let red = rgb(0xDC2626);
    assert_eq!(format_hex_color(red), "#dc2626");
    assert_eq!(format_hex_color(red.opacity(0.6)), "#dc262699");
    assert_eq!(parse_hex_color("#dc2626"), Some(red));
    assert_eq!(parse_hex_color("2C70E6"), Some(rgb(0x2C70E6)));
    let translucent = parse_hex_color("#2c70e699").expect("带透明度也认");
    assert_eq!(
        (translucent.r, translucent.g, translucent.b),
        (rgb(0x2C70E6).r, rgb(0x2C70E6).g, rgb(0x2C70E6).b)
    );
    assert!((translucent.a - 153.0 / 255.0).abs() < 1e-6);
    for bad in [
        "",
        "#12345",
        "#1234567",
        "#123456789",
        "#gggggg",
        "rgb(1,2,3)",
    ] {
        assert_eq!(parse_hex_color(bad), None, "{bad} 不该认");
    }
}

#[test]
fn hsv_round_trips_and_matches_known_colors() {
    let near =
        |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(got, want)| (got - want).abs() < 1e-4);
    assert_eq!(rgb_to_hsv([1.0, 0.0, 0.0]), (0.0, 1.0, 1.0));
    assert_eq!(rgb_to_hsv([0.0, 1.0, 0.0]), (120.0, 1.0, 1.0));
    assert_eq!(rgb_to_hsv([0.0, 0.0, 1.0]), (240.0, 1.0, 1.0));
    assert_eq!(rgb_to_hsv([0.5, 0.5, 0.5]), (0.0, 0.0, 0.5), "灰色没有色相");
    assert!(near(hsv_to_rgb(120.0, 1.0, 1.0), [0.0, 1.0, 0.0]));
    assert!(near(hsv_to_rgb(300.0, 1.0, 1.0), [1.0, 0.0, 1.0]));
    assert!(
        near(hsv_to_rgb(-120.0, 1.0, 1.0), [0.0, 0.0, 1.0]),
        "负的角度绕回去：-120 度就是 240 度"
    );
    for color in [
        [0.9, 0.3, 0.2],
        [0.1, 0.8, 0.4],
        [0.25, 0.5, 0.95],
        [0.3, 0.3, 0.31],
    ] {
        let (h, s, v) = rgb_to_hsv(color);
        assert!(near(hsv_to_rgb(h, s, v), color), "{color:?}");
    }
}

#[test]
fn color_wheel_hits_tell_the_ring_from_the_square() {
    let bounds = Bounds {
        origin: point(px(100.0), px(100.0)),
        size: size(px(COLOR_WHEEL_SIZE), px(COLOR_WHEEL_SIZE)),
    };
    let at = |x: f32, y: f32| point(px(100.0 + x), px(100.0 + y));
    let center = COLOR_WHEEL_SIZE / 2.0;
    let half = COLOR_WHEEL_SQUARE / 2.0;
    let ring = center - COLOR_WHEEL_RING / 2.0;

    // 色相环：三点钟方向是 0 度，六点钟方向是 90 度。
    assert_eq!(
        color_wheel_hit(bounds, at(center + ring, center)),
        Some(ColorWheelHit::Hue(0.0))
    );
    let Some(ColorWheelHit::Hue(hue)) = color_wheel_hit(bounds, at(center, center + ring)) else {
        panic!("色相环下方应是色相");
    };
    assert!((hue - 90.0).abs() < 1e-3, "{hue}");
    assert_eq!(
        color_wheel_hit(bounds, at(center + ring, center)).map(ColorWheelHit::zone),
        Some(ColorWheelZone::Hue)
    );

    // 方块的正中。
    assert_eq!(
        color_wheel_hit(bounds, at(center, center)),
        Some(ColorWheelHit::SatVal { s: 0.5, v: 0.5 })
    );
    // 方块的左上角：饱和度 0、亮度 1。
    assert_eq!(
        color_wheel_hit(bounds, at(center - half, center - half)),
        Some(ColorWheelHit::SatVal { s: 0.0, v: 1.0 })
    );
    assert_eq!(
        color_wheel_hit(bounds, at(center, center)).map(ColorWheelHit::zone),
        Some(ColorWheelZone::Square)
    );

    // 环和方块之间的缝、盘外、盘的四个角都不算。
    assert_eq!(color_wheel_hit(bounds, at(center + 50.0, center)), None);
    assert_eq!(color_wheel_hit(bounds, at(5.0, 5.0)), None);
    assert_eq!(
        color_wheel_hit(bounds, at(COLOR_WHEEL_SIZE - 1.0, 1.0)),
        None
    );
}

#[test]
fn dragging_past_the_wheel_stays_in_the_zone_it_started_in() {
    let bounds = Bounds {
        origin: point(px(0.0), px(0.0)),
        size: size(px(COLOR_WHEEL_SIZE), px(COLOR_WHEEL_SIZE)),
    };
    let far = point(px(400.0), px(-300.0));
    // 方块里开始：拖到天上去也钳在方块里。
    assert_eq!(
        color_wheel_drag_hit(bounds, far, ColorWheelZone::Square),
        ColorWheelHit::SatVal { s: 1.0, v: 1.0 }
    );
    let behind = point(px(-400.0), px(COLOR_WHEEL_SIZE / 2.0));
    assert_eq!(
        color_wheel_drag_hit(bounds, behind, ColorWheelZone::Square),
        ColorWheelHit::SatVal { s: 0.0, v: 0.5 }
    );
    // 环上开始：只看角度。
    assert_eq!(
        color_wheel_drag_hit(bounds, behind, ColorWheelZone::Hue),
        ColorWheelHit::Hue(180.0)
    );
}

#[test]
fn wheel_hit_becomes_a_color() {
    let near =
        |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(got, want)| (got - want).abs() < 1e-4);
    // 拖色相：保留原来的饱和度和亮度。
    assert!(near(
        color_wheel_color(ColorWheelHit::Hue(120.0), [1.0, 0.0, 0.0], 0.0),
        [0.0, 1.0, 0.0]
    ));
    // 灰色没有饱和度，换色相还是灰的。
    assert!(near(
        color_wheel_color(ColorWheelHit::Hue(120.0), [0.5, 0.5, 0.5], 0.0),
        [0.5, 0.5, 0.5]
    ));
    // 拖方块：用记住的色相。
    assert!(near(
        color_wheel_color(
            ColorWheelHit::SatVal { s: 1.0, v: 1.0 },
            [0.5, 0.5, 0.5],
            240.0
        ),
        [0.0, 0.0, 1.0]
    ));
}

#[test]
fn hue_ring_bitmap_can_be_built() {
    assert!(color_wheel::hue_ring_image().is_some(), "色相环位图能生成");
}
