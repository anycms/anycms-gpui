//! 属性面板：顶上一块固定的（选中对象的标题、搜索框），下面一根滚动的列，一节一节排下去，
//! 最底下还可以再固定一块（表单的提交栏）。面板认得分节，节与节之间按样式铺细线或留空；
//! 别的元素原样放进去。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Rgba, Role, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled,
    TestSupportExt as _, Window, div, px, svg, transparent_black,
};

use crate::empty::empty_block;
use crate::fields::here;
use crate::palette::Palette;

use super::{
    PropertySection, PropertyStyle, SectionLook,
    shared::{icon_button, id_name, named},
};

pub(crate) enum PanelChild {
    Section(Box<PropertySection>),
    Custom(AnyElement),
}

/// 属性面板。样式定形状，内容一节一节加：
///
/// ```no_run
/// use anycms_gpui::{Palette, PropertyPanel, PropertyStyle};
/// use gpui_kit::IntoElement;
///
/// fn inspector(p: Palette) -> impl IntoElement {
///     PropertyPanel::new(p, PropertyStyle::inspector(), "inspector")
///         .section("transform", "变换", true, |_, _, _| {})
///         .row("位置", gpui_kit::div())
///         .section("color", "颜色", true, |_, _, _| {})
///         .row("填充", gpui_kit::div())
/// }
/// ```
#[derive(IntoElement)]
pub struct PropertyPanel {
    id: ElementId,
    palette: Palette,
    style: PropertyStyle,
    background: Option<Rgba>,
    /// 顶上固定不滚动的：标题、搜索框。
    top: Vec<AnyElement>,
    pub(crate) children: Vec<PanelChild>,
    /// 底上固定不滚动的：表单的提交栏。
    footer: Option<AnyElement>,
}

impl PropertyPanel {
    /// 一块空面板。`id` 要在窗口里唯一，滚动位置按它记。
    pub fn new(palette: Palette, style: PropertyStyle, id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            palette,
            style,
            background: None,
            top: Vec::new(),
            children: Vec::new(),
            footer: None,
        }
    }

    /// 底色。不设的话是面板的底色，卡片式的面板后面衬得深一点。
    pub fn bg(mut self, color: Rgba) -> Self {
        self.background = Some(color);
        self
    }

    /// 顶上固定的一块，放在搜索框上面：`PropertyHeader`，或者自己画的。
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.top.push(element.into_any_element());
        self
    }

    /// 顶上固定的搜索框：`PropertySearch`。滚动列滚不动它。
    pub fn search(mut self, element: impl IntoElement) -> Self {
        self.top.push(element.into_any_element());
        self
    }

    /// 滚动列里的一块任意内容，和分节并排。
    pub fn content(mut self, element: impl IntoElement) -> Self {
        self.children
            .push(PanelChild::Custom(element.into_any_element()));
        self
    }

    /// 底上固定的一块，不跟着上面的列滚，上沿一条细线：表单的提交栏放这儿（`FormFooter`）。
    /// 上下的留白由放进来那块自己定，左右的留白和分节标题对齐。
    /// 和 [`Self::header`]、[`Self::search`] 一样，要在开第一节之前挂上。
    pub fn footer(mut self, element: impl IntoElement) -> Self {
        self.footer = Some(element.into_any_element());
        self
    }

    /// 第一节。之后在它上面一行行 `row`，再 `section` 开下一节。
    pub fn section(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> PropertySection {
        let section =
            PropertySection::new(self.palette, self.style.clone(), id, title, open, on_toggle);
        PropertySection {
            panel: Some(self),
            ..section
        }
    }
}

/// 分节之间：横带式的留一条细线或者空开，卡片式的空开，其余的一条细线。
fn between(p: Palette, style: &PropertyStyle) -> AnyElement {
    let line = || div().flex_shrink_0().h(px(1.0)).w_full().bg(p.border);
    match (style.sections, style.inset) {
        (SectionLook::Band, false) => line().into_any_element(),
        (SectionLook::Band | SectionLook::Card, true) => {
            div().flex_shrink_0().h(px(10.0)).into_any_element()
        }
        _ => div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .py(px(9.0))
            .child(line())
            .into_any_element(),
    }
}

