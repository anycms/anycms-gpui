//! 构件读的颜色和尺寸。应用按自己的主题填一份，画的时候传给构件；
//! 这里只有数据和几个换算，构件不读任何全局状态；`apply_kit_theme` 反过来，把调色板写给 gpui-kit 的主题。

use gpui_kit::{App, Pixels, Rgba, rgb};

/// 界面用到的全部颜色和尺寸。没有默认值：应用按自己的主题把每个字段填好，深浅两套各一份。
///
/// ```no_run
/// use anycms_gpui::Palette;
/// use gpui_kit::{px, rgb, rgba};
///
/// fn dark_palette() -> Palette {
///     Palette {
///         dark: true,
///         app_bg: rgb(0x111318),
///         sidebar_bg: rgb(0x171a21),
///         panel_bg: rgb(0x1c2028),
///         row_bg: rgb(0x232833),
///         field_bg: rgb(0x14171d),
///         border: rgb(0x2d3340),
///         border_strong: rgb(0x3d4554),
///         text_primary: rgb(0xf3f5f8),
///         text_muted: rgb(0x9aa4b4),
///         text_faint: rgb(0x828da0),
///         accent_bg: rgb(0x2c70e6),
///         accent_hover_bg: rgb(0x2563eb),
///         accent_text: rgb(0xffffff),
///         button_bg: rgb(0x232833),
///         button_hover_bg: rgb(0x323948),
///         button_active_bg: rgb(0x323948),
///         ok: rgb(0x22c55e),
///         warn: rgb(0xf59e0b),
///         danger: rgb(0xef4444),
///         ok_fill: rgb(0x157038),
///         danger_fill: rgb(0xcb3b3b),
///         stage_bg: rgb(0x0d0f14),
///         scrim_bg: rgba(0x0000008c),
///         toast_bg: rgb(0x27303f),
///         hud_bg: rgba(0x0b0e14e6),
///         hud_text: rgb(0xffffff),
///         log_bg: rgb(0x14171d),
///         r_sm: px(4.0),
///         r_md: px(6.0),
///         r_lg: px(10.0),
///         gap_sm: px(6.0),
///         gap_md: px(12.0),
///         gap_lg: px(20.0),
///         page_pad: px(20.0),
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// 深色方案；带透明度的颜色和自绘的阴影按它选。
    pub dark: bool,
    /// 页面底色。
    pub app_bg: Rgba,
    /// 侧栏、工具条这类最外层的底色。
    pub sidebar_bg: Rgba,
    /// 面板底色。
    pub panel_bg: Rgba,
    /// 列表行、卡片行的底色。
    pub row_bg: Rgba,
    /// 输入框、日志这类凹下去区域的底色。
    pub field_bg: Rgba,
    pub border: Rgba,
    pub border_strong: Rgba,
    pub text_primary: Rgba,
    pub text_muted: Rgba,
    /// 最淡的一档文字：说明、占位这类辅助小字。拿它画字的地方都当正文排版，所以
    /// 它对 `panel_bg` 的对比度至少要 4.5（WCAG AA 小字的线）；比这更淡的颜色放
    /// 进来，设置页的小字就不知道达不达标了。用 [`Palette::contrast`] 检查：
    /// `Palette::contrast(faint, panel_bg) >= 4.5`。深浅两套各自对着自己的
    /// `panel_bg` 算，参考值见下面的示例和 `examples/gallery.rs` 里的两套。
    pub text_faint: Rgba,
    pub accent_bg: Rgba,
    pub accent_hover_bg: Rgba,
    pub accent_text: Rgba,
    /// 次操作按钮的底色。
    pub button_bg: Rgba,
    pub button_hover_bg: Rgba,
    /// 页签、分段控件选中时的中性底色。
    pub button_active_bg: Rgba,
    pub ok: Rgba,
    pub warn: Rgba,
    pub danger: Rgba,
    /// 实心的成功按钮的底色：压暗到白字够 4.5 的对比度。
    pub ok_fill: Rgba,
    pub danger_fill: Rgba,
    /// 预览区的底色：[`crate::Stage`] 画框的底。
    pub stage_bg: Rgba,
    /// 盖在一块东西上面的遮罩（[`crate::Scrim`]）的底色，多半是半透明的黑。
    pub scrim_bg: Rgba,
    /// 提示（toast）的底色，给 gpui-kit 的 `Notification` 用；库里没有构件读它。
    pub toast_bg: Rgba,
    /// 压在画面上的浮层（HUD）的底色和文字：[`crate::HudPill`]、[`crate::HudBar`]、[`crate::HudCard`]，
    /// 没有画面时舞台中间的那段话。次要文字和细线是 `hud_text` 掺淡的，见 [`Palette::hud_muted`]、
    /// [`Palette::hud_line`]。
    pub hud_bg: Rgba,
    pub hud_text: Rgba,
    pub log_bg: Rgba,
    pub r_sm: Pixels,
    pub r_md: Pixels,
    pub r_lg: Pixels,
    pub gap_sm: Pixels,
    pub gap_md: Pixels,
    pub gap_lg: Pixels,
    pub page_pad: Pixels,
}

