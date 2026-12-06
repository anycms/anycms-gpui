use super::*;

fn hex(c: Rgba) -> u32 {
    let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (channel(c.r) << 16) | (channel(c.g) << 8) | channel(c.b)
}

#[test]
fn tint_keeps_the_color_and_scales_alpha() {
    let base = Rgba {
        r: 0.5,
        g: 0.25,
        b: 0.75,
        a: 0.4,
    };
    let tinted = Palette::tint(base, 0.5);
    assert_eq!((tinted.r, tinted.g, tinted.b), (base.r, base.g, base.b));
    assert!((tinted.a - 0.2).abs() < 1e-6);
}

#[test]
fn text_on_fill_picks_black_or_white_by_contrast() {
    assert_eq!(hex(Palette::on_color(rgb(0x000000))), 0xffffff);
    assert_eq!(hex(Palette::on_color(rgb(0x181c23))), 0xffffff);
    assert_eq!(hex(Palette::on_color(rgb(0xffffff))), 0x000000);
    assert_eq!(hex(Palette::on_color(rgb(0xf4f5f7))), 0x000000);
    // 半透明的填充按它本身的颜色算。
    let translucent = Rgba {
        a: 0.5,
        ..rgb(0x000000)
    };
    assert_eq!(hex(Palette::on_color(translucent)), 0xffffff);
}
