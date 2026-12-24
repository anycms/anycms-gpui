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
    BarAnchor, BarStyle, DockPlacement, FIELD_GAP, FilterBar, FloatablePanel, FloatingContent,
    FloatingEvent, FloatingTitlebar, FloatingWindow, FormFooter, FrameStyle, HudBar, HudCard,
    HudPill, HudStyle, LoadState, LogConsole, LogLine, PageHeader, Palette, Portal, PortalDock,
    PortalLayout, PortalPanel, PortalTarget, PropertyEmpty, PropertyFilter, PropertyHeader,
    PropertyPanel, PropertySearch, PropertySections, PropertyStyle, RecordEmpty, RecordTable,
    Scrim, Severity, Stage, StateView, StatusTag, TabItem, TabLook, TabPlacement, TabSet, TabStyle,
    TabVariant, angle_field, apply_kit_theme, color_field, color_wheel, field_row,
    format_hex_color, icon_choice, number_field, property_check, property_group, property_pair,
    property_panel, property_row, property_switch, secret_field, segmented, select_field,
    slider_field, text_field, toggle_field,
};
use gpui_kit::assets::IconName;
use gpui_kit::base::Placement;
use gpui_kit::base::dock::{Panel, PanelEvent};
use gpui_kit::component::breadcrumb::BreadcrumbItem;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::pagination::Pagination;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::table::{Column, ColumnSort};
use gpui_kit::component::{Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, Bounds, ClickEvent, ClipboardItem, Context, ElementId,
    Entity, EventEmitter, FocusHandle, Focusable, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement, Pixels, Render, RenderOnce, Rgba, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled as _, Subscription, TaskExt as _,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, linear_color_stop, linear_gradient,
    point, px, relative, rgb, rgba, size, transparent_black,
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
    Table,
    Form,
    Page,
    Console,
    Stage,
    Hud,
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
            Kind::Table => "table",
            Kind::Form => "form",
            Kind::Page => "page",
            Kind::Console => "console",
            Kind::Stage => "stage",
            Kind::Hud => "hud",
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
            Kind::Table => "列表页".into(),
            Kind::Form => "表单".into(),
            Kind::Page => "页面骨架".into(),
            Kind::Console => "日志控制台".into(),
            Kind::Stage => "预览舞台".into(),
            Kind::Hud => "HUD 样式".into(),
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

/// 「列表页」里摆的一张订单。
#[derive(Clone)]
struct Order {
    id: String,
    customer: String,
    status: OrderStatus,
    amount: f32,
    placed: String,
}

#[derive(Clone, Copy, PartialEq)]
enum OrderStatus {
    Unpaid,
    Shipped,
    Done,
    Cancelled,
}

impl OrderStatus {
    fn name(self) -> &'static str {
        match self {
            Self::Unpaid => "待付款",
            Self::Shipped => "已发货",
            Self::Done => "已完成",
            Self::Cancelled => "已取消",
        }
    }

    /// 状态标签的深浅：待付款警告、已发货信息、已完成成功、已取消中性。
    fn severity(self) -> Severity {
        match self {
            Self::Unpaid => Severity::Warn,
            Self::Shipped => Severity::Info,
            Self::Done => Severity::Ok,
            Self::Cancelled => Severity::Neutral,
        }
    }

    /// 列表页状态那一列的标签。
    fn tag(self, p: Palette) -> AnyElement {
        StatusTag::new(p, self.name())
            .severity(self.severity())
            .into_any_element()
    }
}

/// 表格这一会儿显示成什么样。
#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Ready,
    Loading,
    Empty,
    Failed,
}

/// 「列表页」的数据和它自己的状态：筛过、排好、翻到第几页，每次画的时候从这儿算。
struct Orders {
    all: Vec<Order>,
    query: SharedString,
    status: Option<OrderStatus>,
    /// 看第几页，从 0 数。
    page: usize,
    /// 按哪一列、升还是降。
    sort: Option<(usize, ColumnSort)>,
    /// 选中的订单号。记订单号不记行号：翻了页、排了序，行号就变了。
    selected: Option<String>,
    scene: Scene,
}

fn demo_orders() -> Vec<Order> {
    const CUSTOMERS: [(&str, f32); 12] = [
        ("杭州云岫科技有限公司", 1280.0),
        ("上海临江贸易有限公司", 496.5),
        ("深圳南屿设计工作室", 2360.0),
        ("北京星野文化传媒有限公司", 88.0),
        ("成都锦里食品有限公司", 1724.2),
        ("武汉长江建材有限公司", 5300.0),
        ("广州珠江电子有限公司", 742.8),
        ("南京金陵书局有限公司", 216.0),
        ("西安古城旅游有限公司", 3980.0),
        ("重庆山城餐饮管理有限公司", 630.0),
        ("苏州园林景观有限公司", 1520.6),
        ("厦门海风民宿有限公司", 460.0),
    ];
    const STATUS: [OrderStatus; 4] = [
        OrderStatus::Unpaid,
        OrderStatus::Shipped,
        OrderStatus::Done,
        OrderStatus::Cancelled,
    ];
    // 每隔几张夹一个名字特别长的客户，看长文字怎么截断。
    let long =
        "新疆维吾尔自治区伊犁哈萨克自治州霍尔果斯市经济开发区天山雪莲国际贸易物流仓储有限公司";
    (1..=57)
        .map(|n| {
            let (customer, amount) = CUSTOMERS[n % CUSTOMERS.len()];
            Order {
                id: format!("SO-2026-{n:04}"),
                customer: match n % 11 {
                    5 => long,
                    _ => customer,
                }
                .into(),
                status: STATUS[(n * 7) % 4],
                amount: amount + (n as f32 * 13.5) % 90.0,
                placed: format!(
                    "2026-12-{:02} {:02}:{:02}",
                    1 + n % 14,
                    8 + n % 10,
                    (n * 17) % 60
                ),
            }
        })
        .collect()
}

/// 「日志控制台」那一页的运行日志：一个推流任务的，编到第几秒了。
struct ConsoleLog {
    lines: Vec<LogLine>,
    /// 日志里的时间走到第几秒，新来的行接着写。
    seconds: usize,
}

impl ConsoleLog {
    /// 一打开就有的几行：五种级别、一条很长的会换行的、带时间的。
    fn new() -> Self {
        let long = "这一条特别长：推流过程中编码器报告了一次码率协商的细节，包括目标码率、最小和最大码率、关键帧间隔、"
            .repeat(4);
        let lines = vec![
            LogLine::info("推流开始：rtmp://push.example.com/live/stream-01，视频 1920×1080 @ 30 fps，音频 AAC 48 kHz")
                .time("00:00:01"),
            LogLine::debug("编码器就绪：x264 preset=veryfast，码率上限 6 Mbps，关键帧间隔 2 秒")
                .time("00:00:02"),
            LogLine::warn("码率偏高（6.4 Mbps），已经按上限 6 Mbps 压回去").time("00:00:03"),
            LogLine::trace("连接保活：每 5 秒发一次，RTT 23 ms"),
            LogLine::error("推流断开：服务器返回 503，5 秒后重连").time("00:00:05"),
            LogLine::info("重连成功，在线观看 1,204 人").time("00:00:06"),
            LogLine::info(long).time("00:00:07"),
            LogLine::info("推流正常").time("00:00:08"),
        ];
        Self { lines, seconds: 8 }
    }

    fn time(&self) -> String {
        format!(
            "{:02}:{:02}:{:02}",
            self.seconds / 3600,
            self.seconds / 60 % 60,
            self.seconds % 60
        )
    }

    /// 来几行新的：多半是信息，隔几行夹一条别的级别。
    fn push(&mut self, count: usize) {
        for _ in 0..count {
            self.seconds += 1;
            let n = self.seconds;
            let line = match n % 10 {
                3 => LogLine::debug("编码统计：丢帧 0，平均量化参数 23.1"),
                5 => LogLine::trace(format!("心跳：发送 keepalive，RTT {} ms", 18 + n % 9)),
                7 => LogLine::warn("码率波动到 6.3 Mbps，已经压回上限"),
                9 => LogLine::error("网络抖动，重发了一个关键帧"),
                _ => LogLine::info(format!(
                    "推流正常，码率 {}.{} Mbps，在线 {} 人",
                    5 + n % 2,
                    n % 10,
                    1_200 + n * 3
                )),
            };
            self.lines.push(line.time(self.time()));
        }
    }

    fn clear(&mut self) {
        self.lines.clear();
    }

