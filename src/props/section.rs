//! 分节：标题行加正文。正文里的行一行行加进来（`row`），收起时整段不画。
//! 搜索的时候只留匹配上的行，没一行匹配的整节不画，匹配上的节都按展开画（Unreal 的做法）。

use gpui_kit::base::TestTextExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, Empty, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window, div, px, svg,
};

use crate::palette::Palette;

use super::{
    PropertyFilter, PropertyPanel, PropertyRow, PropertyStyle, SectionLook, Side,
    panel::PanelChild,
    row::{RowContext, RowData},
    shared::{Click, icon_button, id_name, named, pill},
};

pub(crate) enum Entry {
    Row(RowData),
    Custom(AnyElement),
}

/// 可折叠的一节：标题行加正文。画出来的时候标题行总在，正文只在展开时画。
///
/// 从面板上 `section` 下来，或者单独建了放进任意容器。分节自己的设置（图标、徽标）在第一行之前调，
/// 之后一行行 `row`：
///
/// ```no_run
/// use anycms_gpui::{Palette, PropertyRow, PropertySection, PropertyStyle};
/// use gpui_kit::IntoElement;
///
/// fn transform(p: Palette, open: bool) -> PropertyRow {
///     PropertySection::new(p, PropertyStyle::inspector(), "transform", "变换", open, |_, _, _| {})
///         .badge("3")
///         .row("位置", gpui_kit::div())
///         .row("旋转", gpui_kit::div())
/// }
/// ```
#[derive(IntoElement)]
pub struct PropertySection {
    pub(crate) id: ElementId,
    /// 挂在那块面板上：有的话画的时候把自己交给面板，再画面板。
    pub(crate) panel: Option<PropertyPanel>,
    pub(crate) palette: Palette,
    pub(crate) style: PropertyStyle,
    pub(crate) title: SharedString,
    pub(crate) icon: Option<SharedString>,
    pub(crate) badge: Option<SharedString>,
    pub(crate) tools: Vec<AnyElement>,
    pub(crate) open: bool,
    pub(crate) on_toggle: Click,
    pub(crate) nested: bool,
    pub(crate) filter: PropertyFilter,
    pub(crate) entries: Vec<Entry>,
}

