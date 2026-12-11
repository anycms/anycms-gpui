use super::*;
use gpui_kit::px;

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
fn kit_theme_takes_its_colours_from_the_palette() {
    let cx = gpui_kit::TestAppContext::single();
    cx.update(gpui_kit::init);
    let palette = test_palette(true);
    cx.update(|cx| apply_kit_theme(palette, cx));
    cx.update(|cx| {
        use gpui_kit::component::theme::Theme;
        let theme = Theme::global(cx);
        assert!(theme.is_dark());
        assert_eq!(hex(theme.background.into()), 0x111318);
        assert_eq!(hex(theme.foreground.into()), 0xf3f5f8);
        assert_eq!(hex(theme.input.into()), 0x3d4554);
        assert_eq!(hex(theme.caret.into()), 0xf3f5f8);
        assert_eq!(hex(theme.primary.into()), 0x2c70e6);
        assert_eq!(theme.radius, px(6.0));
    });
    // 换成浅色，模式和颜色都跟着换。
    let light = Palette {
        dark: false,
        app_bg: rgb(0xf4f5f7),
        ..palette
    };
    cx.update(|cx| apply_kit_theme(light, cx));
    cx.update(|cx| {
        use gpui_kit::component::theme::Theme;
        let theme = Theme::global(cx);
        assert!(!theme.is_dark());
        assert_eq!(hex(theme.background.into()), 0xf4f5f7);
    });
}

/// 参考色板的淡字和次要字对各自的面板底都要过 WCAG AA 小字的线（4.5）。
/// 这就是 [`Palette::text_faint`] 文档里写的合同；哪天参考值挪了，这条先红。
#[test]
fn reference_faint_and_muted_text_meet_contrast_on_the_panel() {
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        assert!(
            Palette::contrast(p.text_faint, p.panel_bg) >= 4.5,
            "{which}的 text_faint 对 panel_bg 要过 4.5"
        );
        assert!(
            Palette::contrast(p.text_muted, p.panel_bg) >= 4.5,
            "{which}的 text_muted 对 panel_bg 要过 4.5"
        );
        // 「淡」还是比「次要」淡：层级不能倒。
        assert!(
            Palette::contrast(p.text_faint, p.panel_bg)
                < Palette::contrast(p.text_muted, p.panel_bg),
            "{which}的 text_faint 得比 text_muted 更淡"
        );
    }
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
