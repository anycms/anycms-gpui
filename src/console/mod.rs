//! 日志控制台：运行日志、推流日志、任务输出这类一行一条的文字。运行中不断有新行，要看最新的，也要能翻回去找。
//!
//! 底下是 gpui 的 `list`：行高可以不一样（长的行换行），只画看得见的行；贴着最新靠它的 `FollowMode::Tail`——
//! 在最底下时来了新行就跟着滚到底，往上翻了就不跟，自己翻回最底下又继续跟。滚动条是 gpui-kit 的 `Scrollbar`，常显。
//!
//! ```no_run
//! use std::rc::Rc;
//!
//! use anycms_gpui::{LogConsole, LogLine, LogLevel, Palette};
//!
//! fn run_log(p: Palette, entries: Rc<Vec<(LogLevel, String, String)>>) -> impl gpui_kit::IntoElement {
//!     LogConsole::new(p, "run-log")
//!         .rows(entries.len())
//!         .line(move |ix| {
//!             let (level, message, time) = &entries[ix];
//!             LogLine::new(*level, message.clone()).time(time.clone())
//!         })
//!         .follow(true)
//!         .empty("暂无运行日志")
//! }
//! ```
//!
//! 要点：
//!
//! - 数据是应用的，每帧给行数和一个取行的闭包，和 [`crate::RecordTable`] 一样；筛选、搜索由应用做，
//!   过滤完把行数和闭包给进来。构件按 `id` 在窗口里记着的只有滚动位置和每行量过的高度。
//! - 一行是「时间 级别 文字」，等宽字体。级别的字色跟级别走，级别那一格一样宽，文字对得齐；文字长了换行，不出界。
//! - 行的元素 id 是 `{id}-row-序号`，行里的三格各加 `-time`、`-level`、`-text`；滚动区是 `{id}-list`，
//!   工具栏是 `{id}-toolbar`，空状态是 `{id}-empty`，「回到最新」是 `{id}-latest`。无头测试里按这个找。

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::base::{ScrollBounce, TestTextExt as _};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Context, ElementId, FollowMode, Font, Hsla, InteractiveElement as _,
    IntoElement, ListAlignment, ListState, ParentElement as _, Pixels, RenderOnce, Rgba, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, TextRun,
    Window, div, list, px, rems, transparent_black,
};

use crate::fields::part;
use crate::palette::Palette;
use crate::table::Batch;

#[cfg(test)]
mod tests;

/// 一行文字 12 号字、行高 18。
const FONT_SIZE: f32 = 0.75;
const LINE_HEIGHT: f32 = 18.0;
/// 一行上下各留这么多。
const ROW_PAD_Y: f32 = 2.0;
/// 一行左边留这么多；右边多留一点给压在边上的滚动条。
const ROW_PAD_X: f32 = 8.0;
const ROW_PAD_RIGHT: f32 = 14.0;
/// 视野外上下多画两行，滚起来不闪。
const OVERDRAW_ROWS: f32 = 2.0;
/// 跟踪那一格的字比 `text_faint` 再淡：掺到这个程度。
const TRACE_FADE: f32 = 0.6;
/// 工具栏一行 32 高，装得下 gpui-kit 小号的按钮。
const TOOLBAR_HEIGHT: f32 = 32.0;

/// 没量过的行先按一行这么高估：行高加上下的留白。
fn row_hint() -> Pixels {
    px(LINE_HEIGHT + ROW_PAD_Y * 2.0)
}

/// 取一行：第几行。每帧只对看得见的行调。
type LineRenderer = Rc<dyn Fn(usize) -> LogLine>;

/// 一行的级别。字色从淡到浓。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LogLevel {
    /// 跟踪：最淡，排错时才开。
    Trace,
    /// 调试。
    Debug,
    /// 信息：正文色。
    Info,
    /// 警告：`warn`。
    Warn,
    /// 出错：`danger`。
    Error,
}

impl LogLevel {
    /// 全部五种，按淡到浓排。
    pub fn all() -> [LogLevel; 5] {
        [
            LogLevel::Trace,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ]
    }

