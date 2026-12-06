//! gallery：anycms-gpui 的每个组件都摆在这儿，边点边看。
//!
//! ```sh
//! cargo run --example gallery
//! ```
//!
//! 整扇窗口就是一块 portal：左边是导航，中间每种组件一页，底下是一条可以收起的日志。
//! 「属性面板」那一页左边是一块能点的面板、能换四套样式，右边四块小的并排对比。
//! 想一打开就停在某一页，把页名跟在后面：`cargo run --example gallery -- fields`；
//! 跟 `light` 用浅色主题，跟 `split` 用一份示范排布打开（中间左右分栏，右边和底下各一条停靠区）。
//! 页签能拖走、拖到别处分割，分割条能拖；「portal」那一页上还有几个按钮，演示怎么用代码改排布。

use std::{cell::RefCell, rc::Rc};

use anycms_gpui::{
    BarAnchor, BarStyle, DockPlacement, FIELD_GAP, FloatablePanel, FloatingContent, FloatingEvent,
    FloatingWindow, FrameStyle, Palette, Portal, PortalDock, PortalLayout, PortalPanel,
    PortalTarget, PropertyEmpty, PropertyFilter, PropertyHeader, PropertyPanel, PropertySearch,
    PropertySections, PropertyStyle, TabItem, TabLook, TabPlacement, TabSet, TabStyle, TabVariant,
    angle_field, apply_kit_theme, color_field, color_wheel, field_row, format_hex_color,
    icon_choice, number_field, property_check, property_group, property_pair, property_panel,
    property_row, property_switch, secret_field, segmented, select_field, slider_field, text_field,
    toggle_field,
};
use gpui_kit::assets::IconName;
use gpui_kit::base::Placement;
use gpui_kit::base::dock::{Panel, PanelEvent};
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Bounds, ClickEvent, Context, ElementId, Entity, EventEmitter,
    FocusHandle, Focusable, Hsla, InteractiveElement as _, IntoElement, ParentElement, Render,
    RenderOnce, Rgba, ScrollHandle, SharedString, StatefulInteractiveElement as _, StyleRefinement,
    Styled as _, Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions, div, point,
    px, rgb, size, transparent_black,
};

/// 深色的一套。
fn dark_palette() -> Palette {
    Palette {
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
    }
}

/// 浅色的一套。
fn light_palette() -> Palette {
    let (bg, text, muted) = (rgb(0xf4f5f7), rgb(0x181c23), rgb(0x5c6675));
    Palette {
        dark: false,
        app_bg: bg,
        sidebar_bg: rgb(0xeceef2),
        panel_bg: rgb(0xffffff),
        row_bg: rgb(0xebeef3),
        field_bg: rgb(0xf8fafc),
        border: rgb(0xdce0e6),
        border_strong: rgb(0xc3c9d4),
        text_primary: text,
        text_muted: muted,
        text_faint: rgb(0x8d96a5),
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
        scrim_bg: rgb(0x0000006b),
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
    }
}

/// 日志：最新的一行在最上面。
struct Log {
    lines: Vec<SharedString>,
    colors: Rc<RefCell<Palette>>,
    scroll: ScrollHandle,
}

impl Log {
    fn push(&mut self, line: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.lines.insert(0, line.into());
        self.lines.truncate(200);
        cx.notify();
    }
}

impl Render for Log {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = *self.colors.borrow();
        div()
            .id("log")
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("log-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .p(px(8.0))
                    .children(
                        self.lines.iter().map(|line| {
                            div().text_xs().text_color(p.text_muted).child(line.clone())
                        }),
                    ),
            )
            .child(scrollbar(&self.scroll, "log-scrollbar", p))
    }
}

/// 整个 gallery 共用的东西：调色板、portal、日志，和几块固定的面板。
struct Shared {
    colors: Rc<RefCell<Palette>>,
    portal: Portal,
    log: Entity<Log>,
    /// 导航和日志这两块架子上用的面板；它们要拿着 `Shared` 才能建，所以建好再放进来。
    nav: RefCell<Option<Entity<Page>>>,
    log_page: RefCell<Option<Entity<Page>>>,
    /// 中间那几页，按页签的顺序。
    pages: RefCell<Vec<Entity<Page>>>,
    notes: RefCell<u32>,
    /// portal 的页签行现在是哪种样式。
    tab_style: RefCell<TabVariant>,
}

impl Shared {
    fn palette(&self) -> Palette {
        *self.colors.borrow()
    }

    fn note(&self, line: impl Into<SharedString>, cx: &mut App) {
        self.log.update(cx, |log, cx| log.push(line, cx));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Nav,
    Palette,
    Fields,
    Props,
    Floating,
    Portal,
    Tabset,
    Log,
    /// 用代码临时加进来的一块面板。
    Note(u32),
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Nav => "nav",
            Kind::Palette => "palette",
            Kind::Fields => "fields",
            Kind::Props => "props",
            Kind::Floating => "floating",
            Kind::Portal => "portal",
            Kind::Tabset => "tabset",
            Kind::Log => "log",
            Kind::Note(_) => "note",
        }
    }

    fn title(self) -> String {
        match self {
            Kind::Nav => "组件".into(),
            Kind::Palette => "调色板".into(),
            Kind::Fields => "输入构件".into(),
            Kind::Props => "属性面板".into(),
            Kind::Floating => "可浮出的面板".into(),
            Kind::Portal => "portal".into(),
            Kind::Tabset => "页签组".into(),
            Kind::Log => "日志".into(),
            Kind::Note(n) => format!("新面板 {n}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Mode {
    #[default]
    Fit,
    Fill,
    Restore,
}

/// 属性面板的四套样式。
#[derive(Clone, Copy, PartialEq, Default)]
enum Look {
    #[default]
    Inspector,
    Designer,
    Settings,
    Form,
}

impl Look {
    const ALL: [Look; 4] = [Look::Inspector, Look::Designer, Look::Settings, Look::Form];

    fn style(self) -> PropertyStyle {
        match self {
            Look::Inspector => PropertyStyle::inspector(),
            Look::Designer => PropertyStyle::designer(),
            Look::Settings => PropertyStyle::settings(),
            Look::Form => PropertyStyle::form(),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Look::Inspector => "检查器",
            Look::Designer => "设计工具",
            Look::Settings => "设置",
            Look::Form => "表单",
        }
    }

    /// 四块小的面板各自的 id 前缀。
    fn key(self) -> &'static str {
        match self {
            Look::Inspector => "inspector",
            Look::Designer => "designer",
            Look::Settings => "settings",
            Look::Form => "form",
        }
    }
}

/// 输入构件的值：存在页面自己这里，构件只报出新值。
#[derive(Clone, Default)]
struct Form {
    x: f32,
    y: f32,
    rotation: f32,
    scale: f32,
    name: SharedString,
    secret: SharedString,
    align: Align,
    mode: Mode,
    enabled: bool,
    color: Rgba,
    rgb: [f32; 3],
    opacity: f32,
    locked: bool,
    look: Look,
    query: SharedString,
    selected: bool,
}

/// 构件报出新值：写回页面的表单，再重画。
fn edit<T: 'static>(
    cx: &mut Context<Page>,
    apply: fn(&mut Form, T),
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |value, _, cx| {
        view.update(cx, |this, cx| {
            apply(&mut this.form, value);
            cx.notify();
        })
    }
}

/// 行尾的「恢复默认值」、标题行上的按钮点了之后要改页面：写回表单，再重画。
fn set(cx: &mut Context<Page>, apply: fn(&mut Form)) -> impl Fn(&mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |_, cx| {
        view.update(cx, |this, cx| {
            apply(&mut this.form);
            cx.notify();
        })
    }
}