    /// 复制出去的文本：一行一条，时间、级别、文字用空格隔开。
    fn text(&self) -> String {
        self.lines
            .iter()
            .map(|line| {
                let time = line.time.clone().unwrap_or_else(|| "        ".into());
                format!("{time} {} {}", line.level.name(), line.text)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// 「日志控制台」页上窄的那个样例：看长行在窄框里怎么换行。
fn narrow_log() -> Vec<LogLine> {
    vec![
        LogLine::warn("码率偏高，已经压回 6 Mbps").time("00:00:03"),
        LogLine::info("这是一条放不下的长行，看它在窄框里怎么换行、不出界，时间、级别还是对得齐的")
            .time("00:00:04"),
        LogLine::error("推流断开").time("00:00:05"),
        LogLine::info("重连成功").time("00:00:06"),
    ]
}

fn order_columns() -> Vec<Column> {
    vec![
        Column::new("id", "订单号")
            .width(px(136.0))
            .fixed_left()
            .sortable(),
        Column::new("customer", "客户").width(px(336.0)).sortable(),
        Column::new("status", "状态").width(px(96.0)),
        Column::new("amount", "金额")
            .width(px(124.0))
            .text_right()
            .sortable(),
        Column::new("placed", "下单时间")
            .width(px(180.0))
            .sortable(),
        Column::new("actions", "操作").width(px(128.0)),
    ]
}

/// 格子里只有文字的那几列。
fn order_text(order: &Order, col: usize) -> SharedString {
    match col {
        0 => order.id.clone().into(),
        1 => order.customer.clone().into(),
        3 => format!("¥{:.2}", order.amount).into(),
        4 => order.placed.clone().into(),
        _ => SharedString::default(),
    }
}

/// 状态下拉的几项：第一项是「全部状态」，也就是没筛。
fn status_options() -> Vec<(Option<OrderStatus>, SharedString)> {
    vec![
        (None, "全部状态".into()),
        (Some(OrderStatus::Unpaid), "待付款".into()),
        (Some(OrderStatus::Shipped), "已发货".into()),
        (Some(OrderStatus::Done), "已完成".into()),
        (Some(OrderStatus::Cancelled), "已取消".into()),
    ]
}

impl Orders {
    /// 一页几张。
    const PER_PAGE: usize = 20;

    fn new() -> Self {
        Self {
            all: demo_orders(),
            query: SharedString::default(),
            status: None,
            page: 0,
            sort: None,
            // 一打开就选中一张，选中的样子一进来就看得见。
            selected: Some("SO-2026-0002".into()),
            scene: Scene::Ready,
        }
    }

    /// 筛过、排好序的订单。
    fn matching(&self) -> Vec<Order> {
        let query = self.query.trim().to_lowercase();
        let mut rows: Vec<Order> = self
            .all
            .iter()
            .filter(|order| {
                self.status.is_none_or(|status| order.status == status)
                    && (query.is_empty()
                        || order.id.to_lowercase().contains(&query)
                        || order.customer.to_lowercase().contains(&query))
            })
            .cloned()
            .collect();
        if let Some((col, sort)) = self.sort {
            rows.sort_by(|a, b| {
                let order = match col {
                    1 => a.customer.cmp(&b.customer),
                    3 => a.amount.total_cmp(&b.amount),
                    4 => a.placed.cmp(&b.placed),
                    _ => a.id.cmp(&b.id),
                };
                match sort {
                    ColumnSort::Ascending => order,
                    _ => order.reverse(),
                }
            });
        }
        rows
    }

    /// 当前这一页的订单，没翻页之前一共几张，一共几页。
    fn shown(&self) -> (Vec<Order>, usize, usize) {
        let rows = self.matching();
        let total = rows.len();
        let pages = total.div_ceil(Self::PER_PAGE).max(1);
        let page = self.page.min(pages - 1);
        let rows = rows
            .into_iter()
            .skip(page * Self::PER_PAGE)
            .take(Self::PER_PAGE)
            .collect();
        (rows, total, pages)
    }

    /// 再加一张订单，接在最后。返回它的订单号。
    fn add(&mut self) -> String {
        let n = self.all.len() + 1;
        let id = format!("SO-2026-{n:04}");
        self.all.push(Order {
            id: id.clone(),
            customer: "新客户，名字还没填".into(),
            status: OrderStatus::Unpaid,
            amount: 0.0,
            placed: "2026-12-15 09:00".into(),
        });
        self.selected = Some(id.clone());
        id
    }

    fn clear_filters(&mut self) {
        self.query = SharedString::default();
        self.status = None;
        self.page = 0;
        self.selected = None;
    }
}

/// 商品的分类。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Category {
    Physical,
    Digital,
    Service,
}

impl Category {
    const ALL: [Category; 3] = [Category::Physical, Category::Digital, Category::Service];

    fn name(self) -> &'static str {
        match self {
            Category::Physical => "实物",
            Category::Digital => "虚拟商品",
            Category::Service => "服务",
        }
    }
}

/// 结算方式。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Payment {
    WeChat,
    Alipay,
    Card,
    OnDelivery,
}

impl Payment {
    fn name(self) -> &'static str {
        match self {
            Payment::WeChat => "微信",
            Payment::Alipay => "支付宝",
            Payment::Card => "刷卡",
            Payment::OnDelivery => "货到付款",
        }
    }
}

/// 校验的时机：填的时候就标出来，还是点了保存以后才标。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Check {
    WhileTyping,
    AfterSave,
}

/// 「表单」那一页的订单：值存在页面自己这里，构件只报出新值。
#[derive(Clone)]
struct Draft {
    customer: SharedString,
    phone: SharedString,
    category: Option<Category>,
    quantity: f32,
    price: f32,
    discount: f32,
    payment: Payment,
    invoice: bool,
    terms: bool,
}

impl Draft {
    /// 刚打开的样子：好几项没填对，一进来就看得出错的行长什么样。
    fn new() -> Self {
        Self {
            customer: "".into(),
            // 少了一位。
            phone: "1380013800".into(),
            category: None,
            quantity: 0.0,
            price: 199.0,
            // 超过了 100。
            discount: 120.0,
            payment: Payment::WeChat,
            invoice: false,
            terms: false,
        }
    }

    /// 校验：必填的、格式有要求的、数值范围的。
    fn check(&self) -> Errors {
        let digits = |text: &str| text.chars().all(|c| c.is_ascii_digit());
        Errors {
            customer: match self.customer.trim() {
                "" => Some("要填客户名称".into()),
                name if name.chars().count() < 2 => Some("客户名称至少两个字".into()),
                _ => None,
            },
            phone: match self.phone.trim() {
                number if number.len() == 11 && number.starts_with('1') && digits(number) => None,
                "" => Some("要填手机号".into()),
                _ => {
                    Some("手机号是 1 开头的 11 位数字，别带空格和横线；填错了收不到发货通知".into())
                }
            },
            category: self.category.is_none().then(|| "要选商品分类".into()),
            quantity: match self.quantity {
                1.0..=999.0 => None,
                _ => Some("数量至少 1 件".into()),
            },
            price: match self.price {
                1.0..=99_999.0 => None,
                _ => Some("单价在 1 到 99999 元之间".into()),
            },
            discount: match self.discount {
                0.0..=100.0 => None,
                _ => Some("折扣不能超过 100：95 就是九五折".into()),
            },
            terms: (!self.terms).then(|| "要同意条款才能保存".into()),
        }
    }

    /// 现在画出来的出错说明：选了「点了保存以后」而还没点过保存，先都不画。
    fn shown_errors(&self, check: Check, tried: bool) -> Errors {
        match check == Check::AfterSave && !tried {
            true => Errors::none(),
            false => self.check(),
        }
    }
}

/// 每一项的出错说明；`None` 是没错。
#[derive(Default)]
struct Errors {
    customer: Option<SharedString>,
    phone: Option<SharedString>,
    category: Option<SharedString>,
    quantity: Option<SharedString>,
    price: Option<SharedString>,
    discount: Option<SharedString>,
    terms: Option<SharedString>,
}

impl Errors {
    fn none() -> Self {
        Self::default()
    }

    /// 一共几项没填对。
    fn count(&self) -> usize {
        [
            &self.customer,
            &self.phone,
            &self.category,
            &self.quantity,
            &self.price,
            &self.discount,
            &self.terms,
        ]
        .into_iter()
        .filter(|error| error.is_some())
        .count()
    }
}

/// 「表单」那一页自己的状态。
#[derive(Clone)]
struct OrderForm {
    draft: Draft,
    /// 校验的时机。
    check: Check,
    /// 点过保存。
    tried: bool,
    /// 正在保存：提交栏转圈，按钮点不动。
    busy: bool,
    /// 上一次保存成了。
    saved: bool,
}

impl OrderForm {
    fn new() -> Self {
        Self {
            draft: Draft::new(),
            check: Check::WhileTyping,
            tried: false,
            busy: false,
            saved: false,
        }
    }
}

/// 构件报出新值：写回页面的订单表单，再重画。
fn fill<T: 'static>(
    cx: &mut Context<Page>,
    apply: fn(&mut Draft, T),
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |value, _, cx| {
        view.update(cx, |this, cx| {
            apply(&mut this.order.draft, value);
            cx.notify();
        })
    }
}

/// 「表单」页样例里的按钮点了什么：往日志里记一行。
fn said(
    view: &Entity<Page>,
    line: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let view = view.clone();
    let line = line.into();
    move |_, cx| view.update(cx, |this, cx| this.shared.note(line.clone(), cx))
}

/// portal 里的一块面板。哪种面板由 `kind` 决定。
struct Page {
    kind: Kind,
    focus: FocusHandle,
    shared: Rc<Shared>,
    form: Form,
    sections: PropertySections,
    floating: FloatablePanel,
    /// 「可浮出的面板」那一页上自绘外框的那一块。
    floating_drawn: FloatablePanel,
    tabs: Vec<DemoTab>,
    /// 「列表页」的订单和这一页自己的状态。
    orders: Orders,
    /// 「表单」那一页：一张新建订单的表单。
    order: OrderForm,
    /// 「日志控制台」那一页的运行日志。
    console: ConsoleLog,
    /// 每一块样式各自选中的是第几页。
    picked: [usize; TAB_BLOCKS],
    /// 加过几页，给新页签起名用。
    added: u32,
    /// 「页面骨架」那一页上几条筛选条各自的值。
    samples: Samples,
}

/// 把不带事件的回调包成 gpui-kit 按钮要的带事件的。
fn clicking(
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| run(window, cx)
}

/// 「页面骨架」页上的一条样例筛选条：值记在页面 `samples` 的第 `which` 条里。
fn sample_bar(
    view: Entity<Page>,
    p: Palette,
    key: &'static str,
    which: usize,
    sample: &Sample,
) -> FilterBar {
    let sample = sample.clone();
    let id = |suffix: &str| ElementId::Name(format!("{key}-{suffix}").into());
    let edit = |apply: fn(&mut Sample, Sample)| {
        let view = view.clone();
        move |next: Sample, cx: &mut App| {
            view.update(cx, |this, cx| {
                let slot = match which {
                    0 => &mut this.samples.plain,
                    1 => &mut this.samples.picked,
                    _ => &mut this.samples.narrow,
                };
                apply(slot, next);
                cx.notify();
            })
        }
    };
    let set_query = edit(|slot, next| slot.query = next.query);
    let set_status = edit(|slot, next| slot.status = next.status);
    let clear_status = edit(|slot, _| slot.status = None);
    let reset = edit(|slot, _| *slot = Sample::default());
    let for_search = sample.clone();
    let for_filter = sample.clone();
    FilterBar::new(p, ElementId::Name(format!("{key}-bar").into()))
        .search(
            "搜索",
            "订单号或客户",
            sample.query.clone(),
            move |query: SharedString, _, cx| {
                set_query(
                    Sample {
                        query,
                        ..for_search.clone()
                    },
                    cx,
                )
            },
        )
        .filter(
            "状态",
            select_field(
                p,
                id("status"),
                "",
                status_options(),
                Some(sample.status),
                move |status, _, cx| {
                    set_status(
                        Sample {
                            status,
                            ..for_filter.clone()
                        },
                        cx,
                    )
                },
            )
            .bare(),
            sample.status.map(OrderStatus::name),
            move |_, cx| clear_status(sample.clone(), cx),
        )
        .actions([
            Button::new(id("refresh"))
                .small()
                .outline()
                .label("刷新")
                .on_click(clicking(said(&view, "点了样例筛选条的刷新"))),
            Button::new(id("new"))
                .small()
                .label("新建订单")
                .on_click(clicking(said(&view, "点了样例筛选条的新建订单"))),
        ])
        .on_reset("清空筛选", {
            let view = view.clone();
            move |_, cx| {
                reset(Sample::default(), cx);
                view.update(cx, |this, cx| this.shared.note("清空了样例的筛选条件", cx))
            }
        })
}

