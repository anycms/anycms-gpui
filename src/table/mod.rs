//! 列表表格：业务系统里「一列数据排成表」的那个表，底下是 gpui-kit 的 `DataTable`。
//!
//! 应用不用自己实现 gpui-kit 的 `TableDelegate`，也不用建和保管它的表格状态：每帧给列、行数和一个画格子的
//! 闭包，用户的操作报回给应用，应用的状态再通过 `selected`、`sorted` 传回来。加载中、没数据、出错这三种
//! 样子一并带着。
//!
//! ```no_run
//! use anycms_gpui::{Palette, RecordEmpty, RecordTable};
//! use gpui_kit::component::table::{Column, ColumnSort};
//! use gpui_kit::{App, IntoElement, SharedString, Window, px};
//!
//! fn orders(p: Palette, rows: Vec<(String, f32)>) -> impl IntoElement {
//!     let rows = std::rc::Rc::new(rows);
//!     RecordTable::new(
//!         p,
//!         "orders",
//!         vec![
//!             Column::new("id", "订单号").width(px(120.0)).fixed_left().sortable(),
//!             Column::new("amount", "金额").width(px(100.0)).text_right().sortable(),
//!         ],
//!     )
//!     .rows(rows.len())
//!     .text(move |row, col| match col {
//!         0 => rows[row].0.clone().into(),
//!         _ => format!("{} 元", rows[row].1).into(),
//!     })
//!     .on_sort(|col, sort: ColumnSort, _, _| {})
//!     .empty(RecordEmpty::new(p, "orders-empty", "还没有订单"))
//! }
//! ```
//!
//! 要点：
//!
//! - 列用 gpui-kit 的 `Column` 写。标了 `sortable()` 的列，列头能点：头一回是升序，同一列再点是反向，
//!   换一列又从升序起；排不排、按哪列排是应用的事，排好了通过 `sorted` 传回来，列头上的箭头跟着它走。
//! - 选中哪一行、排序、双击都报给应用；应用的状态每帧再传回来。两边对不上时以应用为准。
//! - 表格自己记着的只有滚动位置和拖过的列宽，按 `id` 存在窗口里，`id` 同一个窗口里别重名。
//! - 行的元素 id 是 `{id}-row-序号`，能排的列头是 `{id}-head-序号`，空状态上的按钮是它自己的 id 加
//!   `-action`；格子是 gpui-kit 自己的 `("table-cell", 行序号 << 32 | 列序号)`。无头测试里按这个找。
//! - 列头的字和格子里的字都是 `Label` 节点，读屏软件念得到：`{id}-heading-列序号`、`{id}-cell-行-列`。

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::scroll::ScrollbarMode;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::table::{
    Column, ColumnSort, DataTable, TableDelegate, TableEvent, TableState,
};
use gpui_kit::component::{Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AppContext as _, ClickEvent, Context, Div, ElementId, Entity,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, RenderOnce, Role,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Subscription,
    TestSupportExt as _, Window, div, px,
};

use crate::empty::empty_block;
use crate::fields::part;
use crate::palette::Palette;

#[cfg(test)]
mod tests;

/// 加载中画这么多行骨架，多出来的裁掉。
const LOADING_ROWS: usize = 16;

/// 画一个格子：第几行、第几列。画出来的东西宽过列会被裁掉，文字要省略号自己加 `truncate()`。
pub type CellRenderer = Rc<dyn Fn(usize, usize, &mut Window, &mut App) -> AnyElement>;
/// 格子里的文字：第几行、第几列。长了用省略号截断，按这一列的对齐方式排。
/// 画出来的那一行登记成测试文字，无头测试里 `texts` 读得到；读屏软件问一行是什么，答的也是它。
pub type TextRenderer = Rc<dyn Fn(usize, usize) -> SharedString>;

type SelectHandler = Rc<dyn Fn(Option<usize>, &mut Window, &mut App)>;
type RowHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type SortHandler = Rc<dyn Fn(usize, ColumnSort, &mut Window, &mut App)>;

/// 空状态上那个按钮点了调的。
type Click = Rc<dyn Fn(&mut Window, &mut App)>;

/// 一批数据的标记：换了一批（翻到另一页、换了筛选条件）值就变。日志控制台也用它。
pub(crate) trait Batch: 'static {
    fn as_any(&self) -> &dyn std::any::Any;
    fn same(&self, other: &dyn Batch) -> bool;
}