fn rgba24(c: Rgba) -> u32 {
    let channel = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (channel(c.r) << 16) | (channel(c.g) << 8) | channel(c.b)
}

impl Palette {
    /// 语义色的半透明底，给提示块、徽标用。
    pub fn tint(color: Rgba, alpha: f32) -> Rgba {
        Rgba {
            a: color.a * alpha,
            ..color
        }
    }

    /// 实心填充上的文字：黑、白里挑对比度高的那个；透明度按不透明算。
    pub fn on_color(fill: Rgba) -> Rgba {
        let bg = rgba24(fill);
        if contrast_ratio(0xffffff, bg) >= contrast_ratio(0x000000, bg) {
            rgb(0xffffff)
        } else {
            rgb(0x000000)
        }
    }

    /// 两个不透明颜色的对比度（WCAG），大的在前；1.0 到 21.0。调色板的合同
    /// （比如 [`Palette::text_faint`] 对 `panel_bg` 至少 4.5）用它检查。
    ///
    /// ```no_run
    /// use anycms_gpui::Palette;
    ///
    /// # let p: Palette = unimplemented!();
    /// assert!(Palette::contrast(p.text_faint, p.panel_bg) >= 4.5, "小字要达标");
    /// ```
    pub fn contrast(a: Rgba, b: Rgba) -> f32 {
        contrast_ratio(rgba24(a), rgba24(b))
    }

    /// 半透明的颜色铺在不透明底上之后的样子。[`Palette::tint`] 兑出来的淡底自己带透明度，
    /// 字对它的对比度要对着压平以后的实色算：`Palette::contrast(text, Palette::over(bg, p.panel_bg))`。
    /// `background` 当成不透明的，不管它自己带多少透明度；`color` 的透明度按它带的算。
    pub fn over(color: Rgba, background: Rgba) -> Rgba {
        let a = color.a.clamp(0.0, 1.0);
        Rgba {
            r: color.r * a + background.r * (1.0 - a),
            g: color.g * a + background.g * (1.0 - a),
            b: color.b * a + background.b * (1.0 - a),
            a: 1.0,
        }
    }

    /// 把一种颜色调到压在 `background` 上看得清为止：它对底色的对比度已经不低于 `floor` 就原样返回；
    /// 不够的话往黑、往白里挑离底色远的那个方向一档一档地掺（一档是 1/255），掺到刚够为止。
    /// 浅色的底上字往黑里走，深色的底上往白里走；底色不凑巧、掺到头也够不了的，就给掺到头的那个
    /// （黑或者白，已经是能到的最高对比度）。透明度按不透明算，`color` 自己的透明度留着。
    ///
    /// 给带色的字用：调色板里的语义色（`ok`、`warn`、`danger`）是照实心填充上的白字挑的，拿来当
    /// 淡底上的字往往不够——参考色板里浅色的绿、橙对淡底只有 2.7 左右，深色的强调色是 3.0。
    /// [`crate::StatusTag`] 用它保证字对自己的底色够 4.5（和 [`Palette::text_faint`] 是同一条线），
    /// 别处要往淡底上画带色的字也能拿去用：
    ///
    /// ```no_run
    /// use anycms_gpui::Palette;
    ///
    /// # let p: Palette = unimplemented!();
    /// let bg = Palette::tint(p.warn, 0.16);
    /// let text = Palette::ensure_contrast(p.warn, Palette::over(bg, p.panel_bg), 4.5);
    /// ```
    pub fn ensure_contrast(color: Rgba, background: Rgba, floor: f32) -> Rgba {
        let bg = rgba24(background);
        let from = rgba24(color);
        if contrast_ratio(from, bg) >= floor {
            return color;
        }
        // 往黑还是往白：看哪个和底色差得远。浅色的底往黑里调，深色的往白里调。
        let to = match contrast_ratio(0xffffff, bg) >= contrast_ratio(0x000000, bg) {
            true => 0xffffff,
            false => 0x000000,
        };
        // 一档一档地掺，找到刚够的那一档；掺到头都不够就用掺到头的那个。
        let mixed = (1..=255)
            .map(|step| mix24(from, to, step as f32 / 255.0))
            .find(|candidate| contrast_ratio(*candidate, bg) >= floor)
            .unwrap_or(to);
        Rgba {
            r: f32::from((mixed >> 16) as u8) / 255.0,
            g: f32::from((mixed >> 8) as u8) / 255.0,
            b: f32::from(mixed as u8) / 255.0,
            a: color.a,
        }
    }

