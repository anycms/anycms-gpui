//! 筛选条：列表页工具栏的现成写法——搜索框、几个筛选项、靠右的操作按钮；有生效的条件时，底下一行能删的
//! 条件条和「清空筛选」。gpui-kit 的 `Tag` 不能删，条件条自己画（[`FilterChip`]）。
//!
//! 值是应用的：[`FilterBar::search`] 给当前的搜索词，[`FilterBar::filter`] 给每一项现在选中的那段文字，
//! 用户改了调回调报回去，应用写回状态再传进来。放不下就换行：搜索框先收缩，操作按钮不被挤走。
//!
//! ```no_run
//! use anycms_gpui::{FilterBar, Palette, select_field};
//! use gpui_kit::{ParentElement as _, div};
//!
//! fn toolbar(p: Palette) -> impl gpui_kit::IntoElement {
//!     FilterBar::new(p, "order-filters")
//!         .search("搜索", "订单号或客户", "", |_, _, _| {})
//!         .filter(
//!             "状态",
//!             select_field(p, "order-status", "", vec![(1u8, "待付款".into())], Some(1), |_, _, _| {}).bare(),
//!             Some("待付款"),
//!             |_, _| {},
//!         )
//!         .actions([div().child("刷新")])
//!         .on_reset("清空筛选", |_, _| {})
//! }
//! ```

use std::rc::Rc;

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Icon, IconName, Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, ElementId, Entity, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Styled, Subscription, TestSupportExt as _, Window, div, px,
};

use crate::fields::part;
use crate::palette::Palette;

/// 搜索框最窄压到这么宽，再窄就把后面的东西挤到下一行去。
const SEARCH_MIN: f32 = 120.0;
/// 搜索框最宽长到这么宽。
const SEARCH_MAX: f32 = 320.0;
/// 每个筛选项的控件至少这么宽；控件自己更宽就照它的。
const FILTER_MIN: f32 = 132.0;
/// 控件的高，和 gpui-kit 小号档的输入框、下拉、按钮一样高。
const CONTROL: f32 = 24.0;
/// 条件条的高。
const CHIP: f32 = 22.0;
/// 条件条里的字最长这么长，再长用省略号截断。
const CHIP_TEXT: f32 = 200.0;
/// 工具栏上控件之间、两行之间的间距。
const GAP: f32 = 8.0;
/// 条件条之间、条里字和叉之间的间距。
const CHIP_GAP: f32 = 4.0;
/// 叉这一按钮的边长。
const CROSS: f32 = 16.0;

/// 搜索词改了的回调：新的词、窗口、应用。
pub type ChangeHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
/// 不带事件的回调。
type Run = Rc<dyn Fn(&mut Window, &mut App)>;

/// 一枚能删的条件条：「状态：待付款 ×」。字是正文色，别处要画能删的条也能直接拿它。
/// `id` 要在窗口里唯一：叉是它加 `-remove`，文字是它加 `-text`。
/// 叉是个按钮，无障碍名称是「移除」加条上的字；条上的字登记成测试文字。
#[derive(IntoElement)]
pub struct FilterChip {
    id: ElementId,
    palette: Palette,
    text: SharedString,
    on_remove: Option<Run>,
}

impl FilterChip {
    /// 一枚没有叉的条。
    pub fn new(palette: Palette, id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            palette,
            text: text.into(),
            on_remove: None,
        }
    }

    /// 右边的叉，点了调它；不给就没有叉。
    pub fn on_remove(mut self, on_remove: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(on_remove));
        self
    }
}

impl RenderOnce for FilterChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        let id = self.id;
        let remove = SharedString::from(format!("移除 {}", self.text));
        let text = div()
            .id(part(&id, "-text"))
            .test_support()
            .min_w_0()
            .max_w(px(CHIP_TEXT))
            .truncate()
            .role(Role::Label)
            .aria_value(self.text.clone())
            .child(self.text.clone().test_text(self.text.clone()));
        let removable = self.on_remove.is_some();
        let cross = self.on_remove.map(|on_remove| {
            div()
                .id(part(&id, "-remove"))
                .test_support()
                .role(Role::Button)
                .aria_label(remove)
                .group("chip-remove")
                .flex_shrink_0()
                .size(px(CROSS))
                .flex()
                .items_center()
                .justify_center()
                .rounded(p.r_sm)
                .cursor_pointer()
                .hover(move |style| style.bg(p.button_hover_bg))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    on_remove(window, cx)
                })
                .child(
                    // 悬停时叉从次要文字的颜色深到正文色，和底色一起变，一眼看得出点得中。
                    div()
                        .flex()
                        .text_color(p.text_muted)
                        .group_hover("chip-remove", |style| style.text_color(p.text_primary))
                        .child(Icon::new(IconName::Close).xsmall()),
                )
        });
        let chip = div()
            .min_w_0()
            .h(px(CHIP))
            .pl(px(8.0))
            .pr(px(match removable {
                // 叉自己带一圈留白，右边少留一点，文字和叉看着是一组。
                true => 4.0,
                false => 8.0,
            }))
            .flex()
            .items_center()
            .gap(px(CHIP_GAP))
            .rounded(p.r_sm)
            .border_1()
            .border_color(p.border)
            .bg(p.button_bg)
            .text_sm()
            .text_color(p.text_primary)
            .child(text)
            .children(cross)
            .id(id.clone())
            .test_support();
        // 和状态标签一样：放进块容器里也只有内容那么大，放得下时不撑满一行；外层被拉高时条居中。
        div()
            .flex()
            .flex_row()
            .items_center()
            .min_w(px(0.0))
            .max_w_full()
            .child(chip)
    }
}