impl<T: PartialEq + 'static> Batch for T {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn same(&self, other: &dyn Batch) -> bool {
        other.as_any().downcast_ref::<T>() == Some(self)
    }
}

/// 这一帧应用给的东西，表格的委托来读。
#[derive(Default)]
struct Snapshot {
    columns: Vec<Column>,
    rows: usize,
    cell: Option<CellRenderer>,
    text: Option<TextRenderer>,
    sort: Option<(usize, ColumnSort)>,
    selected: Option<usize>,
    loading: bool,
    empty: Option<RecordEmpty>,
    on_select: Option<SelectHandler>,
    on_double_click: Option<RowHandler>,
    on_sort: Option<SortHandler>,
}

/// 构件和 gpui-kit 的表格共用的一份。
struct Shared {
    id: ElementId,
    snapshot: RefCell<Snapshot>,
    /// 用户拖过的列宽，按列的 key 记：每回重新读列都要把它带上，拖出来的宽度才不被规格冲掉。
    widths: RefCell<HashMap<SharedString, Pixels>>,
    /// 列头被点过。gpui-kit 点了会自己改列上的箭头，下一帧要重新读一遍列，对回应用给的状态。
    reread: Cell<bool>,
}

impl Shared {
    /// gpui-kit 的表格报出来的事：转给应用，或者自己记下。
    fn hear(&self, event: &TableEvent, window: &mut Window, cx: &mut App) {
        let snapshot = self.snapshot.borrow();
        let (on_select, on_double_click) =
            (snapshot.on_select.clone(), snapshot.on_double_click.clone());
        match event {
            TableEvent::SelectRow(ix) => {
                // 应用那边的选中写回去的时候，gpui-kit 也会报这一声：和应用的一致的就是回声，不再报。
                let fresh = snapshot.selected != Some(*ix);
                drop(snapshot);
                if fresh && let Some(on_select) = on_select {
                    on_select(Some(*ix), window, cx);
                }
            }
            TableEvent::ClearSelection => {
                let fresh = snapshot.selected.is_some();
                drop(snapshot);
                if fresh && let Some(on_select) = on_select {
                    on_select(None, window, cx);
                }
            }
            TableEvent::DoubleClickedRow(ix) => {
                drop(snapshot);
                if let Some(on_double_click) = on_double_click {
                    on_double_click(*ix, window, cx);
                }
            }
            TableEvent::ColumnWidthsChanged(widths) => {
                for (column, width) in snapshot.columns.iter().zip(widths) {
                    self.widths.borrow_mut().insert(column.key.clone(), *width);
                }
            }
            _ => {}
        }
    }
}

/// 交给 gpui-kit 的表格的委托：数据和画法都从 [`Shared`] 里拿。
struct RecordDelegate {
    palette: Palette,
    shared: Rc<Shared>,
}

impl RecordDelegate {
    fn row_id(&self, row_ix: usize) -> ElementId {
        part(&self.shared.id, &format!("-row-{row_ix}")).into()
    }

    /// 点了一个能排的列头。
    fn sort_clicked(&mut self, col_ix: usize, window: &mut Window, cx: &mut App) {
        self.shared.reread.set(true);
        let snapshot = self.shared.snapshot.borrow();
        let Some(on_sort) = snapshot.on_sort.clone() else {
            return;
        };
        // 同一列再点一次是反向，换了列从升序起。
        let next = match snapshot.sort {
            Some((at, ColumnSort::Ascending)) if at == col_ix => ColumnSort::Descending,
            _ => ColumnSort::Ascending,
        };
        drop(snapshot);
        on_sort(col_ix, next, window, cx);
    }
}

