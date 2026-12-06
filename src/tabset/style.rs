//! 页签组的外观。[`TabStyle`] 说页签行、页签、选中标记和内容框各长什么样；
//! [`TabVariant`] 是内置的几种，应用想要别的样子就自己实现这个 trait，交给 [`crate::tabset::TabSet::style`]。
//!
//! 页签行可以在内容框的四周（[`TabPlacement`]）。样子按两种朝向写：横着排的按「页签在上」写，
//! 竖着排的按「页签在左」写；在下、在右由组件镜像出来，自己写的样式也一样受益。

use gpui_kit::{FontWeight, Pixels, Rgba, StyleRefinement, Styled as _, px};

use crate::palette::Palette;

/// 页签行在内容框的哪一边。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabPlacement {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl TabPlacement {
    /// 页签竖着排（在左或在右）。
    pub fn vertical(self) -> bool {
        matches!(self, TabPlacement::Left | TabPlacement::Right)
    }
}

/// 选中标记贴在哪儿。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndicatorAnchor {
    /// 和页签一样大，垫在它背后。
    Tab,
    /// 贴着页签挨着内容的那条边，和页签一样长，垫在页签背后。
    Edge,
    /// 当前页的标题旁边、和标题对齐的一条短线，画在页签上面。
    Label,
}

/// 选中标记：一块跟着当前页滑过去的小色块。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Indicator {
    pub anchor: IndicatorAnchor,
    /// [`IndicatorAnchor::Edge`] 和 [`IndicatorAnchor::Label`] 的高；和页签一样大时不用。
    pub thickness: Pixels,
    pub radius: Pixels,
    pub color: Rgba,
}

/// 页签在页签行里怎么对齐。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarAnchor {
    /// 居中。
    #[default]
    Center,
    /// 贴着挨着内容的那条边。
    Edge,
}

/// 页签行的度量和底子。
#[derive(Clone, Debug, PartialEq)]
pub struct BarStyle {
    /// 横着排时页签行多高。
    pub height: Pixels,
    /// 竖着排时页签行多宽。
    pub width: Pixels,
    /// 页签之间、页签和行首行尾控件之间的间距。
    pub gap: Pixels,
    /// 挨着内容的那条边上的一条细线；`None` 不画。
    pub border: Option<Rgba>,
    pub anchor: BarAnchor,
    /// 叠在页签行上的样式：底色、圆角、内边距。
    pub frame: StyleRefinement,
}

/// 当前页的脚：贴着内容的那条边上，两头各一道内凹的圆弧，从页签的边弯出去 `radius` 这么宽，
/// 到那条边上收平。弧和页签的边围出来的这块是当前页的颜色，盖在旁边页签的角上。画在页签上面一层。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fillet {
    pub radius: Pixels,
    /// 用当前页的底色。
    pub color: Rgba,
}

/// 页签背后、贴着挨着内容那条边的一条色带：页签们坐在它上面。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    /// 色带多厚，从那条边往页签行里量。
    pub thickness: Pixels,
    /// 色带远端两头的圆角（挨着当前页的那头也是），只在那一头露在视野里时才画。
    pub radius: Pixels,
    pub color: Rgba,
    /// 当前页两头内凹的脚；`None` 是直角相接。
    pub fillet: Option<Fillet>,
    /// 每个没选中的页签各坐一块底，一块挨着一块，离内容远的那头两个角是圆的；
    /// `false` 是连成一整条，只在两头有圆角。
    pub per_tab: bool,
}

/// 一个页签在各状态下的样子。后画的叠在先画的上面。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabLook {
    /// 平时的样子：高度、留白、圆角、文字颜色。
    pub base: StyleRefinement,
    /// 鼠标压上去时叠上的；当前页和不可点的页不叠。
    pub hover: StyleRefinement,
    /// 当前页叠上的。
    pub selected: StyleRefinement,
    /// 不可点的页叠上的。
    pub disabled: StyleRefinement,
}

/// 内容框：页签行旁边那一块，当前页的内容画在里面。
#[derive(Clone, Debug, PartialEq)]
pub struct FrameStyle {
    pub bg: Rgba,
    /// 边线的颜色；`None` 不描。
    pub border: Option<Rgba>,
    /// 挨着页签行的那条边不描线，两块连成一体。
    pub joined: bool,
    pub radius: Pixels,
}

