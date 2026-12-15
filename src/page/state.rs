//! 页面状态：不是表格的那块内容（详情页、仪表盘上的卡片）的四种样子——加载中、没数据、出错重试、正常，
//! 一个入口。表格自己带着这几种状态，不用套它。
//!
//! 没数据和出错直接用 [`RecordEmpty`]；加载中不给骨架就居中一个转圈。没给对应的那一块就什么都不画。
//!
//! ```no_run
//! use anycms_gpui::{LoadState, Palette, RecordEmpty, StateView};
//!
//! fn detail(p: Palette, state: LoadState, detail: impl gpui_kit::IntoElement) -> impl gpui_kit::IntoElement {
//!     StateView::new(p, "order-detail", state)
//!         .empty(RecordEmpty::new(p, "order-detail-empty", "还没有数据"))
//!         .failed(
//!             RecordEmpty::new(p, "order-detail-failed", "加载失败").action("重试", |_, _| {}),
//!         )
//!         .content(detail)
//! }
//! ```

use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{Sizable as _, Size};
use gpui_kit::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Styled as _, TestSupportExt as _, Window, div, px,
};

use crate::fields::part;
use crate::palette::Palette;
use crate::table::RecordEmpty;

/// 没给骨架的时候，加载中那一块至少这么高：外层不定高（摆在会滚的页面里）时转圈也有地方居中。
const LOADING_MIN: f32 = 120.0;

/// 一块内容现在的状态。应用自己记着，每帧传给 [`StateView`]。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadState {
    /// 正常：画 `content`。
    #[default]
    Ready,
    /// 加载中。
    Loading,
    /// 没数据。
    Empty,
    /// 出错。
    Failed,
}

/// 页面状态。按 `state` 画四种样子之一；`id` 要在窗口里唯一，加载中那一块是它加 `-loading`。
#[derive(IntoElement)]
pub struct StateView {
    id: ElementId,
    palette: Palette,
    state: LoadState,
    loading: Option<AnyElement>,
    empty: Option<RecordEmpty>,
    failed: Option<RecordEmpty>,
    content: Option<AnyElement>,
}

impl StateView {
    /// 一块现在处于 `state` 的内容，往上加四种样子各自要画的东西。
    pub fn new(palette: Palette, id: impl Into<ElementId>, state: LoadState) -> Self {
        Self {
            id: id.into(),
            palette,
            state,
            loading: None,
            empty: None,
            failed: None,
            content: None,
        }
    }

    /// 加载中自己画的那块（多半是一列 gpui-kit 的 `Skeleton`）。不给就居中一个转圈。
    pub fn loading(mut self, loading: impl IntoElement) -> Self {
        self.loading = Some(loading.into_any_element());
        self
    }

    /// 没数据的时候画的那块：一句「还没有数据」，可以带一个按钮。
    pub fn empty(mut self, empty: RecordEmpty) -> Self {
        self.empty = Some(empty);
        self
    }

    /// 出错的时候画的那块：一句「加载失败」，按钮多半是「重试」。不给就什么都不画。
    pub fn failed(mut self, failed: RecordEmpty) -> Self {
        self.failed = Some(failed);
        self
    }

    /// 正常的时候画的内容。不给就什么都不画。
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for StateView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        let block = match self.state {
            LoadState::Ready => self.content,
            LoadState::Loading => {
                let inner = match self.loading {
                    Some(skeleton) => skeleton,
                    None => div()
                        .size_full()
                        .min_h(px(LOADING_MIN))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            Spinner::new()
                                .with_size(Size::Large)
                                .color(Hsla::from(p.text_muted)),
                        )
                        .into_any_element(),
                };
                Some(
                    div()
                        .id(part(&self.id, "-loading"))
                        .test_support()
                        .size_full()
                        .min_h(px(0.0))
                        .flex()
                        .flex_col()
                        .child(inner)
                        .into_any_element(),
                )
            }
            LoadState::Empty => self.empty.map(IntoElement::into_any_element),
            LoadState::Failed => self.failed.map(IntoElement::into_any_element),
        };
        // 占满外层给的地方：弹性容器里是剩下的那一块，定高的容器里是整个容器。
        // 没给对应的那一块就什么都不画：display: none，连外层都不占地方，也不算外层间距里的一个。
        match block {
            Some(block) => div()
                .id(self.id)
                .test_support()
                .size_full()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .flex()
                .flex_col()
                .child(block)
                .into_any_element(),
            None => div().hidden().into_any_element(),
        }
    }
}
