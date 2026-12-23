//! 可浮出的面板：一块内容平时画在工作台里，浮出去之后画在单独的悬浮窗口里，同一时刻只画在一处；
//! 从标题栏关掉窗口，内容回到工作台。这里只有机制，标题行上的按钮和提示长什么样由应用自己画。

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, Pixels, Point, Render, SharedString,
    TitlebarOptions, WindowBounds, WindowKind, WindowOptions, point, px, size,
};

/// 悬浮窗口离它贴着的窗口多远。
const FLOATING_WINDOW_GAP: f32 = 16.0;
/// 贴不着主窗口时开在哪儿。
pub const FALLBACK_ORIGIN: Point<Pixels> = point(px(160.0), px(120.0));

/// 一块能浮出去的内容：平时画在工作台里，浮出去之后画在单独的悬浮窗口里，同一时刻只画在一处。
/// 从标题栏关掉窗口，内容回到工作台。
#[derive(Clone, Default)]
pub struct FloatablePanel {
    state: Rc<RefCell<FloatingState>>,
}

#[derive(Default)]
struct FloatingState {
    window: Option<AnyWindowHandle>,
    /// 已经排期、还没开出来的那一次浮出；连点两下只开一个，收回时把它作废。
    opening: Option<u64>,
    ticket: u64,
    /// 窗口开了、没了、没开成之后要告诉谁。
    on_event: Option<Rc<FloatingNotify>>,
}

/// 浮动窗口的根视图怎么建出来。
type FloatingView<V> = Box<dyn FnOnce(&mut Context<V>) -> V>;
/// 浮动窗口开了、没了、没开成的时候的回调。
type FloatingNotify = Box<dyn Fn(FloatingEvent, &mut App)>;

/// 浮动窗口的外框：系统画标题栏，还是应用全自己画。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FloatingTitlebar {
    /// 系统的标题栏和边框，标题文字由系统画。
    #[default]
    System,
    /// 全自绘：窗口不带系统标题栏和边框，整扇都是内容。样子由应用自己画（portal
    /// 的浮出面板画的就是页签行上那一行），拖动用 [`gpui_kit::Window::start_window_move`]，
    /// 关窗调 [`FloatablePanel::dock`]。
    SelfDrawn,
}

/// 浮动窗口开成什么样。
#[derive(Clone)]
pub struct FloatingWindow {
    pub title: SharedString,
    pub size: (f32, f32),
    pub min_size: (f32, f32),
    /// 主窗口旁边只剩这么宽时，窗口收窄了也开在外侧；再窄就不避开主窗口了。
    pub narrowest: f32,
    /// 外框：系统标题栏，还是应用自己画。
    pub titlebar: FloatingTitlebar,
}

/// 浮动窗口里的根视图，和窗口开出来、被关掉之后要告诉谁。
pub struct FloatingContent<V: Render> {
    pub view: FloatingView<V>,
    pub on_event: FloatingNotify,
}

#[derive(Debug, PartialEq)]
pub enum FloatingEvent {
    Opened,
    /// 用户从标题栏关掉了窗口：内容回到工作台。
    Closed,
    Failed(String),
}

impl FloatablePanel {
    /// 浮动窗口开着没，或者正要开。窗口已经没了的在这里顺带把句柄清掉。
    pub fn is_open(&self, cx: &mut App) -> bool {
        let closed = self
            .state
            .borrow()
            .window
            .is_some_and(|handle| handle.update(cx, |_, _, _| ()).is_err());
        if closed {
            self.state.borrow_mut().window = None;
        }
        let state = self.state.borrow();
        state.window.is_some() || state.opening.is_some()
    }

    pub fn window(&self) -> Option<AnyWindowHandle> {
        self.state.borrow().window
    }

