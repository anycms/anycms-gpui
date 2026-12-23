//! 能放进 portal 的面板：行为那半是 gpui-kit 的 `Panel`（名字、能不能关、焦点、渲染），
//! 这里补上外观那半——页签上的标题，和标题行尾部的控件。

use std::{any::Any, ops::Deref, sync::Arc};

use gpui_kit::base::dock::{DockArea, Panel, PanelEvent, PanelId, PanelState, PanelView};
use gpui_kit::{
    AnyElement, AnyView, App, Context, Empty, Entity, EventEmitter, FocusHandle, Focusable,
    IntoElement, Render, SharedString, Window,
};

use crate::floating::{FloatingTitlebar, FloatingWindow};

/// 一块能放进 portal 的面板。
///
/// 在 gpui-kit 的 `Panel` 之上加了标题和标题行尾部的控件。`Panel` 要求面板实现
/// `Render`、`Focusable` 和 `EventEmitter<PanelEvent>`，后两个一般是空的：
///
/// ```no_run
/// use gpui_kit::base::dock::{Panel, PanelEvent};
/// use gpui_kit::{App, Context, EventEmitter, FocusHandle, Focusable, IntoElement, Render, Styled as _, Window, div};
/// use anycms_gpui::PortalPanel;
///
/// struct Inspector {
///     focus_handle: FocusHandle,
/// }
///
/// impl Panel for Inspector {
///     fn panel_name(&self) -> &'static str {
///         "inspector"
///     }
/// }
///
/// impl EventEmitter<PanelEvent> for Inspector {}
///
/// impl Focusable for Inspector {
///     fn focus_handle(&self, _: &App) -> FocusHandle {
///         self.focus_handle.clone()
///     }
/// }
///
/// impl Render for Inspector {
///     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
///         div().size_full()
///     }
/// }
///
/// impl PortalPanel for Inspector {}
/// ```
pub trait PortalPanel: gpui_kit::base::dock::Panel {
    /// 页签上的标题。可以是一段文字，也可以是图标加文字。默认是 `panel_name`。
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.panel_name()
    }

    /// 标题行尾部的控件，从左往右排；应用自己的按钮放这里。
    fn toolbar(&mut self, _: &mut Window, _: &mut Context<Self>) -> Vec<AnyElement> {
        Vec::new()
    }

    /// 页签上给不给浮出去：拖着出了窗口浮不浮、页签行尾有没有浮出按钮。
    /// 只管页签行上的操作，`Portal::float_panel` 不看它。窗口的架子（导航、日志这类）关掉。
    fn floatable(&self, _: &App) -> bool {
        true
    }

    /// 页签组里只开着一页时，还要不要那条页签行。
    ///
    /// 画布这类**自带页签**的面板可以关掉：那一行只剩一个「画布」标题和放大按钮，
    /// 与面板自己的文档页签叠成两行。关掉之后放大按钮由面板自己画。
    /// 组里还有其他页时不生效——总得留个地方切回来。
    fn tab_bar(&self, _: &App) -> bool {
        true
    }

    /// 浮出去之后那扇窗口的样子：标题、多大、最小多大，外框是系统标题栏还是自绘。
    /// 标题默认取 `panel_name`。
    fn floating_window(&self) -> FloatingWindow {
        FloatingWindow {
            title: SharedString::from(self.panel_name()),
            size: (480.0, 320.0),
            min_size: (280.0, 180.0),
            narrowest: 280.0,
            titlebar: FloatingTitlebar::System,
        }
    }
}

/// [`PortalPanel`] 的对象安全版本，给内部拿着异构的面板用。
pub trait PortalPanelView: PanelView {
    fn title(&self, window: &mut Window, cx: &mut App) -> AnyElement;
    fn toolbar(&self, window: &mut Window, cx: &mut App) -> Vec<AnyElement>;
    fn floatable(&self, cx: &App) -> bool;
    fn tab_bar(&self, cx: &App) -> bool;
    fn floating_window(&self, cx: &App) -> FloatingWindow;
    /// 让区域把这块面板拿掉，但面板还归调用方留着。
    fn detach(&self, area: &mut DockArea, window: &mut Window, cx: &mut Context<DockArea>);
}

