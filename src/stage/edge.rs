//! 压在画面上的东西怎么排成一排：HUD 的一条边、横栏里的几格。每样本来多宽要到布局之后才量得出，
//! 所以排版自己是个元素：先量，再分地方（长的先让、短的不动），最后各自摆好。

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AlignItems, AnyElement, App, AvailableSpace, Bounds, ContentMask, Display, Edges, Element,
    ElementId, FlexDirection, GlobalElementId, InspectorElementId, InteractiveElement as _,
    IntoElement, LayoutId, ParentElement as _, Pixels, Position, Size, Style, Styled as _,
    TestSupportExt as _, Window, div, point, px, relative,
};

use crate::fields::part;
use crate::palette::Palette;

/// 一条边的 HUD 占的高：每样东西上下居中在这条线上，比它高的也照这条线的中心摆。
const ROW: f32 = 24.0;
/// 同一份里相邻两样之间的间距。
const GAP: f32 = 6.0;
/// 差得不多就这么些：分到的地方比本来窄这么多以内，就照本来那么宽。
const NEAR: f32 = 8.0;
/// 差得多的那几方扣完之后至少还留这么宽，不然就不扣了，照平分的来。
const LEAST: f32 = 32.0;

// ---------------------------------------------------------------- 分地方

/// 几方分 `room` 这么多地方。每一方本来要 `natural` 那么多，占 `weight` 份（左右两份平分，就合起来占两份地方）。
/// 都放得下就照本来的；放不下时本来最宽的先让，让到和次宽的一样，再一起让。回来的不比本来宽。
///
/// 差得不多（[`NEAR`] 以内）的几方照本来那么宽，短的小牌不至于差零点几像素就被截成省略号；多出来的从
/// 差得多的那几方里按份扣，扣到有哪方剩得不足 [`LEAST`] 就不扣了。
pub(super) fn share(natural: &[f32], weight: &[f32], room: f32) -> Vec<f32> {
    let caps = level(natural, weight, room);
    let shortage = |ix: usize| natural[ix] - caps[ix];
    let short: Vec<usize> = (0..natural.len())
        .filter(|&ix| shortage(ix) > 0.0 && shortage(ix) <= NEAR)
        .collect();
    let long: Vec<usize> = (0..natural.len())
        .filter(|&ix| shortage(ix) > NEAR)
        .collect();
    if short.is_empty() || long.is_empty() {
        return caps;
    }
    let fixed: f32 = (0..natural.len())
        .filter(|ix| !long.contains(ix))
        .map(|ix| weight[ix] * natural[ix])
        .sum();
    let bulk: f32 = long.iter().map(|&ix| weight[ix]).sum();
    let left = room - fixed;
    if left / bulk < LEAST {
        return caps;
    }
    natural
        .iter()
        .enumerate()
        .map(|(ix, natural)| match long.contains(&ix) {
            true => left * weight[ix] / bulk,
            false => *natural,
        })
        .collect()
}

/// 平分的算法：本来最宽的先让，让到和次宽的一样，再一起让。
fn level(natural: &[f32], weight: &[f32], room: f32) -> Vec<f32> {
    if natural.is_empty() {
        return Vec::new();
    }
    let mut order: Vec<usize> = (0..natural.len()).collect();
    order.sort_by(|a, b| natural[*b].total_cmp(&natural[*a]));
    // 本来最宽的 count 方一起压到 `cap`，其余照本来。
    for count in 1..=order.len() {
        let rest: f32 = order[count..]
            .iter()
            .map(|&ix| weight[ix] * natural[ix])
            .sum();
        let bulk: f32 = order[..count].iter().map(|&ix| weight[ix]).sum();
        let cap = ((room - rest) / bulk).max(0.0);
        // 压得比下一方本来还窄，就不该只压这几方：让下一方也进来一起压。
        let next = order.get(count).map(|&ix| natural[ix]);
        if next.is_none_or(|next| cap >= next) {
            return natural.iter().map(|natural| natural.min(cap)).collect();
        }
    }
    unreachable!("至少有一方")
}

/// 一条边 `width` 这么宽，先分给三份：左右两份各不超过回来的第一个数（平分，才互不相压），
/// 中间一份不超过第二个数。放得下都照本来；放不下时三份里本来最宽的先让。
fn split_edge(width: f32, left: f32, center: f32, right: f32) -> (f32, f32) {
    let shared = share(&[left.max(right), center], &[2.0, 1.0], width);
    (shared[0], shared[1])
}