/// 「页面骨架」页上三条筛选条的状态：没有条件的那条、有两个条件的那条、窄的那条，各记各的。
#[derive(Clone, Default)]
struct Samples {
    plain: Sample,
    picked: Sample,
    narrow: Sample,
}

#[derive(Clone, Default)]
struct Sample {
    query: SharedString,
    status: Option<OrderStatus>,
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
            floating_drawn: FloatablePanel::default(),
            tabs: demo_tabs(),
            orders: Orders::new(),
            order: OrderForm::new(),
            console: ConsoleLog::new(),
            picked: [0; TAB_BLOCKS],
            added: 0,
            samples: Samples {
                picked: Sample {
                    query: "云岫".into(),
                    status: Some(OrderStatus::Unpaid),
                },
                ..Samples::default()
            },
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

    /// 浮出去的窗口标题栏写页签上的标题，不写内部的名字。「属性面板」浮出去是自绘的外框：
    /// 没有系统标题栏，画出来的那一行既是标题又是拖动把手，像宿主自己画的窗体。
    fn floating_window(&self) -> FloatingWindow {
        FloatingWindow {
            title: self.kind.title().into(),
            size: (480.0, 320.0),
            min_size: (280.0, 180.0),
            narrowest: 280.0,
            titlebar: match self.kind {
                Kind::Props => FloatingTitlebar::SelfDrawn,
                _ => FloatingTitlebar::System,
            },
        }
    }
}

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(match self.kind {
            Kind::Nav => self.nav(cx),
            Kind::Palette => self.palette_page(),
            Kind::Fields => self.fields(cx),
            Kind::Props => self.props(cx),
            Kind::Floating => self.floating_page(cx),
            Kind::Portal => self.portal_page(cx),
            Kind::Tabset => self.tabset_page(cx),
            Kind::Table => self.table_page(cx),
            Kind::Form => self.form_page(window, cx),
            Kind::Page => self.page_page(cx),
            Kind::Console => self.console_page(cx),
            Kind::Stage => self.stage_page(cx),
            Kind::Hud => self.hud_page(),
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

/// 「页面状态」页里正常时画的那块内容：一张订单的几行。
fn detail(p: Palette) -> AnyElement {
    div()
        .size_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_color(p.text_primary)
                .child("SO-2026-0002"),
        )
        .children(
            [
                "深圳南屿设计工作室",
                "下单时间 2026-12-03 10:34",
                "¥2387.00 · 已完成",
            ]
            .map(|line| div().text_xs().text_color(p.text_muted).child(line)),
        )
        .into_any_element()
}

/// 「页面状态」页里自己画的骨架：标题一条、正文三条。骨架条的颜色取自调色板。
fn detail_skeleton(p: Palette) -> AnyElement {
    // 一条骨架：`width` 是像素或者 relative(..) 的比例。
    fn bar(width: gpui_kit::Length, height: f32, p: Palette) -> Skeleton {
        Skeleton::new().w(width).h(px(height)).bg(p.button_bg)
    }
    div()
        .size_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(bar(px(112.0).into(), 14.0, p))
        .child(bar(relative(1.0).into(), 9.0, p))
        .child(bar(relative(0.72).into(), 9.0, p))
        .child(bar(relative(0.46).into(), 9.0, p))
        .into_any_element()
}

/// 表格行里的小文字按钮：「编辑」「删除」。点了不连行一起选中。
fn row_action(
    id: ElementId,
    label: &'static str,
    color: Rgba,
    p: Palette,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_shrink_0()
        .h(px(20.0))
        .px(px(6.0))
        .flex()
        .items_center()
        .rounded(p.r_sm)
        .text_sm()
        .text_color(color)
        .cursor_pointer()
        .hover(move |style| style.bg(p.button_hover_bg))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx)
        })
        .child(label)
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

/// 自绘外框的浮出检查器：窗口不带系统标题栏，上面这一行是应用自己画的——
/// 按住标题或它右边的空档拖动窗口，行尾的按钮把它收回去。
struct FloatSheetDrawn {
    colors: Rc<RefCell<Palette>>,
    sheet: Entity<FloatSheet>,
    panel: FloatablePanel,
}

impl FloatSheetDrawn {
    fn new(colors: Rc<RefCell<Palette>>, panel: FloatablePanel, cx: &mut Context<Self>) -> Self {
        let sheet = cx.new(|cx| FloatSheet::new(Rc::clone(&colors), cx));
        Self {
            colors,
            sheet,
            panel,
        }
    }
}

