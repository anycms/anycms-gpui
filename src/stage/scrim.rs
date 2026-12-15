//! 遮罩：盖在一块东西上面的半透明的一层，正中摆一块内容。

use std::{panic::Location, rc::Rc};

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement, RenderOnce, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    Window, div, px,
};

use crate::fields::part;
use crate::palette::Palette;

/// 点了遮罩本身调的回调。
type Click = Rc<dyn Fn(&mut Window, &mut App)>;

/// 正中的内容离遮罩四边的距离。
const CONTENT_PAD: f32 = 12.0;

/// 遮罩：盖在一块东西上面（底色 `scrim_bg`），正中摆一块内容，内容离遮罩的四边至少留 12。外层要是 `relative` 的，
/// 遮罩才盖得住它。不限于舞台：页面上盖一个放大的二维码、一个确认框也用它。
///
/// 内容要是可能比遮罩还宽（盖在一块不大的舞台上），给内容 `.max_w_full()`，它自己收进去；不给就裁掉。
///
/// 点了遮罩本身（内容以外的地方）调 [`Scrim::on_click`] 给的回调，多半是收起；点正中的内容不报。
/// 自己不带状态。`id` 默认取建它的那行代码，应用要收起它、或者同一个地方会建好几个遮罩的时候，
/// 用 [`Scrim::id`] 另给一个，无头测试里也靠它找。
///
/// ```no_run
/// use anycms_gpui::{Palette, Scrim};
/// use gpui_kit::ParentElement as _;
///
/// fn enlarged_qr(p: Palette, close: impl Fn(&mut gpui_kit::Window, &mut gpui_kit::App) + 'static) -> impl gpui_kit::IntoElement {
///     Scrim::new(p)
///         .id("qr-scrim")
///         .on_click(close)
///         .child(gpui_kit::div().child("二维码"))
/// }
/// ```
#[derive(IntoElement)]
pub struct Scrim {
    id: ElementId,
    palette: Palette,
    children: Vec<AnyElement>,
    on_click: Option<Click>,
}

impl Scrim {
    /// 一块空的遮罩。
    #[track_caller]
    pub fn new(palette: Palette) -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            palette,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// 点了遮罩本身调的回调。
    pub fn on_click(mut self, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    /// 给它一个 `id`：它自己和正中的内容（加 `-content`）就能在无头测试里按 id 找到。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl ParentElement for Scrim {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Scrim {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            children,
            on_click,
        } = self;
        div()
            .id(id.clone())
            .test_support()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(p.scrim_bg)
            .when_some(on_click, |scrim, on_click| {
                scrim
                    .cursor_pointer()
                    .on_click(move |_: &ClickEvent, window, cx| on_click(window, cx))
            })
            // 正中的内容：四边留 12；鼠标按下和点都到不了遮罩，点了内容不算点了遮罩。
            .child(
                div()
                    .id(part(&id, "-content"))
                    .test_support()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    // 比外层还宽时收到外层那么宽（默认的弹性最小宽度是内容那么宽，收不进去）。
                    .min_w(px(0.0))
                    .p(px(CONTENT_PAD))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .children(children),
            )
    }
}