/// 往日志里记一行。
fn note(cx: &mut Context<Page>, line: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |_, cx| {
        view.update(cx, |this, cx| this.shared.note(line, cx));
    }
}

/// 点一下分节的标题行：开还是合记在页面这里。
fn toggle_section(
    cx: &mut Context<Page>,
    key: &'static str,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |_, _, cx| {
        view.update(cx, |this, cx| {
            this.sections.toggle(key);
            cx.notify();
        })
    }
}

/// 页签组那一页上摆着的页签：几块样式共用同一份，关一页、加一页每一块都跟着变。
#[derive(Clone)]
struct DemoTab {
    label: SharedString,
    icon: Option<SharedString>,
    badge: Option<SharedString>,
    disabled: bool,
}

fn demo_tabs() -> Vec<DemoTab> {
    let tab = |label: &str| DemoTab {
        label: label.into(),
        icon: None,
        badge: None,
        disabled: false,
    };
    vec![
        DemoTab {
            icon: Some(IconName::Folder.path()),
            ..tab("概览")
        },
        tab("属性"),
        DemoTab {
            icon: Some(IconName::Bell.path()),
            badge: Some("3".into()),
            ..tab("通知")
        },
        DemoTab {
            disabled: true,
            ..tab("不可点")
        },
    ]
}

/// 页签组那一页上摆几种样式。
const TAB_BLOCKS: usize = 9;

/// 自己写的样式，示范怎么实现 `TabStyle`：方角，当前页左边一道主题色的竖线。
struct Marker;

impl TabStyle for Marker {
    fn bar(&self, p: Palette) -> BarStyle {
        BarStyle {
            height: px(36.0),
            width: px(160.0),
            gap: px(2.0),
            border: Some(p.border),
            anchor: BarAnchor::Center,
            frame: StyleRefinement::default(),
        }
    }

    fn tab(&self, p: Palette, _: TabPlacement) -> TabLook {
        TabLook {
            base: StyleRefinement::default()
                .h(px(28.0))
                .pl(px(12.0))
                .pr(px(10.0))
                .rounded(p.r_sm)
                .border_l_2()
                .border_color(rgb(0x00000000))
                .text_sm()
                .text_color(p.text_muted),
            hover: StyleRefinement::default()
                .bg(p.button_hover_bg)
                .text_color(p.text_primary),
            selected: StyleRefinement::default()
                .bg(Palette::tint(p.accent_bg, 0.10))
                .border_color(p.accent_bg)
                .text_color(p.text_primary),
            disabled: StyleRefinement::default().text_color(p.text_faint),
        }
    }

    fn indicator(&self, _: Palette) -> Option<anycms_gpui::Indicator> {
        None
    }

    fn frame(&self, p: Palette) -> FrameStyle {
        FrameStyle {
            bg: p.panel_bg,
            border: Some(p.border),
            joined: false,
            radius: p.r_sm,
        }
    }
}

/// portal 里的一块面板。哪种面板由 `kind` 决定。
struct Page {
    kind: Kind,
    focus: FocusHandle,
    shared: Rc<Shared>,
    form: Form,
    sections: PropertySections,
    floating: FloatablePanel,
    tabs: Vec<DemoTab>,
    /// 每一块样式各自选中的是第几页。
    picked: [usize; TAB_BLOCKS],
    /// 加过几页，给新页签起名用。
    added: u32,
}

impl Page {
    fn new(kind: Kind, shared: Rc<Shared>, cx: &mut Context<Self>) -> Self {
        Self {
            kind,
            focus: cx.focus_handle(),
            shared,
            form: Form {
                x: 120.0,
                y: 64.0,
                scale: 1.0,
                color: rgb(0x2c70e6),
                rgb: [0.173, 0.439, 0.902],
                enabled: true,
                opacity: 100.0,
                selected: true,
                ..Form::default()
            },
            sections: PropertySections::collapsed(["color"]),
            floating: FloatablePanel::default(),
            tabs: demo_tabs(),
            picked: [0; TAB_BLOCKS],
            added: 0,
        }
    }

    /// 用代码把中间某种面板浮出去（`float`），或者收回来。
    fn set_floating(
        &mut self,
        kind: Kind,
        float: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let page = self
            .shared
            .pages
            .borrow()
            .iter()
            .find(|page| page.read(cx).kind == kind)
            .cloned();
        let Some(page) = page else {
            return;
        };
        let portal = self.shared.portal.clone();
        let done = match float {
            true => portal.float_panel(&page, window, cx),
            false => portal.dock_panel(&page, window, cx),
        };
        if !done {
            let why = match float {
                true => "不在 portal 里，浮不出去",
                false => "没浮着",
            };
            self.shared.note(format!("「{}」{}", kind.title(), why), cx);
        }
    }

    /// 关掉一页：各块样式选中的页跟着挪到前一期。
    fn close_tab(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix >= self.tabs.len() {
            return;
        }
        self.tabs.remove(ix);
        for picked in &mut self.picked {
            *picked = match *picked {
                at if at == ix => at.saturating_sub(1),
                at if at > ix => at - 1,
                at => at,
            };
        }
        cx.notify();
    }

    /// 加一页并选上它。
    fn add_tab(&mut self, block: usize, cx: &mut Context<Self>) {
        self.added += 1;
        self.tabs.push(DemoTab {
            label: format!("新页 {}", self.added).into(),
            icon: Some(IconName::FileText.path()),
            badge: None,
            disabled: false,
        });
        self.picked[block] = self.tabs.len() - 1;
        cx.notify();
    }
}

impl Panel for Page {
    fn panel_name(&self) -> &'static str {
        self.kind.name()
    }

    /// 导航和日志是这扇窗口的架子，不给关。
    fn closable(&self, _: &App) -> bool {
        !matches!(self.kind, Kind::Nav | Kind::Log)
    }
}

impl EventEmitter<PanelEvent> for Page {}

impl Focusable for Page {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl PortalPanel for Page {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.kind.title()
    }

    /// 导航和日志是这扇窗口的架子，页签上不给浮出去。
    fn floatable(&self, _: &App) -> bool {
        !matches!(self.kind, Kind::Nav | Kind::Log)
    }

    /// 浮出去的窗口标题栏写页签上的标题，不写内部的名字。
    fn floating_window(&self) -> FloatingWindow {
        FloatingWindow {
            title: self.kind.title().into(),
            size: (480.0, 320.0),
            min_size: (280.0, 180.0),
            narrowest: 280.0,
        }
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(match self.kind {
            Kind::Nav => self.nav(cx),
            Kind::Palette => self.palette_page(),
            Kind::Fields => self.fields(cx),
            Kind::Props => self.props(cx),
            Kind::Floating => self.floating_page(cx),
            Kind::Portal => self.portal_page(cx),
            Kind::Tabset => self.tabset_page(cx),
            Kind::Log => div()
                .size_full()
                .child(self.shared.log.clone())
                .into_any_element(),
            Kind::Note(n) => {
                let p = self.shared.palette();
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(Palette::tint(p.accent_bg, 0.12))
                    .text_color(p.text_muted)
                    .child(format!("新面板 {n}"))
                    .into_any_element()
            }
        })
    }
}

/// 一个能滚动的页面。
/// 一页内容：放不下时上下滚，右边常显一条滚动条。
#[derive(IntoElement)]
struct Sheet {
    p: Palette,
    id: &'static str,
    children: Vec<AnyElement>,
}

