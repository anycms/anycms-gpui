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
    // 按钮每个变体读自己的一组：只写 `primary` 的话开关换了颜色，实心按钮还是 gpui-kit 默认的。
    cx.update(|cx| {
        use gpui_kit::component::theme::Theme;
        let theme = Theme::global(cx);
        assert_eq!(hex(theme.button_primary.into()), 0x2c70e6);
        assert_eq!(hex(theme.button_primary_hover.into()), 0x2563eb);
        assert_eq!(hex(theme.button_primary_active.into()), 0x2563eb);
        assert_eq!(hex(theme.button_primary_foreground.into()), 0xffffff);
        assert_eq!(hex(theme.button_secondary.into()), 0x232833);
        assert_eq!(hex(theme.button_secondary_hover.into()), 0x323948);
        assert_eq!(hex(theme.button_secondary_foreground.into()), 0xf3f5f8);
        assert_eq!(hex(theme.button_danger.into()), 0xcb3b3b);
        assert_eq!(hex(theme.button_danger_foreground.into()), 0xffffff);
        assert_eq!(hex(theme.button_success.into()), 0x157038);
        assert_eq!(hex(theme.button_warning.into()), 0xf59e0b);
        // 琥珀色上白字不够对比度，压黑字。
        assert_eq!(hex(theme.button_warning_foreground.into()), 0x000000);
        assert_eq!(hex(theme.link.into()), 0x2c70e6);
        assert_eq!(hex(theme.link_hover.into()), 0x2563eb);
        assert_eq!(hex(theme.link_active.into()), 0x2563eb);
    });
    // 开关关着时的轨道、圆钮，和滑杆的轨道、滑块也跟着调色板走；圆钮要和开、关两种轨道都分得开。
    cx.update(|cx| {
        use gpui_kit::component::theme::Theme;
        let theme = Theme::global(cx);
        assert_eq!(hex(theme.switch.into()), 0x3d4554);
        assert_eq!(hex(theme.switch_thumb.into()), 0xffffff);
        assert_eq!(hex(theme.slider_bar.into()), 0x2c70e6);
        assert_eq!(hex(theme.slider_thumb.into()), 0x2c70e6);
        let thumb: Rgba = theme.switch_thumb.into();
        for (state, track) in [("关", theme.switch), ("开", theme.primary)] {
            let track: Rgba = track.into();
            assert_ne!(hex(thumb), hex(track), "圆钮要和{state}着的轨道分得开");
        }
    });
    // gpui-kit 的表格读自己的一组颜色：表头、行线、悬停跟着调色板走，选中的行是强调色的淡底，
    // 和悬停的灰底分得开。表格画的时候读的是 tokens，它也得跟上。
    cx.update(|cx| {
        use gpui_kit::Hsla;
        use gpui_kit::component::theme::Theme;
        let theme = Theme::global(cx);
        assert_eq!(hex(theme.table.into()), 0x1c2028);
        assert_eq!(hex(theme.table_head.into()), 0x232833);
        assert_eq!(hex(theme.table_head_foreground.into()), 0x9aa4b4);
        assert_eq!(hex(theme.table_row_border.into()), 0x2d3340);
        assert_eq!(hex(theme.drag_border.into()), 0x2c70e6);
        assert_eq!(hex(theme.skeleton.into()), 0x232833);
        // 滚动条不在这儿改。画的时候轨道的透明度是直接换成可见度的，带一点颜色都会铺成实色的一条。
        let track = theme.scrollbar;
        assert_eq!(track.a, 0.0);
        let active: Rgba = theme.table_active.into();
        assert_eq!(
            (hex(active), active.a),
            (0x2c70e6, 0.18),
            "选中的行是强调色掺了 18% 的底"
        );
        assert_ne!(hex(active), hex(theme.table_hover.into()));
        let hover: Hsla = palette.button_hover_bg.into();
        assert_eq!(theme.tokens.table_hover.color, hover);
        assert_eq!(theme.tokens.table_head.color, palette.row_bg.into());
        assert_eq!(theme.tokens.table_active.color, theme.table_active);
    });
    // 换成浅色，模式和颜色都跟着换。选中的行掺得比深色多：浅色里强调色淡得快，掺少了和悬停的
    // 灰底一样亮。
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
        let active: Rgba = theme.table_active.into();
        assert_eq!(
            (hex(active), active.a),
            (0x2c70e6, 0.28),
            "浅色里选中的行是强调色掺了 28% 的底"
        );
        assert_eq!(theme.tokens.table_active.color, theme.table_active);
    });
}