    /// 浮出去。已经浮着就把它提到前面。
    ///
    /// 开窗会立刻画第一帧，那一帧要回来读外壳，所以外壳不能被占着：开窗推迟到这次更新之后。
    /// `main` 是主窗口，`other` 是另一个开着的悬浮窗口：新窗口贴在它们外侧，谁也不压。
    pub fn float<V: Render>(
        &self,
        main: Option<WindowBounds>,
        other: Option<AnyWindowHandle>,
        window: FloatingWindow,
        cx: &mut App,
        content: FloatingContent<V>,
    ) {
        if self.is_open(cx) {
            if let Some(handle) = self.window() {
                let _ = handle.update(cx, |_, window, _| window.activate_window());
            }
            return;
        }
        let other = other
            .and_then(|handle| {
                handle
                    .update(cx, |_, window, _| window.window_bounds())
                    .ok()
            })
            .and_then(|bounds| match bounds {
                WindowBounds::Windowed(bounds) | WindowBounds::Maximized(bounds) => Some(bounds),
                WindowBounds::Fullscreen(_) => None,
            });
        let options = window.options(main, other, cx);
        let panel = self.clone();
        let ticket = {
            let mut state = self.state.borrow_mut();
            state.ticket += 1;
            state.opening = Some(state.ticket);
            state.ticket
        };
        let on_event = Rc::new(content.on_event);
        self.state.borrow_mut().on_event = Some(Rc::clone(&on_event));
        let FloatingContent { view, .. } = content;
        cx.defer(move |cx| {
            // 排队期间被收回了：不再开。
            if panel.state.borrow().opening != Some(ticket) {
                return;
            }
            let floating = panel.clone();
            let opened = gpui_kit::open_window(options, cx, move |window, cx| {
                window.on_window_should_close(cx, move |_, cx| {
                    floating.window_closed(cx);
                    true
                });
                cx.new(|cx| view(cx))
            });
            // 开窗是异步的：窗口真正开出来之后再来记句柄、报事件。
            cx.spawn(async move |cx| {
                let opened = opened.await;
                cx.update(|cx| {
                    // 窗口开出来之前被收回了：立刻关掉，当作没开过。
                    if panel.state.borrow().opening != Some(ticket) {
                        if let Ok((handle, _)) = opened {
                            let _ = handle.update(cx, |_, window, _| window.remove_window());
                        }
                        return;
                    }
                    match opened {
                        Ok((handle, _view)) => {
                            panel.set_window(Some(handle));
                            on_event(FloatingEvent::Opened, cx);
                        }
                        Err(err) => {
                            panel.set_window(None);
                            tracing::error!("打开「{}」窗口失败：{err}", window.title);
                            on_event(FloatingEvent::Failed(err.to_string()), cx);
                        }
                    }
                });
            })
            .detach();
        });
    }

    /// 收回来：窗口关掉，内容回到工作台。返回刚才是不是真有东西浮着。
    pub fn dock(&self, cx: &mut App) -> bool {
        let (floating, window) = {
            let mut state = self.state.borrow_mut();
            let floating = state.opening.take().is_some() || state.window.is_some();
            state.on_event = None;
            (floating, state.window.take())
        };
        let Some(window) = window else {
            return floating;
        };
        let _ = window.update(cx, |_, window, _| window.remove_window());
        true
    }

    /// 用户从窗口的标题栏关掉了它：内容回到工作台，并告诉一声。
    pub fn window_closed(&self, cx: &mut App) {
        self.set_window(None);
        let on_event = self.state.borrow_mut().on_event.take();
        if let Some(on_event) = on_event {
            on_event(FloatingEvent::Closed, cx);
        }
    }

    fn set_window(&self, window: Option<AnyWindowHandle>) {
        let mut state = self.state.borrow_mut();
        state.opening = None;
        state.window = window;
    }
}

impl FloatingWindow {
    fn options(
        &self,
        main: Option<WindowBounds>,
        other: Option<Bounds<Pixels>>,
        cx: &App,
    ) -> WindowOptions {
        let (width, height) = self.size;
        let full = size(px(width), px(height));
        let main = match main {
            Some(WindowBounds::Windowed(bounds) | WindowBounds::Maximized(bounds)) => Some(bounds),
            _ => None,
        };
        let bounds = main
            .map(|main| place_floating(main, other, full, FLOATING_WINDOW_GAP, self.narrowest, cx))
            .unwrap_or(Bounds {
                origin: FALLBACK_ORIGIN,
                size: full,
            });
        let (min_width, min_height) = self.min_size;
        let (titlebar, app_owns_titlebar_drag) = match self.titlebar {
            FloatingTitlebar::System => (
                Some(TitlebarOptions {
                    title: Some(self.title.clone()),
                    ..Default::default()
                }),
                false,
            ),
            // 自绘不带边框；macOS 上拖动由应用发起（start_window_move），
            // 让系统别把内容视图当它自己的标题栏来管。
            FloatingTitlebar::SelfDrawn => (None, true),
        };
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar,
            window_min_size: Some(size(px(min_width), px(min_height))),
            kind: WindowKind::Floating,
            app_owns_titlebar_drag,
            ..Default::default()
        }
    }
}