/// 页签组的样子。几个函数各管一块，都从 `Palette` 取色；`band` 有默认值，不加就是 `None`。
///
/// 页签的样子拿到 `placement`，是为了横排、竖排各给各的尺寸；按「在上」「在左」写就行。
pub trait TabStyle {
    fn bar(&self, p: Palette) -> BarStyle;
    fn tab(&self, p: Palette, placement: TabPlacement) -> TabLook;
    /// 选中标记；`None` 是不加。
    fn indicator(&self, p: Palette) -> Option<Indicator>;
    fn frame(&self, p: Palette) -> FrameStyle;
    fn band(&self, _: Palette, _: TabPlacement) -> Option<Band> {
        None
    }
}

/// 竖着排的时候页签行多宽。
pub const SIDE_WIDTH: f32 = 168.0;

/// 内置的几种样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabVariant {
    /// 平的一排字，当前页挨着内容的那条边上一条会滑动的主题色线。
    #[default]
    Underline,
    /// 一条凹下去的轨道，当前页是一枚会在页签之间滑动的药丸。
    Pill,
    /// 一圈描边的轨道，当前页是着了主题色的色块。
    Tint,
    /// 像文件夹的标签：当前页凸出来，和内容框连成一体。
    Card,
    /// 每一页都坐在一块圆角的底上，一样高；当前页的底是面板色，压在上层，底部两道内凹的弧盖住旁边的页签；和内容框连成一体。
    Raised,
}

/// 不可点的页签上的字和图标：比没选中的（`text_muted`）淡一大截，一眼看得出点不动。
pub(crate) fn disabled_ink(p: Palette) -> Rgba {
    Palette::tint(p.text_faint, 0.5)
}

fn transparent() -> Rgba {
    Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    }
}

fn swap<T>(a: &mut T, b: &mut T) {
    std::mem::swap(a, b);
}

/// 上下（或者左右）对调一个样式里的四条边和四个角。
fn flip_style(style: &mut StyleRefinement, vertical: bool) {
    macro_rules! edges {
        ($field:ident) => {{
            let edge = &mut style.$field;
            if vertical {
                swap(&mut edge.top, &mut edge.bottom);
            } else {
                swap(&mut edge.left, &mut edge.right);
            }
        }};
    }
    edges!(padding);
    edges!(margin);
    edges!(border_widths);
    let corners = &mut style.corner_radii;
    if vertical {
        swap(&mut corners.top_left, &mut corners.bottom_left);
        swap(&mut corners.top_right, &mut corners.bottom_right);
    } else {
        swap(&mut corners.top_left, &mut corners.top_right);
        swap(&mut corners.bottom_left, &mut corners.bottom_right);
    }
}

/// 把按「在上」「在左」写的样子镜像成「在下」「在右」。
pub(crate) fn mirror(mut look: TabLook, placement: TabPlacement) -> TabLook {
    let vertical = match placement {
        TabPlacement::Bottom => true,
        TabPlacement::Right => false,
        _ => return look,
    };
    flip_style(&mut look.base, vertical);
    flip_style(&mut look.hover, vertical);
    flip_style(&mut look.selected, vertical);
    flip_style(&mut look.disabled, vertical);
    look
}

/// 同 [`mirror`]，给页签行的底子用。
pub(crate) fn mirror_frame(mut frame: StyleRefinement, placement: TabPlacement) -> StyleRefinement {
    match placement {
        TabPlacement::Bottom => flip_style(&mut frame, true),
        TabPlacement::Right => flip_style(&mut frame, false),
        _ => {}
    }
    frame
}

