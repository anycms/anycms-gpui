//! 构件读的颜色和尺寸。应用按自己的主题填一份，画的时候传给构件；
//! 这里只有数据和几个换算，不读任何全局状态。

use gpui_kit::{Pixels, Rgba, rgb};

/// 界面用到的全部颜色和尺寸。没有默认值：应用按自己的主题把每个字段填好，深浅两套各一份。
///
/// ```no_run
/// use anycms_gpui::Palette;
/// use gpui_kit::{px, rgb};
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
///         text_faint: rgb(0x6b7687),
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
///         scrim_bg: rgb(0x0000008c),
///         toast_bg: rgb(0x27303f),
///         hud_bg: rgb(0x0b0e14e6),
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
    /// 预览区的底色。
    pub stage_bg: Rgba,
    pub scrim_bg: Rgba,
    pub toast_bg: Rgba,
    /// 压在画面上的浮层（HUD）的底色和文字。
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

#[cfg(test)]
mod tests;