    /// 压在画面上的次要文字：`hud_text` 掺淡到七成。HUD 上的第二行字、没选中的标签用它，
    /// 和 [`Palette::hud_text`] 的正文分得开。参考色板里对着 HUD 的底色，深浅主题的对比度都在 9 以上。
    pub fn hud_muted(self) -> Rgba {
        Palette::tint(self.hud_text, HUD_MUTED)
    }

    /// 压在画面上的细线：`hud_text` 掺淡到两成多。HUD 的分隔线、小牌和占位块没选中时的边用它。
    pub fn hud_line(self) -> Rgba {
        Palette::tint(self.hud_text, HUD_LINE)
    }
}

/// 次要文字那一档：`hud_text` 留下多少。
const HUD_MUTED: f32 = 0.7;
/// 细线那一档。
const HUD_LINE: f32 = 0.22;

/// `from` 往 `to` 掺 `t`（0 到 1），每个通道按 8 位色阶四舍五入。
fn mix24(from: u32, to: u32, t: f32) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = (
            f32::from(((from >> shift) & 255) as u8),
            f32::from(((to >> shift) & 255) as u8),
        );
        (((a + (b - a) * t).round() as u32) & 255) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// 让 gpui-kit 自带构件（输入框的光标和选区、开关、下拉、滑杆、提示、按钮、表格）的配色和这份调色板一致。