fn sheet(p: Palette, id: &'static str) -> Sheet {
    Sheet {
        p,
        id,
        children: Vec::new(),
    }
}

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = self.p;
        let scroll = window.use_keyed_state(
            ElementId::Name(format!("{}-handle", self.id).into()),
            cx,
            |_, _| ScrollHandle::new(),
        );
        let handle = scroll.read(cx).clone();
        div()
            .id(self.id)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .text_color(p.text_primary)
            .child(
                div()
                    .id(ElementId::Name(format!("{}-scroll", self.id).into()))
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&handle)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .p(px(16.0))
                    .children(self.children),
            )
            .child(scrollbar(
                &handle,
                ElementId::Name(format!("{}-scrollbar", self.id).into()),
                p,
            ))
    }
}

/// 常显的竖向滚动条：细、灰，压在滚动区的右沿上。
fn scrollbar(handle: &ScrollHandle, id: impl Into<ElementId>, p: Palette) -> impl IntoElement {
    Scrollbar::vertical(handle)
        .id(id)
        .mode(ScrollbarMode::Always)
        .viewport_from_layout()
        .styles(|styles| {
            styles
                .track(|track| track.bg(transparent_black()))
                .thumb(|thumb| thumb.bg(Hsla::from(p.text_faint)).inset(px(2.0)))
                .thumb_hover(|thumb| thumb.bg(Hsla::from(p.text_muted)))
        })
}

fn heading(p: Palette, text: &'static str) -> gpui_kit::Div {
    div()
        .text_lg()
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .text_color(p.text_primary)
        .child(text)
}

fn para(p: Palette, text: String) -> gpui_kit::Div {
    div()
        .max_w(px(560.0))
        .text_sm()
        .text_color(p.text_muted)
        .child(text)
}