impl Render for FloatSheetDrawn {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let p = *self.colors.borrow();
        let panel = self.panel.clone();
        let grab = |d: gpui_kit::Div| {
            d.on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.panel_bg)
            .text_color(p.text_primary)
            .child(
                div()
                    .h(px(32.0))
                    .pl(px(10.0))
                    .pr(px(6.0))
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .bg(p.row_bg)
                    .border_b_1()
                    .border_color(p.border)
                    .child(grab(
                        div()
                            .h_full()
                            .flex()
                            .items_center()
                            .text_sm()
                            .child("浮出的检查器"),
                    ))
                    .child(grab(div().flex_1().min_w(px(0.0)).h_full()))
                    .child(button(
                        p,
                        "float-drawn-close",
                        "收回",
                        false,
                        move |_, _, cx| {
                            // 正在自己那扇窗口里关它：排到这次更新之后，别在事件派发中间关窗。
                            let panel = panel.clone();
                            cx.defer(move |cx| {
                                let _ = panel.dock(cx);
                            });
                        },
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .child(self.sheet.clone()),
            )
    }
}

impl Page {
    /// 可浮出的面板：一块检查器内容，浮出去画在自己的窗口里，同一时刻只画在一处。
    /// 两块对照：一块带系统标题栏，一块自绘外框——窗口不带边框，标题行自己画。
    fn floating_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let floating = self.floating.is_open(cx);
        let drawn = self.floating_drawn.is_open(cx);
        let form = self.form.clone();
        let x = edit(cx, |form, value: f32| form.x = value);
        let y = edit(cx, |form, value: f32| form.y = value);
        fn row(
            p: Palette,
            name: &'static str,
            dock: &'static str,
            out: &'static str,
            out_now: bool,
            go: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        ) -> AnyElement {
            div()
                .h(px(36.0))
                .pl(px(10.0))
                .pr(px(6.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .bg(p.row_bg)
                .child(div().text_sm().child(name))
                .child(if out_now {
                    button(p, dock, "收回", false, go).into_any_element()
                } else {
                    button(p, out, "浮出", false, go).into_any_element()
                })
                .into_any_element()
        }

        let mut block = div()
            .w(px(360.0))
            .flex()
            .flex_col()
            .rounded(p.r_lg)
            .border_1()
            .border_color(p.border)
            .bg(p.panel_bg)
            .overflow_hidden()
            .child(row(
                p,
                "检查器",
                "float-dock",
                "float-out",
                floating,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    if this.floating.is_open(cx) {
                        let _ = this.floating.dock(cx);
                    } else {
                        this.float_out(window, cx);
                    }
                }),
            ))
            .child(row(
                p,
                "检查器（自绘窗）",
                "float-drawn-dock",
                "float-drawn-out",
                drawn,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    if this.floating_drawn.is_open(cx) {
                        let _ = this.floating_drawn.dock(cx);
                    } else {
                        this.float_out_drawn(window, cx);
                    }
                }),
            ));
        block = block.child(match floating || drawn {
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
                "一块内容平时画在主窗口里。点「浮出」，它搬到贴着主窗口的一扇自己的窗口里，同一时刻只画在一处；关掉那扇窗口，或者点「收回」，它就回来。窗口摆哪儿由 place_floating 算：放不下先收窄，再换到另一边。「检查器（自绘窗）」浮进一扇自绘外框的窗口：没有系统标题栏，标题行是应用自己画的，按住它可以拖动窗口。".into(),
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
                titlebar: FloatingTitlebar::System,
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

    /// 同一块检查器，浮进一扇自绘外框的窗口：不带系统标题栏，样子应用自己画。
    fn float_out_drawn(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shared = Rc::clone(&self.shared);
        let colors = Rc::clone(&self.shared.colors);
        let panel = self.floating_drawn.clone();
        let opened = window.window_bounds();
        self.floating_drawn.float(
            Some(opened),
            None,
            FloatingWindow {
                title: "浮出的检查器".into(),
                size: (320.0, 140.0),
                min_size: (260.0, 120.0),
                narrowest: 260.0,
                titlebar: FloatingTitlebar::SelfDrawn,
            },
            cx,
            FloatingContent {
                view: Box::new(move |cx| FloatSheetDrawn::new(Rc::clone(&colors), panel, cx)),
                on_event: Box::new(move |event, cx| {
                    let line = match &event {
                        FloatingEvent::Opened => "自绘窗口浮出去了",
                        FloatingEvent::Closed => "自绘窗口回来了",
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

    /// 「列表页」：一个完整的业务列表页——页头、筛选条、订单表，底下的条数和分页。
    /// 数据、筛选、排序、翻页、选中的行都记在页面自己这里，表格每帧照着画。
    fn table_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let view = cx.entity();
        let orders = &self.orders;
        let (rows, total, pages) = orders.shown();
        let rows = Rc::new(rows);
        let selected = orders
            .selected
            .as_ref()
            .and_then(|id| rows.iter().position(|order| &order.id == id));
        let shown = match orders.scene {
            Scene::Ready | Scene::Loading => rows.len(),
            Scene::Empty | Scene::Failed => 0,
        };
        let picks = move |this: &mut Page, selected: Option<String>, cx: &mut Context<Page>| {
            match &selected {
                Some(id) => this.shared.note(format!("选中了 {id}"), cx),
                None => this.shared.note("取消了选中", cx),
            }
            this.orders.selected = selected;
            cx.notify();
        };

        let mut table = RecordTable::new(p, "orders", order_columns())
            .rows(shown)
            // 翻到别的页、换了筛选条件，就算换了一批数据：表格回到最上面。
            .batch((orders.page, orders.query.clone(), orders.status))
            .sorted(orders.sort)
            .selected(selected)
            .loading(orders.scene == Scene::Loading)
            .stripe()
            // 格子都是下面自己画的；这份文字是给读屏软件报一行是什么用的。
            .text({
                let rows = Rc::clone(&rows);
                move |row, col| order_text(&rows[row], col)
            })
            .on_select({
                let (view, rows) = (view.clone(), Rc::clone(&rows));
                move |selected, _, cx| {
                    let selected = selected.map(|row| rows[row].id.clone());
                    view.update(cx, |this, cx| picks(this, selected, cx))
                }
            })
            .on_double_click({
                let view = view.clone();
                let rows = Rc::clone(&rows);
                move |row, _, cx| {
                    let id = rows[row].id.clone();
                    view.update(cx, |this, cx| {
                        this.shared.note(format!("双击了 {id}，打开订单详情"), cx);
                    })
                }
            })
            .on_sort({
                let view = view.clone();
                move |col, sort, _, cx| {
                    view.update(cx, |this, cx| {
                        this.orders.sort = Some((col, sort));
                        let (name, how) = (
                            order_columns()[col].name.to_string(),
                            match sort {
                                ColumnSort::Ascending => "升序",
                                ColumnSort::Descending => "降序",
                                ColumnSort::Default => "默认顺序",
                            },
                        );
                        this.shared.note(format!("按{name}{how}排了"), cx);
                        cx.notify();
                    })
                }
            })
            .cell({
                let (view, rows) = (view.clone(), Rc::clone(&rows));
                move |row, col, _, _| {
                    let order = &rows[row];
                    match col {
                        2 => order.status.tag(p),
                        5 => {
                            let (id, ix) = (order.id.clone(), row);
                            div()
                                .flex()
                                .items_center()
                                .gap(px(2.0))
                                .child(row_action(
                                    ElementId::Name(format!("order-edit-{ix}").into()),
                                    "编辑",
                                    p.accent_bg,
                                    p,
                                    {
                                        let (view, id) = (view.clone(), id.clone());
                                        move |_, cx| {
                                            view.update(cx, |this, cx| {
                                                this.shared.note(format!("点了 {id} 的编辑"), cx);
                                            })
                                        }
                                    },
                                ))
                                .child(row_action(
                                    ElementId::Name(format!("order-delete-{ix}").into()),
                                    "删除",
                                    p.danger,
                                    p,
                                    {
                                        let view = view.clone();
                                        move |_, cx| {
                                            view.update(cx, |this, cx| {
                                                this.shared.note(format!("点了 {id} 的删除"), cx);
                                            })
                                        }
                                    },
                                ))
                                .into_any_element()
                        }
                        _ => div()
                            .truncate()
                            .child(order_text(order, col))
                            .into_any_element(),
                    }
                }
            });
        table = match orders.scene {
            Scene::Empty => table.empty(
                RecordEmpty::new(p, "orders-empty", "还没有订单")
                    .icon(IconName::Inbox.path())
                    .hint("点「新建订单」加一张试试")
                    .action("新建订单", {
                        let view = view.clone();
                        move |_, cx| view.update(cx, |this, cx| this.new_order(cx))
                    }),
            ),
            Scene::Failed => table.empty(
                RecordEmpty::new(p, "orders-failed", "订单加载失败")
                    .icon(IconName::CircleAlert.path())
                    .hint("网络连接超时，请检查后再试")
                    .action("重试", {
                        let view = view.clone();
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.orders.scene = Scene::Ready;
                                this.shared.note("重试了一次，订单回来了", cx);
                                cx.notify();
                            })
                        }
                    }),
            ),
            Scene::Ready if total == 0 => table.empty(
                RecordEmpty::new(p, "orders-none", "没有找到匹配的订单")
                    .icon(IconName::Search.path())
                    .hint("换个关键词，或者清空筛选条件")
                    .action("清空筛选", {
                        let view = view.clone();
                        move |_, cx| {
                            view.update(cx, |this, cx| {
                                this.orders.clear_filters();
                                this.shared.note("清空了筛选条件", cx);
                                cx.notify();
                            })
                        }
                    }),
            ),
            _ => table,
        };

        let filters = FilterBar::new(p, "order-filters")
            .search("搜索", "订单号或客户", orders.query.clone(), {
                let view = view.clone();
                move |query: SharedString, _, cx| {
                    view.update(cx, |this, cx| {
                        this.orders.query = query;
                        this.orders.page = 0;
                        cx.notify();
                    })
                }
            })
            .filter(
                "状态",
                select_field(
                    p,
                    "order-status",
                    "",
                    status_options(),
                    Some(orders.status),
                    {
                        let view = view.clone();
                        move |status: Option<OrderStatus>, _, cx| {
                            view.update(cx, |this, cx| {
                                this.orders.status = status;
                                this.orders.page = 0;
                                cx.notify();
                            })
                        }
                    },
                )
                .bare(),
                orders.status.map(OrderStatus::name),
                {
                    let view = view.clone();
                    move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.orders.status = None;
                            this.orders.page = 0;
                            cx.notify();
                        })
                    }
                },
            )
            .actions([
                // 新建订单在页头的操作里，这儿只留刷新。
                Button::new("order-refresh")
                    .small()
                    .outline()
                    .label("刷新")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.refresh_orders(cx))),
            ])
            .on_reset("清空筛选", {
                let view = view.clone();
                move |_, cx| {
                    view.update(cx, |this, cx| {
                        this.orders.clear_filters();
                        this.shared.note("清空了筛选条件", cx);
                        cx.notify();
                    })
                }
            });
        let range = match (orders.page + 1).min(pages) {
            1 => format!("共 {total} 条"),
            page => format!("共 {total} 条 · 第 {page} / {pages} 页"),
        };

        div()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(16.0))
            .text_color(p.text_primary)
            .child(heading(p, "列表页"))
            .child(para(
                p,
                "RecordTable 把 gpui-kit 的 DataTable 包起来：给它列、行数和画格子的闭包，选中、排序、双击报回来；加载中、没数据、出错的样子一并带着。".into(),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().text_sm().text_color(p.text_muted).child("数据"))
                    .child(segmented(
                        p,
                        "order-scene",
                        vec![
                            (Scene::Ready, "正常".into()),
                            (Scene::Loading, "加载中".into()),
                            (Scene::Empty, "没数据".into()),
                            (Scene::Failed, "出错".into()),
                        ],
                        Some(orders.scene),
                        {
                            let view = view.clone();
                            move |scene: Scene, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.orders.scene = scene;
                                    cx.notify();
                                })
                            }
                        },
                    )),
            )
            // 页头：面包屑、标题、说明、主操作。一个业务列表页从这儿开始。
            .child(
                PageHeader::new(p, "订单")
                    .id("orders-header")
                    .crumb(
                        BreadcrumbItem::new("销售").on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| this.shared.note("点了页头面包屑的「销售」", cx),
                        )),
                    )
                    .crumb("订单")
                    .description(format!("一共 {} 张订单", orders.all.len()))
                    .actions([
                        Button::new("order-new")
                            .small()
                            .primary()
                            .label("新建订单")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.new_order(cx))),
                    ]),
            )
            .child(filters)
            .child(div().flex_1().min_h(px(0.0)).flex().flex_col().child(table))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(div().text_sm().text_color(p.text_muted).child(range))
                    .child(
                        Pagination::new("order-pages")
                            .with_size(Size::Small)
                            .current_page(orders.page + 1)
                            .total_pages(pages)
                            .on_click(cx.listener(|this, page: &usize, _, cx| {
                                this.orders.page = page.saturating_sub(1);
                                this.orders.selected = None;
                                this.shared.note(format!("翻到第 {page} 页"), cx);
                                cx.notify();
                            })),
                    ),
            )
            .into_any_element()
    }

    /// 「新建订单」：加一张，日志记一笔。表里没数据的时候点它，回到正常的样子。
    fn new_order(&mut self, cx: &mut Context<Self>) {
        let id = self.orders.add();
        self.orders.scene = Scene::Ready;
        let count = self.orders.all.len();
        self.shared
            .note(format!("新建了 {id}，现在共 {count} 张"), cx);
        cx.notify();
    }

    /// 「刷新」：每张的金额挪一点，行数不变，看表格怎么跟着数据重画。
    fn refresh_orders(&mut self, cx: &mut Context<Self>) {
        for (ix, order) in self.orders.all.iter_mut().enumerate() {
            order.amount += if ix % 2 == 0 { 1.5 } else { -1.5 };
        }
        self.shared.note("刷新了订单列表", cx);
        cx.notify();
    }

    /// 「页面骨架」：页头、状态标签、筛选条、页面状态四块。页头和页面状态是整行宽的东西，各占一整行；
    /// 状态标签和筛选条左右分栏，放不下就上下堆叠。
    fn page_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let view = cx.entity();
        // 每块上面一行小标题，块里每一行左边是这一行叫什么。
        let block = |title: &'static str, rows: AnyElement| {
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .child(rows)
        };
        let row = |caption: &'static str, body: AnyElement| {
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(10.0))
                .child(
                    div()
                        .w(px(76.0))
                        .flex_shrink_0()
                        .h(px(24.0))
                        .flex()
                        .items_center()
                        .text_xs()
                        .text_color(p.text_muted)
                        .child(caption),
                )
                .child(div().flex_1().min_w(px(0.0)).flex().flex_col().child(body))
        };
        let tags = |texts: [(&'static str, Severity); 5]| {
            div()
                .h(px(24.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .children(texts.into_iter().map(|(text, severity)| {
                    StatusTag::new(p, text)
                        .severity(severity)
                        .into_any_element()
                }))
        };
        let long = "待审核：客户提交的资料还在核对当中，请稍候再回来看";
        // 一栏至少这么宽：左边一栏最宽的一行是「五种深浅」的五枚标签，算上名称列要 420 左右。
        const COLUMN_MIN: f32 = 440.0;
        let column = |body: AnyElement| {
            div()
                .flex_grow(1.0)
                .flex_basis(px(COLUMN_MIN))
                .min_w(px(COLUMN_MIN))
                .flex()
                .flex_col()
                .child(body)
        };
        let tag_block = block(
            "状态标签",
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(row(
                    "五种深浅",
                    tags([
                        ("已取消", Severity::Neutral),
                        ("已发货", Severity::Info),
                        ("已完成", Severity::Ok),
                        ("待付款", Severity::Warn),
                        ("已作废", Severity::Danger),
                    ])
                    .into_any_element(),
                ))
                .child(row(
                    "带圆点",
                    div()
                        .h(px(24.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(StatusTag::new(p, "运行中").info().dot())
                        .child(StatusTag::new(p, "已同步").ok().dot())
                        .child(StatusTag::new(p, "连接断开").danger().dot())
                        .into_any_element(),
                ))
                .child(row(
                    "自己给颜色",
                    div()
                        .h(px(24.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(StatusTag::new(p, "紫").color(rgb(0x7c3aed)))
                        .child(StatusTag::new(p, "青").color(rgb(0x0891b2)))
                        .child(StatusTag::new(p, "灰").color(rgb(0x6b7280)))
                        .into_any_element(),
                ))
                .child(row(
                    "长文字截断",
                    div()
                        .id("page-tag-row")
                        .w(px(260.0))
                        .h(px(24.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(StatusTag::new(p, long).warn().id("page-long-tag"))
                        .child(
                            div()
                                .flex_shrink_0()
                                .h(px(20.0))
                                .px(px(8.0))
                                .flex()
                                .items_center()
                                .rounded(p.r_sm)
                                .border_1()
                                .border_color(p.border)
                                .text_xs()
                                .text_color(p.text_muted)
                                .child("旁边的东西"),
                        )
                        .into_any_element(),
                ))
                .into_any_element(),
        );
        let sample =
            |key: &'static str, which: usize, caption: &'static str, width: Option<f32>| {
                let sample = match which {
                    0 => self.samples.plain.clone(),
                    1 => self.samples.picked.clone(),
                    _ => self.samples.narrow.clone(),
                };
                let bar = sample_bar(view.clone(), p, key, which, &sample).into_any_element();
                let body = match width {
                    Some(width) => div()
                        .w(px(width))
                        .flex()
                        .flex_col()
                        .child(bar)
                        .into_any_element(),
                    None => bar,
                };
                row(caption, body)
            };
        let filter_block = block(
            "筛选条",
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(sample("page-plain", 0, "没有条件", None))
                .child(sample("page-picked", 1, "有两个条件", None))
                .child(sample("page-narrow", 2, "窄宽度换行", Some(320.0)))
                .into_any_element(),
        );

        // 一张带边框的小卡片，上面一行小字说它摆的是什么；窄了卡片换行。
        let card = |caption: &'static str, min_w: f32, body: AnyElement| {
            div()
                .flex_1()
                .min_w(px(min_w))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(div().text_xs().text_color(p.text_muted).child(caption))
                .child(
                    div()
                        .rounded(p.r_md)
                        .border_1()
                        .border_color(p.border)
                        .child(body),
                )
        };
        let long_title = "二〇二六年第四季度华东区大客户续约与回款跟进情况（含新疆维吾尔自治区伊犁哈萨克自治州霍尔果斯市经济开发区）";
        let header_block = block(
            "页头",
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(12.0))
                .child(card(
                    "面包屑、说明、靠右的操作",
                    280.0,
                    div()
                        .p(px(12.0))
                        .child(
                            PageHeader::new(p, "订单")
                                .id("page-header-orders")
                                .crumb(
                                    BreadcrumbItem::new("销售").on_click(clicking(said(
                                        &view,
                                        "点了页头面包屑的「销售」",
                                    ))),
                                )
                                .crumb("订单")
                                .description("一共 57 张，待付款 12 张")
                                .actions([
                                    Button::new("page-header-export")
                                        .small()
                                        .outline()
                                        .label("导出")
                                        .on_click(clicking(said(&view, "点了页头的导出"))),
                                    Button::new("page-header-new")
                                        .small()
                                        .primary()
                                        .label("新建订单")
                                        .on_click(clicking(said(&view, "点了页头的新建订单"))),
                                ]),
                        )
                        .into_any_element(),
                ))
                .child(card(
                    "标题旁边的状态标签",
                    280.0,
                    div()
                        .p(px(12.0))
                        .child(
                            PageHeader::new(p, "推流任务")
                                .id("page-header-task")
                                .status(StatusTag::new(p, "进行中").info().dot())
                                .description("开始于 09:30，预计 45 分钟"),
                        )
                        .into_any_element(),
                ))
                .child(card(
                    "长标题截断，按钮不被挤走",
                    280.0,
                    div()
                        .p(px(12.0))
                        .child(
                            PageHeader::new(p, long_title)
                                .id("page-header-long")
                                .description(
                                    "说明长了也一样：放不下就用省略号截断，不会把右边的东西挤走",
                                )
                                .actions([Button::new("page-header-save")
                                    .small()
                                    .primary()
                                    .label("保存")
                                    .on_click(clicking(said(&view, "点了页头的保存")))]),
                        )
                        .into_any_element(),
                ))
                .into_any_element(),
        );
        // 页面状态的样例摆在定高的卡片里：空状态和转圈才看得出是居中的。
        let stage = |view: StateView| {
            div()
                .h(px(148.0))
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(view)
                .into_any_element()
        };
        let state_block = block(
            "页面状态",
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(12.0))
                .child(card(
                    "加载中：默认居中一个转圈",
                    184.0,
                    stage(StateView::new(p, "page-state-loading", LoadState::Loading)),
                ))
                .child(card(
                    "没数据",
                    184.0,
                    stage(
                        StateView::new(p, "page-state-empty", LoadState::Empty).empty(
                            RecordEmpty::new(p, "page-state-empty-block", "还没有数据")
                                .icon(IconName::Inbox.path())
                                .hint("等有了数据会显示在这儿"),
                        ),
                    ),
                ))
                .child(card(
                    "出错：带一个「重试」",
                    184.0,
                    stage(
                        StateView::new(p, "page-state-failed", LoadState::Failed).failed(
                            RecordEmpty::new(p, "page-state-failed-block", "加载失败")
                                .icon(IconName::CircleAlert.path())
                                .hint("网络超时，请稍后再试")
                                .action("重试", said(&view, "点了页面状态的「重试」")),
                        ),
                    ),
                ))
                .child(card(
                    "正常：画自己的内容",
                    184.0,
                    stage(
                        StateView::new(p, "page-state-ready", LoadState::Ready).content(detail(p)),
                    ),
                ))
                .child(card(
                    "加载中：自己给骨架",
                    184.0,
                    stage(
                        StateView::new(p, "page-state-skeleton", LoadState::Loading)
                            .loading(detail_skeleton(p)),
                    ),
                ))
                .into_any_element(),
        );

        sheet(p, "page-scroll")
            .child(heading(p, "页面骨架"))
            .child(para(
                p,
                "页头把面包屑、标题、状态标签、靠右的操作和底下的说明拼成页面顶上的那一块；状态标签把业务状态对到调色板的语义色上，字对底色的对比度够 4.5，深浅主题都是；筛选条是列表页工具栏的现成写法；页面状态管一块内容的加载中、没数据、出错、正常四种样子。".into(),
            ))
            .child(header_block)
            .child(
                // 两栏并排；窗口窄到放不下两栏（最小窗口的内容区只有 640 左右）就上下堆叠，哪一栏都不被挤、
                // 不出界。基准宽取一栏至少要的宽度（「五种深浅」那一行要 420 左右）而不是 0：基准比最窄还小
                // 的栏会被钉死在最窄处，宽的时候长不起来，两栏就平分不了了。
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(20.0))
                    .child(column(tag_block.into_any_element()))
                    .child(column(filter_block.into_any_element())),
            )
            .child(state_block)
            .into_any_element()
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
                "· 页签行的样子和页签组共用一套 TabStyle：PortalOptions 里的 tab_style 传内置的 TabVariant，或者自己写的样式。默认是 Underline。".into(),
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

impl Page {
    /// 「表单」：一张新建订单的表单。出错的行一打开就看得见，提交栏固定在面板底下。
    fn form_page(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let view = cx.entity();
        // 表单面板占满标题底下剩下的高度：窗口矮了它跟着收缩，自己里面滚，提交栏始终露在外面。
        let height = (window.viewport_size().height - px(212.0)).clamp(px(280.0), px(588.0));
        let draft = self.order.draft.clone();
        let errors = draft.shown_errors(self.order.check, self.order.tried);
        let failed = errors.count();
        let Errors {
            customer,
            phone,
            category,
            quantity,
            price,
            discount,
            terms,
        } = errors;
        // 小字跟着状态走：有错的用警示色，保存好了用绿色；还没轮到校验的那句是中性的。
        let (note, color) = match (self.order.check, self.order.tried) {
            (Check::AfterSave, false) => ("保存时才校验".to_string(), p.text_muted),
            _ => match (failed, self.order.saved) {
                (count, _) if count > 0 => (format!("还有 {count} 项没填对"), p.danger),
                (_, true) => ("保存好了".to_string(), p.ok),
                (_, false) => ("可以保存了".to_string(), p.text_muted),
            },
        };
        let is_open = |key: &'static str| self.sections.is_open(key);
        let terms_link = "查看《服务条款》";
        let form = PropertyPanel::new(p, PropertyStyle::form(), "order-form")
            .header(PropertyHeader::new(p, "新建订单").subtitle("带 * 的必填"))
            .footer(
                FormFooter::new(p, "order-actions")
                    .note(note)
                    .note_color(color)
                    .reset("重置", {
                        let view = view.clone();
                        move |_, cx| view.update(cx, |this, cx| this.reset_order("重置", cx))
                    })
                    .cancel("取消", {
                        let view = view.clone();
                        move |_, cx| view.update(cx, |this, cx| this.reset_order("取消", cx))
                    })
                    .submit("保存", {
                        let view = view.clone();
                        move |_, cx| view.update(cx, |this, cx| this.save_order(cx))
                    })
                    .busy(self.order.busy),
            )
            .section(
                "order-customer",
                "客户",
                is_open("order-customer"),
                toggle_section(cx, "order-customer"),
            )
            .row(
                "客户名称（填营业执照上的全称，个体户填经营者姓名）",
                text_field(
                    p,
                    "order-name",
                    "",
                    "公司或者个人的名称",
                    draft.customer.clone(),
                    fill(cx, |draft, value: SharedString| draft.customer = value),
                )
                .bare()
                .invalid(customer.is_some()),
            )
            .key("name")
            .required()
            .invalid(customer)
            .row(
                "手机号",
                text_field(
                    p,
                    "order-phone",
                    "",
                    "收发货通知发到这个号",
                    draft.phone.clone(),
                    fill(cx, |draft, value: SharedString| draft.phone = value),
                )
                .bare()
                .invalid(phone.is_some()),
            )
            .required()
            .invalid(phone)
            .section(
                "order-goods",
                "订单",
                is_open("order-goods"),
                toggle_section(cx, "order-goods"),
            )
            .row(
                "商品分类",
                select_field(
                    p,
                    "order-category",
                    "",
                    std::iter::once((None, "请选择".into()))
                        .chain(
                            Category::ALL
                                .into_iter()
                                .map(|category| (Some(category), category.name().into())),
                        )
                        .collect(),
                    Some(draft.category),
                    fill(cx, |draft, value: Option<Category>| draft.category = value),
                )
                .bare()
                .invalid(category.is_some()),
            )
            .required()
            .invalid(category)
            .row(
                "数量",
                number_field(
                    p,
                    "order-quantity",
                    "",
                    draft.quantity,
                    0.0,
                    999.0,
                    1.0,
                    Some("件".into()),
                    fill(cx, |draft, value| draft.quantity = value),
                )
                .invalid(quantity.is_some()),
            )
            .required()
            .invalid(quantity)
            .row(
                "单价",
                number_field(
                    p,
                    "order-price",
                    "",
                    draft.price,
                    0.0,
                    99_999.0,
                    1.0,
                    Some("元".into()),
                    fill(cx, |draft, value| draft.price = value),
                )
                .invalid(price.is_some()),
            )
            .required()
            .invalid(price)
            .row(
                "折扣",
                slider_field(
                    p,
                    "order-discount",
                    "",
                    draft.discount,
                    0.0,
                    150.0,
                    5.0,
                    Some("%".into()),
                    fill(cx, |draft, value| draft.discount = value),
                )
                .bare()
                .invalid(discount.is_some()),
            )
            .invalid(discount)
            .row(
                "结算方式",
                segmented(
                    p,
                    "order-payment",
                    [
                        Payment::WeChat,
                        Payment::Alipay,
                        Payment::Card,
                        Payment::OnDelivery,
                    ]
                    .into_iter()
                    .map(|payment| (payment, payment.name().into()))
                    .collect(),
                    Some(draft.payment),
                    fill(cx, |draft, value| draft.payment = value),
                ),
            )
            .row(
                "开发票",
                property_switch(
                    p,
                    "order-invoice",
                    draft.invoice,
                    fill(cx, |draft, value| draft.invoice = value),
                ),
            )
            .section(
                "order-more",
                "其他",
                is_open("order-more"),
                toggle_section(cx, "order-more"),
            )
            .row(
                "同意条款",
                div().text_sm().text_color(p.accent_bg).child(terms_link),
            )
            .leading(property_check(
                "order-terms",
                draft.terms,
                fill(cx, |draft, value| draft.terms = value),
            ))
            .required()
            .invalid(terms);

        // 右边几块：小标题底下接一块面板。
        let block = |title: &'static str, panel: AnyElement| {
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .child(panel)
        };
        // 三栏并排放不下就换行：窄窗口里一块一块上下排，不挤在一起。
        sheet(p, "form-page")
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(heading(p, "表单"))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(div().text_sm().text_color(p.text_muted).child("校验时机"))
                            .child(segmented(
                                p,
                                "order-check",
                                vec![
                                    (Check::WhileTyping, "填的时候".into()),
                                    (Check::AfterSave, "点了保存以后".into()),
                                ],
                                Some(self.order.check),
                                {
                                    let view = view.clone();
                                    move |check, _, cx| {
                                        view.update(cx, |this, cx| {
                                            this.order.check = check;
                                            cx.notify();
                                        })
                                    }
                                },
                            )),
                    ),
            )
            .child(para(
                p,
                "行上标必填、写出错说明，输入构件自己描红框，提交栏固定在面板底下、不跟着滚。"
                    .into(),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(12.0))
                    .child(div().w(px(380.0)).h(height).child(form))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(300.0))
                            .child(block("出错的控件", self.invalid_samples())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(310.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(block("提交栏", self.footer_samples(cx)))
                            .child(block("名称在左", self.inline_samples()))
                            .child(block("卡片式", self.card_samples())),
                    ),
            )
            .into_any_element()
    }

    /// 「保存」：每一项都标出来，有错的留在页面上；都对了等一下再报保存好了。
    fn save_order(&mut self, cx: &mut Context<Self>) {
        self.order.tried = true;
        self.order.saved = false;
        let failed = self.order.draft.check().count();
        if failed > 0 {
            self.shared
                .note(format!("点了保存：还有 {failed} 项没填对"), cx);
        } else {
            self.order.busy = true;
            self.shared.note("点了保存：正在保存", cx);
            // 保存要一会儿：这里等一下再报好了。
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(800))
                    .await;
                this.update(cx, |this, cx| {
                    this.order.busy = false;
                    this.order.saved = true;
                    this.shared.note("保存好了", cx);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// 「重置」「取消」：回到刚打开的样子，算没点过保存。
    fn reset_order(&mut self, which: &'static str, cx: &mut Context<Self>) {
        self.order.draft = Draft::new();
        self.order.tried = false;
        self.order.saved = false;
        self.shared
            .note(format!("点了{which}：表单回到刚打开的样子"), cx);
        cx.notify();
    }

    /// 每一种输入构件出错的样子（名称在上的设计工具样式）：带框的自己描红框，行上再写说明；
    /// 没有框的靠名称和说明。
    fn invalid_samples(&self) -> AnyElement {
        let p = self.shared.palette();
        let note = || Some(SharedString::from("这一项填得不对"));
        PropertyPanel::new(p, PropertyStyle::designer(), "sample-invalid")
            .section("sample-boxed", "带框的", true, |_, _, _| {})
            .row(
                "文字",
                text_field(p, "sample-text", "", "", "甲", |_, _, _| {})
                    .bare()
                    .invalid(true),
            )
            .required()
            .invalid(note())
            .row(
                "数值",
                number_field(
                    p,
                    "sample-number",
                    "",
                    12.0,
                    0.0,
                    20.0,
                    1.0,
                    None,
                    |_, _, _| {},
                )
                .invalid(true),
            )
            .invalid(note())
            .row(
                "下拉",
                select_field(
                    p,
                    "sample-select",
                    "",
                    vec![(1, "甲".into())],
                    Some(1),
                    |_, _, _| {},
                )
                .bare()
                .invalid(true),
            )
            .invalid(note())
            .row(
                "滑杆",
                slider_field(
                    p,
                    "sample-slider",
                    "",
                    150.0,
                    0.0,
                    200.0,
                    1.0,
                    None,
                    |_, _, _| {},
                )
                .bare()
                .invalid(true),
            )
            .invalid(note())
            .section("sample-plain", "没有框的", true, |_, _, _| {})
            .row(
                "分段",
                segmented(
                    p,
                    "sample-seg",
                    vec![(1, "甲".into()), (2, "乙".into())],
                    None,
                    |_, _, _| {},
                )
                .invalid(true),
            )
            .required()
            .invalid(note())
            .row(
                "开关",
                property_switch(p, "sample-switch", false, |_, _, _| {}),
            )
            .invalid(note())
            .row("勾选", div())
            .leading(property_check("sample-check", false, |_, _, _| {}))
            .required()
            .invalid(note())
            .into_any_element()
    }

    /// 提交栏的三种状态：普通、提交中、点不动。每块是一小面板，只有一行说明和底下的提交栏。
    fn footer_samples(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let view = cx.entity();
        let sample = |id: &'static str, caption: &'static str, footer: FormFooter| {
            div()
                .rounded(p.r_md)
                .border_1()
                .border_color(p.border)
                .bg(p.panel_bg)
                .overflow_hidden()
                .child(
                    PropertyPanel::new(p, PropertyStyle::designer(), id)
                        .content(
                            div()
                                .h(px(20.0))
                                .flex()
                                .items_center()
                                .text_xs()
                                .text_color(p.text_muted)
                                .child(caption),
                        )
                        .footer(footer),
                )
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(sample(
                "sample-foot-plain",
                "普通：小字在左，按钮在右",
                FormFooter::new(p, "sample-actions-plain")
                    .note("还有 2 项没填对")
                    .note_color(p.danger)
                    .reset("重置", said(&view, "点了样例提交栏的重置"))
                    .submit("保存", said(&view, "点了样例提交栏的保存")),
            ))
            .child(sample(
                "sample-foot-busy",
                "提交中：转圈，都点不动",
                FormFooter::new(p, "sample-actions-busy")
                    .note("正在保存")
                    .reset("重置", said(&view, "点了样例提交栏的重置"))
                    .submit("保存", said(&view, "点了样例提交栏的保存"))
                    .busy(true),
            ))
            .child(sample(
                "sample-foot-off",
                "点不动：没有要保存的改动",
                FormFooter::new(p, "sample-actions-off")
                    .note("没有要保存的改动")
                    .reset("重置", said(&view, "点了样例提交栏的重置"))
                    .submit("保存", said(&view, "点了样例提交栏的保存"))
                    .disabled(true),
            ))
            .into_any_element()
    }

    /// 名称在左的排法（检查器样式）出错的样子：一行必填的，一行出错的。
    fn inline_samples(&self) -> AnyElement {
        let p = self.shared.palette();
        PropertyPanel::new(p, PropertyStyle::inspector(), "sample-inline")
            .section("sample-inline-customer", "客户", true, |_, _, _| {})
            .row(
                "联系人",
                text_field(p, "sample-inline-name", "", "", "张三", |_, _, _| {}).bare(),
            )
            .required()
            .row(
                "手机号",
                text_field(p, "sample-inline-phone", "", "", "1380013800", |_, _, _| {})
                    .bare()
                    .invalid(true),
            )
            .required()
            .invalid(Some("手机号是 11 位数字"))
            .into_any_element()
    }

    /// 卡片式的排法（设置样式）出错的样子：一行必填的，一行出错的。
    fn card_samples(&self) -> AnyElement {
        let p = self.shared.palette();
        PropertyPanel::new(p, PropertyStyle::settings(), "sample-card")
            .section("sample-card-order", "订单", true, |_, _, _| {})
            .row(
                "商品分类",
                select_field(
                    p,
                    "sample-card-category",
                    "",
                    vec![(1, "实物".into())],
                    Some(1),
                    |_, _, _| {},
                )
                .bare(),
            )
            .required()
            .row(
                "数量",
                number_field(
                    p,
                    "sample-card-quantity",
                    "",
                    0.0,
                    0.0,
                    999.0,
                    1.0,
                    Some("件".into()),
                    |_, _, _| {},
                )
                .invalid(true),
            )
            .required()
            .invalid(Some("数量至少 1 件"))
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

impl Page {
    /// 「日志控制台」：一个推流任务的运行日志占大半页，工具栏能加行、清空、复制；再摆一个空的、一个窄的样例。
    fn console_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let lines = Rc::new(self.console.lines.clone());
        let count = lines.len();
        let copy = cx.listener(|this, _: &ClickEvent, _, cx| {
            let text = this.console.text();
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            let copied = this.console.lines.len();
            this.shared.note(format!("复制了 {copied} 行日志"), cx);
            cx.notify();
        });
        let main = div()
            .id("console-main")
            .flex_1()
            .min_h(px(160.0))
            .w_full()
            .flex()
            .flex_col()
            .child(
                LogConsole::new(p, "console-log")
                    .rows(count)
                    .line({
                        let lines = Rc::clone(&lines);
                        move |ix| lines[ix].clone()
                    })
                    .follow(true)
                    .empty("暂无运行日志")
                    .actions([
                        Button::new("console-add")
                            .small()
                            .outline()
                            .label("来一条")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.console.push(1);
                                cx.notify();
                            })),
                        Button::new("console-add-100")
                            .small()
                            .outline()
                            .label("来 100 条")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.console.push(100);
                                cx.notify();
                            })),
                        Button::new("console-clear")
                            .small()
                            .outline()
                            .label("清空")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.console.clear();
                                cx.notify();
                            })),
                        Button::new("console-copy")
                            .small()
                            .outline()
                            .label("复制")
                            .on_click(copy),
                    ]),
            );
        let narrow = Rc::new(narrow_log());
        let narrow_count = narrow.len();
        let caption = |text: &'static str| div().text_xs().text_color(p.text_muted).child(text);
        let samples = div()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(caption("空的：一行都没有时写的一句话"))
                    .child(
                        div().h(px(120.0)).w_full().child(
                            LogConsole::new(p, "console-empty")
                                .rows(0)
                                .empty("暂无运行日志"),
                        ),
                    ),
            )
            .child(
                div()
                    .w(px(300.0))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(caption("窄的：长的行换行，不出界"))
                    .child(
                        div().h(px(120.0)).w_full().child(
                            LogConsole::new(p, "console-narrow")
                                .rows(narrow_count)
                                .line({
                                    let narrow = Rc::clone(&narrow);
                                    move |ix| narrow[ix].clone()
                                })
                                .follow(true),
                        ),
                    ),
            );
        div()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(16.0))
            .text_color(p.text_primary)
            .child(heading(p, "日志控制台"))
            .child(para(
                p,
                "LogConsole 给它行数和一个取行的闭包，一行是「时间 级别 文字」，等宽字体。贴着最新的一行：往上翻了右下角出「回到最新」，点了回去接着跟；长的行换行、不出界；只画看得见的行，一万行也不卡。工具栏上的按钮是应用自己的。".into(),
            ))
            .child(main)
            .child(samples)
            .into_any_element()
    }

    /// 「预览舞台」：上面三块舞台（横画面、竖画面、遮罩），中间一块没有画面的、一块 HUD 压满的、一块铺满的，
    /// 下面单独摆提示和横栏、占位块、状态标签。
    fn stage_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.shared.palette();
        let view = cx.entity();
        let card = |caption: &'static str, min_w: f32, body: AnyElement| {
            div()
                .flex_grow(1.0)
                .flex_basis(px(min_w))
                .min_w(px(min_w))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(div().text_xs().text_color(p.text_muted).child(caption))
                // 同一行里说明占的行数不一样多时卡片还是一样高：正文撑满剩下的一块，贴着底摆。
                .child(
                    div()
                        .flex_1()
                        .min_h(px(0.0))
                        .flex()
                        .flex_col()
                        .justify_end()
                        .child(body),
                )
        };
        let row = |items: Vec<AnyElement>| div().flex().flex_wrap().gap(px(12.0)).children(items);
        let boxed = |body: AnyElement| {
            div()
                .flex_1()
                .rounded(p.r_md)
                .border_1()
                .border_color(p.border)
                .child(body)
                .into_any_element()
        };
        let framed = |height: f32, stage: Stage| {
            div()
                .h(px(height))
                .flex()
                .flex_col()
                .child(stage)
                .into_any_element()
        };
        let tags = |texts: Vec<AnyElement>| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .children(texts)
        };

        let wide = Stage::new(p, "stage-wide")
            .fit(16.0 / 9.0)
            .picture(|w, h, _, _| scenery(w, h, false, Some("横画面 1920×1080")))
            .top_left(StatusTag::new(p, "输出").solid().danger())
            .top_right(StatusTag::new(p, "预览").solid().info());
        let tall = Stage::new(p, "stage-tall")
            .fit(9.0 / 16.0)
            .picture(|w, h, _, _| scenery(w, h, true, Some("竖画面 1080×1920")))
            .top_left(StatusTag::new(p, "直播中").solid().ok().dot())
            .bottom_right(StatusTag::new(p, "网络不稳").solid().warn());
        let cover = Stage::new(p, "stage-cover")
            .fit(16.0 / 9.0)
            .picture(|w, h, _, _| scenery(w, h, false, None))
            .scrim(
                Scrim::new(p)
                    .id("stage-scrim")
                    .on_click(said(&view, "点了遮罩本身：当作不停止"))
                    .child(
                        div()
                            .id("stage-confirm")
                            .w(px(236.0))
                            .max_w_full()
                            .p(px(14.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .bg(p.panel_bg)
                            .rounded(p.r_lg)
                            .border_1()
                            .border_color(p.border)
                            .text_color(p.text_primary)
                            .shadow_lg()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                    .child("停止推流？"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_muted)
                                    .child("6 路画面会一起停掉。"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_end()
                                    .gap(px(8.0))
                                    .child(
                                        Button::new("stage-keep")
                                            .small()
                                            .outline()
                                            .label("继续推流")
                                            .on_click(clicking(said(
                                                &view,
                                                "点了遮罩里的「继续推流」",
                                            ))),
                                    )
                                    .child(
                                        Button::new("stage-stop")
                                            .small()
                                            .danger()
                                            .label("停止")
                                            .on_click(clicking(said(
                                                &view,
                                                "点了遮罩里的「停止」",
                                            ))),
                                    ),
                            ),
                    ),
            );
        let waiting = Stage::new(p, "stage-waiting")
            .message("还没有画面", "在视图栏里选一路画面，或者等采集设备连上。");
        let full = Stage::new(p, "stage-full")
            .picture(|w, h, _, _| scenery(w, h, false, Some("铺满画框")))
            .top_left(StatusTag::new(p, "输出").solid().danger())
            .top_right(StatusTag::new(p, "直播中").solid().ok().dot());
        let everywhere = Stage::new(p, "stage-hud")
            .fit(16.0 / 9.0)
            .picture(|w, h, _, _| scenery(w, h, false, None))
            .top_left(StatusTag::new(p, "输出").solid().danger())
            .top_left(StatusTag::new(p, "预览").solid().info())
            .top(HudPill::new(p, "按空格键退出全屏").icon(IconName::Keyboard.path()))
            .top_right(StatusTag::new(p, "直播中").solid().ok().dot())
            .bottom_left(HudPill::new(p, "00:12:34").icon(IconName::Timer.path()))
            // 这一块窄窗口下只有三百来点宽，横栏放两个短的才不挤。
            .bottom(HudBar::new(p).child("1080p").child("60 fps"))
            .bottom_right(StatusTag::new(p, "码率偏高").solid().warn());

        // 状态标签：淡底、实底、自己给颜色的，一行对着一行；每行左边写明是哪一种。
        let kind = |label: &'static str, items: Vec<AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(40.0))
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(p.text_muted)
                        .child(label),
                )
                .child(tags(items))
        };
        let five = |solid: bool| {
            let tag = |text, severity| {
                let tag = StatusTag::new(p, text).severity(severity);
                match solid {
                    true => tag.solid(),
                    false => tag,
                }
                .into_any_element()
            };
            vec![
                tag("已取消", Severity::Neutral),
                tag("已发货", Severity::Info),
                tag("已完成", Severity::Ok),
                tag("待付款", Severity::Warn),
                tag("已作废", Severity::Danger),
            ]
        };
        let own = |text, color| {
            vec![
                StatusTag::new(p, text).color(color).into_any_element(),
                StatusTag::new(p, text)
                    .solid()
                    .color(color)
                    .into_any_element(),
            ]
        };
        let mut custom = Vec::new();
        for (text, color) in [
            ("草稿", rgb(0x7c3aed)),
            ("待审", rgb(0x0891b2)),
            ("归档", rgb(0x6b7280)),
        ] {
            custom.extend(own(text, color));
        }
        let solid = boxed(
            div()
                .p(px(12.0))
                .flex_1()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(10.0))
                .child(kind("淡底", five(false)))
                .child(kind("实底", five(true)))
                .child(kind("自定义", custom))
                .into_any_element(),
        );
        let pieces = boxed(
            div()
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(tags(vec![
                    HudPill::new(p, "按空格键退出全屏").into_any_element(),
                    HudPill::new(p, "已锁定")
                        .icon(IconName::Lock.path())
                        .into_any_element(),
                    HudPill::new(p, "00:12:34")
                        .icon(IconName::Timer.path())
                        .into_any_element(),
                ]))
                .child(
                    HudBar::new(p)
                        .child("1920×1080")
                        .child("60 fps")
                        .child("6.0 Mbps"),
                )
                // 这一块舞台摆在应用背景色上，不是页面的底色：圆角外头那一小块得让舞台知道底下是什么颜色。
                .child(
                    div()
                        .p(px(6.0))
                        .max_w(px(340.0))
                        .bg(p.app_bg)
                        .rounded(p.r_sm)
                        .child(
                            div().h(px(56.0)).flex().flex_col().child(
                                Stage::new(p, "stage-squeezed")
                                    .backdrop(p.app_bg)
                                    .picture(|w, h, _, _| scenery(w, h, true, None))
                                    .top_left(HudPill::new(
                                        p,
                                        "这是一段放不下的长提示，看它怎么让位",
                                    ))
                                    .top_right(
                                        HudPill::new(p, "00:12:34").icon(IconName::Timer.path()),
                                    ),
                            ),
                        ),
                )
                .into_any_element(),
        );
        let slot = |caption: &'static str, card: HudCard| {
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(div().w(px(76.0)).h(px(108.0)).child(card))
                .child(
                    div()
                        .w(px(76.0))
                        .text_center()
                        .text_xs()
                        .text_color(p.text_faint)
                        .child(caption),
                )
        };
        let cards = boxed(
            div()
                .p(px(12.0))
                .flex()
                .flex_row()
                .items_start()
                .gap(px(10.0))
                .child(slot(
                    "没选中",
                    HudCard::new(p, "摄像头")
                        .icon(IconName::Camera.path())
                        .hint("等待首帧"),
                ))
                .child(slot(
                    "选中",
                    HudCard::new(p, "桌面采集")
                        .icon(IconName::Monitor.path())
                        .hint("等待首帧")
                        .selected(true),
                ))
                .child(slot(
                    "提示用警示色",
                    HudCard::new(p, "窗口采集")
                        .icon(IconName::Image.path())
                        .hint("窗口关了")
                        .hint_color(p.warn),
                ))
                .into_any_element(),
        );
        // 内容长的页都摆在能滚的 sheet 里：窗口矮了能滚到头，滚动条常显、放得下时不露。
        sheet(p, "stage-scroll")
            .child(heading(p, "预览舞台"))
            .child(
                div()
                    .max_w(px(1000.0))
                    .text_sm()
                    .text_color(p.text_muted)
                    .child("预览舞台是一块深色的画框，画面摆在中间：画面按给的比例缩放、居中，出不了框，放不下的地方露出舞台的底色；没有画面时正中写一段话；遮罩盖满一层，点它本身报回调；小牌、提示、横栏钉在四个角和上下两条边上，同一条边上放几样就横着排，窄了长的先截断。"),
            )
            // 每栏的起步宽度和最小宽度一样：窗口窄了卡片换行，换了行还是按这个比例分。
            .child(row(vec![
                card(
                    "横画面：两边露出舞台的底色",
                    190.0,
                    framed(156.0, wide),
                )
                .into_any_element(),
                card(
                    "竖画面：暗画面上压着实底的小牌",
                    190.0,
                    framed(156.0, tall),
                )
                .into_any_element(),
                card(
                    "遮罩：盖住画面，正中一块内容",
                    190.0,
                    framed(156.0, cover),
                )
                .into_any_element(),
            ]))
            .child(row(vec![
                card(
                    "没有画面：正中一段话",
                    160.0,
                    framed(148.0, waiting),
                )
                .into_any_element(),
                card(
                    "四个角和两条边都压了东西：同一条边上放几样就横着排",
                    295.0,
                    framed(148.0, everywhere),
                )
                .into_any_element(),
                card(
                    "铺满画框，圆角照样裁",
                    140.0,
                    framed(148.0, full),
                )
                .into_any_element(),
            ]))
            .child(row(vec![
                card(
                    "提示和横栏：窄了长的先截断",
                    300.0,
                    pieces,
                )
                .into_any_element(),
                card(
                    "占位块：没选中的和选中的并排",
                    252.0,
                    cards,
                )
                .into_any_element(),
                card(
                    "状态标签：淡底和实底对着排",
                    364.0,
                    solid,
                )
                .into_any_element(),
            ]))
            .into_any_element()
    }

    /// 「HUD 样式」：五套现成的加一块自己调透明的，每块里一座舞台、一块占位块、提示、横栏、小牌。
    fn hud_page(&self) -> AnyElement {
        let p = self.shared.palette();
        // 一块的起步宽度和最小宽度一样：窗口窄了换成一行一块，换了行还是按这个比例分。
        const WIDE: f32 = 496.0;
        let cyan = rgb(0x22d3ee);
        let samples: [(&'static str, &'static str, bool, HudStyle); 6] = [
            (
                "plain",
                "默认 plain：小圆角、一圈细线、调色板给的那个底",
                false,
                HudStyle::plain(),
            ),
            (
                "capsule",
                "胶囊 capsule：两头全圆、不描边",
                false,
                HudStyle::capsule(),
            ),
            (
                "broadcast",
                "导播 broadcast：直角、不透明的底（opacity 1）、左边一条强调色的竖线",
                false,
                HudStyle::broadcast(),
            ),
            (
                "sci-fi",
                "科幻 sci_fi：切角、强调色的描边、发光、字前一截短线；强调色另给了青色",
                false,
                HudStyle {
                    accent: Some(cyan),
                    ..HudStyle::sci_fi()
                },
            ),
            (
                "viewfinder",
                "取景器 viewfinder：四个角的括号、底留七成半、等宽字体；强调色另给了青色",
                false,
                HudStyle {
                    accent: Some(cyan),
                    ..HudStyle::viewfinder()
                },
            ),
            (
                "clear",
                "透明 opacity 0：取景器那套把底色调没，只剩括号和字（配暗画面）",
                true,
                HudStyle {
                    opacity: Some(0.0),
                    accent: Some(cyan),
                    ..HudStyle::viewfinder()
                },
            ),
        ];
        sheet(p, "hud-scroll")
            .child(heading(p, "HUD 样式"))
            .child(
                div()
                    .max_w(px(1000.0))
                    .text_sm()
                    .text_color(p.text_muted)
                    .child("压在画面上的东西有五套现成的样式（HudStyle）：形状、边线、底色多透明（opacity，0 全透明、1 不透明，不给照调色板）、发光、字前面的记号、字体。提示、横栏、占位块调 .style(..)，实底的小牌调 .hud(..)，舞台调 .style(..) 连画框一起换；颜色还是取自调色板，强调色可以另给。最后一块是拿取景器那套把 opacity 设成 0。"),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(12.0))
                    .children(samples.into_iter().map(|(key, caption, night, look)| {
                        let named = |suffix: &'static str| {
                            ElementId::Name(format!("hud-{key}-{suffix}").into())
                        };
                        // 舞台：画框跟着样式走，角上和底边压着小牌、提示、横栏。
                        let stage = Stage::new(p, named("stage"))
                            .style(look)
                            .picture(move |w, h, _, _| scenery(w, h, night, None))
                            .top_left(StatusTag::new(p, "输出").solid().danger().hud(look))
                            .top_right(
                                HudPill::new(p, "00:12:34")
                                    .icon(IconName::Timer.path())
                                    .style(look),
                            )
                            .bottom(
                                HudBar::new(p)
                                    .style(look)
                                    .child("1920×1080")
                                    .child("60 fps"),
                            );
                        // 散件：占位块、小牌、带图标的提示、横栏。它们是压在画面上的东西（字是 `hud_text`，
                        // 浅色主题里也是白的），所以和舞台一样摆在深色的底上，不直接摆在页面上。
                        div()
                            .flex_grow(1.0)
                            .flex_basis(px(WIDE))
                            .min_w(px(WIDE))
                            .p(px(12.0))
                            .rounded(p.r_md)
                            .border_1()
                            .border_color(p.border)
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(div().text_xs().text_color(p.text_muted).child(caption))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_start()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .w(px(240.0))
                                            .h(px(128.0))
                                            .flex()
                                            .flex_col()
                                            .child(stage),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .h(px(128.0))
                                            .p(px(6.0))
                                            .rounded(p.r_md)
                                            .bg(p.stage_bg)
                                            .flex()
                                            .flex_row()
                                            .items_start()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .flex_shrink_0()
                                                    .w(px(64.0))
                                                    .h(px(116.0))
                                                    .child(
                                                        HudCard::new(p, "摄像头")
                                                            .icon(IconName::Camera.path())
                                                            .hint("等待首帧")
                                                            .selected(true)
                                                            .style(look),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w(px(0.0))
                                                    .flex()
                                                    .flex_col()
                                                    .items_start()
                                                    .gap(px(6.0))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .flex_col()
                                                            .items_start()
                                                            .gap(px(4.0))
                                                            .child(
                                                                StatusTag::new(p, "直播中")
                                                                    .solid()
                                                                    .ok()
                                                                    .dot()
                                                                    .hud(look),
                                                            )
                                                            .child(
                                                                StatusTag::new(p, "码率偏高")
                                                                    .solid()
                                                                    .warn()
                                                                    .hud(look),
                                                            ),
                                                    )
                                                    .child(
                                                        HudPill::new(p, "按 F 退出全屏")
                                                            .icon(IconName::Keyboard.path())
                                                            .style(look),
                                                    )
                                                    .child(
                                                        HudBar::new(p)
                                                            .style(look)
                                                            .child("6.0 Mbps")
                                                            .child("12 ms"),
                                                    ),
                                            ),
                                    ),
                            )
                            .into_any_element()
                    })),
            )
            .into_any_element()
    }
}