/// 搜索框：框里的提示、现在的搜索词、改了调谁。
struct Search {
    label: SharedString,
    placeholder: SharedString,
    value: SharedString,
    on_change: ChangeHandler,
}

/// 一个筛选项。
struct Filter {
    name: SharedString,
    control: AnyElement,
    value: Option<SharedString>,
    on_clear: Run,
}

struct SearchState {
    input: Entity<InputState>,
    _subscription: Subscription,
}

/// 筛选条。`id` 要在窗口里唯一：搜索框是它加 `-search`、`-search-input`，每个筛选项的控件是它加
/// `-filter-序号`，条件条那一行是它加 `-chips`，条件条是它加 `-chip-search`、`-chip-序号`，
/// 「清空筛选」是它加 `-reset`（它的字是 `-reset-label`）。
///
/// 按名称找得着的：搜索框的名字是 `search` 给的 `label`，「清空筛选」的名字是 `on_reset` 给的那段文字，
/// 条件条的叉是「移除」加条上的字。
#[derive(IntoElement)]
pub struct FilterBar {
    id: ElementId,
    palette: Palette,
    search: Option<Search>,
    filters: Vec<Filter>,
    actions: Vec<AnyElement>,
    reset: Option<(SharedString, Run)>,
}

impl FilterBar {
    /// 一条空的筛选条，往上加搜索框、筛选项、操作按钮。
    pub fn new(palette: Palette, id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            palette,
            search: None,
            filters: Vec::new(),
            actions: Vec::new(),
            reset: None,
        }
    }

    /// 搜索框，带放大镜，有内容的时候能一键清空。`label` 是条件条上这一条的名字（「搜索」），
    /// `placeholder` 是框里没字时的提示，`value` 是现在的搜索词，改了调 `on_change`（每敲一个字一次）。
    pub fn search(
        mut self,
        label: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
        value: impl Into<SharedString>,
        on_change: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.search = Some(Search {
            label: label.into(),
            placeholder: placeholder.into(),
            value: value.into(),
            on_change: Rc::new(on_change),
        });
        self
    }

    /// 一个筛选项。`name` 是条件条上这一条的名字；`control` 是它的控件，`select_field(..).bare()`
    /// 这样不带名称列的，至少 132 像素宽，自己更宽就照它的；`value` 是现在选中的那段文字，
    /// `None`（或者空的）是这一项没选；条件条上点了叉调 `on_clear`。
    pub fn filter(
        mut self,
        name: impl Into<SharedString>,
        control: impl IntoElement,
        value: Option<impl Into<SharedString>>,
        on_clear: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.filters.push(Filter {
            name: name.into(),
            control: control.into_any_element(),
            value: value
                .map(Into::into)
                .filter(|value| !value.trim().is_empty()),
            on_clear: Rc::new(on_clear),
        });
        self
    }

    /// 靠右的操作按钮，从左到右。放不下的时候整组换到下一行，还是靠右；不会被挤走。
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions = actions
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect();
        self
    }

    /// 「清空筛选」：有生效的条件的时候才画在条件条的末尾，点了调 `on_reset`。搜索框里有字的话
    /// 框也一起清掉；筛选项的控件由应用在 `on_reset` 里改了值，下一帧自己对回去。
    pub fn on_reset(
        mut self,
        label: impl Into<SharedString>,
        on_reset: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.reset = Some((label.into(), Rc::new(on_reset)));
        self
    }
}

/// 搜索框自己的那一块：放大镜在左，框里没字时灰着，有字了右边出一枚清空的叉。框的无障碍名称是 `name`。
/// 基准宽取最窄的宽度而不是 0：基准比最窄还小的项在弹性布局里会被钉死在最窄处，长不起来。
fn search_box(
    p: Palette,
    id: &ElementId,
    input: &Entity<InputState>,
    name: SharedString,
) -> impl IntoElement {
    div()
        .id(part(id, "-search"))
        .test_support()
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .flex_basis(px(SEARCH_MIN))
        .min_w(px(SEARCH_MIN))
        .max_w(px(SEARCH_MAX))
        .h(px(CONTROL))
        .flex()
        .flex_row()
        .child(
            Input::new(input)
                .id(ElementId::Name(part(id, "-search-input")))
                .aria_label(name)
                .with_size(Size::Small)
                .cleanable(true)
                .prefix(
                    Icon::new(IconName::Search)
                        .xsmall()
                        .text_color(p.text_faint),
                ),
        )
}