/// 一个按钮。`quiet` 是给侧栏用的那种：不描边，悬停才有底色。
fn button(
    p: Palette,
    id: &'static str,
    label: &'static str,
    quiet: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_shrink_0()
        .h(px(26.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .rounded(p.r_sm)
        .text_sm()
        .text_color(p.text_primary)
        .cursor_pointer()
        .map(|button| match quiet {
            true => button.hover(move |style| style.bg(p.button_hover_bg)),
            false => button
                .bg(p.button_bg)
                .border_1()
                .border_color(p.border)
                .hover(move |style| style.bg(p.button_hover_bg)),
        })
        .on_click(on_click)
        .child(label)
}

impl Page {
    /// 导航：中间的每一页一项，点一下切过去；再往下是主题和几个开关。
    fn nav(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let portal = self.shared.portal.clone();
        let mut list = div().flex().flex_col().gap(px(2.0)).p(px(8.0));
        for page in self.shared.pages.borrow().clone() {
            let shown = portal
                .group_of(Portal::panel_id(&page), cx)
                .and_then(|group| portal.active_panel(group, cx))
                == Some(Portal::panel_id(&page));
            let (title, name) = (page.read(cx).kind.title(), page.read(cx).kind.name());
            let on_click = cx.listener({
                let portal = portal.clone();
                move |_, _: &ClickEvent, window, cx| portal.select_panel(&page, window, cx)
            });
            list = list.child(
                div()
                    .id(ElementId::Name(format!("nav-{name}").into()))
                    .flex_shrink_0()
                    .h(px(28.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .rounded(p.r_sm)
                    .text_sm()
                    .cursor_pointer()
                    .map(|item| match shown {
                        true => item.bg(p.button_active_bg).text_color(p.text_primary),
                        false => item
                            .text_color(p.text_muted)
                            .hover(move |style| style.bg(p.button_hover_bg)),
                    })
                    .on_click(on_click)
                    .child(title),
            );
        }
        let dark = p.dark;
        let view = cx.entity();
        let colors = Rc::clone(&self.shared.colors);
        let on_theme = move |dark: bool, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                *colors.borrow_mut() = match dark {
                    true => dark_palette(),
                    false => light_palette(),
                };
                this.shared.portal.set_palette(this.shared.palette(), cx);
                apply_kit_theme(this.shared.palette(), cx);
                this.shared.note("换了主题", cx);
                cx.refresh_windows();
            });
        };
        list = list
            .child(div().h(px(12.0)))
            .child(segmented(
                p,
                "theme",
                vec![(true, "深色".into()), (false, "浅色".into())],
                Some(dark),
                on_theme,
            ))
            .child(div().h(px(12.0)))
            .child(button(p, "toggle-log", "收起 / 展开日志", true, {
                let portal = portal.clone();
                move |_, window, cx| portal.toggle_dock(DockPlacement::Bottom, window, cx)
            }))
            .child(button(p, "reset-layout", "恢复默认排布", true, {
                let shared = Rc::clone(&self.shared);
                move |_, window, cx| {
                    install(&shared, window, cx);
                    shared.note("排布恢复成默认的了", cx);
                }
            }));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(list)
            .into_any_element()
    }

    /// 调色板：每个字段一块色。
    fn palette_page(&self) -> AnyElement {
        let p = self.shared.palette();
        let colors = [
            ("app_bg", p.app_bg),
            ("sidebar_bg", p.sidebar_bg),
            ("panel_bg", p.panel_bg),
            ("row_bg", p.row_bg),
            ("field_bg", p.field_bg),
            ("border", p.border),
            ("border_strong", p.border_strong),
            ("text_primary", p.text_primary),
            ("text_muted", p.text_muted),
            ("text_faint", p.text_faint),
            ("accent_bg", p.accent_bg),
            ("accent_hover_bg", p.accent_hover_bg),
            ("accent_text", p.accent_text),
            ("button_bg", p.button_bg),
            ("button_hover_bg", p.button_hover_bg),
            ("button_active_bg", p.button_active_bg),
            ("ok", p.ok),
            ("warn", p.warn),
            ("danger", p.danger),
            ("ok_fill", p.ok_fill),
            ("danger_fill", p.danger_fill),
            ("stage_bg", p.stage_bg),
            ("scrim_bg", p.scrim_bg),
            ("toast_bg", p.toast_bg),
            ("hud_bg", p.hud_bg),
            ("hud_text", p.hud_text),
            ("log_bg", p.log_bg),
        ];
        let mut grid = div().flex().flex_wrap().gap(px(12.0));
        for (name, color) in colors {
            grid = grid.child(
                div()
                    .w(px(124.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .h(px(40.0))
                            .rounded(p.r_md)
                            .border_1()
                            .border_color(p.border_strong)
                            .bg(color)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(Palette::on_color(color))
                            .child("Aa"),
                    )
                    .child(div().text_sm().child(name))
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_muted)
                            .child(format_hex_color(color)),
                    ),
            );
        }
        let sizes = [
            ("r_sm", p.r_sm),
            ("r_md", p.r_md),
            ("r_lg", p.r_lg),
            ("gap_sm", p.gap_sm),
            ("gap_md", p.gap_md),
            ("gap_lg", p.gap_lg),
            ("page_pad", p.page_pad),
        ];
        sheet(p, "palette-scroll")
            .child(heading(p, "调色板"))
            .child(para(
                p,
                "构件不带自己的颜色，每次都从一份 Palette 取。左边导航里切深浅，整扇窗口跟着换。"
                    .into(),
            ))
            .child(grid)
            .child(heading(p, "尺寸"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(12.0))
                    .children(sizes.map(|(name, size)| {
                        div()
                            .text_sm()
                            .text_color(p.text_muted)
                            .child(format!("{name}  {}", f32::from(size)))
                    })),
            )
            .into_any_element()
    }

    /// 输入构件：一列各式各样的输入框。
    fn fields(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let x = edit(cx, |form, value: f32| form.x = value);
        let y = edit(cx, |form, value: f32| form.y = value);
        let rotation = edit(cx, |form, value: f32| form.rotation = value);
        let scale = edit(cx, |form, value: f32| form.scale = value);
        let name = edit(cx, |form, value: SharedString| form.name = value);
        let secret = edit(cx, |form, value: SharedString| form.secret = value);
        let align = edit(cx, |form, value: Align| form.align = value);
        let mode = edit(cx, |form, value: Mode| form.mode = value);
        let enabled = edit(cx, |form, value: bool| form.enabled = value);
        let color = edit(cx, |form, value: Rgba| form.color = value);
        let wheel = edit(cx, |form, value: [f32; 3]| form.rgb = value);
        let angle = edit(cx, |form, value: f32| form.rotation = value);
        let icons = edit(cx, |form, value: Align| form.align = value);
        let form = self.form.clone();
        sheet(p, "fields-scroll")
            .child(heading(p, "输入构件"))
            .child(para(
                p,
                "值存在页面自己这里；构件不存值，改了就报出新值。数值框、颜色框不带名称列，放进表单行里；滑杆、文字框、下拉、开关自带名称列。".into(),
            ))
            .child(
                div()
                    .w(px(420.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(field_row(
                        p,
                        "位置".into(),
                        // 数值框自己不定宽度，外面给它一个。
                        div().flex().flex_row().gap(px(FIELD_GAP))
                            .child(div().w(px(104.0)).child(number_field(
                                p,
                                "f-x",
                                "X",
                                form.x,
                                -960.0,
                                1920.0,
                                1.0,
                                Some("px".into()),
                                x,
                            )))
                            .child(div().w(px(104.0)).child(number_field(
                                p,
                                "f-y",
                                "Y",
                                form.y,
                                -540.0,
                                1080.0,
                                1.0,
                                Some("px".into()),
                                y,
                            )))
                            .into_any_element(),
                    ))
                    .child(field_row(
                        p,
                        "旋转".into(),
                        div()
                            .w(px(112.0))
                            .child(
                                number_field(
                                    p,
                                    "f-rot",
                                    "角度",
                                    form.rotation,
                                    0.0,
                                    360.0,
                                    1.0,
                                    Some("°".into()),
                                    rotation,
                                )
                                .wraps()
                                .default_value(0.0),
                            )
                            .into_any_element(),
                    ))
                    .child(field_row(
                        p,
                        "颜色".into(),
                        color_field(p, "f-color", form.color, color)
                            .picker([
                                rgb(0xffffff),
                                rgb(0x2c70e6),
                                rgb(0x22c55e),
                                rgb(0xf59e0b),
                                rgb(0xef4444),
                                rgb(0x111318),
                            ])
                            .into_any_element(),
                    ))
                    .child(slider_field(
                        p,
                        "f-scale",
                        "缩放",
                        form.scale,
                        0.0,
                        4.0,
                        0.1,
                        Some("×".into()),
                        scale,
                    ))
                    .child(text_field(
                        p,
                        "f-name",
                        "名称",
                        "给这一层起个名字",
                        form.name.clone(),
                        name,
                    ))
                    .child(secret_field(
                        p,
                        "f-secret",
                        "密钥",
                        "粘贴进来不会显示明文",
                        form.secret.clone(),
                        secret,
                    ))
                    .child(select_field(
                        p,
                        "f-mode",
                        "模式",
                        vec![
                            (Mode::Fit, "适应".into()),
                            (Mode::Fill, "填满".into()),
                            (Mode::Restore, "还原".into()),
                        ],
                        Some(form.mode),
                        mode,
                    ))
                    .child(field_row(
                        p,
                        "对齐".into(),
                        segmented(
                            p,
                            "f-align",
                            vec![
                                (Align::Left, "左".into()),
                                (Align::Center, "中".into()),
                                (Align::Right, "右".into()),
                            ],
                            Some(form.align),
                            align,
                        )
                        .into_any_element(),
                    ))
                    .child(field_row(
                        p,
                        "角度".into(),
                        // 小表盘拖着转；数值框照常能左右拖、点一下打字。
                        angle_field(p, "f-angle", form.rotation, angle).into_any_element(),
                    ))
                    .child(field_row(
                        p,
                        "图标".into(),
                        icon_choice(
                            p,
                            "f-icons",
                            vec![
                                (Align::Left, "icons/align-left.svg".into(), "左对齐".into()),
                                (Align::Center, "icons/align-center.svg".into(), "居中".into()),
                                (Align::Right, "icons/align-right.svg".into(), "右对齐".into()),
                            ],
                            Some(form.align),
                            icons,
                        )
                        .into_any_element(),
                    ))
                    .child(toggle_field(p, "启用", form.enabled, enabled))
                    .child(field_row(
                        p,
                        "色盘".into(),
                        color_wheel(p, "f-wheel", form.rgb)
                            .on_change(wheel)
                            .into_any_element(),
                    )),
            )
            .into_any_element()
    }

    /// 属性面板：左边一块能点的，样式能换；右边四套样式并排，画的是同一份内容。
    fn props(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let form = self.form.clone();
        let on_look = edit(cx, |form, value: Look| form.look = value);
        let on_query = edit(cx, |form, value: SharedString| form.query = value);
        let main = self.inspector(
            cx,
            "main",
            form.look.style(),
            Some(PropertyHeader::new(p, "矩形").subtitle("位图图层 · 640 × 480")),
            Some(PropertySearch::new(
                p,
                form.look.style(),
                "main-search",
                form.query.clone(),
                on_query,
            )),
        );
        let minis: Vec<AnyElement> = Look::ALL
            .into_iter()
            .map(|look| {
                let style = look.style();
                div()
                    .flex_1()
                    .min_w(px(300.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_xs()
                            .text_color(p.text_faint)
                            .child(format!("PropertyStyle::{}()", look.key())),
                    )
                    .child(
                        div()
                            .h(px(238.0))
                            .rounded(p.r_md)
                            .border_1()
                            .border_color(p.border)
                            .overflow_hidden()
                            .child(self.inspector(cx, look.key(), style, None, None)),
                    )
                    .into_any_element()
            })
            .collect();
        sheet(p, "props-scroll")
            .child(heading(p, "属性面板"))
            .child(para(
                p,
                "一块 PropertyPanel：顶上是选中对象的标题和搜索框，下面一节一节可折叠的分节。样式（PropertyStyle）定形状——分节标题铺不铺横带、是不是卡片，名称在控件旁边还是上面，行距留白。左边这块能换样式，右边四块是四套现成的。".into(),
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .child(segmented(
                        p,
                        "props-look",
                        Look::ALL
                            .into_iter()
                            .map(|look| (look, SharedString::from(look.name())))
                            .collect(),
                        Some(form.look),
                        on_look,
                    ))
                    .child(button(p, "props-expand", "全部展开", false, cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            this.sections.expand_all();
                            cx.notify();
                        },
                    )))
                    .child(button(p, "props-selected", "选中 / 取消选中", false, cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            this.form.selected = !this.form.selected;
                            cx.notify();
                        },
                    ))),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(12.0))
                    .items_start()
                    .child(
                        div()
                            .w(px(340.0))
                            .h(px(500.0))
                            .flex_shrink_0()
                            .rounded(p.r_md)
                            .border_1()
                            .border_color(p.border)
                            .overflow_hidden()
                            .child(main),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(612.0))
                            .h(px(500.0))
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(12.0))
                            .children(minis),
                    ),
            )
            .into_any_element()
    }

    /// 一块属性面板，画的是页面这份表单。`header`、`search` 给了就摆在顶上；
    /// 没选中图层的时候只画一块空状态。
    fn inspector(
        &mut self,
        cx: &mut Context<Self>,
        key: &'static str,
        style: PropertyStyle,
        header: Option<PropertyHeader>,
        search: Option<PropertySearch>,
    ) -> AnyElement {
        let p = self.shared.palette();
        let form = self.form.clone();
        let query = PropertyFilter::new(&form.query);
        let id = |suffix: &str| ElementId::Name(format!("{key}-{suffix}").into());
        let x = edit(cx, |form, value: f32| form.x = value);
        let y = edit(cx, |form, value: f32| form.y = value);
        let rotation = edit(cx, |form, value: f32| form.rotation = value);
        let scale = edit(cx, |form, value: f32| form.scale = value);
        let name = edit(cx, |form, value: SharedString| form.name = value);
        let mode = edit(cx, |form, value: Mode| form.mode = value);
        let align = edit(cx, |form, value: Align| form.align = value);
        let enabled = edit(cx, |form, value: bool| form.enabled = value);
        let color = edit(cx, |form, value: Rgba| form.color = value);
        let opacity = edit(cx, |form, value: f32| form.opacity = value);
        if !form.selected {
            return PropertyEmpty::new(p, "没有选中的图层")
                .icon(IconName::Frame.path())
                .hint("在画布上点一个图层，它的属性就出现在这里")
                .into_any_element();
        }
        let mut panel = PropertyPanel::new(p, style, id("panel"));
        if let Some(header) = header {
            panel = panel.header(header.tool(
                "help",
                IconName::Info.path(),
                "这一页的属性说明",
                note(cx, "点了标题上的说明按钮"),
            ));
        }
        if let Some(search) = search {
            panel = panel.search(search);
        }
        panel
            .section(
                id("sec-transform"),
                "变换",
                self.sections.is_open("transform"),
                toggle_section(cx, "transform"),
            )
            .badge("3")
            .filter(query.clone())
            .tool(
                IconName::RotateCw.path(),
                "把这一节恢复默认",
                note(cx, "点了「变换」的重置按钮"),
            )
            .row(
                "位置",
                property_group(
                    p,
                    [
                        number_field(p, id("x"), "X", form.x, -960.0, 1920.0, 1.0, None, x)
                            .bare()
                            .axis('X'),
                        number_field(p, id("y"), "Y", form.y, -540.0, 1080.0, 1.0, None, y)
                            .bare()
                            .axis('Y'),
                    ],
                ),
            )
            .row("旋转", angle_field(p, id("rot"), form.rotation, rotation))
            .reset(form.rotation != 0.0, set(cx, |form| form.rotation = 0.0))
            .hint("拖着左边的小表盘转，Shift 吸到 15 度；也能左右拖数值，点一下打字")
            .row(
                "缩放",
                slider_field(
                    p,
                    id("scale"),
                    "缩放",
                    form.scale,
                    0.0,
                    4.0,
                    0.1,
                    Some("×".into()),
                    scale,
                )
                .bare(),
            )
            .section(
                id("sec-style"),
                "外观",
                self.sections.is_open("style"),
                toggle_section(cx, "style"),
            )
            .filter(query.clone())
            .row(
                "填充",
                color_field(p, id("color"), form.color, color).picker([
                    rgb(0xffffff),
                    rgb(0xf3f5f8),
                    rgb(0x9aa4b4),
                    rgb(0x2c70e6),
                    rgb(0x22c55e),
                    rgb(0xf59e0b),
                    rgb(0xef4444),
                    rgb(0x111318),
                ]),
            )
            .row(
                "不透明度",
                number_field(
                    p,
                    id("opacity"),
                    "",
                    form.opacity,
                    0.0,
                    100.0,
                    1.0,
                    Some("%".into()),
                    opacity,
                ),
            )
            .reset(form.opacity != 100.0, set(cx, |form| form.opacity = 100.0))
            .row(
                "可见",
                property_switch(p, id("visible"), form.enabled, enabled),
            )
            .row(
                "锁定",
                property_check(
                    id("locked"),
                    form.locked,
                    edit(cx, |form, value: bool| form.locked = value),
                ),
            )
            .hint("锁住的图层在画布上点不到")
            .section(
                id("sec-content"),
                "内容",
                self.sections.is_open("content"),
                toggle_section(cx, "content"),
            )
            .filter(query.clone())
            .row(
                "名称",
                text_field(
                    p,
                    id("name"),
                    "名称",
                    "给这一层起个名字",
                    form.name.clone(),
                    name,
                )
                .bare(),
            )
            .row(
                "模式",
                select_field(
                    p,
                    id("mode"),
                    "模式",
                    vec![
                        (Mode::Fit, "适应".into()),
                        (Mode::Fill, "填满".into()),
                        (Mode::Restore, "还原".into()),
                    ],
                    Some(form.mode),
                    mode,
                )
                .bare(),
            )
            .row(
                "对齐",
                icon_choice(
                    p,
                    id("align"),
                    vec![
                        (Align::Left, "icons/align-left.svg".into(), "左对齐".into()),
                        (
                            Align::Center,
                            "icons/align-center.svg".into(),
                            "居中".into(),
                        ),
                        (
                            Align::Right,
                            "icons/align-right.svg".into(),
                            "右对齐".into(),
                        ),
                    ],
                    Some(form.align),
                    align,
                ),
            )
            .section(
                id("sec-blend"),
                "混合选项",
                self.sections.is_open("blend"),
                toggle_section(cx, "blend"),
            )
            .nested()
            .filter(query)
            .row(
                "混合",
                segmented(
                    p,
                    id("blend-mode"),
                    vec![
                        (0, "正常".into()),
                        (1, "正片叠底".into()),
                        (2, "滤色".into()),
                    ],
                    Some(0),
                    edit(cx, |_, _: i32| {}),
                ),
            )
            .into_any_element()
    }
}