    /// 级别的名字，画在级别那一格里的。五个名字在等宽字体里都不超过五个字符，那一格按最宽的留。
    pub fn name(self) -> &'static str {
        match self {
            LogLevel::Trace => "TRACE",
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }

    /// 级别那一格的字色：出错是 `danger`、警告是 `warn`、信息是正文色、调试是 `text_muted`、跟踪再淡一档。
    pub fn color(self, p: Palette) -> Rgba {
        match self {
            LogLevel::Trace => Palette::tint(p.text_faint, TRACE_FADE),
            LogLevel::Debug => p.text_muted,
            LogLevel::Info => p.text_primary,
            LogLevel::Warn => p.warn,
            LogLevel::Error => p.danger,
        }
    }
}

/// 一行：级别、文字、可选的时间。
///
/// ```no_run
/// use anycms_gpui::{LogLine, LogLevel};
///
/// let line = LogLine::new(LogLevel::Warn, "码率偏高，已降到 6 Mbps").time("12:34:56");
/// let same = LogLine::warn("码率偏高，已降到 6 Mbps").time("12:34:56");
/// # let _ = (line, same);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub level: LogLevel,
    /// 这一行的文字，长了换行。
    pub text: SharedString,
    /// 这一行的开头：时间、序号都行，等宽字体，淡色。
    pub time: Option<SharedString>,
    /// 级别那一格写别的字（「警告」、小写的 `info`）；`None` 是 [`LogLevel::name`]。
    pub label: Option<SharedString>,
}

impl LogLine {
    pub fn new(level: LogLevel, text: impl Into<SharedString>) -> Self {
        Self {
            level,
            text: text.into(),
            time: None,
            label: None,
        }
    }

    pub fn trace(text: impl Into<SharedString>) -> Self {
        Self::new(LogLevel::Trace, text)
    }

    pub fn debug(text: impl Into<SharedString>) -> Self {
        Self::new(LogLevel::Debug, text)
    }

    pub fn info(text: impl Into<SharedString>) -> Self {
        Self::new(LogLevel::Info, text)
    }

    pub fn warn(text: impl Into<SharedString>) -> Self {
        Self::new(LogLevel::Warn, text)
    }

    pub fn error(text: impl Into<SharedString>) -> Self {
        Self::new(LogLevel::Error, text)
    }

    /// 开头写的时间。
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// 级别那一格写别的字。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// 取行的时候顺手量出来的两列宽度。只长不缩：换了一批或者清空才归零。
#[derive(Default)]
struct Columns {
    time: Option<Pixels>,
    level: Option<Pixels>,
    /// 这一帧里有哪一格比上次的宽，下一帧要重量。
    changed: bool,
}

impl Columns {
    fn note_time(&mut self, width: Pixels) {
        if self.time.is_none_or(|seen| seen < width) {
            self.time = Some(width);
            self.changed = true;
        }
    }