// ---------------------------------------------------------------- 量、摆、画

/// 一样东西：元素、它在布局树里的节点、本来多大。
struct Measured {
    element: AnyElement,
    layout: LayoutId,
    natural: Size<Pixels>,
}

/// 一样东西和它最后分到的地方。
pub(super) struct Placed {
    element: AnyElement,
    place: Bounds<Pixels>,
}

/// 先量：不受挤的时候本来多大。`layout` 是外层已经替它要过的节点；没要过的这儿要。
fn measure(
    element: AnyElement,
    layout: Option<LayoutId>,
    window: &mut Window,
    cx: &mut App,
) -> Measured {
    let mut element = element;
    let layout = layout.unwrap_or_else(|| element.request_layout(window, cx));
    let natural = element.layout_as_root(
        Size {
            width: AvailableSpace::MaxContent,
            height: AvailableSpace::MaxContent,
        },
        window,
        cx,
    );
    Measured {
        element,
        layout,
        natural,
    }
}

/// 最后摆：占 `place` 这么大。分到的比本来窄，就按分到的宽度重新排一遍，里头的文字省略号截断。
/// 再裁在分到的地方里，应用给的再宽也压不到隔壁、出不了画框。
fn place(mut item: Measured, place: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Placed {
    if place.size.width < item.natural.width {
        item.element.layout_as_root(
            Size {
                width: AvailableSpace::Definite(place.size.width),
                height: AvailableSpace::Definite(item.natural.height),
            },
            window,
            cx,
        );
    }
    // 重新排过之后它在自己的节点里是 (0, 0)：照布局算出来的位置就是它该待的那一排的起点。
    // 从那儿挪到分到的地方（和 gpui 自己的 `anchored` 是一个办法）。
    let shift = place.origin - window.layout_bounds(item.layout).origin;
    window.with_content_mask(Some(ContentMask { bounds: place }), |window| {
        window.with_element_offset(shift, |window| item.element.prepaint(window, cx))
    });
    Placed {
        element: item.element,
        place,
    }
}

fn paint_all(placed: &mut [Placed], window: &mut Window, cx: &mut App) {
    for item in placed {
        let place = item.place;
        window.with_content_mask(Some(ContentMask { bounds: place }), |window| {
            item.element.paint(window, cx)
        });
    }
}

/// 几样东西排成一排，宽度是 `widths`，连间距一共多宽。
fn span(widths: &[f32], gap: f32) -> f32 {
    widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32
}

/// 一排各分到多宽：连间距一共不超过 `room`，长的先让、短的不动。
fn shared_widths(items: &[Measured], gap: f32, room: f32) -> Vec<f32> {
    let naturals: Vec<f32> = items
        .iter()
        .map(|item| f32::from(item.natural.width))
        .collect();
    let weights = vec![1.0; naturals.len()];
    let inner = room - gap * naturals.len().saturating_sub(1) as f32;
    share(&naturals, &weights, inner)
}

/// 一排量好的东西从 `x` 起往右排，上下居中在 `middle` 上。
fn lay_out(
    items: Vec<Measured>,
    widths: Vec<f32>,
    gap: f32,
    x: Pixels,
    middle: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Vec<Placed> {
    let mut x = x;
    let mut placed = Vec::new();
    for (item, width) in items.into_iter().zip(widths) {
        let width = px(width);
        let spot = Bounds {
            origin: point(x, middle - item.natural.height / 2.0),
            size: Size {
                width,
                height: item.natural.height,
            },
        };
        x += width + px(gap);
        placed.push(place(item, spot, window, cx));
    }
    placed
}

// ---------------------------------------------------------------- HUD 的一条边

/// 一条边的 HUD：左边一份、中间一份、右边一份，每份从左到右排。
pub(super) struct Edge {
    pub left: Vec<AnyElement>,
    pub center: Vec<AnyElement>,
    pub right: Vec<AnyElement>,
}

impl Edge {
    pub fn new() -> Self {
        Self {
            left: Vec::new(),
            center: Vec::new(),
            right: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.left.is_empty() && self.center.is_empty() && self.right.is_empty()
    }

    /// 摆到画框的一条边上：`top` 是上边，不然是下边。离画框的边 `inset`（[`super::HUD_INSET`]，
    /// 切了角的画框上是切掉的那块）。
    pub fn render(
        self,
        id: &ElementId,
        p: Palette,
        name: &str,
        top: bool,
        inset: f32,
    ) -> AnyElement {
        div()
            .id(part(id, &format!("-hud-{name}")))
            .test_support()
            .absolute()
            .left(px(inset))
            .right(px(inset))
            .when(top, |row| row.top(px(inset)))
            .when(!top, |row| row.bottom(px(inset)))
            .h(px(ROW))
            .text_color(p.hud_text)
            .child(HudEdge {
                left: self.left,
                center: self.center,
                right: self.right,
            })
            .into_any_element()
    }
}

/// 一条边的三份怎么摆。铺满外层给的那一条，里面的东西到布局之后才排。
struct HudEdge {
    left: Vec<AnyElement>,
    center: Vec<AnyElement>,
    right: Vec<AnyElement>,
}

impl Element for HudEdge {
    type RequestLayoutState = ();
    type PrepaintState = Vec<Placed>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = Style {
            position: Position::Absolute,
            inset: Edges::all(px(0.0).into()),
            ..Style::default()
        };
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let HudEdge {
            left,
            center,
            right,
        } = self;
        // 先量：每样东西不受挤的时候本来多大。
        let groups = [
            std::mem::take(left),
            std::mem::take(center),
            std::mem::take(right),
        ]
        .map(|group| {
            group
                .into_iter()
                .map(|element| measure(element, None, window, cx))
                .collect::<Vec<Measured>>()
        });
        // 再分：先在三份之间分，再在每一份里头分。都是长的先让、短的不动。
        let naturals: Vec<f32> = groups
            .iter()
            .map(|group| span(&shared_widths(group, GAP, f32::MAX), GAP))
            .collect();
        let (side, center) = split_edge(
            f32::from(bounds.size.width),
            naturals[0],
            naturals[1],
            naturals[2],
        );
        let middle = bounds.origin.y + bounds.size.height / 2.0;
        // 最后摆：左边一份靠左、中间一份在这条边上居中、右边一份靠右，上下居中在这条线上。
        let mut placed = Vec::new();
        for (which, group) in groups.into_iter().enumerate() {
            let widths = shared_widths(&group, GAP, [side, center, side][which]);
            let total = px(span(&widths, GAP));
            let x = match which {
                0 => bounds.left(),
                1 => bounds.left() + (bounds.size.width - total) / 2.0,
                _ => bounds.right() - total,
            };
            placed.extend(lay_out(group, widths, GAP, x, middle, window, cx));
        }
        placed
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        paint_all(prepaint, window, cx);
    }
}

// ---------------------------------------------------------------- 横向的一排

/// 一排平分宽度的东西，从左到右排，上下居中，`gap` 是相邻两样之间的间距。占满外层给的地方；
/// 外层要知道这一排本来多宽（没受挤的时候只有内容那么大），所以它照普通的一排挂进布局树，
/// 真正各占多宽到布局之后才量。横栏里的几格用它。
pub(super) struct SharedRow {
    pub items: Vec<AnyElement>,
    pub gap: f32,
}

impl Element for SharedRow {
    /// 每一样在布局树里的节点。
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = Vec<Placed>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        // 先按普通的一排挂进去：外层才知道这一排本来多宽。这一遍排出来的位置不用。
        let children: Vec<LayoutId> = self
            .items
            .iter_mut()
            .map(|item| item.request_layout(window, cx))
            .collect();
        let style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            align_items: Some(AlignItems::Center),
            gap: Size {
                width: px(self.gap).into(),
                height: px(0.0).into(),
            },
            size: Size {
                height: relative(1.0).into(),
                ..Size::auto()
            },
            ..Style::default()
        };
        (
            window.request_layout(style, children.iter().copied(), cx),
            children,
        )
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let layouts = std::mem::take(request_layout).into_iter().map(Some);
        let items: Vec<Measured> = std::mem::take(&mut self.items)
            .into_iter()
            .zip(layouts)
            .map(|(element, layout)| measure(element, layout, window, cx))
            .collect();
        let widths = shared_widths(&items, self.gap, f32::from(bounds.size.width));
        lay_out(
            items,
            widths,
            self.gap,
            bounds.left(),
            bounds.origin.y + bounds.size.height / 2.0,
            window,
            cx,
        )
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        paint_all(prepaint, window, cx);
    }
}
