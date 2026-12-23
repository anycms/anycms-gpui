//! 分段选择：并排的几段文字，选中的一段有底色。整组在键盘上是一个焦点停靠点：
//! 方向键在段间挪待选段，空格或回车确认。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::TestTextExt as _;
use gpui_kit::{
    App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement as _,
    Styled, TestSupportExt as _, Window, accesskit, div, px,
};

use super::{invalid_ring, part};
use crate::palette::Palette;

/// 分段控件交给应用的选中回调。
pub type SegmentedHandler<V> = Rc<dyn Fn(V, &mut Window, &mut App)>;

/// 选中项序号；没选中返回 `None`。
pub fn segmented_index<V: PartialEq>(
    options: &[(V, SharedString)],
    selected: Option<V>,
) -> Option<usize> {
    let selected = selected?;
    options.iter().position(|(value, _)| *value == selected)
}

/// 分段控件：选中项是中性底色加高亮文字；每一段的 id 是 `segment-0`、`segment-1`。
/// 每一段是个单选项，无障碍名称是它的文字；文字登记成测试文字。
///
/// 鼠标点哪段选哪段。键盘上整组一个停靠点：Tab 进来落在选中的那一段，方向键
/// （左右上下都行）把待选段挪到上/下一段，首尾绕回，空格或回车确认、这时才报
/// `on_change`。方向键不直接改值——挪一下就把主题、语言改了不行。焦点是键盘给
/// 的才在待选段上画一圈，鼠标点上去不画。
pub fn segmented<V: Copy + PartialEq + 'static>(
    palette: Palette,
    id: impl Into<ElementId>,
    options: Vec<(V, SharedString)>,
    selected: Option<V>,
    on_change: impl Fn(V, &mut Window, &mut App) + 'static,
) -> Segmented<V> {
    segmented_prefixed(palette, id, "", options, selected, on_change)
}

/// 同 `segmented`，每一段的 id 前加 `prefix-`，页面上有几个分段控件时测试才点得准。
pub fn segmented_prefixed<V: Copy + PartialEq + 'static>(
    palette: Palette,
    id: impl Into<ElementId>,
    prefix: &str,
    options: Vec<(V, SharedString)>,
    selected: Option<V>,
    on_change: impl Fn(V, &mut Window, &mut App) + 'static,
) -> Segmented<V> {
    Segmented {
        id: id.into(),
        palette,
        prefix: prefix.into(),
        options,
        selected,
        invalid: false,
        on_change: Rc::new(on_change),
    }
}

/// 分段控件的状态：整组共用的焦点，和方向键挪出来的待选段。
struct SegmentedState {
    focus: FocusHandle,
    /// 待选段；组没焦点时跟着选中段走，Tab 进来从它起步。
    pending: Rc<Cell<usize>>,
}

/// [`segmented`] 拼出来的分段控件。
#[derive(IntoElement)]
pub struct Segmented<V: Copy + PartialEq + 'static> {
    id: ElementId,
    palette: Palette,
    prefix: SharedString,
    options: Vec<(V, SharedString)>,
    selected: Option<V>,
    invalid: bool,
    on_change: SegmentedHandler<V>,
}