    fn note_level(&mut self, width: Pixels) {
        if self.level.is_none_or(|seen| seen < width) {
            self.level = Some(width);
            self.changed = true;
        }
    }
}

/// 取行的闭包和量字宽要的东西；`list` 画每一行时来拿。
struct Shared {
    id: ElementId,
    palette: Palette,
    line: Option<LineRenderer>,
    font: Font,
    font_size: Pixels,
    /// 级别那一格至少这么宽：最长的级别名字。
    level_floor: Pixels,
    columns: Rc<RefCell<Columns>>,
}

impl Shared {
    /// 一行：时间、级别、文字。列宽比上一次宽就当场用宽的，这一行自己先对，别的行下一帧跟上。
    fn row(&self, ix: usize, window: &Window) -> AnyElement {
        let Some(line) = self.line.as_ref().map(|line| line(ix)) else {
            return div().into_any_element();
        };
        let p = self.palette;
        let label = line
            .label
            .clone()
            .unwrap_or_else(|| line.level.name().into());
        let level_width =
            text_width(window, &self.font, self.font_size, &label).max(self.level_floor);
        // 时间那一格：这一行有时间就量它的，没有也照着见过的宽度留空，各行的时间、级别、文字才对得齐。
        let time_width = {
            let mut columns = self.columns.borrow_mut();
            columns.note_level(level_width);
            if let Some(time) = &line.time {
                columns.note_time(text_width(window, &self.font, self.font_size, time));
            }
            columns.time
        };
        let row: ElementId = part(&self.id, &format!("-row-{ix}")).into();
        div()
            .id(row.clone())
            .test_support()
            .w_full()
            .flex()
            .flex_row()
            .items_start()
            .pt(px(ROW_PAD_Y))
            .pb(px(ROW_PAD_Y))
            .pl(px(ROW_PAD_X))
            .pr(px(ROW_PAD_RIGHT))
            .font_family(self.font.family.clone())
            .text_xs()
            .line_height(px(LINE_HEIGHT))
            // 三格的字都是 `Label` 节点，读屏软件一行一行念得到。
            .when_some(time_width, |this, width| {
                this.child(
                    div()
                        .id(part(&row, "-time"))
                        .test_support()
                        .flex_shrink_0()
                        .w(width)
                        .mr(px(ROW_PAD_X))
                        .whitespace_nowrap()
                        .text_color(p.text_faint)
                        .when_some(line.time.clone(), |this, time| {
                            this.role(Role::Label)
                                .aria_value(time.clone())
                                .child(time.clone().test_text(time))
                        }),
                )
            })
            .child(
                div()
                    .id(part(&row, "-level"))
                    .test_support()
                    .flex_shrink_0()
                    .w(level_width)
                    .mr(px(ROW_PAD_X))
                    .whitespace_nowrap()
                    .text_color(line.level.color(p))
                    .role(Role::Label)
                    .aria_value(label.clone())
                    .child(label.clone().test_text(label)),
            )
            .child(
                div()
                    .id(part(&row, "-text"))
                    .test_support()
                    .flex_1()
                    .min_w(px(0.0))
                    .text_color(p.text_primary)
                    .role(Role::Label)
                    .aria_value(line.text.clone())
                    .child(line.text.clone().test_text(line.text)),
            )
            .into_any_element()
    }
}

/// 一段文字在给定字体下的宽度：按文字系统实际排出来的算，和画出来的一致。
fn text_width(window: &Window, font: &Font, font_size: Pixels, text: &str) -> Pixels {
    let runs = [TextRun {
        len: text.len(),
        font: font.clone(),
        ..TextRun::default()
    }];
    window
        .text_system()
        .shape_text(text.into(), font_size, &runs, None, None)
        .map(|lines| {
            lines
                .iter()
                .map(|line| line.width())
                .max()
                .unwrap_or(px(0.0))
        })
        .unwrap_or(px(0.0))
}

/// 上一帧应用给的行数、贴底和批次标记。
struct Seen {
    follow: Option<bool>,
    batch: Option<Rc<dyn Batch>>,
}

/// 构件在窗口里记着的：gpui 的列表状态（滚动位置、量过的行高）、两列的宽度。
struct ConsoleState {
    list: ListState,
    columns: Rc<RefCell<Columns>>,
    seen: Seen,
    /// 上一次给列表补高度提示时的宽度：列表的宽度一变，它会把所有高度连提示一起丢掉，要重新补。
    hint_width: Option<Pixels>,
    /// 上一次报出去的「翻上去了没有」，变了才重画。
    reported: Cell<Option<bool>>,
}

impl ConsoleState {
    fn new() -> Self {
        Self {
            list: ListState::new(0, ListAlignment::Top, row_hint() * OVERDRAW_ROWS),
            columns: Rc::default(),
            seen: Seen {
                follow: None,
                batch: None,
            },
            hint_width: None,
            reported: Cell::new(None),
        }
    }

    /// 用户翻上去了：开着贴底、能滚、现在没在跟着最底下。这时右下角出「回到最新」。
    fn scrolled_up(&self) -> bool {
        self.seen.follow == Some(true)
            && self.list.max_offset_for_scrollbar().y > px(0.0)
            && !self.list.is_following_tail()
    }

