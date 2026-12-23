//! 页签组：一行（或者一列）页签，旁边一块内容框。样子交给 [`TabStyle`]——内置下划线、药丸、着色、
//! 卡片、凸起几种，也可以自己写；选中的是哪一页存在应用自己的视图里，构件只报出点击和关闭。
//!
//! ```no_run
//! use anycms_gpui::{Palette, TabItem, TabPlacement, TabSet, TabVariant};
//! use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div, px, PathBuilder, Point,};
//!
//! struct Settings {
//!     palette: Palette,
//!     page: usize,
//! }
//!
//! impl Render for Settings {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         let view = cx.entity();
//!         TabSet::new(
//!             self.palette,
//!             "settings",
//!             vec![
//!                 TabItem::new("通用"),
//!                 TabItem::new("外观").badge("新"),
//!                 TabItem::new("快捷键").closable(),
//!             ],
//!         )
//!         .selected(self.page)
//!         .style(TabVariant::Raised)
//!         .placement(TabPlacement::Left)
//!         .on_change(move |ix, _, cx| {
//!             view.update(cx, |this, cx| {
//!                 this.page = ix;
//!                 cx.notify();
//!             })
//!         })
//!         .content(|ix, _, _| div().p(px(16.0)).child(["常规设置", "主题", "键位"][ix]).into_any_element())
//!     }
//! }
//! ```
//!
//! 要点：
//!
//! - 页签行可以在内容框的上、下、左、右：`placement`。页签多了就顺着排的方向滚动，换了页，当前页自动滚进视野。
//! - 键盘：`Tab` 进到页签行，顺着排的方向的箭头键在页签间移动，回车或空格选中；`Home` / `End` 跳到头尾。
//! - 页签的元素 id 是 `tabset-tab-序号`，关闭按钮是 `tabset-close-序号`，内容框是 `tabset-content`。
//! - 页签的无障碍名称是它的标题，关闭按钮是「关闭」加标题；标题和徽标登记成测试文字，
//!   各是一个 `Label` 节点（id 从页签的派生，加 `-label`、`-badge`），读屏软件念得到。

#[cfg(not(target_family = "wasm"))]
use std::time::Instant;
use std::{cell::RefCell, rc::Rc, time::Duration};
// wasm 上标准库的 `Instant::now()` 会 panic；`web_time` 在桌面就是 `std` 的再导出。
#[cfg(target_family = "wasm")]
use web_time::Instant;

use gpui_kit::base::{
    ElementExt as _, ScrollableMask, StyledExt as _, Tab, Tabs, TestTextExt as _,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Axis, Bounds, BoxShadow, Corners, Div, ElementId, Hsla,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, PathBuilder, Pixels,
    Point, Refineable as _, RenderOnce, Rgba, Role, ScrollHandle, SharedString, Stateful,
    StatefulInteractiveElement as _, StyleRefinement, Styled as _, TestSupportExt as _, Window,
    canvas, div, fill, point, px, size, svg,
};

use crate::fields::part;
use crate::palette::Palette;

pub mod style;

use style::{disabled_ink, mirror, mirror_frame};

pub use style::{
    Band, BarAnchor, BarStyle, Fillet, FrameStyle, Indicator, IndicatorAnchor, SIDE_WIDTH, TabLook,
    TabPlacement, TabStyle, TabVariant,
};

#[cfg(test)]
mod tests;

/// 选中标记从一页滑到另一页用多久。
const SLIDE: Duration = Duration::from_millis(180);
/// 把当前页滚进视野时，两端多留的空。
const REVEAL_MARGIN: f32 = 16.0;
/// 页签最宽这么宽，再长的标题截断。
const TAB_MAX_WIDTH: f32 = 220.0;
/// 放不下时页签最窄收到这么窄，再窄才滚动。
const TAB_MIN_WIDTH: f32 = 88.0;
/// 贴着标题的选中标记最短这么长。
const LABEL_MARK_MIN: f32 = 32.0;
/// 页签行上，页签和行首行尾控件之间的间距。
pub(crate) const BAR_GAP: f32 = 8.0;

pub(crate) type Callback = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type Content = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
/// 每个页签标题画在哪儿，给贴着标题的选中标记量长短用。
type LabelSlots = Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>;

/// 一页：标题，可以带图标、徽标、关闭按钮，标题前后还能各放一块自己的东西。
#[derive(Default)]
pub struct TabItem {
    label: SharedString,
    icon: Option<SharedString>,
    badge: Option<SharedString>,
    disabled: bool,
    closable: bool,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
}

impl TabItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Default::default()
        }
    }

    /// 标题前面的图标，svg 路径。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 标题后面的徽标。
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// 灰掉：点了没反应，键盘也跳过它。
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    /// 标题后面带一个关闭按钮，点了调 [`TabSet::on_close`]。
    pub fn closable(mut self) -> Self {
        self.closable = true;
        self
    }

    /// 标题最前面放的东西，排在图标前面。
    pub fn prefix(mut self, element: impl IntoElement) -> Self {
        self.prefix = Some(element.into_any_element());
        self
    }

    /// 标题后面放的东西，排在徽标和关闭按钮前面。
    pub fn suffix(mut self, element: impl IntoElement) -> Self {
        self.suffix = Some(element.into_any_element());
        self
    }
}