impl<T: PortalPanel> PortalPanelView for Entity<T> {
    fn title(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        self.update(cx, |this, cx| this.title(window, cx).into_any_element())
    }

    fn toolbar(&self, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        self.update(cx, |this, cx| this.toolbar(window, cx))
    }

    fn floatable(&self, cx: &App) -> bool {
        self.read(cx).floatable(cx)
    }

    fn tab_bar(&self, cx: &App) -> bool {
        self.read(cx).tab_bar(cx)
    }

    fn floating_window(&self, cx: &App) -> FloatingWindow {
        self.read(cx).floating_window()
    }

    fn detach(&self, area: &mut DockArea, window: &mut Window, cx: &mut Context<DockArea>) {
        area.remove_panel(self.clone(), window, cx);
    }
}

/// 引擎只认它自己的 `PanelView`，拿不到标题；这个包装把标题带到引擎那里，画页签时再认回来。
#[derive(Clone)]
pub(crate) struct PortalPanelHandle(Arc<dyn PortalPanelView>);

impl PortalPanelHandle {
    pub(crate) fn new<P: PortalPanel>(view: Entity<P>) -> Self {
        Self(Arc::new(view))
    }

    /// 面板是不是经由这里放进 portal 的；不是的话（比如这个版本不认识的面板）返回空。
    pub(crate) fn of(panel: &Arc<dyn PanelView>) -> Option<&Self> {
        panel.as_any().downcast_ref()
    }
}

impl Deref for PortalPanelHandle {
    type Target = dyn PortalPanelView;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl PanelView for PortalPanelHandle {
    fn panel_name(&self, cx: &App) -> &'static str {
        self.0.panel_name(cx)
    }

    fn panel_id(&self, cx: &App) -> PanelId {
        self.0.panel_id(cx)
    }

    fn closable(&self, cx: &App) -> bool {
        self.0.closable(cx)
    }

    fn zoomable(&self, cx: &App) -> bool {
        self.0.zoomable(cx)
    }

    fn visible(&self, cx: &App) -> bool {
        self.0.visible(cx)
    }

    fn set_active(&self, active: bool, window: &mut Window, cx: &mut App) {
        self.0.set_active(active, window, cx)
    }

    fn set_zoomed(&self, zoomed: bool, window: &mut Window, cx: &mut App) {
        self.0.set_zoomed(zoomed, window, cx)
    }

    fn on_added_to(
        &self,
        group: gpui_kit::WeakEntity<gpui_kit::base::dock::TabGroup>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.on_added_to(group, window, cx)
    }

    fn on_removed(&self, window: &mut Window, cx: &mut App) {
        self.0.on_removed(window, cx)
    }

    fn view(&self) -> AnyView {
        self.0.view()
    }

    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.0.focus_handle(cx)
    }

    fn dump(&self, cx: &App) -> PanelState {
        self.0.dump(cx)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// 存下来的排布里有、这个版本却认不出的一块面板：画不出内容，页签上写它原来的名字，
/// 存盘时原样写回去，等认得它的版本再打开。
pub(crate) struct MissingPanel {
    state: PanelState,
    focus: FocusHandle,
}

impl MissingPanel {
    pub(crate) fn new(state: PanelState, cx: &mut Context<Self>) -> Self {
        Self {
            state,
            focus: cx.focus_handle(),
        }
    }
}

impl Panel for MissingPanel {
    fn panel_name(&self) -> &'static str {
        "PortalMissingPanel"
    }

    fn closable(&self, _: &App) -> bool {
        false
    }

    fn dump(&self, _: &App) -> PanelState {
        self.state.clone()
    }
}

impl EventEmitter<PanelEvent> for MissingPanel {}

impl Focusable for MissingPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for MissingPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl PortalPanel for MissingPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        SharedString::from(self.state.panel_name.clone())
    }

    fn floatable(&self, _: &App) -> bool {
        false
    }
}