    /// 每帧把应用给的行数、贴底、批次对到列表上。
    fn sync(&mut self, rows: usize, follow: bool, batch: Option<Rc<dyn Batch>>) {
        let count = self.list.item_count();
        let moved = match (&self.seen.batch, &batch) {
            (Some(before), Some(now)) => !before.same(now.as_ref()),
            (None, None) => false,
            _ => true,
        };
        if self.seen.follow != Some(follow) {
            self.list.set_follow_mode(match follow {
                true => FollowMode::Tail,
                false => FollowMode::Normal,
            });
        }
        // 换了一批、或者清空了：整个重来，开着贴底就回到最底下等着。
        let reset = moved || (rows == 0 && count > 0);
        if reset {
            self.list.reset(rows);
            *self.columns.borrow_mut() = Columns::default();
            if follow {
                self.list.set_follow_mode(FollowMode::Tail);
            }
        } else if rows > count {
            self.list.splice(count..rows, rows - count);
        } else if rows < count {
            self.list.splice(rows..count, 0);
        }
        // 新来的行没有高度，没画到之前在滚动条上不算数：先按一行高估。第一次布局之前补了会被丢掉，留给 after_layout。
        if (reset || rows > count) && self.hint_width.is_some() {
            self.list.clone().with_uniform_item_height(row_hint());
        }
        self.seen = Seen {
            follow: Some(follow),
            batch,
        };
    }

    /// 一帧画完之后：宽度变了要补高度提示，列宽变了要重量，「回到最新」出没出要报。有事才重画。
    fn after_layout(&mut self, cx: &mut Context<Self>) {
        let mut again = false;
        let width = self.list.viewport_bounds().size.width;
        if width > px(0.0) && Some(width) != self.hint_width {
            self.hint_width = Some(width);
            self.list.clone().with_uniform_item_height(row_hint());
            again = true;
        }
        if std::mem::take(&mut self.columns.borrow_mut().changed) {
            self.list.remeasure();
            again = true;
        }
        let up = self.scrolled_up();
        if self.reported.replace(Some(up)) != Some(up) {
            again = true;
        }
        if again {
            cx.notify();
        }
    }

    fn back_to_latest(&mut self, cx: &mut Context<Self>) {
        self.list.set_follow_mode(FollowMode::Tail);
        cx.notify();
    }
}

/// 日志控制台。`id` 要在窗口里唯一。
///
/// 占满外层给的地方：弹性容器（`div().flex().flex_col()`）里是剩下的那一块，定高的容器里是整个容器。
/// 底色是调色板的 `log_bg`。
#[derive(IntoElement)]
pub struct LogConsole {
    id: ElementId,
    palette: Palette,
    rows: usize,
    line: Option<LineRenderer>,
    follow: bool,
    batch: Option<Rc<dyn Batch>>,
    empty: Option<SharedString>,
    actions: Option<Vec<AnyElement>>,
    latest: SharedString,
    font: Option<SharedString>,
}

impl LogConsole {
    /// 一个空的控制台，贴着最新的一行。
    pub fn new(palette: Palette, id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            palette,
            rows: 0,
            line: None,
            follow: true,
            batch: None,
            empty: None,
            actions: None,
            latest: "回到最新".into(),
            font: None,
        }
    }

    /// 有几行。数据是应用的，每帧问一次；行数变了列表跟着改。
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// 怎么取一行：第几行。每帧只对看得见的行调，一万行也不卡。
    pub fn line(mut self, line: impl Fn(usize) -> LogLine + 'static) -> Self {
        self.line = Some(Rc::new(line));
        self
    }

    /// 贴着最新的一行：视图在最底下时来了新行就跟着滚到底；用户往上翻了就不跟，右下角出「回到最新」，
    /// 点了滚回最底下并继续跟；自己翻回最底下也一样继续跟。默认开着；关了就来新行不动、也没有那颗按钮。
    pub fn follow(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    /// 换了一批数据：换了筛选条件的时候把这个值换掉，列表整个重来，量过的行高和列宽都归零，贴底的回到最底下。
    pub fn batch(mut self, batch: impl PartialEq + 'static) -> Self {
        self.batch = Some(Rc::new(batch));
        self
    }

    /// 一行都没有的时候居中写的一句话；不给就什么都不画。
    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// 顶上的工具栏，按钮靠右；不给就没有工具栏。按钮多半是 gpui-kit 的 `Button::new(..).small()`。
    pub fn actions(mut self, actions: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.actions = Some(
            actions
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect(),
        );
        self
    }

    /// 「回到最新」那颗按钮上的字。
    pub fn back_to_latest(mut self, label: impl Into<SharedString>) -> Self {
        self.latest = label.into();
        self
    }

    /// 等宽字体的名字；默认取 gpui-kit 主题的 `mono_font_family`。
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font = Some(family.into());
        self
    }
}