/// 悬浮窗口开在哪儿：贴在 `main`（和 `other` 合起来）的右边外侧，上沿对齐；右边放不下就先把宽度
/// 收窄，再不行同样试左边。合起来两侧都放不下就只避开主窗口，可能压到 `other`；
/// 主窗口也避不开就贴着显示器右沿，压在主窗口右边那一段上。
pub fn place_floating(
    main: Bounds<Pixels>,
    other: Option<Bounds<Pixels>>,
    wanted: gpui_kit::Size<Pixels>,
    gap: f32,
    min_width: f32,
    cx: &App,
) -> Bounds<Pixels> {
    if let Some(other) = other
        && let Some(bounds) =
            beside_main_window(joined_horizontally(main, other), wanted, gap, min_width, cx)
    {
        return bounds;
    }
    beside_main_window(main, wanted, gap, min_width, cx)
        .unwrap_or_else(|| over_main_window(main, wanted, cx))
}

/// 贴在 `main` 右边的外侧，上沿对齐；右边放不下就先把宽度收窄，不窄过 `min_width`，
/// 再不行同样试左边。两侧都不行返回空。
pub fn beside_main_window(
    main: Bounds<Pixels>,
    wanted: gpui_kit::Size<Pixels>,
    gap: f32,
    min_width: f32,
    cx: &App,
) -> Option<Bounds<Pixels>> {
    let left = f32::from(main.origin.x);
    let top = f32::from(main.origin.y);
    let right = left + f32::from(main.size.width);
    let width = f32::from(wanted.width);
    let display = cx
        .displays()
        .into_iter()
        .map(|display| display.visible_bounds())
        .find(|display| {
            (f32::from(display.origin.x)..=f32::from(display.origin.x + display.size.width))
                .contains(&(left + f32::from(main.size.width) / 2.0))
        });
    let (display_left, display_right) = match display {
        Some(display) => (
            f32::from(display.origin.x),
            f32::from(display.origin.x + display.size.width),
        ),
        // 不知道主窗口在哪块显示器上：当作左右都放得下。
        None => (f32::NEG_INFINITY, f32::INFINITY),
    };
    let at_right = right + gap;
    let width_at_right = width.min(display_right - at_right);
    if width_at_right >= min_width {
        return Some(Bounds {
            origin: point(px(at_right), px(top)),
            size: size(px(width_at_right), wanted.height),
        });
    }
    let width_at_left = width.min(left - gap - display_left);
    if width_at_left >= min_width {
        return Some(Bounds {
            origin: point(px(left - gap - width_at_left), px(top)),
            size: size(px(width_at_left), wanted.height),
        });
    }
    None
}

/// 避不开主窗口了：贴着它所在显示器（不知道就是主窗口自己）的右沿，压在主窗口右边那一段上。
fn over_main_window(
    main: Bounds<Pixels>,
    wanted: gpui_kit::Size<Pixels>,
    cx: &App,
) -> Bounds<Pixels> {
    let left = f32::from(main.origin.x);
    let top = f32::from(main.origin.y);
    let right = left + f32::from(main.size.width);
    let width = f32::from(wanted.width);
    let display_right = cx
        .displays()
        .into_iter()
        .map(|display| display.visible_bounds())
        .find(|display| {
            (f32::from(display.origin.x)..=f32::from(display.origin.x + display.size.width))
                .contains(&(left + f32::from(main.size.width) / 2.0))
        })
        .map_or(right, |display| {
            f32::from(display.origin.x + display.size.width)
        });
    Bounds {
        origin: point(px((display_right - width).max(right - width)), px(top)),
        size: wanted,
    }
}

/// 主窗口和另一个悬浮窗口合起来的那一块：再开一个悬浮窗口时贴在它的外侧，两个都不压。
/// 上沿取主窗口的。
pub fn joined_horizontally(main: Bounds<Pixels>, other: Bounds<Pixels>) -> Bounds<Pixels> {
    let left = main.origin.x.min(other.origin.x);
    Bounds {
        origin: point(left, main.origin.y),
        size: size(main.right().max(other.right()) - left, main.size.height),
    }
}

#[cfg(test)]
mod tests;