impl<V: Copy + PartialEq + 'static> Segmented<V> {
    /// 一段都没选、而这里必须选：整组描一圈警示色。说明文字由外面的行写（`PropertyRow::invalid`）。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl<V: Copy + PartialEq + 'static> RenderOnce for Segmented<V> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            prefix,
            options,
            selected,
            invalid,
            on_change,
        } = self;
        let len = options.len();
        let selected_ix = segmented_index(&options, selected);
        let state = window.use_keyed_state(id.clone(), cx, |_, cx| SegmentedState {
            focus: cx.focus_handle(),
            pending: Rc::new(Cell::new(0)),
        });
        let (focus, pending) = {
            let state = state.read(cx);
            (state.focus.clone(), Rc::clone(&state.pending))
        };
        let focused = focus.is_focused(window);
        // 不在键盘上的时候待选段跟选中段对齐：Tab 进来从选中的那段起步，段数变了也对得上。
        if !focused {
            pending.set(selected_ix.unwrap_or(0).min(len.saturating_sub(1)));
        }
        let pending_ix = pending.get().min(len.saturating_sub(1));
        // 焦点是键盘给的才画待选框，鼠标点上去不画（`:focus-visible` 的规矩）。
        let focus_visible = focused && window.last_input_was_keyboard();

        let on_key = {
            let on_change = Rc::clone(&on_change);
            let options = options.clone();
            let pending = Rc::clone(&pending);
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if len == 0 || event.keystroke.modifiers.modified() {
                    return;
                }
                let step = match event.keystroke.key.as_str() {
                    "left" | "up" => len - 1,
                    "right" | "down" => 1,
                    "space" | "enter" => {
                        cx.stop_propagation();
                        window.prevent_default();
                        let ix = pending.get().min(len - 1);
                        pending.set(ix);
                        on_change(options[ix].0, window, cx);
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                window.prevent_default();
                pending.set((pending.get() + step) % len);
                // 待选段挪了要重画那一圈。
                window.refresh();
            }
        };

        let mut row = div()
            .id(id.clone())
            .test_support()
            .relative()
            .track_focus(&focus.clone().tab_index(0).tab_stop(true))
            .role(Role::RadioGroup)
            .aria_orientation(accesskit::Orientation::Horizontal)
            .on_key_down(on_key)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(2.0))
            .p(px(2.0))
            .rounded(p.r_md)
            .bg(p.button_bg);
        for (ix, (value, label)) in options.into_iter().enumerate() {
            let is_selected = Some(ix) == selected_ix;
            let is_pending = focus_visible && ix == pending_ix;
            let segment_id = ElementId::Name(
                if prefix.is_empty() {
                    format!("segment-{ix}")
                } else {
                    format!("{prefix}-segment-{ix}")
                }
                .into(),
            );
            let mut segment = div()
                .id(segment_id.clone())
                .test_support()
                .relative()
                // 跟 gpui-kit 的 Small 控件一样高（`h_6`），放进同一行表单里和下拉框齐平。
                .px_3()
                .h_6()
                .flex()
                .flex_row()
                .items_center()
                .rounded(p.r_sm)
                .text_sm()
                .bg(if is_selected {
                    p.button_active_bg
                } else {
                    transparent()
                })
                .text_color(if is_selected {
                    p.text_primary
                } else {
                    p.text_muted
                })
                .role(Role::RadioButton)
                .aria_toggled(if is_selected {
                    accesskit::Toggled::True
                } else {
                    accesskit::Toggled::False
                })
                .aria_label(label.clone())
                .hover(move |s| s.bg(p.button_hover_bg))
                // 段是单选项，名字已经有了；字自己再挂一个 `Label` 节点，规矩统一。
                .child(
                    div()
                        .id(ElementId::Name(part(&segment_id, "-label")))
                        .test_support()
                        .role(Role::Label)
                        .aria_value(label.clone())
                        .child(label.clone().test_text(label)),
                );
            if is_pending {
                // 待选框画在段里面的一圈：不占布局，字不挪。
                segment = segment.child(
                    div()
                        .id(ElementId::Name(if prefix.is_empty() {
                            "ring".into()
                        } else {
                            format!("{prefix}-ring").into()
                        }))
                        .test_support()
                        .absolute()
                        .inset_0()
                        .rounded(p.r_sm)
                        .border_1()
                        .border_color(p.accent_bg),
                );
            }
            let on_change = Rc::clone(&on_change);
            let pending = Rc::clone(&pending);
            segment = segment.on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                pending.set(ix);
                on_change(value, window, cx);
            });
            row = row.child(segment);
        }
        if invalid {
            // 红框画在整组的外面一圈：不占布局，段不挪。
            row = row.child(invalid_ring(part(&id, "-invalid"), p.r_md, p.danger));
        }
        // 外面包一层，免得在纵向布局里被拉满整行。
        div().flex().flex_row().items_center().child(row)
    }
}

fn transparent() -> Rgba {
    Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    }
}