impl TableDelegate for RecordDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.shared.snapshot.borrow().columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.shared.snapshot.borrow().rows
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        let snapshot = self.shared.snapshot.borrow();
        let Some(spec) = snapshot.columns.get(col_ix) else {
            return Column::default();
        };
        let mut column = spec.clone();
        // 能排的列，列头上的箭头跟着应用给的排序走；别的列不带排序。
        column.sort = column.sort.is_some().then(|| match snapshot.sort {
            Some((at, sort)) if at == col_ix => sort,
            _ => ColumnSort::Default,
        });
        if let Some(width) = self.shared.widths.borrow().get(&column.key) {
            column.width = *width;
        }
        column
    }

    /// 点了列头上 gpui-kit 自己画的那枚排序图标。
    fn perform_sort(
        &mut self,
        col_ix: usize,
        _: ColumnSort,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        self.sort_clicked(col_ix, window, cx);
    }

    /// 列头的名字。能排的列，整个名字都点得。
    fn render_th(
        &mut self,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let snapshot = self.shared.snapshot.borrow();
        let (name, sortable) = match snapshot.columns.get(col_ix) {
            Some(column) => (column.name.clone(), column.sort.is_some()),
            None => (SharedString::default(), false),
        };
        let heading = part(&self.shared.id, &format!("-heading-{col_ix}"));
        div()
            .id(part(&self.shared.id, &format!("-head-{col_ix}")))
            .test_support()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .flex()
            .items_center()
            .when(sortable, |head| {
                head.cursor_pointer().on_click(cx.listener(
                    move |table, _: &ClickEvent, window, cx| {
                        table.delegate_mut().sort_clicked(col_ix, window, cx)
                    },
                ))
            })
            .child(
                div()
                    .id(ElementId::Name(heading))
                    .test_support()
                    .truncate()
                    .when(!name.is_empty(), |text| {
                        text.role(Role::Label).aria_value(name.clone())
                    })
                    .child(name.clone().test_text(name)),
            )
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        div().id(self.row_id(row_ix))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let snapshot = self.shared.snapshot.borrow();
        let (cell, text) = (snapshot.cell.clone(), snapshot.text.clone());
        drop(snapshot);
        if let Some(cell) = cell {
            return cell(row_ix, col_ix, window, cx).into_any_element();
        }
        match text {
            Some(text) => {
                let shown = text(row_ix, col_ix);
                div()
                    .id(ElementId::Name(part(
                        &self.shared.id,
                        &format!("-cell-{row_ix}-{col_ix}"),
                    )))
                    .test_support()
                    .truncate()
                    .when(!shown.is_empty(), |cell| {
                        cell.role(Role::Label).aria_value(shown.clone())
                    })
                    .child(shown.clone().test_text(shown))
                    .into_any_element()
            }
            None => div().into_any_element(),
        }
    }

    /// 格子里的文字，给读屏软件报一行是什么；读屏没开的时候 gpui-kit 不来问。
    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        let snapshot = self.shared.snapshot.borrow();
        snapshot.text.as_ref().map(|text| text(row_ix, col_ix))
    }

    fn loading(&self, _: &App) -> bool {
        self.shared.snapshot.borrow().loading
    }

    /// 加载中：照着列宽画一排排的骨架条，第一排是表头。
    fn render_loading(
        &mut self,
        size: Size,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let height = size.table_row_height();
        let padding = size.table_cell_padding();
        let columns: Vec<Pixels> = (0..self.columns_count(cx))
            .map(|col_ix| self.column(col_ix, cx).width)
            .collect();
        let p = self.palette;
        let row = |is_head: bool| {
            div()
                .flex_shrink_0()
                .w_full()
                .h(height)
                .flex()
                .overflow_hidden()
                .border_b_1()
                .border_color(p.border)
                .when(is_head, |row| row.bg(p.row_bg))
                .children(columns.iter().map(|width| {
                    div()
                        .w(*width)
                        .h_full()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .pl(padding.left)
                        .pr(padding.right)
                        .child(Skeleton::new().h(height * 0.5).bg(p.button_bg))
                }))
        };
        div()
            .id(part(&self.shared.id, "-loading"))
            .test_support()
            .size_full()
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(row(true))
            .children((0..LOADING_ROWS).map(|_| row(false)))
    }

    /// 没有一行的时候画的那块。
    fn render_empty(
        &mut self,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let snapshot = self.shared.snapshot.borrow();
        let empty = snapshot.empty.clone();
        drop(snapshot);
        match empty {
            Some(empty) => empty.render(window, cx).into_any_element(),
            None => div().into_any_element(),
        }
    }
}

/// 上一次给 gpui-kit 的：变了才去动它的表格状态。
#[derive(Default)]
struct Seen {
    /// 每列的 key、名字、宽度和能不能排。
    columns: Vec<(SharedString, SharedString, Pixels, bool)>,
    rows: usize,
    sort: Option<(usize, ColumnSort)>,
    batch: Option<Rc<dyn Batch>>,
}

struct RecordTableState {
    table: Entity<TableState<RecordDelegate>>,
    shared: Rc<Shared>,
    seen: RefCell<Seen>,
    _subscription: Subscription,
}