/// 页签组。`id` 要在窗口里唯一。
#[derive(IntoElement)]
pub struct TabSet {
    id: ElementId,
    palette: Palette,
    tabs: Vec<TabItem>,
    selected: usize,
    placement: TabPlacement,
    style: Rc<dyn TabStyle>,
    close_icon: SharedString,
    even: bool,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    content: Option<Content>,
    fill: bool,
    on_change: Option<Callback>,
    on_close: Option<Callback>,
}

/// 页签组：`selected` 是当前页的序号，点了哪一页调 `on_change`。
pub fn tabset(
    palette: Palette,
    id: impl Into<ElementId>,
    tabs: Vec<TabItem>,
    selected: usize,
    on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> TabSet {
    TabSet::new(palette, id, tabs)
        .selected(selected)
        .on_change(on_change)
}

impl TabSet {
    pub fn new(palette: Palette, id: impl Into<ElementId>, tabs: Vec<TabItem>) -> Self {
        Self {
            id: id.into(),
            palette,
            tabs,
            selected: 0,
            placement: TabPlacement::Top,
            style: Rc::new(TabVariant::Underline),
            close_icon: gpui_kit::assets::IconName::Close.path(),
            even: false,
            fill: false,
            leading: None,
            trailing: None,
            content: None,
            on_change: None,
            on_close: None,
        }
    }

    /// 当前页的序号；没有页或者超出了页数，当作哪一页都没选。
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    /// 换一种样子：内置的 [`TabVariant`]，或者自己实现的 [`TabStyle`]。
    pub fn style(mut self, style: impl TabStyle + 'static) -> Self {
        self.style = Rc::new(style);
        self
    }

    /// 页签行放在内容框的哪一边；默认在上。
    pub fn placement(mut self, placement: TabPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// 关闭按钮的图标，svg 路径；默认取 gpui-kit 自带的那一套。
    pub fn close_icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.close_icon = icon.into();
        self
    }

    /// 页签顺着排的方向平分整行。默认各占各的宽度，放不下就滚动。
    pub fn even(mut self) -> Self {
        self.even = true;
        self
    }

    /// 占满外层这个弹性容器（`div().flex()`、`div().flex_col()` 这类）主轴上剩下的那一段。
    /// 加的是 `flex_1`，只有弹性容器认：放进普通的块容器里不起作用，页签组还是只有内容那么大
    /// （不调它也是这样）。
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// 页签行最前面放的东西：一个「新建」按钮之类。
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// 页签行最后面放的东西。
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// 内容框：按当前页的序号画。不给就只有页签行。
    pub fn content(
        mut self,
        content: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Some(Box::new(content));
        self
    }

    /// 点了哪一页。不可点的页不报。
    pub fn on_change(mut self, on_change: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    /// 点了哪一页的关闭按钮，或者在这一页上按了鼠标中键。
    /// 构件自己不动页签，应用在回调里拿掉它。
    pub fn on_close(mut self, on_close: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(on_close));
        self
    }
}

/// 页签行的两个方向：`along` 顺着页签排，`inward` 从挨着内容的那条边往页签行里量。
#[derive(Clone, Copy)]
struct Axes {
    /// 页签竖着排。
    vertical: bool,
    /// 挨着内容的那条边在后头（横排的底边、竖排的右边）。
    edge_last: bool,
}

impl Axes {
    fn new(placement: TabPlacement) -> Self {
        match placement {
            TabPlacement::Top | TabPlacement::Left => Self {
                vertical: placement.vertical(),
                edge_last: true,
            },
            _ => Self {
                vertical: placement.vertical(),
                edge_last: false,
            },
        }
    }

    /// 一块矩形顺着页签排占了哪一段。
    fn along(self, rect: Bounds<Pixels>) -> (Pixels, Pixels) {
        match self.vertical {
            true => (rect.top(), rect.bottom()),
            false => (rect.left(), rect.right()),
        }
    }

    /// 一块矩形挨着内容的那条边在另一个方向上的位置。
    fn edge(self, rect: Bounds<Pixels>) -> Pixels {
        match (self.vertical, self.edge_last) {
            (true, true) => rect.right(),
            (true, false) => rect.left(),
            (false, true) => rect.bottom(),
            (false, false) => rect.top(),
        }
    }

    /// 顺着页签 `along`、从 `edge` 往里 `depth` 的那个点。
    fn point(self, along: Pixels, edge: Pixels, depth: Pixels) -> Point<Pixels> {
        let across = match self.edge_last {
            true => edge - depth,
            false => edge + depth,
        };
        match self.vertical {
            true => point(across, along),
            false => point(along, across),
        }
    }

    /// 顺着页签从 `start` 到 `end`、从 `edge` 往里 `depth` 到 `far` 的一块。
    fn rect(
        self,
        start: Pixels,
        end: Pixels,
        edge: Pixels,
        depth: Pixels,
        far: Pixels,
    ) -> Bounds<Pixels> {
        let (near, far) = match self.edge_last {
            true => (edge - far, edge - depth),
            false => (edge + depth, edge + far),
        };
        match self.vertical {
            true => Bounds {
                origin: point(near, start),
                size: size(far - near, end - start),
            },
            false => Bounds {
                origin: point(start, near),
                size: size(end - start, far - near),
            },
        }
    }

    /// 色带远端（离内容远的那头）前后两个角的圆角：那一头露在视野里才圆。
    fn far_corners(self, start_shown: bool, end_shown: bool, radius: Pixels) -> Corners<Pixels> {
        let pick = |shown: bool| if shown { radius } else { px(0.0) };
        let (zero, start, end) = (px(0.0), pick(start_shown), pick(end_shown));
        match (self.vertical, self.edge_last) {
            (false, true) => Corners {
                top_left: start,
                top_right: end,
                bottom_left: zero,
                bottom_right: zero,
            },
            (false, false) => Corners {
                top_left: zero,
                top_right: zero,
                bottom_left: start,
                bottom_right: end,
            },
            (true, true) => Corners {
                top_left: start,
                top_right: zero,
                bottom_left: end,
                bottom_right: zero,
            },
            (true, false) => Corners {
                top_left: zero,
                top_right: start,
                bottom_left: zero,
                bottom_right: end,
            },
        }
    }
}

/// 选中标记此刻滑到哪儿了。
#[derive(Default)]
struct Slider {
    selected: Option<usize>,
    /// 上一帧画的位置；还没画过是 `None`。
    last: Option<Bounds<Pixels>>,
    /// 正在从哪一块滑过来；没在滑是 `None`。
    from: Option<Bounds<Pixels>>,
    started: Option<Instant>,
}

impl Slider {
    /// 换页时从上一帧的位置起滑；头一回没得滑，直接落位。
    fn retarget(&mut self, selected: Option<usize>) {
        if self.selected != selected {
            self.from = self.last.filter(|_| self.selected.is_some());
            self.started = Some(Instant::now());
            self.selected = selected;
        }
    }

    /// 这一帧画的位置；滑完之后每次都落在 `target` 上。
    fn at(&mut self, target: Bounds<Pixels>, now: Instant) -> Bounds<Pixels> {
        let Some(from) = self.from else {
            self.last = Some(target);
            return target;
        };
        let t = now
            .saturating_duration_since(self.started.unwrap_or(now))
            .as_secs_f32()
            / SLIDE.as_secs_f32();
        let rect = if t < 1.0 {
            lerp(from, target, ease_out(t))
        } else {
            self.from = None;
            target
        };
        self.last = Some(rect);
        rect
    }

    fn sliding(&self) -> bool {
        self.from.is_some()
    }
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

fn lerp(from: Bounds<Pixels>, to: Bounds<Pixels>, t: f32) -> Bounds<Pixels> {
    let mix = |a: Pixels, b: Pixels| a + (b - a) * t;
    Bounds {
        origin: point(
            mix(from.origin.x, to.origin.x),
            mix(from.origin.y, to.origin.y),
        ),
        size: size(
            mix(from.size.width, to.size.width),
            mix(from.size.height, to.size.height),
        ),
    }
}

fn sized(rect: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    (rect.size.width > px(0.0) && rect.size.height > px(0.0)).then_some(rect)
}

/// 选中标记这一帧盖住的那一块：按贴法算出整块，再裁进页签行的视野。
fn mark_bounds(
    tab: Bounds<Pixels>,
    label: Option<Bounds<Pixels>>,
    bar: Bounds<Pixels>,
    view: Bounds<Pixels>,
    axes: Axes,
    indicator: Indicator,
) -> Option<Bounds<Pixels>> {
    let (start, end) = axes.along(tab);
    let full = match indicator.anchor {
        IndicatorAnchor::Tab => tab,
        IndicatorAnchor::Edge => {
            axes.rect(start, end, axes.edge(bar), px(0.0), indicator.thickness)
        }
        IndicatorAnchor::Label => {
            let (from, to) = label.map(|label| axes.along(label)).unwrap_or((start, end));
            // 标题太短的撑到最短，还是居中。
            let mid = (from + to) / 2.0;
            let half = px(LABEL_MARK_MIN / 2.0).max((to - from) / 2.0);
            axes.rect(
                mid - half,
                mid + half,
                axes.edge(tab),
                px(0.0),
                indicator.thickness,
            )
        }
    };
    sized(full.intersect(&view))
}

/// 色带切成几段、哪儿有凹角：每段顺着页签的范围和它两头远角要不要圆，凹角贴着当前页的哪一头。
#[derive(Debug, PartialEq)]
struct BandShape {
    segments: Vec<(Pixels, Pixels, bool, bool)>,
    /// `-1.0` 贴着当前页的前头，`1.0` 贴着后头。
    fillets: Vec<(Pixels, f32)>,
}

/// 色带从第一个页签排到最后一个；当前页把它截成前后两段，一直排到当前页的边上。
/// 每一段远端（离内容远的那头）的两个角是圆的，那一头露在视野里才圆；挨着当前页的近端是直角，
/// 由当前页的脚盖住。脚伸进视野外的那头干脆不画。
fn band_shape(
    start: Pixels,
    end: Pixels,
    selected: Option<(Pixels, Pixels)>,
    view: (Pixels, Pixels),
    fillet: Option<Pixels>,
) -> BandShape {
    let Some((tab_start, tab_end)) = selected else {
        return BandShape {
            segments: vec![(start, end, start >= view.0, end <= view.1)],
            fillets: Vec::new(),
        };
    };
    let mut shape = BandShape {
        segments: Vec::new(),
        fillets: Vec::new(),
    };
    if tab_start > start {
        shape
            .segments
            .push((start, tab_start, start >= view.0, tab_start <= view.1));
    }
    if end > tab_end {
        shape
            .segments
            .push((tab_end, end, tab_end >= view.0, end <= view.1));
    }
    if let Some(radius) = fillet {
        if tab_start - radius >= view.0 {
            shape.fillets.push((tab_start, -1.0));
        }
        if tab_end + radius <= view.1 {
            shape.fillets.push((tab_end, 1.0));
        }
    }
    shape
}

/// 页签背后那条色带：贴着挨着内容的那条边，从当前页的边上断开。
fn paint_band(
    window: &mut Window,
    scroll: &ScrollHandle,
    bar: Bounds<Pixels>,
    band: Band,
    axes: Axes,
    count: usize,
    selected: Option<usize>,
) {
    let view = scroll.bounds();
    let (view_start, view_end) = axes.along(view);
    let edge = axes.edge(bar);
    let mut block = |rect: Bounds<Pixels>, corners: Corners<Pixels>| {
        let Some(rect) = sized(rect) else {
            return;
        };
        window.paint_quad(
            fill(rect, band.color).corner_radii(corners.clamp_radii_for_quad_size(rect.size)),
        );
    };
    // 每个没选中的页签自己坐一块底，一块挨着一块：离内容远的那头两个角是圆的，挨着内容的那头是直的。
    // 选中的那块由它在前面盖着，不画。
    if band.per_tab {
        for ix in 0..count {
            if Some(ix) == selected {
                continue;
            }
            let Some(item) = scroll.bounds_for_item(ix) else {
                continue;
            };
            let (start, end) = axes.along(item);
            block(
                axes.rect(start, end, edge, px(0.0), band.thickness)
                    .intersect(&view),
                axes.far_corners(start >= view_start, end <= view_end, band.radius),
            );
        }
        return;
    }
    let (Some(first), Some(last)) = (
        scroll.bounds_for_item(0),
        scroll.bounds_for_item(count.saturating_sub(1)),
    ) else {
        return;
    };
    let shape = band_shape(
        axes.along(first).0,
        axes.along(last).1,
        selected
            .and_then(|ix| scroll.bounds_for_item(ix))
            .map(|tab| axes.along(tab)),
        (view_start, view_end),
        band.fillet.map(|fillet| fillet.radius),
    );
    for (from, to, round_start, round_end) in shape.segments {
        block(
            axes.rect(from, to, edge, px(0.0), band.thickness)
                .intersect(&view),
            axes.far_corners(round_start, round_end, band.radius),
        );
    }
}

/// 当前页的脚：贴着内容的那条边上，两头各一道内凹的弧，弯出去盖在旁边页签的角上。
/// 画在页签上面一层。
fn paint_feet(
    window: &mut Window,
    scroll: &ScrollHandle,
    bar: Bounds<Pixels>,
    band: Band,
    axes: Axes,
    count: usize,
    selected: Option<Bounds<Pixels>>,
) {
    let Some(fillet) = band.fillet else {
        return;
    };
    let (Some(first), Some(last)) = (
        scroll.bounds_for_item(0),
        scroll.bounds_for_item(count.saturating_sub(1)),
    ) else {
        return;
    };
    let view = scroll.bounds();
    let shape = band_shape(
        axes.along(first).0,
        axes.along(last).1,
        selected.map(|tab| axes.along(tab)),
        axes.along(view),
        Some(fillet.radius),
    );
    let edge = axes.edge(bar);
    for (at, side) in shape.fillets {
        paint_fillet(window, axes, edge, at, side, fillet);
    }
}

/// 四分之一圆弧的三次贝塞尔控制系数。
const KAPPA: f32 = 0.5523;

/// 当前页的一只脚：页签的边竖直下来，在离内容 `radius` 的地方开始向内凹着弯出去，
/// 到挨着内容的那条边收平，弯出去的这块是当前页的颜色。
/// 靠页签的直边伸进当前页 1 像素，接缝处才不透出一条线。
fn paint_fillet(
    window: &mut Window,
    axes: Axes,
    edge: Pixels,
    at: Pixels,
    side: f32,
    fillet: Fillet,
) {
    let radius = fillet.radius;
    let reach = at + side * radius;
    let inside = at - side * px(1.0);
    let bend = radius * KAPPA;
    let mut path = PathBuilder::fill();
    path.move_to(axes.point(inside, edge, radius));
    path.line_to(axes.point(inside, edge, px(0.0)));
    path.line_to(axes.point(reach, edge, px(0.0)));
    path.cubic_bezier_to(
        axes.point(at, edge, radius),
        axes.point(reach - side * bend, edge, px(0.0)),
        axes.point(at, edge, radius - bend),
    );
    path.close();
    let Ok(path) = path.build() else {
        return;
    };
    window.paint_path(path, fillet.color);
}

/// 把页签滚进视野：两头离边太近或者出了界就挪一挪。滚了返回 `true`。
fn reveal(scroll: &ScrollHandle, tab: Bounds<Pixels>, axes: Axes) -> bool {
    let (start, end) = axes.along(tab);
    let (view_start, view_end) = axes.along(scroll.bounds());
    let margin = px(REVEAL_MARGIN);
    let mut offset = match axes.vertical {
        true => scroll.offset().y,
        false => scroll.offset().x,
    };
    // 偏移往回（负方向）记：页签在视野后头就减，在前头出界就加。
    if start < view_start + margin {
        offset += view_start + margin - start;
    }
    if end > view_end - margin {
        offset -= end - view_end + margin;
    }
    let max = match axes.vertical {
        true => scroll.max_offset().y,
        false => scroll.max_offset().x,
    };
    offset = offset.clamp(-max, px(0.0));
    let (x, y) = match axes.vertical {
        true => (scroll.offset().x, offset),
        false => (offset, scroll.offset().y),
    };
    if (x, y) == (scroll.offset().x, scroll.offset().y) {
        return false;
    }
    scroll.set_offset(point(x, y));
    true
}

/// 画选中标记：换了页先把当前页滚进视野，再从上一帧的位置滑过去。
fn paint_mark(
    window: &mut Window,
    scroll: &ScrollHandle,
    slider: &RefCell<Slider>,
    selected: Option<usize>,
    axes: Axes,
    indicator: Indicator,
    place: impl FnOnce() -> Option<Bounds<Pixels>>,
) {
    let Some(ix) = selected else {
        *slider.borrow_mut() = Slider::default();
        return;
    };
    let Some(tab) = scroll.bounds_for_item(ix) else {
        slider.borrow_mut().last = None;
        return;
    };
    let mut state = slider.borrow_mut();
    // 换了页才把它滚进视野；平时滚到哪儿是用户的事。
    if state.selected != selected && reveal(scroll, tab, axes) {
        window.request_animation_frame();
    }
    state.retarget(selected);
    let Some(rect) = place().map(|rect| state.at(rect, Instant::now())) else {
        state.last = None;
        return;
    };
    if state.sliding() {
        window.request_animation_frame();
    }
    window.paint_quad(fill(rect, indicator.color).corner_radii(indicator.radius));
}

/// 一个页签里画的东西。`label` 是标题，`name` 是它的无障碍名称，其余都可以没有。
pub(crate) struct TabContent {
    pub(crate) label: AnyElement,
    pub(crate) name: SharedString,
    pub(crate) icon: Option<SharedString>,
    pub(crate) badge: Option<SharedString>,
    pub(crate) prefix: Option<AnyElement>,
    pub(crate) suffix: Option<AnyElement>,
}

/// 一个页签。`ids` 是页签自己的和它的关闭按钮的元素 id；`close` 给了才有关闭按钮：图标，和点了调的回调。
/// 返回的页签还能接着挂拖放。
#[allow(clippy::too_many_arguments)]
pub(crate) fn tab(
    ix: usize,
    ids: (ElementId, ElementId),
    content: TabContent,
    selected: bool,
    disabled: bool,
    look: &TabLook,
    vertical: bool,
    on_change: Option<Callback>,
    close: Option<(SharedString, Callback)>,
    label_slots: Option<LabelSlots>,
    p: Palette,
) -> Tab {
    let TabContent {
        label,
        name,
        icon,
        badge,
        prefix,
        suffix,
    } = content;

    let mut style = StyleRefinement::default().justify_start().gap(px(6.0));
    // 竖着排的页签占满页签行的宽度。
    if vertical {
        style = style.w_full();
    } else {
        style = style.max_w(px(TAB_MAX_WIDTH));
    }
    style.refine(&look.base);
    if selected {
        style.refine(&look.selected);
    }
    if disabled {
        style.refine(&look.disabled);
    }

    let accent: Hsla = p.accent_bg.into();
    let (tab_id, close_id) = ids;
    // 标题和徽标都是 `Label` 节点，id 从页签的派生。
    let label_id = part(&tab_id, "-label");
    let badge_id = part(&tab_id, "-badge");
    let close =
        close.map(|(icon, on_close)| (icon, on_close, SharedString::from(format!("关闭 {name}"))));
    let mut tab = Tab::new(tab_id)
        .accessibility_label(name.clone())
        .selected(selected)
        .disabled(disabled)
        .focus_visible(move |style| {
            style.shadow(vec![BoxShadow {
                color: accent,
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(1.0),
                inset: false,
            }])
        })
        .refine_style(&style);
    // 当前页和不可点的页不叠悬停的样子。
    if !selected && !disabled {
        let hover = look.hover.clone();
        tab = tab.hover(move |style| {
            let mut style = style;
            style.refine(&hover);
            style
        });
    }
    if let Some(on_change) = on_change {
        tab = tab.on_click(move |_, window, cx| on_change(ix, window, cx));
    }
    tab = tab.children(prefix);
    if let Some(icon) = icon {
        tab = tab.child(svg().path(icon).size(px(14.0)).flex_shrink_0().text_color(
            match disabled {
                true => disabled_ink(p),
                false => p.text_muted,
            },
        ));
    }
    // 标题画在哪儿要记下来，贴着标题的选中标记才知道自己多长。
    // 页签的名字已经有了（`accessibility_label`）；标题自己再挂一个 `Label` 节点，规矩统一。
    let label_node = div()
        .id(ElementId::Name(label_id))
        .test_support()
        .role(Role::Label)
        .aria_value(name.clone())
        .min_w_0()
        .truncate();
    let label_element = match label_slots {
        Some(slots) => label_node
            .relative()
            .on_prepaint(move |bounds, _, _| {
                if let Some(slot) = slots.borrow_mut().get_mut(ix) {
                    *slot = Some(bounds);
                }
            })
            .child(label)
            .into_any_element(),
        None => label_node.child(label).into_any_element(),
    };
    tab = tab.child(label_element).children(suffix);
    if let Some(badge) = badge {
        tab = tab.child(
            div()
                .id(ElementId::Name(badge_id))
                .test_support()
                .flex_shrink_0()
                .h(px(16.0))
                .px(px(5.0))
                .flex()
                .items_center()
                .rounded(px(8.0))
                .text_xs()
                .bg(Palette::tint(p.accent_bg, 0.16))
                .text_color(p.accent_bg)
                .role(Role::Label)
                .aria_value(badge.clone())
                .child(badge.clone().test_text(badge)),
        );
    }
    // 关闭按钮排在最后。鼠标中键也是关。
    if let Some((close_icon, on_close, close_name)) = close {
        tab = tab
            .on_mouse_down(MouseButton::Middle, {
                let on_close = on_close.clone();
                move |_, window, cx| {
                    cx.stop_propagation();
                    on_close(ix, window, cx);
                }
            })
            .child(
                div()
                    .id(close_id)
                    .test_support()
                    .role(Role::Button)
                    .aria_label(close_name)
                    .flex_shrink_0()
                    .size(px(16.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(p.r_sm)
                    .cursor_pointer()
                    .hover(move |style| style.bg(p.button_hover_bg))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        on_close(ix, window, cx);
                    })
                    .child(
                        svg()
                            .path(close_icon)
                            .size(px(10.0))
                            .text_color(p.text_muted),
                    ),
            );
    }
    tab
}

/// 一排会滚动的页签，连同垫在它背后、画在它上面的那几层。
///
/// 只管页签。页签行上别的东西（行首行尾的控件、投放区）由用的人自己排，
/// [`Self::under`] 和 [`Self::front`] 交出来的那几层要盖住整个页签行：色带和贴边的选中标记
/// 是从页签行挨着内容的那条边量起的。
pub(crate) struct TabStrip {
    id: ElementId,
    scroll: ScrollHandle,
    slider: Rc<RefCell<Slider>>,
    labels: Option<LabelSlots>,
    axes: Axes,
    gap: Pixels,
    anchor: BarAnchor,
    indicator: Option<Indicator>,
    band: Option<Band>,
    count: usize,
    selected: Option<usize>,
}

impl TabStrip {
    /// `selected` 是当前页在页签里的序号；哪页都没选是 `None`。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        id: ElementId,
        window: &mut Window,
        cx: &mut App,
        placement: TabPlacement,
        bar: &BarStyle,
        indicator: Option<Indicator>,
        band: Option<Band>,
        count: usize,
        selected: Option<usize>,
    ) -> Self {
        let scroll = window
            .use_keyed_state((id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let slider = window
            .use_keyed_state((id.clone(), "slider"), cx, |_, _| {
                Rc::new(RefCell::new(Slider::default()))
            })
            .read(cx)
            .clone();
        // 贴着标题的选中标记要知道每个标题画在哪儿。
        let labels =
            (indicator.is_some_and(|mark| mark.anchor == IndicatorAnchor::Label)).then(|| {
                window
                    .use_keyed_state((id.clone(), "labels"), cx, |_, _| {
                        Rc::new(RefCell::new(Vec::new())) as LabelSlots
                    })
                    .read(cx)
                    .clone()
            });
        if let Some(labels) = &labels {
            labels.borrow_mut().clear();
            labels.borrow_mut().resize(count, None);
        }
        Self {
            id,
            scroll,
            slider,
            labels,
            axes: Axes::new(placement),
            gap: bar.gap,
            anchor: bar.anchor,
            indicator,
            band,
            count,
            selected,
        }
    }

    pub(crate) fn labels(&self) -> Option<LabelSlots> {
        self.labels.clone()
    }

    /// 装页签的滚动框。`tabs` 是每个页签连同它的格位。
    pub(crate) fn strip(&self, tabs: Vec<AnyElement>, even: bool) -> Stateful<Div> {
        let vertical = self.axes.vertical;
        let anchor = self.anchor;
        let edge_last = self.axes.edge_last;
        div()
            .id((self.id.clone(), "strip"))
            .flex()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .gap(self.gap)
            .map(|strip| match vertical {
                true => strip.flex_col().w_full().overflow_y_scroll(),
                false => strip.flex_row().h_full().overflow_x_scroll(),
            })
            .scrollbar_width(px(0.0))
            .track_scroll(&self.scroll)
            .map(|strip| match (vertical, anchor) {
                (false, BarAnchor::Center) => strip.items_center(),
                (false, BarAnchor::Edge) => strip.items_end(),
                (true, BarAnchor::Center) => strip.items_stretch(),
                (true, BarAnchor::Edge) if edge_last => strip.items_end(),
                (true, BarAnchor::Edge) => strip.items_start(),
            })
            .children(tabs.into_iter().map(|tab| {
                div()
                    // 竖着排的格位占满页签行的宽度，页签在里头按页签行的对齐方式靠边。
                    .when(vertical, |slot| {
                        slot.w_full()
                            .flex()
                            .flex_row()
                            .map(|slot| match (anchor, edge_last) {
                                (BarAnchor::Edge, true) => slot.justify_end(),
                                (BarAnchor::Edge, false) => slot.justify_start(),
                                (BarAnchor::Center, _) => slot,
                            })
                    })
                    .when(even, |slot| slot.flex_1().min_w(px(0.0)).min_h(px(0.0)))
                    // 放不下时先收缩、标题截断，收到最窄才滚动；竖着排的页签厚薄不随标题变。
                    .when(!even, |slot| match vertical {
                        true => slot.flex_shrink_0(),
                        false => slot.min_w(px(TAB_MIN_WIDTH)),
                    })
                    .child(tab)
            }))
    }

    /// 页签的视野：裁掉滚出去的，横着排的时候鼠标滚轮左右滚。占多大由用的人定。
    pub(crate) fn viewport(&self, strip: Stateful<Div>) -> Div {
        let vertical = self.axes.vertical;
        let viewport = div()
            .relative()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .map(|viewport| match vertical {
                true => viewport.w_full(),
                false => viewport.h_full(),
            })
            .overflow_hidden()
            .child(strip);
        // 鼠标滚轮只有上下，横着排的时候拿它左右滚。
        match vertical {
            true => viewport,
            false => viewport
                .child(ScrollableMask::vertical_wheel(&self.scroll).id((self.id.clone(), "wheel"))),
        }
    }

    /// 垫在页签背后的：色带，和跟页签一样大、或者贴着边的选中标记。
    /// 换了页，选中标记先把当前页滚进视野，再从上一帧的位置滑过去。
    pub(crate) fn under(&self) -> Option<AnyElement> {
        let indicator = self
            .indicator
            .filter(|mark| mark.anchor != IndicatorAnchor::Label);
        (self.band.is_some() || indicator.is_some()).then(|| {
            let scroll = self.scroll.clone();
            let slider = Rc::clone(&self.slider);
            let band = self.band;
            let (axes, count, selected) = (self.axes, self.count, self.selected);
            canvas(
                |bar, _, _| bar,
                move |_, bar, window, _| {
                    if let Some(band) = band {
                        paint_band(window, &scroll, bar, band, axes, count, selected);
                    }
                    if let Some(indicator) = indicator {
                        let place = {
                            let scroll = scroll.clone();
                            move || {
                                scroll.bounds_for_item(selected?).and_then(|tab| {
                                    mark_bounds(tab, None, bar, scroll.bounds(), axes, indicator)
                                })
                            }
                        };
                        paint_mark(window, &scroll, &slider, selected, axes, indicator, place);
                    }
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .into_any_element()
        })
    }

    /// 画在页签上面一层的：当前页的脚，贴着标题的选中标记。
    pub(crate) fn front(&self) -> Vec<AnyElement> {
        let foot = self.band.filter(|band| band.fillet.is_some()).map(|band| {
            let scroll = self.scroll.clone();
            let selected = self.selected;
            let (axes, count) = (self.axes, self.count);
            canvas(
                |bar, _, _| bar,
                move |_, bar, window, _| {
                    paint_feet(
                        window,
                        &scroll,
                        bar,
                        band,
                        axes,
                        count,
                        selected.and_then(|ix| scroll.bounds_for_item(ix)),
                    );
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .into_any_element()
        });
        let mark = match (self.indicator, &self.labels) {
            (Some(indicator), Some(labels)) if indicator.anchor == IndicatorAnchor::Label => {
                let scroll = self.scroll.clone();
                let slider = Rc::clone(&self.slider);
                let labels = labels.clone();
                let (axes, selected) = (self.axes, self.selected);
                Some(
                    canvas(
                        |bar, _, _| bar,
                        move |_, bar, window, _| {
                            let place = {
                                let scroll = scroll.clone();
                                let labels = labels.clone();
                                move || {
                                    let tab = scroll.bounds_for_item(selected?)?;
                                    let label = labels.borrow().get(selected?).copied().flatten();
                                    mark_bounds(tab, label, bar, scroll.bounds(), axes, indicator)
                                }
                            };
                            paint_mark(window, &scroll, &slider, selected, axes, indicator, place);
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .into_any_element(),
                )
            }
            _ => None,
        };
        foot.into_iter().chain(mark).collect()
    }
}

/// 页签行挨着内容的那条边上的细线。
pub(crate) fn bar_line(placement: TabPlacement, color: Rgba) -> Div {
    match placement {
        TabPlacement::Top => div().absolute().left_0().right_0().bottom_0().h(px(1.0)),
        TabPlacement::Bottom => div().absolute().left_0().right_0().top_0().h(px(1.0)),
        TabPlacement::Left => div().absolute().top_0().bottom_0().right_0().w(px(1.0)),
        TabPlacement::Right => div().absolute().top_0().bottom_0().left_0().w(px(1.0)),
    }
    .bg(color)
}

impl RenderOnce for TabSet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            tabs,
            selected,
            placement,
            style,
            close_icon,
            even,
            fill,
            leading,
            trailing,
            content,
            on_change,
            on_close,
        } = self;
        let vertical = placement.vertical();
        let bar = style.bar(p);
        let bar = BarStyle {
            frame: mirror_frame(bar.frame, placement),
            ..bar
        };
        let indicator = style.indicator(p);
        let band = style.band(p, placement);
        let count = tabs.len();
        let selected = (selected < count).then_some(selected);
        let strip = TabStrip::new(
            id.clone(),
            window,
            cx,
            placement,
            &bar,
            indicator,
            band,
            count,
            selected,
        );
        let items = tabs
            .into_iter()
            .enumerate()
            .map(|(ix, item)| {
                let look = mirror(style.tab(p, placement), placement);
                let close = item
                    .closable
                    .then(|| on_close.clone())
                    .flatten()
                    .map(|on_close| (close_icon.clone(), on_close));
                tab(
                    ix,
                    (("tabset-tab", ix).into(), ("tabset-close", ix).into()),
                    TabContent {
                        label: item
                            .label
                            .clone()
                            .test_text(item.label.clone())
                            .into_any_element(),
                        name: item.label,
                        icon: item.icon,
                        badge: item.badge,
                        prefix: item.prefix,
                        suffix: item.suffix,
                    },
                    Some(ix) == selected,
                    item.disabled,
                    &look,
                    vertical,
                    on_change.clone(),
                    close,
                    strip.labels(),
                    p,
                )
                .into_any_element()
            })
            .collect();
        let under = strip.under();
        let front = strip.front();
        let viewport = strip.viewport(strip.strip(items, even)).flex_1();
        let line = bar.border.map(|color| bar_line(placement, color));
        let bar = Tabs::new((id.clone(), "bar"))
            .axis(match vertical {
                true => Axis::Vertical,
                false => Axis::Horizontal,
            })
            .relative()
            .flex()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .map(|row| match vertical {
                true => row.flex_col().w(bar.width),
                false => row.flex_row().h(bar.height),
            })
            .gap(px(BAR_GAP))
            .children(line)
            .children(under)
            .children(leading)
            .child(viewport)
            .children(front)
            .children(trailing)
            .refine_style(&bar.frame);

        let body = match (content, selected) {
            (Some(content), Some(ix)) => {
                let frame = style.frame(p);
                let joined = frame.joined;
                Some(
                    div()
                        .id("tabset-content")
                        .test_support()
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(0.0))
                        .bg(frame.bg)
                        .when_some(frame.border, |body, color| {
                            body.border_1().border_color(color)
                        })
                        .map(|body| match (placement, joined) {
                            (TabPlacement::Top, true) => body.border_t_0().rounded_b(frame.radius),
                            (TabPlacement::Bottom, true) => {
                                body.border_b_0().rounded_t(frame.radius)
                            }
                            (TabPlacement::Left, true) => body.border_l_0().rounded_r(frame.radius),
                            (TabPlacement::Right, true) => {
                                body.border_r_0().rounded_l(frame.radius)
                            }
                            _ => body.rounded(frame.radius),
                        })
                        .child(content(ix, window, cx))
                        .into_any_element(),
                )
            }
            _ => None,
        };
        let mut root = div()
            .id(id)
            .flex()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .when(fill, |root| root.flex_1())
            .map(|root| match vertical {
                true => root.flex_row(),
                false => root.flex_col(),
            });
        root = match placement {
            TabPlacement::Top | TabPlacement::Left => root.child(bar).children(body),
            _ => root.children(body).child(bar),
        };
        root
    }
}