impl PropertySection {
    /// 一节。`id` 要在窗口里唯一；`open` 是现在开没开，点标题行调 `on_toggle`，开合记在应用那里。
    pub fn new(
        palette: Palette,
        style: PropertyStyle,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            panel: None,
            palette,
            style,
            title: title.into(),
            icon: None,
            badge: None,
            tools: Vec::new(),
            open,
            on_toggle: std::rc::Rc::new(on_toggle),
            nested: false,
            filter: PropertyFilter::default(),
            entries: Vec::new(),
        }
    }

    /// 没有标题行的一节：给单独的 `PropertyRow` 当底。
    pub(crate) fn detached(palette: Palette, style: PropertyStyle, id: ElementId) -> Self {
        Self::new(palette, style, id, "", true, |_, _, _| {})
    }

    /// 接在一节后面开新的一节：前一节最后等着的那一行先归位，前一节交给面板。
    pub(crate) fn start(
        previous: PropertySection,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        pending: Option<RowData>,
    ) -> Self {
        let (palette, style) = (previous.palette, previous.style.clone());
        let mut previous = previous;
        previous.entries.extend(pending.map(Entry::Row));
        let panel = previous.panel.take().map(|mut panel| {
            panel.children.push(PanelChild::Section(Box::new(previous)));
            panel
        });
        let mut next = Self::new(palette, style, id, title, open, on_toggle);
        next.panel = panel;
        next
    }

    /// 标题前面的图标。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 标题后面的一小块计数。
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// 标题行末尾的图标按钮：重置这一节、加一项。点了不会连标题行一起触发。
    pub fn tool(
        mut self,
        icon: impl Into<SharedString>,
        tip: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let ix = self.tools.len();
        self.tools.push(
            icon_button(
                super::shared::named(&id_name(&self.id), &format!("-tool-{ix}")),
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

    /// 上一节底下的子分节：缩进去，标题淡一些，不铺横带。
    pub fn nested(mut self) -> Self {
        self.nested = true;
        self
    }

    /// 按搜索词筛：只留名称对得上的行。搜索词由应用记着，面板上的搜索框改一次报一次。
    pub fn filter(mut self, filter: PropertyFilter) -> Self {
        self.filter = filter;
        self
    }

    /// 正文最前面的一块任意内容：一条说明、一块预览。搜索的时候不画。
    pub fn child(mut self, element: impl IntoElement) -> Self {
        self.entries.push(Entry::Custom(element.into_any_element()));
        self
    }

    /// 正文的第一行。
    pub fn row(self, label: impl Into<SharedString>, control: impl IntoElement) -> PropertyRow {
        let row = RowData::new(label.into(), control.into_any_element());
        PropertyRow { section: self, row }
    }

    /// 不加行，直接接下一节。
    pub fn section(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::start(self, id, title, open, on_toggle, None)
    }

    /// 只有标题行：老的 `property_section` 用。
    pub(crate) fn into_header(mut self) -> impl IntoElement {
        self.tools.clear();
        self.header()
    }

    /// 标题行。折角箭头在这头还是那头、铺不铺横带，都看样式。
    fn header(self) -> impl IntoElement {
        let p = self.palette;
        let style = &self.style;
        let icons = &style.icons;
        let pad = f32::from(style.padding());
        let card = style.sections == SectionLook::Card;
        let (open, nested) = (self.open, self.nested);
        let band = style.sections == SectionLook::Band && !nested;
        // 通栏的标题行右边压着滚动条，按钮往里让一让。
        let scroll_room = match style.sections == SectionLook::Band && !style.inset {
            true => SCROLLBAR_ROOM,
            false => 0.0,
        };
        let on_toggle = self.on_toggle.clone();
        let chevron = || {
            svg()
                .path(match open {
                    true => icons.collapse.clone(),
                    false => icons.expand.clone(),
                })
                .flex_shrink_0()
                .size(px(12.0))
                .text_color(match nested {
                    true => p.text_faint,
                    false => p.text_muted,
                })
        };
        let title = div()
            .id(named(&id_name(&self.id), "-title"))
            .test_support()
            .min_w(px(0.0))
            .truncate()
            .text_sm()
            .font_weight(match nested {
                true => FontWeight::NORMAL,
                false => FontWeight::MEDIUM,
            })
            .text_color(match nested {
                true => p.text_muted,
                false => p.text_primary,
            })
            .role(Role::Label)
            .aria_value(self.title.clone())
            .child(self.title.clone().test_text(self.title.clone()));
        let icon = self.icon.as_ref().map(|icon| {
            svg()
                .path(icon.clone())
                .flex_shrink_0()
                .size(px(12.0))
                .text_color(p.text_muted)
        });
        let name = self.title.clone();
        div()
            .id(self.id.clone())
            .test_support()
            // 整行点得动，是个按钮：名字是标题，开没开报给读屏软件。
            .role(Role::Button)
            .aria_label(name)
            .aria_expanded(open)
            .flex_shrink_0()
            .h(if card {
                style.header_height() + px(4.0)
            } else {
                style.header_height()
            })
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .pl(px(pad
                + match (card, nested) {
                    (false, true) => 12.0,
                    _ => 0.0,
                }))
            .pr(px(match card {
                true => pad,
                false => pad - 2.0 + scroll_room,
            }))
            .cursor_pointer()
            .hover(move |style| style.bg(p.button_hover_bg))
            .when(band, |header| header.bg(p.row_bg))
            // 卡片里的标题行不通栏圆角：卡片自己的圆角会裁掉它。
            .when(!band && !card, |header| header.rounded(p.r_sm))
            .on_click(move |event, window, cx| on_toggle(event, window, cx))
            .when(style.chevron == Side::Leading, |header| {
                header.child(chevron())
            })
            .children(icon)
            .child(title)
            .children(
                self.badge
                    .as_ref()
                    .map(|badge| pill(p, named(&id_name(&self.id), "-badge"), badge.clone())),
            )
            .child(div().flex_1().min_w(px(0.0)))
            .children(self.tools)
            .when(style.chevron == Side::Trailing, |header| {
                header.child(chevron())
            })
    }

    fn draw(mut self) -> AnyElement {
        let p = self.palette;
        let filtering = !self.filter.is_empty();
        if filtering {
            self.entries
                .retain(|entry| matches!(entry, Entry::Row(row) if row.matches(&self.filter)));
            if self.entries.is_empty() {
                return Empty.into_any_element();
            }
        }
        let (style, nested) = (self.style.clone(), self.nested);
        let (prefix, open) = (id_name(&self.id), self.open || filtering);
        let entries = std::mem::take(&mut self.entries);
        let header = self.header();
        let mut section = div().flex().flex_col().flex_shrink_0().child(header);
        if open && !entries.is_empty() {
            let body = body(p, &style, &prefix, entries, filtering, nested);
            let pad = f32::from(style.padding());
            section = section.child(match style.sections {
                SectionLook::Card => body.px(px(pad)).border_t_1().border_color(p.border),
                _ => body,
            });
        }
        match style.sections {
            SectionLook::Card => card(p, section).into_any_element(),
            _ => section.into_any_element(),
        }
    }
}

/// 通栏的行右边给滚动条让出的地方。
const SCROLLBAR_ROOM: f32 = 8.0;

/// 标题文字比正文多缩进的那一截：名称列对齐到标题文字下面。
fn title_room(style: &PropertyStyle) -> f32 {
    match style.sections {
        SectionLook::Band => 18.0,
        SectionLook::Plain => 16.0,
        SectionLook::Card => 0.0,
    }
}

/// 一张卡片：圆角、细边框。标题行和正文各自留白，标题行的悬停底色通栏铺到卡片的边。
fn card(p: Palette, content: Div) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .rounded(p.r_md)
        .border_1()
        .border_color(p.border)
        .bg(p.panel_bg)
        .overflow_hidden()
        .child(content)
}

/// 正文：一行行排下去。卡片里的行之间一条细线，别的是留空。
fn body(
    p: Palette,
    style: &PropertyStyle,
    prefix: &SharedString,
    entries: Vec<Entry>,
    filtering: bool,
    nested: bool,
) -> Div {
    let card = style.sections == SectionLook::Card;
    // 通栏铺开的行右边压着滚动条，多让开一点。
    let flush = style.sections == SectionLook::Band && !style.inset;
    let right = f32::from(style.padding())
        + match flush {
            true => SCROLLBAR_ROOM,
            false => 0.0,
        };
    let left = f32::from(style.padding())
        + title_room(style)
        + match nested {
            true => 12.0,
            false => 0.0,
        };
    let mut body = div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .pt(px(4.0))
        .pb(px(f32::from(style.padding()) / 2.0 + 2.0));
    if !card {
        body = body.gap(style.row_gap());
    }
    let (mut rows, mut drawn) = (0usize, 0usize);
    for entry in entries {
        let element = match entry {
            Entry::Row(row) => {
                let stripe = style.striped && rows % 2 == 1;
                rows += 1;
                row.draw(&RowContext {
                    palette: p,
                    style,
                    prefix,
                    stripe,
                    left,
                    rounded: !flush,
                    card,
                    right,
                })
            }
            Entry::Custom(element) => match filtering {
                true => continue,
                false => element,
            },
        };
        drawn += 1;
        if card && drawn > 1 {
            body = body.child(div().flex_shrink_0().h(px(1.0)).bg(p.border));
        }
        body = body.child(element);
    }
    body
}

impl RenderOnce for PropertySection {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        match self.panel.take() {
            Some(mut panel) => {
                panel.children.push(PanelChild::Section(Box::new(self)));
                panel.into_any_element()
            }
            None => self.draw(),
        }
    }
}