/// 浮出去之后画在自己窗口里的内容。
struct FloatSheet {
    colors: Rc<RefCell<Palette>>,
    x: f32,
    y: f32,
}

impl FloatSheet {
    fn new(colors: Rc<RefCell<Palette>>, _cx: &mut Context<Self>) -> Self {
        Self {
            colors,
            x: 40.0,
            y: 40.0,
        }
    }
}

impl Render for FloatSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *self.colors.borrow();
        let (x, y) = (self.x, self.y);
        let view = cx.entity();
        let set_x = {
            let view = view.clone();
            move |value: f32, _: &mut Window, cx: &mut App| {
                view.update(cx, |this, cx| {
                    this.x = value;
                    cx.notify();
                })
            }
        };
        let set_y = move |value: f32, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.y = value;
                cx.notify();
            })
        };
        div()
            .size_full()
            .bg(p.panel_bg)
            .text_color(p.text_primary)
            .child(property_panel("float-sheet").child(property_row(
                p,
                "位置",
                property_pair(
                    number_field(
                        p,
                        "sheet-x",
                        "X",
                        x,
                        -960.0,
                        1920.0,
                        1.0,
                        Some("px".into()),
                        set_x,
                    ),
                    number_field(
                        p,
                        "sheet-y",
                        "Y",
                        y,
                        -540.0,
                        1080.0,
                        1.0,
                        Some("px".into()),
                        set_y,
                    ),
                    None,
                ),
            )))
    }
}

impl Page {
    /// 可浮出的面板：一块检查器内容，浮出去画在自己的窗口里，同一时刻只画在一处。
    fn floating_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let floating = self.floating.is_open(cx);
        let form = self.form.clone();
        let x = edit(cx, |form, value: f32| form.x = value);
        let y = edit(cx, |form, value: f32| form.y = value);