/// 「预览舞台」页里当画面用的图：白天的山或者夜里的山，按舞台算好的宽、高铺满。
/// 颜色是这张样例画面自己的，不是构件的；真用的时候 `.picture(..)` 里给的是应用的一帧画面。
fn scenery(across: Pixels, tall: Pixels, night: bool, name: Option<&'static str>) -> AnyElement {
    let (sky_top, sky_bottom, orb, far, near, ink) = match night {
        true => (
            rgb(0x0a1030),
            rgb(0x2b3d7c),
            rgb(0xeef1f8),
            rgb(0x17284e),
            rgb(0x0a1526),
            rgb(0xdfe8ff),
        ),
        false => (
            rgb(0x7fc4f5),
            rgb(0xe6f3ff),
            rgb(0xffd66b),
            rgb(0x8ccf8f),
            rgb(0x3f9f5a),
            rgb(0x10324a),
        ),
    };
    let (w, h) = (f32::from(across), f32::from(tall));
    let dot = |size: f32, x: f32, y: f32, color: Rgba| {
        div()
            .absolute()
            .size(px(size))
            .rounded_full()
            .bg(color)
            .left(px(x))
            .top(px(y))
    };
    // 一座山是一个大圆，只露出顶上的一截。
    let hill = |color: Rgba, across: f32, seen: f32, at: f32| {
        div()
            .absolute()
            .size(px(across))
            .rounded_full()
            .bg(color)
            .left(px(w * at - across / 2.0))
            .bottom(px(seen - across))
    };
    let cloud = |x: f32, y: f32| {
        div()
            .absolute()
            .w(px(h * 0.34))
            .h(px(h * 0.09))
            .rounded_full()
            .bg(rgba(0xffffffd9))
            .left(px(w * x))
            .top(px(h * y))
    };
    div()
        .w(across)
        .h(tall)
        .relative()
        .overflow_hidden()
        .bg(linear_gradient(
            180.0,
            linear_color_stop(sky_top, 0.0),
            linear_color_stop(sky_bottom, 1.0),
        ))
        .when(night, |scene| {
            scene
                .child(dot(2.0, w * 0.1, h * 0.1, rgb(0xcdd8ff)))
                .child(dot(2.0, w * 0.26, h * 0.2, rgb(0x9fb2ea)))
                .child(dot(2.0, w * 0.4, h * 0.08, rgb(0xcdd8ff)))
                .child(dot(2.0, w * 0.56, h * 0.16, rgb(0x9fb2ea)))
                .child(dot(2.0, w * 0.88, h * 0.1, rgb(0xcdd8ff)))
        })
        .when(!night, |scene| {
            scene
                .child(cloud(w * 0.1, h * 0.12))
                .child(cloud(w * 0.52, h * 0.14))
        })
        .child(match across < tall {
            // 竖的画面窄，月亮挪到上头，不压着中间的字。
            true => dot(h * 0.2, w * 0.74 - h * 0.1, h * 0.1, orb),
            false => dot(h * 0.2, w * 0.82 - h * 0.1, h * 0.3, orb),
        })
        .child(hill(far, h * 2.6, h * 0.3, 0.74))
        .child(hill(near, h * 3.2, h * 0.2, 0.22))
        .when_some(name, |scene, name| {
            scene.child(
                div()
                    .absolute()
                    .left_0()
                    .top(px(h * 0.4))
                    .w_full()
                    .text_center()
                    .text_sm()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(ink)
                    .child(name),
            )
        })
        .into_any_element()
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
            tab_style: RefCell::new(TabVariant::Underline),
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
            Kind::Table,
            Kind::Form,
            Kind::Page,
            Kind::Console,
            Kind::Stage,
            Kind::Hud,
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
            // gpui-kit 自带构件的文字（分页、下拉的占位）跟着它的语言走，示例用中文。
            gpui_kit::component::set_locale("zh-CN");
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
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| Gallery::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