impl TabStyle for TabVariant {
    fn bar(&self, p: Palette) -> BarStyle {
        let base = BarStyle {
            height: px(34.0),
            width: px(SIDE_WIDTH),
            gap: px(2.0),
            border: None,
            anchor: BarAnchor::Center,
            frame: StyleRefinement::default(),
        };
        match self {
            TabVariant::Underline => BarStyle {
                height: px(36.0),
                border: Some(p.border),
                ..base
            },
            TabVariant::Pill => BarStyle {
                frame: StyleRefinement::default()
                    .p(px(3.0))
                    .rounded(p.r_lg)
                    .bg(p.field_bg),
                ..base
            },
            TabVariant::Tint => BarStyle {
                height: px(36.0),
                gap: px(3.0),
                frame: StyleRefinement::default()
                    .p(px(3.0))
                    .border_1()
                    .border_color(p.border)
                    .rounded(p.r_md),
                ..base
            },
            // 挨着内容的那边留 1 给线，另一边留 4。
            TabVariant::Card => BarStyle {
                height: px(32.0),
                border: Some(p.border),
                frame: StyleRefinement::default().pt(px(4.0)).pb(px(1.0)),
                ..base
            },
            // 页签之间不留缝，色带才连得成一整条。
            TabVariant::Raised => BarStyle {
                height: px(36.0),
                gap: px(0.0),
                ..base
            },
        }
    }

    fn tab(&self, p: Palette, placement: TabPlacement) -> TabLook {
        if placement.vertical() {
            self.side_tab(p)
        } else {
            self.top_tab(p)
        }
    }

    fn indicator(&self, p: Palette) -> Option<Indicator> {
        match self {
            TabVariant::Underline => Some(Indicator {
                anchor: IndicatorAnchor::Edge,
                thickness: px(2.0),
                radius: px(1.0),
                color: p.accent_bg,
            }),
            TabVariant::Pill => Some(Indicator {
                anchor: IndicatorAnchor::Tab,
                thickness: px(0.0),
                radius: p.r_md,
                color: p.button_active_bg,
            }),
            TabVariant::Tint => Some(Indicator {
                anchor: IndicatorAnchor::Tab,
                thickness: px(0.0),
                radius: p.r_sm,
                color: Palette::tint(p.accent_bg, 0.14),
            }),
            // 当前页脚底下那一段线抹掉，它才和内容框连得上。
            TabVariant::Card => Some(Indicator {
                anchor: IndicatorAnchor::Edge,
                thickness: px(1.0),
                radius: px(0.0),
                color: p.panel_bg,
            }),
            TabVariant::Raised => Some(Indicator {
                anchor: IndicatorAnchor::Label,
                thickness: px(3.0),
                radius: px(0.0),
                color: p.text_primary,
            }),
        }
    }

    fn frame(&self, p: Palette) -> FrameStyle {
        let base = FrameStyle {
            bg: p.panel_bg,
            border: Some(p.border),
            joined: false,
            radius: p.r_md,
        };
        match self {
            TabVariant::Card => FrameStyle {
                joined: true,
                ..base
            },
            TabVariant::Raised => FrameStyle {
                joined: true,
                radius: p.r_lg,
                ..base
            },
            _ => base,
        }
    }

    fn band(&self, p: Palette, placement: TabPlacement) -> Option<Band> {
        match self {
            TabVariant::Raised => Some(Band {
                thickness: match placement.vertical() {
                    true => px(SIDE_WIDTH),
                    false => px(36.0),
                },
                radius: p.r_lg,
                color: p.row_bg,
                per_tab: true,
                // 弧的半径取页签厚度的八分之三：上头的圆角、一段竖边、这道凹弧，比例照着参考图量的。
                fillet: Some(Fillet {
                    radius: px(13.0),
                    color: p.panel_bg,
                }),
            }),
            _ => None,
        }
    }
}

