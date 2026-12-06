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
    let palette = Palette {
        dark: true,
        app_bg: rgb(0x111318),
        sidebar_bg: rgb(0x171a21),
        panel_bg: rgb(0x1c2028),
        row_bg: rgb(0x232833),
        field_bg: rgb(0x14171d),
        border: rgb(0x2d3340),
        border_strong: rgb(0x3d4554),
        text_primary: rgb(0xf3f5f8),
        text_muted: rgb(0x9aa4b4),
        text_faint: rgb(0x6b7687),
        accent_bg: rgb(0x2c70e6),
        accent_hover_bg: rgb(0x2563eb),
        accent_text: rgb(0xffffff),
        button_bg: rgb(0x232833),
        button_hover_bg: rgb(0x323948),
        button_active_bg: rgb(0x323948),
        ok: rgb(0x22c55e),
        warn: rgb(0xf59e0b),
        danger: rgb(0xef4444),
        ok_fill: rgb(0x157038),
        danger_fill: rgb(0xcb3b3b),
        stage_bg: rgb(0x0d0f14),
        scrim_bg: rgb(0x0000008c),
        toast_bg: rgb(0x27303f),
        hud_bg: rgb(0x0b0e14e6),
        hud_text: rgb(0xffffff),
        log_bg: rgb(0x14171d),
        r_sm: px(4.0),
        r_md: px(6.0),
        r_lg: px(10.0),
        gap_sm: px(6.0),
        gap_md: px(12.0),
        gap_lg: px(20.0),
        page_pad: px(20.0),
    };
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