        let mut block = div()
            .w(px(360.0))
            .flex()
            .flex_col()
            .rounded(p.r_lg)
            .border_1()
            .border_color(p.border)
            .bg(p.panel_bg)
            .overflow_hidden()
            .child(
                div()
                    .h(px(36.0))
                    .pl(px(10.0))
                    .pr(px(6.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .bg(p.row_bg)
                    .child(div().text_sm().child("检查器"))
                    .child(match floating {
                        true => button(p, "float-dock", "收回", false, {
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                let _ = this.floating.dock(cx);
                            })
                        })
                        .into_any_element(),
                        false => button(p, "float-out", "浮出", false, {
                            cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.float_out(window, cx)
                            })
                        })
                        .into_any_element(),
                    }),
            );
        block = block.child(match floating {
            true => div()
                .h(px(96.0))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(p.text_faint)
                .border_1()
                .border_dashed()
                .border_color(p.border_strong)
                .child("内容浮出去了，关掉那个窗口它就回来")
                .into_any_element(),
            false => property_panel("float-inline")
                .child(property_row(
                    p,
                    "位置",
                    property_pair(
                        number_field(
                            p,
                            "i-x",
                            "X",
                            form.x,
                            -960.0,
                            1920.0,
                            1.0,
                            Some("px".into()),
                            x,
                        ),
                        number_field(
                            p,
                            "i-y",
                            "Y",
                            form.y,
                            -540.0,
                            1080.0,
                            1.0,
                            Some("px".into()),
                            y,
                        ),
                        None,
                    ),
                ))
                .into_any_element(),
        });

        sheet(p, "floating-scroll")
            .child(heading(p, "可浮出的面板"))
            .child(para(
                p,
                "一块内容平时画在主窗口里。点「浮出」，它搬到贴着主窗口的一扇自己的窗口里，同一时刻只画在一处；关掉那扇窗口，或者点「收回」，它就回来。窗口摆哪儿由 place_floating 算：放不下先收窄，再换到另一边。".into(),
            ))
            .child(block)
            .into_any_element()
    }

    fn float_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shared = Rc::clone(&self.shared);
        let colors = Rc::clone(&self.shared.colors);
        let opened = window.window_bounds();
        self.floating.float(
            Some(opened),
            None,
            FloatingWindow {
                title: "浮出的检查器".into(),
                size: (320.0, 140.0),
                min_size: (260.0, 120.0),
                narrowest: 260.0,
            },
            cx,
            FloatingContent {
                view: Box::new(move |cx| FloatSheet::new(Rc::clone(&colors), cx)),
                on_event: Box::new(move |event, cx| {
                    let line = match &event {
                        FloatingEvent::Opened => "面板浮出去了",
                        FloatingEvent::Closed => "面板回来了",
                        FloatingEvent::Failed(err) => {
                            shared.note(format!("面板浮不出去：{err}"), cx);
                            return;
                        }
                    };
                    shared.note(line, cx);
                }),
            },
        );
    }

    /// 页签组：几种内置的样式和自己写的一块，摆在一起比；底下是页签行在内容框四周的摆法。
    fn tabset_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let label = |name: &'static str, note: &'static str| {
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap(px(8.0))
                .text_sm()
                .text_color(p.text_primary)
                .child(name)
                .child(div().text_color(p.text_muted).child(note))
        };
        // 当前页用的是面板底色，后面垫一块更深的底才看得出它压在色带上面。
        let stage = |set: TabSet| {
            div()
                .size_full()
                .flex()
                .flex_col()
                .p(px(8.0))
                .bg(p.app_bg)
                .rounded(p.r_md)
                .child(set)
        };
        let block = |name: &'static str, note: &'static str, height: f32, set: AnyElement| {
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(label(name, note))
                .child(div().flex().flex_col().h(px(height)).child(set))
        };
        let side = |width: f32, name: &'static str, note: &'static str, set: AnyElement| {
            div()
                .w(px(width))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(label(name, note))
                .child(div().flex().flex_col().h(px(160.0)).child(set))
        };

        let view = cx.entity();
        let shared = Rc::clone(&self.shared);
        let marker = self
            .tabset(cx, 5, "tabset-marker", Marker, TabPlacement::Top)
            .even()
            .leading(button(p, "tabset-add", "＋", true, {
                let view = view.clone();
                move |_, _, cx| view.update(cx, |this, cx| this.add_tab(5, cx))
            }))
            .trailing(button(p, "tabset-more", "···", true, {
                let shared = Rc::clone(&shared);
                move |_, _, cx| shared.note("点了页签行尾的按钮", cx)
            }));

        sheet(p, "tabset-scroll")
            .child(heading(p, "页签组"))
            .child(para(
                p,
                "选中的页记在页面自己这里，构件只报出点击和关闭；样子交给 TabStyle。".into(),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap(px(20.0))
                            .child(block(
                                "TabVariant::Underline",
                                "当前页底下一条会滑动的线",
                                86.0,
                                self.tabset(cx, 0, "tabset-underline", TabVariant::Underline, TabPlacement::Top).into_any_element(),
                            ))
                            .child(block(
                                "TabVariant::Raised",
                                "当前页压在上层，底部内凹的弧盖住邻页",
                                96.0,
                                stage(self.tabset(cx, 4, "tabset-raised", TabVariant::Raised, TabPlacement::Top)).into_any_element(),
                            )),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap(px(20.0))
                            .child(block(
                                "TabVariant::Pill",
                                "当前页是一枚会滑动的药丸",
                                86.0,
                                self.tabset(cx, 1, "tabset-pill", TabVariant::Pill, TabPlacement::Top).into_any_element(),
                            ))
                            .child(block(
                                "TabVariant::Tint",
                                "当前页是着了主题色的色块",
                                86.0,
                                self.tabset(cx, 2, "tabset-tint", TabVariant::Tint, TabPlacement::Top).into_any_element(),
                            )),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap(px(20.0))
                            .child(block(
                                "TabVariant::Card",
                                "当前页和内容框连成一体",
                                86.0,
                                self.tabset(cx, 3, "tabset-card", TabVariant::Card, TabPlacement::Top).into_any_element(),
                            ))
                            .child(block(
                                "自己写的样式",
                                "实现 TabStyle 就行：方角、当前页左边一道竖线",
                                86.0,
                                marker.into_any_element(),
                            )),
                    ),
            )
            .child(para(
                p,
                "页签行可以放在内容框的四周（placement）；在下、在右是在上、在左的镜像：".into(),
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(side(
                        300.0,
                        "在左",
                        "TabPlacement::Left",
                        stage(self.tabset(cx, 6, "tabset-left", TabVariant::Raised, TabPlacement::Left)).into_any_element(),
                    ))
                    .child(side(
                        300.0,
                        "在下",
                        "TabPlacement::Bottom",
                        self.tabset(cx, 7, "tabset-bottom", TabVariant::Card, TabPlacement::Bottom).into_any_element(),
                    ))
                    .child(side(
                        300.0,
                        "在右",
                        "TabPlacement::Right",
                        self.tabset(cx, 8, "tabset-right", TabVariant::Tint, TabPlacement::Right).into_any_element(),
                    )),
            )
            .child(para(
                p,
                "· 点页签切换，选中标记会滑过去；点 × 或者按鼠标中键关掉一页，每一块都跟着少一页。\n· 页签多了顺着滚动，换了页自动滚进视野；Tab 进页签行，箭头键移动，回车选中。".into(),
            ))
            .into_any_element()
    }

    /// 页签组那一页上的一块：和别的块共用同一份页签，各自记着选中的是第几页。
    fn tabset<S: TabStyle + 'static>(
        &self,
        cx: &mut Context<Self>,
        block: usize,
        id: &'static str,
        style: S,
        placement: TabPlacement,
    ) -> TabSet {
        let p = self.shared.palette();
        let view = cx.entity();
        let on_change = move |ix: usize, _: &mut gpui_kit::Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.picked[block] = ix;
                cx.notify();
            })
        };
        let view = cx.entity();
        let on_close = move |ix: usize, _: &mut gpui_kit::Window, cx: &mut App| {
            view.update(cx, |this, cx| this.close_tab(ix, cx))
        };
        let items = self
            .tabs
            .iter()
            .cloned()
            .map(|tab| {
                let mut item = TabItem::new(tab.label).closable();
                if let Some(icon) = tab.icon {
                    item = item.icon(icon);
                }
                if let Some(badge) = tab.badge {
                    item = item.badge(badge);
                }
                if tab.disabled {
                    item = item.disabled();
                }
                item
            })
            .collect();
        TabSet::new(p, id, items)
            .selected(self.picked[block])
            .style(style)
            .placement(placement)
            .fill()
            .on_change(on_change)
            .on_close(on_close)
            .content(move |ix, _, _| {
                div()
                    .size_full()
                    .p(px(12.0))
                    .text_sm()
                    .text_color(p.text_muted)
                    .child(format!("第 {ix} 页"))
                    .into_any_element()
            })
    }

    /// portal 自己：讲讲怎么用，再给几个按钮用代码改排布。
    fn portal_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let portal = self.shared.portal.clone();
        let state = describe(&portal, cx);

        let add_notes = |to: PortalTarget, count: u32| {
            cx.listener(move |this, _: &ClickEvent, window, cx| {
                let n = add_notes(&this.shared, &to, count, window, cx);
                this.shared.note(
                    format!("往 {to:?} 加了 {count} 块面板，最后一块是第 {n} 块"),
                    cx,
                );
            })
        };
        let view = cx.entity();
        let on_style = move |variant: TabVariant, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                *this.shared.tab_style.borrow_mut() = variant;
                let mut options = this.shared.portal.options();
                options.tab_style = Rc::new(variant);
                this.shared.portal.set_options(options, cx);
                this.shared.note("换了 portal 页签行的样式", cx);
                cx.notify();
            })
        };

        sheet(p, "portal-scroll")
            .child(heading(p, "portal"))
            .child(para(
                p,
                "一块可以自由划分的区域。面板装在页签组里，页签组和分割任意嵌套。这扇窗口就是一块：左边导航、中间这几页、底下的日志。".into(),
            ))
            .child(para(
                p,
                "· 拖页签到另一组的内容上，并进去；拖到内容区的四边，在那一侧新开一组。\n· 拖页签行后面的空处，接在那一组的最后。\n· 拖分割条调大小，拖停靠区的边调它的宽窄。\n· 页签行尾的按钮放大这一组、关掉当前页。".into(),
            ))
            .child(para(p, "排布用代码写：PortalLayout::row() / column() / tabs() 任意嵌套，child_sized 固定大小，key 起名字；之后用 PortalTarget 往 region、group 或 beside 落。".into()))
            .child(para(
                p,
                "· 页签多了放不下时先收缩、标题截断，再放不下就顺着滚，鼠标滚轮左右滚；换了页，当前页自己滚进视野。".into(),
            ))
            .child(para(
                p,
                "· 页签行的样子和页签组共用一套 TabStyle：PortalOptions 里的 tab_style 传内置的 TabVariant，或者自己写的样式。默认是 Raised。".into(),
            ))
            .child(para(
                p,
                "· 面板能浮出去：拖着页签出了窗口，或者点页签行尾的浮出按钮，它画进自己的一扇窗口，标题行的样子跟着页签行走；关掉那扇窗口、点它行尾的收回按钮，它回到原来那一页。单独一组的面板回来时还在原来那一格、那么宽。\n· 浮着的时候存盘，它写在原来的页签组里，下次启动排在原处。".into(),
            ))
            .child(div().text_sm().text_color(p.text_muted).child(state))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().text_sm().text_color(p.text_muted).child("页签行的样式"))
                    .child(segmented(
                        p,
                        "portal-tab-style",
                        vec![
                            (TabVariant::Underline, "Underline".into()),
                            (TabVariant::Pill, "Pill".into()),
                            (TabVariant::Tint, "Tint".into()),
                            (TabVariant::Card, "Card".into()),
                            (TabVariant::Raised, "Raised".into()),
                        ],
                        Some(*self.shared.tab_style.borrow()),
                        on_style,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(button(p, "p-to-nav", "往导航那组加一页", false, {
                        let add = add_notes(PortalTarget::group("nav"), 1);
                        move |event, window, cx| add(event, window, cx)
                    }))
                    .child(button(p, "p-crowd", "往导航那组加十页", false, {
                        let add = add_notes(PortalTarget::group("nav"), 10);
                        move |event, window, cx| add(event, window, cx)
                    }))
                    .child(button(p, "p-beside", "在页面组右边新开一组", false, {
                        let add = add_notes(PortalTarget::beside("pages", Placement::Right).sized(240.0), 1);
                        move |event, window, cx| add(event, window, cx)
                    }))
                    .child(button(p, "p-to-bottom", "放进底下的停靠区", false, {
                        let add = add_notes(PortalTarget::region(DockPlacement::Bottom), 1);
                        move |event, window, cx| add(event, window, cx)
                    }))
                    .child(button(p, "p-toggle-left", "收起 / 展开左边停靠区", false, {
                        let portal = portal.clone();
                        move |_, window, cx| {
                            let open = portal.dock(DockPlacement::Left, cx).is_none_or(|dock| !dock.open);
                            portal.set_dock_open(DockPlacement::Left, open, window, cx);
                        }
                    }))
                    .child(button(p, "p-lock", "锁住 / 解锁", false, {
                        let portal = portal.clone();
                        move |_, window, cx| {
                            let locked = !portal.is_locked(cx);
                            portal.set_locked(locked, window, cx);
                        }
                    }))
                    .child(button(p, "p-float", "把「字段」那页浮出去", false, {
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.set_floating(Kind::Fields, true, window, cx);
                        })
                    }))
                    .child(button(p, "p-dock", "把它收回来", false, {
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.set_floating(Kind::Fields, false, window, cx);
                        })
                    })),
            )
            .into_any_element()
    }
}