impl TabVariant {
    /// 页签在上（或者镜像一下在下）的样子。
    fn top_tab(&self, p: Palette) -> TabLook {
        let text = || StyleRefinement::default().text_sm();
        let faint = || StyleRefinement::default().text_color(disabled_ink(p));
        let lift = || {
            StyleRefinement::default()
                .bg(p.button_hover_bg)
                .text_color(p.text_primary)
        };
        match self {
            TabVariant::Underline => TabLook {
                base: text()
                    .h(px(28.0))
                    .px(px(12.0))
                    .rounded(p.r_md)
                    .text_color(p.text_muted),
                hover: lift(),
                selected: StyleRefinement::default().text_color(p.text_primary),
                disabled: faint(),
            },
            TabVariant::Pill => TabLook {
                base: text()
                    .h(px(28.0))
                    .px(px(14.0))
                    .rounded(p.r_md)
                    .text_color(p.text_muted),
                hover: StyleRefinement::default().text_color(p.text_primary),
                selected: StyleRefinement::default().text_color(p.text_primary),
                disabled: faint(),
            },
            TabVariant::Tint => TabLook {
                base: text()
                    .h(px(28.0))
                    .px(px(14.0))
                    .rounded(p.r_sm)
                    .text_color(p.text_muted),
                hover: lift(),
                selected: StyleRefinement::default().text_color(p.accent_bg),
                disabled: faint(),
            },
            TabVariant::Card => TabLook {
                base: text()
                    .h(px(27.0))
                    .px(px(12.0))
                    .rounded_t(p.r_sm)
                    .border_1()
                    .border_color(transparent())
                    .text_color(p.text_muted),
                hover: lift(),
                selected: StyleRefinement::default()
                    .bg(p.panel_bg)
                    .border_color(p.border),
                disabled: faint(),
            },
            // 选中的和别的一样高，只是画在上面一层；圆角、底色不同。
            // 悬停的底色和它背后那块底对齐：上头圆角，下沿是直的，接着内容框。
            TabVariant::Raised => TabLook {
                base: text()
                    .h(px(36.0))
                    .px(px(20.0))
                    .rounded_t(p.r_lg)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_muted),
                hover: StyleRefinement::default()
                    .rounded_t(p.r_lg)
                    .bg(Palette::tint(p.panel_bg, 0.55))
                    .text_color(p.text_primary),
                selected: StyleRefinement::default()
                    .bg(p.panel_bg)
                    .text_color(p.text_primary),
                disabled: faint(),
            },
        }
    }

    /// 页签在左（或者镜像一下在右）的样子。
    fn side_tab(&self, p: Palette) -> TabLook {
        let text = || StyleRefinement::default().text_sm();
        let faint = || StyleRefinement::default().text_color(disabled_ink(p));
        let lift = || {
            StyleRefinement::default()
                .bg(p.button_hover_bg)
                .text_color(p.text_primary)
        };
        match self {
            TabVariant::Underline => TabLook {
                base: text()
                    .w_full()
                    .py(px(7.0))
                    .px(px(12.0))
                    .rounded_l(p.r_md)
                    .text_color(p.text_muted),
                hover: lift(),
                selected: StyleRefinement::default().text_color(p.text_primary),
                disabled: faint(),
            },
            TabVariant::Pill => TabLook {
                base: text()
                    .w_full()
                    .py(px(7.0))
                    .px(px(14.0))
                    .rounded(p.r_md)
                    .text_color(p.text_muted),
                hover: StyleRefinement::default().text_color(p.text_primary),
                selected: StyleRefinement::default().text_color(p.text_primary),
                disabled: faint(),
            },
            TabVariant::Tint => TabLook {
                base: text()
                    .w_full()
                    .py(px(7.0))
                    .px(px(14.0))
                    .rounded(p.r_sm)
                    .text_color(p.text_muted),
                hover: lift(),
                selected: StyleRefinement::default().text_color(p.accent_bg),
                disabled: faint(),
            },
            TabVariant::Card => TabLook {
                base: text()
                    .w_full()
                    .py(px(5.0))
                    .px(px(12.0))
                    .rounded_l(p.r_sm)
                    .border_1()
                    .border_color(transparent())
                    .text_color(p.text_muted),
                hover: lift(),
                selected: StyleRefinement::default()
                    .bg(p.panel_bg)
                    .border_color(p.border),
                disabled: faint(),
            },
            // 选中的和别的一样宽，上下留足它的脚伸过来盖住的地方。
            TabVariant::Raised => TabLook {
                base: text()
                    .w_full()
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded_l(p.r_lg)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_muted),
                hover: StyleRefinement::default()
                    .rounded_l(p.r_lg)
                    .bg(Palette::tint(p.panel_bg, 0.55))
                    .text_color(p.text_primary),
                selected: StyleRefinement::default()
                    .bg(p.panel_bg)
                    .text_color(p.text_primary),
                disabled: faint(),
            },
        }
    }
}
