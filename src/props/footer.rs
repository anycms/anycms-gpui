//! 表单的提交栏：左边一行小字，右边排「重置」「取消」「保存」。给 `PropertyPanel::footer` 用，
//! 固定在面板底部不跟着滚。
//!
//! ```no_run
//! use anycms_gpui::{FormFooter, Palette};
//!
//! fn actions(p: Palette) -> FormFooter {
//!     FormFooter::new(p, "order-actions")
//!         .note("还有 2 项没填对")
//!         .reset("重置", |_, _| {})
//!         .cancel("取消", |_, _| {})
//!         .submit("保存", |_, _| {})
//! }
//! ```

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce, Rgba,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, px,
};

use crate::fields::{FIELD_HEIGHT, part};
use crate::palette::Palette;

use super::shared::Run;

/// 提交栏。按钮从左到右是重置、取消、保存，哪个没给就不画；`id` 要在窗口里唯一，
/// 按钮的元素 id 是它加 `-reset`、`-cancel`、`-submit`，小字是它加 `-note`。
/// 按钮的无障碍名称是它的文字，小字登记成测试文字。
#[derive(IntoElement)]
pub struct FormFooter {
    id: ElementId,
    palette: Palette,
    note: Option<SharedString>,
    note_color: Option<Rgba>,
    submit: Option<(SharedString, Run)>,
    reset: Option<(SharedString, Run)>,
    cancel: Option<(SharedString, Run)>,
    danger: bool,
    busy: bool,
    disabled: bool,
}

impl FormFooter {
    /// 一条空的提交栏：只有小字的位置，按钮一个个加。
    pub fn new(palette: Palette, id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            palette,
            note: None,
            note_color: None,
            submit: None,
            reset: None,
            cancel: None,
            danger: false,
            busy: false,
            disabled: false,
        }
    }

    /// 左边的一行小字：「还有 2 项没填对」。长了用省略号截断，不给按钮让地方。
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// 小字的颜色；不给是次要文字的颜色。出错的用 `danger`，保存成功的用 `ok`。
    pub fn note_color(mut self, color: Rgba) -> Self {
        self.note_color = Some(color);
        self
    }

    /// 「保存」：最右边那个主按钮。
    pub fn submit(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.submit = Some((label.into(), std::rc::Rc::new(on_click)));
        self
    }

    /// 「重置」：排在最前面。
    pub fn reset(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.reset = Some((label.into(), std::rc::Rc::new(on_click)));
        self
    }

    /// 「取消」：排在重置和保存之间。
    pub fn cancel(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.cancel = Some((label.into(), std::rc::Rc::new(on_click)));
        self
    }

    /// 保存按钮是危险色的：删掉什么东西之前要填的表单。
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// 提交中：按钮都点不动，保存那个转圈。
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// 整条都点不动。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// 带框的次按钮：重置、取消。至少这么宽，两个字的话不至于挤成一小块。
const MIN_WIDTH: f32 = 64.0;

impl RenderOnce for FormFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        let id = self.id;
        let off = self.disabled || self.busy;
        let plain = |key: &'static str, label: SharedString, on_click: Run| {
            Button::new(ElementId::Name(part(&id, key)))
                .small()
                .outline()
                .min_w(px(MIN_WIDTH))
                .label(label)
                .disabled(off)
                .on_click(move |_, window, cx| on_click(window, cx))
        };
        div()
            .id(id.clone())
            .test_support()
            .flex()
            .flex_row()
            // 窄到放不下时按钮换到下一行，靠右；不溢出面板。
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap(px(8.0))
            .py(px(8.0))
            .child(
                div()
                    .id(ElementId::Name(part(&id, "-note")))
                    .test_support()
                    .flex_1()
                    .min_w(px(FIELD_HEIGHT))
                    .truncate()
                    .text_sm()
                    .text_color(self.note_color.unwrap_or(p.text_muted))
                    .when_some(self.note.clone(), |note, text| {
                        note.role(Role::Label)
                            .aria_value(text.clone())
                            .child(text.clone().test_text(text))
                    }),
            )
            .children(
                self.reset
                    .map(|(label, on_click)| plain("-reset", label, on_click)),
            )
            .children(
                self.cancel
                    .map(|(label, on_click)| plain("-cancel", label, on_click)),
            )
            .children(self.submit.map(|(label, on_click)| {
                Button::new(ElementId::Name(part(&id, "-submit")))
                    .small()
                    .min_w(px(MIN_WIDTH))
                    .label(label)
                    .when(self.danger, |button| button.danger())
                    .when(!self.danger, |button| button.primary())
                    .disabled(off)
                    .loading(self.busy)
                    .on_click(move |_, window, cx| on_click(window, cx))
            }))
    }
}