///
/// 输入框里闪烁的光标、选中的文字底色只有 gpui-kit 的主题管得了，`fields` 里借用它输入框的构件
/// 因此跟着主题走。gpui-kit 的按钮每个变体读自己的一组颜色，这里一并写上；调色板里没有信息色，
/// `Button::Info` 不跟，还是 gpui-kit 自己的颜色。应用启动时调一次，换主题时再调：
///
/// ```no_run
/// use anycms_gpui::{Palette, apply_kit_theme};
/// use gpui_kit::App;
///
/// fn install(palette: Palette, cx: &mut App) {
///     apply_kit_theme(palette, cx);
/// }
/// ```
pub fn apply_kit_theme(palette: Palette, cx: &mut App) {
    use gpui_kit::component::theme::{Theme, ThemeMode};

    // 切模式和改颜色要分两步：同一步里切模式，随后装进来的主题会把改过的颜色盖掉。
    Theme::change(
        match palette.dark {
            true => ThemeMode::Dark,
            false => ThemeMode::Light,
        },
        None,
        cx,
    );
    Theme::update(cx, |theme| {
        theme.background = palette.app_bg.into();
        theme.foreground = palette.text_primary.into();
        theme.muted = palette.row_bg.into();
        theme.muted_foreground = palette.text_muted.into();
        theme.border = palette.border.into();
        theme.input = palette.border_strong.into();
        theme.ring = palette.accent_bg.into();
        theme.caret = palette.text_primary.into();
        theme.selection = Palette::tint(palette.accent_bg, 0.32).into();
        theme.primary = palette.accent_bg.into();
        theme.primary_hover = palette.accent_hover_bg.into();
        theme.primary_active = palette.accent_hover_bg.into();
        theme.primary_foreground = palette.accent_text.into();
        theme.accent = palette.button_hover_bg.into();
        theme.accent_foreground = palette.text_primary.into();
        theme.secondary = palette.button_bg.into();
        theme.secondary_hover = palette.button_hover_bg.into();
        theme.secondary_active = palette.button_active_bg.into();
        theme.secondary_foreground = palette.text_primary.into();
        theme.button = palette.button_bg.into();
        theme.button_hover = palette.button_hover_bg.into();
        theme.button_active = palette.button_active_bg.into();
        theme.button_foreground = palette.text_primary.into();
        theme.list_hover = palette.button_hover_bg.into();
        theme.list_active = palette.button_active_bg.into();
        theme.list_active_border = palette.accent_bg.into();
        theme.list_even = palette.row_bg.into();
        theme.popover = palette.panel_bg.into();
        theme.popover_foreground = palette.text_primary.into();
        theme.sidebar = palette.sidebar_bg.into();
        theme.sidebar_border = palette.border.into();
        theme.title_bar = palette.sidebar_bg.into();
        theme.title_bar_border = palette.border.into();
        theme.tab = palette.sidebar_bg.into();
        theme.tab_bar = palette.row_bg.into();
        theme.tab_foreground = palette.text_muted.into();
        theme.tab_active = palette.panel_bg.into();
        theme.tab_active_foreground = palette.text_primary.into();
        theme.link = palette.accent_bg.into();
        theme.success = palette.ok.into();
        theme.warning = palette.warn.into();
        theme.danger = palette.danger.into();
        theme.red = palette.danger.into();
        theme.green = palette.ok.into();
        theme.blue = palette.accent_bg.into();

        // 按钮每个变体读自己的一组，描边的文字和边读上面对应的颜色。这几组是装主题的时候才从
        // `primary` 这些颜色回退出来的，装完再改它们追不到按钮，所以单独写一遍。
        theme.button_primary = palette.accent_bg.into();
        theme.button_primary_hover = palette.accent_hover_bg.into();
        theme.button_primary_active = palette.accent_hover_bg.into();
        theme.button_primary_foreground = palette.accent_text.into();
        theme.button_secondary = palette.button_bg.into();
        theme.button_secondary_hover = palette.button_hover_bg.into();
        theme.button_secondary_active = palette.button_active_bg.into();
        theme.button_secondary_foreground = palette.text_primary.into();
        theme.link_hover = palette.accent_hover_bg.into();
        theme.link_active = palette.accent_hover_bg.into();

        // 状态色的悬停、按下两档调色板里没有：照强调色的做法两档都比底色深，压在上面的白字
        // 对比度只增不减。实心的用调色板里压暗过的填充色，描边的用亮的那一档。
        const HOVER: f32 = 0.1;
        const PRESSED: f32 = 0.18;
        theme.danger_hover = darkened(palette.danger, HOVER).into();
        theme.danger_active = darkened(palette.danger, PRESSED).into();
        theme.button_danger = palette.danger_fill.into();
        theme.button_danger_hover = darkened(palette.danger_fill, HOVER).into();
        theme.button_danger_active = darkened(palette.danger_fill, PRESSED).into();
        theme.button_danger_foreground = Palette::on_color(palette.danger_fill).into();
        theme.warning_hover = darkened(palette.warn, HOVER).into();
        theme.warning_active = darkened(palette.warn, PRESSED).into();
        theme.button_warning = palette.warn.into();
        theme.button_warning_hover = darkened(palette.warn, HOVER).into();
        theme.button_warning_active = darkened(palette.warn, PRESSED).into();
        theme.button_warning_foreground = Palette::on_color(palette.warn).into();
        theme.success_hover = darkened(palette.ok, HOVER).into();
        theme.success_active = darkened(palette.ok, PRESSED).into();
        theme.button_success = palette.ok_fill.into();
        theme.button_success_hover = darkened(palette.ok_fill, HOVER).into();
        theme.button_success_active = darkened(palette.ok_fill, PRESSED).into();
        theme.button_success_foreground = Palette::on_color(palette.ok_fill).into();

        // 开关关着时的轨道和圆钮还读 gpui-kit 的默认值（开着的轨道由构件自己换成强调色）。
        // 滑杆这两个只管直接用 gpui-kit `Slider` 的应用：库里的 `slider_field` 自己传色。
        theme.switch = palette.border_strong.into();
        theme.switch_thumb = palette.accent_text.into();
        theme.slider_bar = palette.accent_bg.into();
        theme.slider_thumb = palette.accent_bg.into();

        // gpui-kit 的表格读自己的一组颜色，默认值是装主题的时候从它自己的底色、强调色里兑出来的，
        // 不跟调色板走。悬停的行是灰底，选中的行是强调色的淡底，两种分得开；骨架屏和拖动列的
        // 提示线也在这儿。滚动条不在这儿管：轨道和滑块是 gpui-kit 按深浅主题自带的颜色。
        // 选中的行在浅色主题里掺得多一些：强调色铺在白底上淡得快，掺 18% 和悬停的灰底一样亮，
        // 分不出来；深色里 18% 就够。
        let selected = match palette.dark {
            true => 0.18,
            false => 0.28,
        };
        theme.table = palette.panel_bg.into();
        theme.table_head = palette.row_bg.into();
        theme.table_head_foreground = palette.text_muted.into();
        theme.table_foot = palette.row_bg.into();
        theme.table_foot_foreground = palette.text_muted.into();
        theme.table_even = Palette::tint(palette.row_bg, 0.5).into();
        theme.table_hover = palette.button_hover_bg.into();
        theme.table_active = Palette::tint(palette.accent_bg, selected).into();
        theme.table_active_border = palette.accent_bg.into();
        theme.table_row_border = palette.border.into();
        theme.drag_border = palette.accent_bg.into();
        theme.drop_target = Palette::tint(palette.accent_bg, 0.2).into();
        theme.skeleton = palette.button_bg.into();

        theme.radius = palette.r_md;
        theme.radius_lg = palette.r_lg;
    });
}