/// 列表表格。`id` 要在窗口里唯一。
///
/// 占满外层给的地方：弹性容器（`div().flex().flex_col()`）里是剩下的那一块，定高的容器里是整个容器。
/// 外层不定高、也不是弹性容器的话只剩一条表头：表格不会自己长到装下所有行。
#[derive(IntoElement)]
pub struct RecordTable {
    id: ElementId,
    palette: Palette,
    columns: Vec<Column>,
    rows: usize,
    cell: Option<CellRenderer>,
    text: Option<TextRenderer>,
    selected: Option<usize>,
    sort: Option<(usize, ColumnSort)>,
    batch: Option<Rc<dyn Batch>>,
    loading: bool,
    empty: Option<RecordEmpty>,
    stripe: bool,
    on_select: Option<SelectHandler>,
    on_double_click: Option<RowHandler>,
    on_sort: Option<SortHandler>,
}

impl RecordTable {
    /// 一块空表格。列用 gpui-kit 的 [`Column`] 写。
    pub fn new(palette: Palette, id: impl Into<ElementId>, columns: Vec<Column>) -> Self {
        Self {
            id: id.into(),
            palette,
            columns,
            rows: 0,
            cell: None,
            text: None,
            selected: None,
            sort: None,
            batch: None,
            loading: false,
            empty: None,
            stripe: false,
            on_select: None,
            on_double_click: None,
            on_sort: None,
        }
    }

    /// 有几行。数据是应用的，每帧问一次；行数变了表格跟着重排。
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// 怎么画一个格子：第几行、第几列。画出来的东西宽过列会被裁掉，文字要省略号自己加 `truncate()`。
    /// 给了它，格子里的文字读屏软件就报不出来了；要报，再给一份 [`RecordTable::text`]。
    pub fn cell(
        mut self,
        cell: impl Fn(usize, usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.cell = Some(Rc::new(cell));
        self
    }

    /// 格子里只有文字：长了用省略号截断，按这一列的对齐方式排。读屏软件报一行是什么也用它。
    pub fn text(mut self, text: impl Fn(usize, usize) -> SharedString + 'static) -> Self {
        self.text = Some(Rc::new(text));
        self
    }

    /// 选中的是第几行；`None` 哪行都没选。用户点了行，通过 [`RecordTable::on_select`] 报给应用，
    /// 应用记下后再从这里传回来。
    pub fn selected(mut self, row: Option<usize>) -> Self {
        self.selected = row;
        self
    }

    /// 现在按哪一列、升还是降排的；`None` 没排。列头上的箭头跟着它走。
    pub fn sorted(mut self, sort: Option<(usize, ColumnSort)>) -> Self {
        self.sort = sort;
        self
    }

    /// 换了一批数据：翻到另一页、换了筛选条件的时候把这个值换掉，表格回到最上面一行。
    pub fn batch(mut self, batch: impl PartialEq + 'static) -> Self {
        self.batch = Some(Rc::new(batch));
        self
    }

    /// 加载中：画一排排的骨架条，格子先不画。
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// 一行都没有的时候画的那块：一句「还没有订单」，可以带一个按钮。
    pub fn empty(mut self, empty: RecordEmpty) -> Self {
        self.empty = Some(empty);
        self
    }

    /// 隔行铺一层浅底。
    pub fn stripe(mut self) -> Self {
        self.stripe = true;
        self
    }

    /// 选中的行变了：点了哪一行、上下键挪到了哪一行，`None` 是取消了选中（按 Esc）。
    pub fn on_select(
        mut self,
        on_select: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }

    /// 双击了哪一行。
    pub fn on_double_click(
        mut self,
        on_double_click: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_double_click = Some(Rc::new(on_double_click));
        self
    }

    /// 点了一个能排的列头：哪一列、升还是降。应用排好数据，再按 [`RecordTable::sorted`] 传回来。
    /// 不接它的表格，列头点了没反应。
    pub fn on_sort(
        mut self,
        on_sort: impl Fn(usize, ColumnSort, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort = Some(Rc::new(on_sort));
        self
    }
}

impl RenderOnce for RecordTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            palette,
            columns,
            rows,
            cell,
            text,
            selected,
            sort,
            batch,
            loading,
            empty,
            stripe,
            on_select,
            on_double_click,
            on_sort,
        } = self;
        // 列的样子：和上一次给的不一样了，才让 gpui-kit 重新读一遍列。
        let shape: Vec<_> = columns
            .iter()
            .map(|column| {
                (
                    column.key.clone(),
                    column.name.clone(),
                    column.width,
                    column.sort.is_some(),
                )
            })
            .collect();
        let state = window.use_keyed_state((id.clone(), "record-table"), cx, {
            let (id, palette) = (id.clone(), palette);
            move |window, cx| {
                let shared = Rc::new(Shared {
                    id,
                    snapshot: RefCell::new(Snapshot::default()),
                    widths: RefCell::new(HashMap::new()),
                    reread: Cell::new(false),
                });
                let table = cx.new(|cx| {
                    // 列不拖着换位：列的顺序是应用的数据。点列头也不选整列。
                    TableState::new(
                        RecordDelegate {
                            palette,
                            shared: Rc::clone(&shared),
                        },
                        window,
                        cx,
                    )
                    .col_movable(false)
                    .col_selectable(false)
                });
                let subscription = cx.subscribe_in(&table, window, {
                    let shared = Rc::clone(&shared);
                    move |_, _, event, window, cx| shared.hear(event, window, cx)
                });
                RecordTableState {
                    table,
                    shared,
                    seen: RefCell::new(Seen::default()),
                    _subscription: subscription,
                }
            }
        });
        let shared = Rc::clone(&state.read(cx).shared);
        shared.snapshot.replace(Snapshot {
            columns,
            rows,
            cell,
            text,
            sort,
            selected,
            loading,
            empty,
            on_select,
            on_double_click,
            on_sort,
        });
        // 行数、排序、列的样子变了，或者列头被点过，才让 gpui-kit 重新读一遍列：拖动列宽的那一会儿
        // 它正自己改着列，不能每帧都去冲掉。
        state.update(cx, |state, cx| {
            let moved = match (&state.seen.borrow().batch, &batch) {
                (Some(before), Some(now)) => !before.same(now.as_ref()),
                (None, None) => false,
                _ => true,
            };
            let mut seen = state.seen.borrow_mut();
            let reshuffled = state.shared.reread.take()
                || seen.rows != rows
                || seen.sort != sort
                || seen.columns != shape;
            state.table.update(cx, |table, cx| {
                if reshuffled {
                    table.refresh(cx);
                }
                if moved {
                    table.scroll_to_row(0, cx);
                }
                *seen = Seen {
                    columns: shape,
                    rows,
                    sort,
                    batch,
                };
                // 选中的行以应用为准。
                if table.selected_row() != selected {
                    match selected {
                        Some(ix) => table.set_selected_row(ix, cx),
                        None => table.clear_selection(cx),
                    }
                }
            });
        });
        let table = state.read(cx).table.clone();
        div()
            .id(id)
            .test_support()
            .size_full()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .child(
                // 滚动条常显：静止的时候也看得出后面还有行。
                DataTable::new(&table)
                    .with_size(Size::Small)
                    .stripe(stripe)
                    .scrollbar_mode(ScrollbarMode::Always),
            )
    }
}