/// 往 `to` 加 `count` 块新面板，最后加的那块成为当前页。返回最后一块的编号。
fn add_notes(
    shared: &Rc<Shared>,
    to: &PortalTarget,
    count: u32,
    window: &mut Window,
    cx: &mut App,
) -> u32 {
    let mut n = 0;
    for _ in 0..count {
        n = {
            let mut notes = shared.notes.borrow_mut();
            *notes += 1;
            *notes
        };
        let page = cx.new(|cx| Page::new(Kind::Note(n), Rc::clone(shared), cx));
        shared.portal.add_panel(page, to.clone(), window, cx);
    }
    n
}

/// 现在的排布，写成一行。
fn describe(portal: &Portal, cx: &App) -> String {
    let docks = [DockPlacement::Left, DockPlacement::Bottom]
        .into_iter()
        .filter_map(|placement| {
            let dock = portal.dock(placement, cx)?;
            Some(format!(
                "{}{} {}px",
                match placement {
                    DockPlacement::Left => "左边",
                    _ => "底下",
                },
                match dock.open {
                    true => "开着",
                    false => "收着",
                },
                dock.size
            ))
        })
        .collect::<Vec<_>>()
        .join("，");
    format!(
        "现在的排布：中间 {} 页，{}。",
        portal.panels(DockPlacement::Center, cx).len(),
        docks
    )
}

/// 默认排布：左边导航，中间每种组件各一页，底下一条收着的日志。
fn install(shared: &Shared, window: &mut Window, cx: &mut App) {
    let (Some(nav), Some(log_page)) = (
        shared.nav.borrow().clone(),
        shared.log_page.borrow().clone(),
    ) else {
        return;
    };
    shared.portal.set_dock(
        DockPlacement::Left,
        PortalDock::new(PortalLayout::tabs().key("nav").panel(nav)).size(208.0),
        window,
        cx,
    );
    shared.portal.set_center(
        PortalLayout::tabs()
            .key("pages")
            .panels(shared.pages.borrow().clone()),
        window,
        cx,
    );
    shared.portal.set_dock(
        DockPlacement::Bottom,
        PortalDock::new(PortalLayout::tabs().panel(log_page))
            .size(150.0)
            .collapsed(),
        window,
        cx,
    );
}