/// 往黑里掺 `amount`。
fn darkened(color: Rgba, amount: f32) -> Rgba {
    Rgba {
        r: color.r * (1.0 - amount),
        g: color.g * (1.0 - amount),
        b: color.b * (1.0 - amount),
        a: color.a,
    }
}

/// 相对亮度（WCAG）；透明度按不透明算。
fn luminance(color: u32) -> f32 {
    let channel = |shift: u32| {
        let v = ((color >> shift) & 255) as f32 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// 两个不透明颜色的对比度，大的在前。
fn contrast_ratio(a: u32, b: u32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    if la >= lb {
        (la + 0.05) / (lb + 0.05)
    } else {
        (lb + 0.05) / (la + 0.05)
    }
}

/// 测试用的参考色板：深浅各一套，`text_faint` 对 `panel_bg` 过 4.5 的线。
/// `examples/gallery.rs` 里的两套和它同源，改值要两边一起改。
#[cfg(test)]
pub(crate) fn test_palette(dark: bool) -> Palette {
    use gpui_kit::{px, rgba};

    let deep = Palette {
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
        text_faint: rgb(0x828da0),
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
        scrim_bg: rgba(0x0000008c),
        toast_bg: rgb(0x27303f),
        hud_bg: rgba(0x0b0e14e6),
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
    let light = Palette {
        dark: false,
        app_bg: rgb(0xf4f5f7),
        sidebar_bg: rgb(0xeceef2),
        panel_bg: rgb(0xffffff),
        row_bg: rgb(0xebeef3),
        field_bg: rgb(0xf8fafc),
        border: rgb(0xdce0e6),
        border_strong: rgb(0xc3c9d4),
        text_primary: rgb(0x181c23),
        text_muted: rgb(0x5c6675),
        text_faint: rgb(0x6b7482),
        accent_bg: rgb(0x2563eb),
        accent_hover_bg: rgb(0x1d4ed8),
        accent_text: rgb(0xffffff),
        button_bg: rgb(0xebeef3),
        button_hover_bg: rgb(0xe0e6ef),
        button_active_bg: rgb(0xe0e6ef),
        ok: rgb(0x16a34a),
        warn: rgb(0xd97706),
        danger: rgb(0xdc2626),
        ok_fill: rgb(0x11833b),
        danger_fill: rgb(0xbb2020),
        stage_bg: rgb(0x181c23),
        scrim_bg: rgba(0x0000006b),
        toast_bg: rgb(0x1f2937),
        hud_bg: rgb(0x111827),
        hud_text: rgb(0xffffff),
        log_bg: rgb(0xf8fafc),
        r_sm: px(4.0),
        r_md: px(6.0),
        r_lg: px(10.0),
        gap_sm: px(6.0),
        gap_md: px(12.0),
        gap_lg: px(20.0),
        page_pad: px(20.0),
    };
    match dark {
        true => deep,
        false => light,
    }
}

#[cfg(test)]
mod tests;