/// 没有一行的时候表格里画的那块：一个图标、一句话、一行提示，可以带一个按钮。`id` 要在窗口里唯一。
#[derive(Clone, IntoElement)]
pub struct RecordEmpty {
    id: ElementId,
    palette: Palette,
    icon: Option<SharedString>,
    title: SharedString,
    hint: Option<SharedString>,
    action: Option<(SharedString, Click)>,
}

impl RecordEmpty {
    /// 一句话：「还没有订单」「订单加载失败」。
    pub fn new(palette: Palette, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            palette,
            icon: None,
            title: title.into(),
            hint: None,
            action: None,
        }
    }

    /// 标题上面的图标，svg 路径。
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 标题下面的一行小字：怎么才能有数据、出了什么错。
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// 一个按钮：「新建订单」「重试」。点了调 `on_click`。
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(on_click)));
        self
    }
}

impl RenderOnce for RecordEmpty {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id.clone())
            .test_support()
            .size_full()
            .min_h(px(0.0))
            .flex()
            .flex_col()
            .justify_center()
            .child(empty_block(
                self.id.clone(),
                self.palette,
                self.icon,
                self.title,
                self.hint,
                self.action.map(|(label, on_click)| {
                    Button::new(part(&self.id, "-action"))
                        .small()
                        .outline()
                        .label(label)
                        .on_click(move |_, window, cx| on_click(window, cx))
                        .into_any_element()
                }),
            ))
    }
}