impl RenderOnce for PropertyPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = self.palette;
        let style = &self.style;
        let background = self.background.unwrap_or(match style.sections {
            SectionLook::Card => p.sidebar_bg,
            _ => p.panel_bg,
        });
        let prefix = id_name(&self.id);
        let scroll = window.use_keyed_state(named(&prefix, "-handle"), cx, |_, _| {
            ScrollHandle::default()
        });
        let handle = scroll.read(cx).clone();
        let mut list = div().flex().flex_col();
        let mut after_section = false;
        for child in self.children {
            match child {
                PanelChild::Section(section) => {
                    if after_section {
                        list = list.child(between(p, style));
                    }
                    list = list.child(*section);
                    after_section = true;
                }
                PanelChild::Custom(element) => {
                    list = list.child(element);
                    after_section = false;
                }
            }
        }
        let flush = style.sections == SectionLook::Band && !style.inset;
        let inset = style.inset_padding();
        let scrollbar = Scrollbar::vertical(&handle)
            .id(named(&prefix, "-scrollbar"))
            .mode(ScrollbarMode::Always)
            .viewport_from_layout()
            .styles(|styles| {
                styles
                    .track(|track| track.bg(transparent_black()))
                    .thumb(|thumb| thumb.bg(Hsla::from(p.text_faint)).inset(px(2.0)))
                    .thumb_hover(|thumb| thumb.bg(Hsla::from(p.text_muted)))
            });
        div()
            .id(self.id)
            .test_support()
            .size_full()
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .bg(background)
            .text_color(p.text_primary)
            .children(self.top)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .relative()
                    .flex()
                    .flex_col()
                    // 滚动区靠弹性撑满，不写百分比高度：套在弹性布局里百分比会算不出来。
                    .child(
                        div()
                            .id(named(&prefix, "-scroll"))
                            .test_support()
                            .flex_1()
                            .min_h(px(0.0))
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .track_scroll(&handle)
                            .child(list.px(inset).pt(match flush {
                                true => px(0.0),
                                false => px(6.0),
                            })),
                    )
                    .child(scrollbar),
            )
            .children(self.footer.map(|footer| {
                let inset = style.inset_padding() + style.padding();
                div()
                    .id(named(&prefix, "-footer"))
                    .test_support()
                    .flex_shrink_0()
                    .px(inset)
                    .border_t_1()
                    .border_color(p.border)
                    .child(footer)
                    .into_any_element()
            }))
    }
}

/// 面板顶上的一块：选中对象的名字，底下一行小字，末尾放几个按钮（Unity 组件标题、Xcode 的标题栏）。
/// 名字和小字都是 `Label` 节点，id 从标题派生（`{标题}-title`、`{标题}-subtitle`），同一个父节点下标题别重复。
#[derive(IntoElement)]
pub struct PropertyHeader {
    palette: Palette,
    icon: Option<SharedString>,
    title: SharedString,
    subtitle: Option<SharedString>,
    tools: Vec<AnyElement>,
    key: SharedString,
}

impl PropertyHeader {
    /// 标题块。
    pub fn new(palette: Palette, title: impl Into<SharedString>) -> Self {
        let title = title.into();
        Self {
            palette,
            icon: None,
            key: title.clone(),
            title,
            subtitle: None,
            tools: Vec::new(),
        }
    }

    /// 名字前面的图标。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 名字底下的小字：对象的种类、路径。
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// 末尾的图标按钮。`key` 用在按钮的 id 上，同一块里别重名。
    pub fn tool(
        mut self,
        key: &'static str,
        icon: impl Into<SharedString>,
        tip: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.tools.push(
            icon_button(
                named(&self.key, &format!("-header-{key}")),
                icon.into(),
                tip.into(),
                self.palette,
                true,
                on_click,
            )
            .into_any_element(),
        );
        self
    }
}

impl RenderOnce for PropertyHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        div()
            .flex_shrink_0()
            .min_h(px(44.0))
            .px(px(10.0))
            .py(px(6.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .border_b_1()
            .border_color(p.border)
            .children(self.icon.map(|icon| {
                svg()
                    .path(icon)
                    .flex_shrink_0()
                    .size(px(16.0))
                    .text_color(p.text_muted)
            }))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .id(named(&self.key, "-title"))
                            .test_support()
                            .truncate()
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                            .role(Role::Label)
                            .aria_value(self.title.clone())
                            .child(self.title.clone().test_text(self.title)),
                    )
                    .children(self.subtitle.map(|subtitle| {
                        div()
                            .id(named(&self.key, "-subtitle"))
                            .test_support()
                            .truncate()
                            .text_xs()
                            .text_color(p.text_faint)
                            .role(Role::Label)
                            .aria_value(subtitle.clone())
                            .child(subtitle.clone().test_text(subtitle))
                    })),
            )
            .children(self.tools)
    }
}

/// 没有选中任何东西的时候画这块：一个图标、一句话、一行提示。
/// 标题和提示的节点 id 取自调用处：同一个父节点下画好几个的（循环里）会重名，读屏软件只念得到第一个。
#[derive(IntoElement)]
pub struct PropertyEmpty {
    palette: Palette,
    icon: Option<SharedString>,
    title: SharedString,
    hint: Option<SharedString>,
    caller: ElementId,
}

impl PropertyEmpty {
    /// 空状态：一句「没有选中图层」这样的话。
    #[track_caller]
    pub fn new(palette: Palette, title: impl Into<SharedString>) -> Self {
        Self {
            palette,
            icon: None,
            title: title.into(),
            hint: None,
            caller: here(),
        }
    }

    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 怎么才能有东西：在画布上选一个图层。
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

impl RenderOnce for PropertyEmpty {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        empty_block(
            self.caller,
            self.palette,
            self.icon,
            self.title,
            self.hint,
            None,
        )
    }
}