/// 常显的竖向滚动条：细、灰，压在滚动区的右沿上。
fn scrollbar(handle: &ListState, id: impl Into<ElementId>, p: Palette) -> impl IntoElement {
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

impl RenderOnce for LogConsole {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette: p,
            rows,
            line,
            follow,
            batch,
            empty,
            actions,
            latest,
            font,
        } = self;
        let state =
            window.use_keyed_state((id.clone(), "log-console"), cx, |_, _| ConsoleState::new());
        let mono = font.unwrap_or_else(|| cx.theme().mono_font_family.clone());
        let font = Font {
            family: mono,
            ..window.text_style().font()
        };
        let font_size = rems(FONT_SIZE).to_pixels(window.rem_size());
        let level_floor = text_width(window, &font, font_size, LogLevel::Error.name());
        let shared = Rc::new(Shared {
            id: id.clone(),
            palette: p,
            line,
            font,
            font_size,
            level_floor,
            columns: state.read(cx).columns.clone(),
        });
        let shows_rows = rows > 0 && shared.line.is_some();
        state.update(cx, |state, _| state.sync(rows, follow, batch));
        let (list_state, scrolled_up) = {
            let state = state.read(cx);
            (state.list.clone(), state.scrolled_up())
        };
        // 这一帧画完之后再看一眼：宽度变了要补高度提示，列宽变了要重量，「回到最新」出没出要报。
        window.defer(cx, {
            let state = state.clone();
            move |_, cx| state.update(cx, |state, cx| state.after_layout(cx))
        });

        let body: AnyElement = match shows_rows {
            true => {
                let for_rows = Rc::clone(&shared);
                let items = list(list_state.clone(), move |ix, window, _| {
                    for_rows.row(ix, window)
                })
                .size_full();
                let items = ScrollBounce::new(part(&id, "-bounce"), &list_state, items);
                div()
                    .id(part(&id, "-list"))
                    .test_support()
                    .size_full()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(items)
                    .child(scrollbar(&list_state, part(&id, "-scrollbar"), p))
                    .when(scrolled_up, |body| {
                        body.child(
                            div().absolute().bottom(px(8.0)).right(px(12.0)).child(
                                Button::new(part(&id, "-latest"))
                                    .small()
                                    .outline()
                                    .label(latest)
                                    .on_click({
                                        let state = state.clone();
                                        move |_, _, cx| {
                                            state.update(cx, |state, cx| state.back_to_latest(cx))
                                        }
                                    }),
                            ),
                        )
                    })
                    .into_any_element()
            }
            false => {
                let block = div()
                    .id(part(&id, "-list"))
                    .test_support()
                    .size_full()
                    .relative()
                    .flex()
                    .flex_col();
                match empty {
                    Some(text) => block
                        .child(
                            div()
                                .id(part(&id, "-empty"))
                                .test_support()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_sm()
                                .text_color(p.text_muted)
                                .role(Role::Label)
                                .aria_value(text.clone())
                                .child(text.clone().test_text(text)),
                        )
                        .into_any_element(),
                    None => block.into_any_element(),
                }
            }
        };
        div()
            .id(id.clone())
            .test_support()
            .size_full()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .bg(p.log_bg)
            .rounded(p.r_md)
            .border_1()
            .border_color(p.border)
            .overflow_hidden()
            .when_some(actions, |this, actions| {
                this.child(
                    div()
                        .id(part(&id, "-toolbar"))
                        .test_support()
                        .flex_shrink_0()
                        .h(px(TOOLBAR_HEIGHT))
                        .px(px(8.0))
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(6.0))
                        .border_b_1()
                        .border_color(p.border)
                        .children(actions),
                )
            })
            .child(body)
    }
}