/// 整扇窗口的根视图：里面就一块 portal。
/// 示范排布：中间左右分栏、右边再上下分，左右和底下各一条停靠区，看得出分割和停靠区长什么样。
/// 每一格都放得下里面的内容，没有裁切的。
fn install_split(shared: &Shared, window: &mut Window, cx: &mut App) {
    let (Some(nav), Some(log_page)) = (
        shared.nav.borrow().clone(),
        shared.log_page.borrow().clone(),
    ) else {
        return;
    };
    let pages = shared.pages.borrow().clone();
    let page = |ix: usize| pages.get(ix).cloned();
    let (Some(palette), Some(fields), Some(props), Some(floating), Some(portal)) =
        (page(0), page(1), page(2), page(3), page(4))
    else {
        return;
    };
    shared.portal.set_dock(
        DockPlacement::Left,
        PortalDock::new(PortalLayout::tabs().key("nav").panel(nav)).size(208.0),
        window,
        cx,
    );
    shared.portal.set_center(
        PortalLayout::row()
            .child_sized(PortalLayout::tabs().key("pages").panel(fields), 460.0)
            .child(
                PortalLayout::column()
                    .child_sized(
                        PortalLayout::tabs().key("side").panel(props).panel(palette),
                        380.0,
                    )
                    .child(floating),
            ),
        window,
        cx,
    );
    shared.portal.set_dock(
        DockPlacement::Right,
        PortalDock::new(PortalLayout::tabs().panel(portal)).size(250.0),
        window,
        cx,
    );
    shared.portal.set_dock(
        DockPlacement::Bottom,
        PortalDock::new(PortalLayout::tabs().panel(log_page)).size(110.0),
        window,
        cx,
    );
}

struct Gallery {
    shared: Rc<Shared>,
    _subscriptions: Vec<Subscription>,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let light = args.iter().any(|arg| arg == "light");
        let colors = Rc::new(RefCell::new(match light {
            true => light_palette(),
            false => dark_palette(),
        }));
        // 借来的输入框、开关跟着 gpui-kit 的主题走，先让主题和调色板对上。
        apply_kit_theme(*colors.borrow(), cx);
        let portal = Portal::new("gallery", *colors.borrow(), window, cx);
        let log = cx.new(|_| Log {
            lines: Vec::new(),
            colors: Rc::clone(&colors),
            scroll: ScrollHandle::new(),
        });
        let shared = Rc::new(Shared {
            colors,
            portal: portal.clone(),
            log,
            nav: RefCell::new(None),
            log_page: RefCell::new(None),
            pages: RefCell::new(Vec::new()),
            notes: RefCell::new(0),
            tab_style: RefCell::new(TabVariant::Raised),
        });
        *shared.nav.borrow_mut() = Some(cx.new(|cx| Page::new(Kind::Nav, Rc::clone(&shared), cx)));
        *shared.log_page.borrow_mut() =
            Some(cx.new(|cx| Page::new(Kind::Log, Rc::clone(&shared), cx)));
        let kinds = [
            Kind::Palette,
            Kind::Fields,
            Kind::Props,
            Kind::Floating,
            Kind::Portal,
            Kind::Tabset,
        ];
        *shared.pages.borrow_mut() = kinds
            .iter()
            .map(|kind| cx.new(|cx| Page::new(*kind, Rc::clone(&shared), cx)))
            .collect();
        install(&shared, window, cx);
        if args.iter().any(|arg| arg == "split") {
            install_split(&shared, window, cx);
        }
        // `just gallery float portal`：一打开就把「字段」那页浮出去，看那扇窗口长什么样。
        if args.iter().any(|arg| arg == "float") {
            let page = shared.pages.borrow()[1].clone();
            shared.portal.float_panel(&page, window, cx);
        }
        // `just gallery crowded`：一打开就塞满页签，看页签多了怎么滚。
        if args.iter().any(|arg| arg == "crowded") {
            for (to, count) in [
                (PortalTarget::group("nav"), 10),
                (PortalTarget::group("pages"), 6),
            ] {
                add_notes(&shared, &to, count, window, cx);
            }
        }
        // 命令行的参数里有页名，就一打开停在那一页；`just gallery tabset light` 也认得。
        if let Some(page) = shared
            .pages
            .borrow()
            .iter()
            .find(|page| args.iter().any(|arg| arg == page.read(cx).kind.name()))
            .cloned()
        {
            shared.portal.select_panel(&page, window, cx);
        }
        let subscription = portal.on_layout_changed(cx, {
            let shared = Rc::clone(&shared);
            move |portal, cx| shared.note(describe(&portal, cx), cx)
        });
        shared.note(
            "gallery 开起来了。拖页签、拖分割条试试，每次改动都记在这儿。",
            cx,
        );
        Self {
            shared,
            _subscriptions: vec![subscription],
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(self.shared.palette().app_bg)
            .child(self.shared.portal.view())
    }
}

/// 示例自己带的几个图标（对齐），其余的还用 gpui-kit 自带的那套：
/// 应用带自己的 svg 也是这么接。
struct GalleryAssets;

impl gpui_kit::AssetSource for GalleryAssets {
    fn load(
        &self,
        path: &str,
    ) -> Result<Option<std::borrow::Cow<'static, [u8]>>, gpui_kit::private::anyhow::Error> {
        Ok(match path {
            "icons/align-left.svg" => Some(std::borrow::Cow::Borrowed(
                &b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><line x1=\"21\" x2=\"3\" y1=\"6\" y2=\"6\"/><line x1=\"15\" x2=\"3\" y1=\"12\" y2=\"12\"/><line x1=\"17\" x2=\"3\" y1=\"18\" y2=\"18\"/></svg>"[..],
            )),
            "icons/align-center.svg" => Some(std::borrow::Cow::Borrowed(
                &b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><line x1=\"21\" x2=\"3\" y1=\"6\" y2=\"6\"/><line x1=\"17\" x2=\"7\" y1=\"12\" y2=\"12\"/><line x1=\"19\" x2=\"5\" y1=\"18\" y2=\"18\"/></svg>"[..],
            )),
            "icons/align-right.svg" => Some(std::borrow::Cow::Borrowed(
                &b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><line x1=\"21\" x2=\"3\" y1=\"6\" y2=\"6\"/><line x1=\"21\" x2=\"9\" y1=\"12\" y2=\"12\"/><line x1=\"21\" x2=\"7\" y1=\"18\" y2=\"18\"/></svg>"[..],
            )),
            _ => gpui_kit::assets::AllAssets.load(path)?,
        })
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>, gpui_kit::private::anyhow::Error> {
        gpui_kit::assets::AllAssets.list(path)
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(GalleryAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            // macOS 上关掉窗口默认还留在 Dock 里；示例就一扇窗，关了就退。
            cx.set_quit_mode(gpui_kit::QuitMode::LastWindowClosed);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(120.0), px(80.0)),
                    size: size(px(1280.0), px(800.0)),
                })),
                titlebar: Some(TitlebarOptions {
                    title: Some("anycms-gpui gallery".into()),
                    ..Default::default()
                }),
                window_min_size: Some(size(px(880.0), px(560.0))),
                ..Default::default()
            };
            if let Err(err) = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Gallery::new(window, cx))
            }) {
                tracing::error!("gallery 的窗口打不开：{err}");
            }
        });
}