impl RenderOnce for FilterBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            search,
            filters,
            actions,
            reset,
        } = self;

        // 搜索框的输入状态按 id 存在窗口里；值还是应用的，每帧对回去（框正编辑着的时候不打扰）。
        let search = search.map(|search| {
            let Search {
                label,
                placeholder,
                value,
                on_change,
            } = search;
            let state = window.use_keyed_state((id.clone(), "search"), cx, {
                let (placeholder, value, on_change) =
                    (placeholder.clone(), value.clone(), on_change.clone());
                move |window, cx| {
                    let input = cx.new(|cx| {
                        InputState::new(window, cx)
                            .placeholder(placeholder)
                            .default_value(value)
                    });
                    let subscription =
                        cx.subscribe_in(&input, window, move |_, input, event, window, cx| {
                            if let InputEvent::Change = event {
                                on_change(input.read(cx).value(), window, cx);
                            }
                        });
                    SearchState {
                        input,
                        _subscription: subscription,
                    }
                }
            });
            let input = state.read(cx).input.clone();
            input.update(cx, |input, cx| {
                if input.value() != value && !input.focus_handle(cx).is_focused(window) {
                    input.set_value(value.clone(), window, cx);
                }
            });
            (input, label, value, on_change)
        });

        // 条件条：搜索词非空一条，每个有值的筛选项一条。
        let mut chips: Vec<AnyElement> = Vec::new();
        if let Some((input, label, value, on_change)) = &search
            && !value.trim().is_empty()
        {
            // 点了搜索那一条的叉：框直接清掉（它多半还带着焦点，等应用把空值传回来要等失焦），再报给应用。
            let (input, on_change) = (input.clone(), Rc::clone(on_change));
            chips.push(
                FilterChip::new(p, part(&id, "-chip-search"), format!("{label}：{value}"))
                    .on_remove(move |window, cx| {
                        input.update(cx, |input, cx| input.set_value("", window, cx));
                        on_change(SharedString::default(), window, cx);
                    })
                    .into_any_element(),
            );
        }
        for (ix, filter) in filters.iter().enumerate() {
            if let Some(value) = &filter.value {
                let on_clear = Rc::clone(&filter.on_clear);
                chips.push(
                    FilterChip::new(
                        p,
                        part(&id, &format!("-chip-{ix}")),
                        format!("{}：{value}", filter.name),
                    )
                    .on_remove(move |window, cx| on_clear(window, cx))
                    .into_any_element(),
                );
            }
        }
        let reset = reset
            .filter(|_| !chips.is_empty())
            .map(|(label, on_reset)| {
                // 「清空筛选」把搜索框一起清掉；框里没字就不用动它。
                let input = search
                    .as_ref()
                    .filter(|(_, _, value, _)| !value.is_empty())
                    .map(|(input, ..)| input.clone());
                div()
                    .id(part(&id, "-reset"))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .flex_shrink_0()
                    .h(px(CHIP))
                    .px(px(6.0))
                    .flex()
                    .items_center()
                    .rounded(p.r_sm)
                    .cursor_pointer()
                    .text_sm()
                    .text_color(p.text_muted)
                    .hover(move |style| style.bg(p.button_hover_bg).text_color(p.text_primary))
                    .on_click(move |_, window, cx| {
                        if let Some(input) = &input {
                            input.update(cx, |input, cx| input.set_value("", window, cx));
                        }
                        on_reset(window, cx);
                    })
                    // 按钮的名字已经有了；字自己再挂一个 `Label` 节点，规矩统一。
                    .child(
                        div()
                            .id(ElementId::Name(part(&id, "-reset-label")))
                            .test_support()
                            .role(Role::Label)
                            .aria_value(label.clone())
                            .child(label.clone().test_text(label)),
                    )
            });

        // 工具栏。放不下就换行：搜索框最窄压到 SEARCH_MIN，筛选项不收缩，哪一组放不下就整组换到下一行。
        // 靠右靠的是操作按钮这一组自己会长：它和搜索框分余下的宽度，按钮在它里面贴着右沿排，
        // 所以不管它待在第一行还是换到第二行，都贴着筛选条的右边。不用垫片，垫片会跟着换行的筛选项跑。
        let bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(GAP))
            .children(
                search
                    .as_ref()
                    .map(|(input, label, ..)| search_box(p, &id, input, label.clone())),
            )
            .children(filters.into_iter().enumerate().map(|(ix, filter)| {
                div()
                    .id(part(&id, &format!("-filter-{ix}")))
                    .test_support()
                    .flex_shrink_0()
                    .min_w(px(FILTER_MIN))
                    .h(px(CONTROL))
                    .flex()
                    .flex_row()
                    .child(filter.control)
            }))
            .when(!actions.is_empty(), |bar| {
                bar.child(
                    div()
                        .flex_auto()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(GAP))
                        .children(actions),
                )
            });

        div()
            .id(id.clone())
            .test_support()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(px(GAP))
            .child(bar)
            .when(!chips.is_empty(), |this| {
                this.child(
                    div()
                        .id(part(&id, "-chips"))
                        .test_support()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(CHIP_GAP))
                        .children(chips)
                        .children(reset),
                )
            })
    }
}
