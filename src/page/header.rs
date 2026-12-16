//! 页头：业务页面顶上的那一块——面包屑、标题、标题旁边的状态标签、靠右的操作按钮、底下一行说明。
//!
//! 三行：面包屑（可不给）、标题行（标题和状态标签在左，操作按钮靠右）、说明（可不给）。
//! 标题长了截断，操作按钮不被挤走。面包屑直接用 gpui-kit 的 `Breadcrumb`，它的配色经主题跟调色板走。
//!
//! ```no_run
//! use anycms_gpui::{PageHeader, Palette, StatusTag};
//! use gpui_kit::component::breadcrumb::BreadcrumbItem;
//! use gpui_kit::component::button::{Button, ButtonVariants as _};
//! use gpui_kit::component::Sizable as _;
//!
//! fn header(p: Palette) -> impl gpui_kit::IntoElement {
//!     PageHeader::new(p, "订单")
//!         .crumb(BreadcrumbItem::new("销售").on_click(|_, _, _| {}))
//!         .crumb("订单")
//!         .status(StatusTag::new(p, "进行中").warn())
//!         .description("本月一共 57 张")
//!         .actions([
//!             Button::new("export").small().outline().label("导出").on_click(|_, _, _| {}),
//!             Button::new("new").small().primary().label("新建订单").on_click(|_, _, _| {}),
//!         ])
//! }
//! ```

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, div, px,
};

use crate::fields::{here, part};
use crate::page::status::StatusTag;
use crate::palette::Palette;

/// 标题和状态标签之间、操作按钮之间的间距。
const GAP: f32 = 8.0;

/// 页头。自己不带状态，不用 `id`；要在无头测试里找它就给一个（[`PageHeader::id`]）。
/// 标题和说明都是 `Label` 节点，读屏软件念得到；没给 `id` 的话节点的 id 取自调用处。
#[derive(IntoElement)]
pub struct PageHeader {
    id: Option<ElementId>,
    /// 没给 `id` 时标题和说明的节点 id 从它派生：取自调用处。
    caller: ElementId,
    palette: Palette,
    title: SharedString,
    crumbs: Vec<BreadcrumbItem>,
    status: Option<StatusTag>,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
}

impl PageHeader {
    /// 只有标题的页头；面包屑、状态、说明、操作用下面的写法往上加。
    #[track_caller]
    pub fn new(palette: Palette, title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            caller: here(),
            palette,
            title: title.into(),
            crumbs: Vec::new(),
            status: None,
            description: None,
            actions: Vec::new(),
        }
    }

    /// 给它一个 `id`，同一个窗口里别重名：页头、面包屑那一行（加 `-crumbs`）、标题（加 `-title`）、
    /// 操作按钮那一组（加 `-actions`）、说明（加 `-description`）就能在无头测试里按 id 找到。
    /// 一个视图里画好几个页头时也要给（比如在循环里）：不给的话面包屑、标题和说明的元素 id 取自调用处，
    /// 所有页头共用的就是那一个，会重名。
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// 面包屑的一项，从上往下加：`BreadcrumbItem::new("销售").on_click(..)` 是点得中的一级，
    /// `"订单"` 这样的文字是点不动的当前页。最后那一项的字是正文色，前面的是次要文字的颜色。
    pub fn crumb(mut self, crumb: impl Into<BreadcrumbItem>) -> Self {
        self.crumbs.push(crumb.into());
        self
    }

    /// 标题右边的一枚状态标签。
    pub fn status(mut self, status: StatusTag) -> Self {
        self.status = Some(status);
        self
    }

    /// 标题底下的一行说明；长了用省略号截断。
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// 靠右的操作按钮，从左到右，用 gpui-kit 的 `Button`（列表页里多半是 `.small()` 的）。不会被挤走。
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions = actions
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect();
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        let id = self.id;
        // 字的节点总要有 id：给了就从它派生，没给就从调用处。
        let text_id = id.clone().unwrap_or(self.caller);
        let named = |suffix: &str| id.as_ref().map(|id| part(id, suffix));

        // 面包屑那一行：直接用 gpui-kit 的 Breadcrumb。特别长了就在页头的右边裁掉，不出界。
        let crumbs = (!self.crumbs.is_empty()).then(|| {
            let nav = match named("-breadcrumb") {
                Some(id) => Breadcrumb::new().id(id),
                None => Breadcrumb::new(),
            }
            .children(self.crumbs);
            let row = div()
                .min_w_0()
                .overflow_hidden()
                .flex()
                .items_center()
                .child(nav);
            match named("-crumbs") {
                Some(id) => row.id(id).test_support().into_any_element(),
                None => row.into_any_element(),
            }
        });

        let title = {
            let title = div()
                .id(part(&text_id, "-title"))
                .test_support()
                .min_w_0()
                .truncate()
                .text_lg()
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_primary)
                .role(Role::Label)
                .aria_value(self.title.clone())
                .child(self.title.clone().test_text(self.title.clone()));
            title.into_any_element()
        };
        // 标题和状态标签在左：标题放得下就只有文字那么大，放不下它收缩、省略号截断，标签不缩。
        let left = div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(GAP))
            .child(title)
            .children(
                self.status
                    .map(|tag| div().flex_shrink_0().child(tag).into_any_element()),
            );
        // 操作按钮靠右，不收缩：标题再长，挤走的也只是标题自己的宽度。
        let actions = (!self.actions.is_empty()).then(|| {
            let group = div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(GAP))
                .children(self.actions);
            match named("-actions") {
                Some(id) => group.id(id).test_support().into_any_element(),
                None => group.into_any_element(),
            }
        });
        let row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(GAP))
            .child(left)
            .children(actions);

        let description = self.description.map(|text| {
            div()
                .id(part(&text_id, "-description"))
                .test_support()
                .min_w_0()
                .truncate()
                .text_sm()
                .text_color(p.text_muted)
                .role(Role::Label)
                .aria_value(text.clone())
                .child(text.clone().test_text(text))
                .into_any_element()
        });

        let header = div()
            .w_full()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(p.gap_sm)
            .children(crumbs)
            .child(row)
            .children(description);
        match id {
            Some(id) => header.id(id).test_support().into_any_element(),
            None => header.into_any_element(),
        }
    }
}