/// 状态色的实心按钮三档（底色、悬停、按下）要分得开，字压在每一档上都要够 4.5；深浅两套都查。
#[test]
fn status_buttons_read_apart_in_every_state() {
    let cx = gpui_kit::TestAppContext::single();
    cx.update(gpui_kit::init);
    for dark in [true, false] {
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        cx.update(|cx| apply_kit_theme(test_palette(dark), cx));
        cx.update(|cx| {
            use gpui_kit::component::theme::Theme;
            let theme = Theme::global(cx);
            for (name, text, base, hover, active) in [
                (
                    "危险",
                    theme.button_danger_foreground,
                    theme.button_danger,
                    theme.button_danger_hover,
                    theme.button_danger_active,
                ),
                (
                    "警告",
                    theme.button_warning_foreground,
                    theme.button_warning,
                    theme.button_warning_hover,
                    theme.button_warning_active,
                ),
                (
                    "成功",
                    theme.button_success_foreground,
                    theme.button_success,
                    theme.button_success_hover,
                    theme.button_success_active,
                ),
            ] {
                let text: Rgba = text.into();
                let (base, hover, active): (Rgba, Rgba, Rgba) =
                    (base.into(), hover.into(), active.into());
                assert_ne!(hex(hover), hex(base), "{which}的{name}按钮悬停了要有变化");
                assert_ne!(
                    hex(active),
                    hex(hover),
                    "{which}的{name}按钮按下要和悬停分得开"
                );
                for (state, bg) in [("底色", base), ("悬停", hover), ("按下", active)] {
                    assert!(
                        Palette::contrast(text, bg) >= 4.5,
                        "{which}的{name}按钮{state}上的字要够 4.5"
                    );
                }
            }
        });
    }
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

#[test]
fn over_flattens_a_translucent_colour_on_an_opaque_one() {
    // 一半透明的红铺在白上是粉红，铺完就不透明了。
    let pink = Palette::over(
        Rgba {
            a: 0.5,
            ..rgb(0xff0000)
        },
        rgb(0xffffff),
    );
    assert_eq!((hex(pink), pink.a), (0xff8080, 1.0));
    // 不透明的颜色铺上去还是它；全透明的是底色。
    assert_eq!(hex(Palette::over(rgb(0x123456), rgb(0xffffff))), 0x123456);
    assert_eq!(
        hex(Palette::over(
            Rgba {
                a: 0.0,
                ..rgb(0xff0000)
            },
            rgb(0x112233)
        )),
        0x112233
    );
    // 底色自己带的透明度不管，当成不透明。
    let glass = Rgba {
        a: 0.3,
        ..rgb(0x000000)
    };
    assert_eq!(hex(Palette::over(rgb(0xff0000), glass)), 0xff0000);
}

/// 已经够对比度的原样不动；不够的往离底色远的那个方向调到刚够为止：浅色的底往黑里走，
/// 深色的底往白里走。少掺一档就不够，才算「刚够」。
#[test]
fn ensure_contrast_adjusts_only_as_far_as_needed() {
    for dark in [true, false] {
        let p = test_palette(dark);
        let which = match dark {
            true => "深色",
            false => "浅色",
        };
        let palette_colours = [p.text_muted, p.accent_bg, p.ok, p.warn, p.danger];
        let own = [
            rgb(0x6b7280),
            rgb(0xffffff),
            rgb(0x000000),
            rgb(0xff00ff),
            rgb(0x7c3aed),
        ];
        for color in palette_colours.iter().copied().chain(own) {
            let bg = Palette::over(Palette::tint(color, 0.16), p.panel_bg);
            let text = Palette::ensure_contrast(color, bg, 4.5);
            assert!(
                Palette::contrast(text, bg) >= 4.5,
                "{which} {color:?} 调完要对 {:?} 够 4.5，现在 {}",
                bg,
                Palette::contrast(text, bg)
            );
            assert_eq!(text.a, color.a, "透明度留着");
            if Palette::contrast(color, bg) >= 4.5 {
                assert_eq!(
                    hex(text),
                    hex(color),
                    "{which} {color:?} 已经够了，原样返回"
                );
                continue;
            }
            let (from, bg24) = (rgba24(color), rgba24(bg));
            let to = match contrast_ratio(0xffffff, bg24) >= contrast_ratio(0x000000, bg24) {
                true => 0xffffff,
                false => 0x000000,
            };
            match dark {
                true => assert!(luminance(rgba24(text)) > luminance(from), "{which}往白里调"),
                false => assert!(luminance(rgba24(text)) < luminance(from), "{which}往黑里调"),
            }
            // 找到它是第几档，前一档必须还不够。
            let step = (1..=255)
                .find(|step| mix24(from, to, *step as f32 / 255.0) == rgba24(text))
                .unwrap_or_else(|| panic!("{which} {color:?} 调出来的不是往 {to:06x} 掺的某一档"));
            assert!(
                step == 1 || contrast_ratio(mix24(from, to, (step - 1) as f32 / 255.0), bg24) < 4.5,
                "{which} {color:?} 掺得比需要的多"
            );
        }
    }
}

/// 线要得低就少调一点；底色不凑巧、怎么调都到不了线的，给调到头的那个（已经是能到的最高对比度）。
#[test]
fn ensure_contrast_respects_the_floor_and_gives_up_at_the_far_end() {
    let p = test_palette(false);
    let bg = Palette::over(Palette::tint(p.ok, 0.16), p.panel_bg);
    let strict = Palette::ensure_contrast(p.ok, bg, 4.5);
    let lenient = Palette::ensure_contrast(p.ok, bg, 3.0);
    assert!(Palette::contrast(lenient, bg) >= 3.0);
    assert!(
        luminance(rgba24(lenient)) > luminance(rgba24(strict)),
        "线低就少往黑里走"
    );
    assert_eq!(hex(Palette::ensure_contrast(p.ok, bg, 3.0)), hex(lenient));
    // 这个灰底对黑、对白都不到 5：调到头也够不了，给黑（离底色远的那个）。
    let grey = rgb(0x767676);
    assert!(Palette::contrast(rgb(0x000000), grey) < 5.0);
    assert_eq!(
        hex(Palette::ensure_contrast(rgb(0xaaaaaa), grey, 5.0)),
        0x000000
    );
}
