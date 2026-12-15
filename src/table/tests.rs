use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::component::table::{Column, ColumnSort};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, ElementId, Entity, Render, ScrollDelta, TestAppContext, point, px, size,
};

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    Select(Option<usize>),
    DoubleClick(usize),
    Sort(usize, ColumnSort),
    Retry,
}

/// 应用一方的状态：表格每帧照着它画，回调往它里面写。
#[derive(Default)]
struct State {
    rows: Cell<usize>,
    selected: Cell<Option<usize>>,
    sort: Cell<Option<(usize, ColumnSort)>>,
    loading: Cell<bool>,
    /// 第几批数据。
    page: Cell<usize>,
    /// 第 0 行第 2 列放一段很长的字。
    long: Cell<bool>,
    /// 自己画的格子不加 `truncate()`，看表格裁不裁。
    overflowing: Cell<bool>,
    /// 只给文字，不给画格子的闭包。
    text_only: Cell<bool>,
    empty: Cell<bool>,
    /// 应用排不排：不排的话接了回调也不改排序。
    handles_sort: Cell<bool>,
    events: RefCell<Vec<Event>>,
}

struct Host {
    state: Rc<State>,
    /// 外层是不是弹性容器。
    flex: bool,
}

/// 三列：第一列不能排，后两列能。
fn columns() -> Vec<Column> {
    vec![
        Column::new("a", "A").width(px(100.0)),
        Column::new("b", "B").width(px(120.0)).sortable(),
        Column::new("c", "C").width(px(100.0)).sortable(),
    ]
}

fn selected(host: &mut Host, row: Option<usize>) {
    host.state.events.borrow_mut().push(Event::Select(row));
    host.state.selected.set(row);
}

fn double_clicked(host: &mut Host, row: usize) {
    host.state.events.borrow_mut().push(Event::DoubleClick(row));
}

fn sorted(host: &mut Host, (col, sort): (usize, ColumnSort)) {
    if host.state.handles_sort.get() {
        host.state.events.borrow_mut().push(Event::Sort(col, sort));
        host.state.sort.set(Some((col, sort)));
    }
}

/// 回调里照应用的做法：记一笔、改自己的状态、重画。
fn change<T: Copy + 'static>(
    cx: &Context<Host>,
    apply: fn(&mut Host, T),
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |value, _, cx| {
        view.update(cx, |host, cx| {
            apply(host, value);
            cx.notify();
        })
    }
}

impl Host {
    fn table(&self, cx: &mut Context<Self>) -> RecordTable {
        let view = cx.entity();
        let state = Rc::clone(&self.state);
        let p = crate::palette::test_palette(true);
        let mut table = RecordTable::new(p, "orders", columns())
            .rows(state.rows.get())
            .selected(state.selected.get())
            .sorted(state.sort.get())
            .batch(state.page.get())
            .loading(state.loading.get());
        if state.empty.get() {
            table = table.empty(RecordEmpty::new(p, "orders-empty", "还没有订单").action(
                "重试",
                {
                    let view = view.clone();
                    move |_, cx| {
                        view.update(cx, |host, cx| {
                            host.state.events.borrow_mut().push(Event::Retry);
                            cx.notify();
                        })
                    }
                },
            ));
        }
        table = table
            .on_select(change(cx, selected))
            .on_double_click(change(cx, double_clicked))
            .on_sort({
                let view = cx.entity();
                move |col, sort, _, cx| {
                    view.update(cx, |host, cx| {
                        sorted(host, (col, sort));
                        cx.notify();
                    })
                }
            });
        let long = state.long.get();
        let text = move |row: usize, col: usize| -> SharedString {
            (match (long, row, col) {
                (true, 0, 2) => "很长很长很长很长很长很长很长很长很长很长".repeat(6),
                _ => format!("r{row}c{col}"),
            })
            .into()
        };
        let mut table = table.text(text);
        if !state.text_only.get() {
            let overflowing = state.overflowing.get();
            table = table.cell(move |row, col, _, _| {
                let cell = div().child(text(row, col));
                match overflowing {
                    true => cell.into_any_element(),
                    false => cell.truncate().into_any_element(),
                }
            });
        }
        table
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let host = div().size_full().p(px(16.0));
        if self.flex {
            host.flex().flex_col().child(self.table(cx))
        } else {
            host.child(self.table(cx))
        }
    }
}

struct Fixture {
    window: AnyWindowHandle,
    host: Entity<Host>,
}

/// 开一扇 400×240 的窗口，里面一张表格。
fn open(cx: &mut TestAppContext, flex: bool, tune: impl FnOnce(&mut State)) -> Fixture {
    let mut state = State::default();
    tune(&mut state);
    let state = Rc::new(state);
    let window = cx.open_window(size(px(400.0), px(240.0)), {
        let state = Rc::clone(&state);
        move |_, _| Host { state, flex }
    });
    let host = window.root(cx).expect("根视图");
    Fixture {
        window: window.into(),
        host,
    }
}

fn with(cx: &mut TestAppContext, f: &Fixture, run: impl FnOnce(&mut Window, &mut App)) {
    cx.update_window(f.window, |_, window, cx| run(window, cx))
        .expect("窗口还开着");
}

fn frames(window: &mut Window, cx: &mut App) {
    for _ in 0..4 {
        window.render_frame(cx);
    }
}

/// 应用改了状态之后重画几帧。
fn redraw(cx: &mut TestAppContext, f: &Fixture) {
    f.host.update(cx, |_, cx| cx.notify());
    with(cx, f, frames);
}

fn events(f: &Fixture, cx: &mut TestAppContext) -> Vec<Event> {
    f.host
        .read_with(cx, |host, _| host.state.events.borrow().clone())
}

/// gpui-kit 给格子的元素 id。
fn cell(row: usize, col: usize) -> ElementId {
    let row = u32::try_from(row).expect("行号放得下");
    let col = u32::try_from(col).expect("列号放得下");
    ("table-cell", (u64::from(row) << 32) | u64::from(col)).into()
}

fn row(ix: usize) -> ElementId {
    format!("orders-row-{ix}").into()
}

fn head(ix: usize) -> ElementId {
    format!("orders-head-{ix}").into()
}

fn selected_flag(window: &Window, ix: usize) -> Option<bool> {
    window.find(row(ix)).selected()
}

#[test]
fn cells_show_their_text_and_follow_the_row_count() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.rows.set(3));
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        for row in 0..3 {
            for col in 0..3 {
                assert!(
                    window.try_find(cell(row, col)).is_some(),
                    "第 {row} 行第 {col} 列在"
                );
            }
        }
        assert!(window.try_find(cell(3, 0)).is_none(), "只有三行");
        assert_eq!(
            window.find(row(1)).label(),
            Some("r1c0, r1c1, r1c2"),
            "读屏软件报的是这一行的文字"
        );
        // 列宽、行高照着小号的那一档。
        assert_eq!(window.find(cell(0, 1)).bounds().size.width, px(120.0));
        assert_eq!(window.find(row(0)).bounds().size.height, px(30.0));
    });
    f.host.update(&mut cx, |host, _| host.state.rows.set(5));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find(cell(4, 2)).is_some(), "多出来的行画出来了");
    });
    f.host.update(&mut cx, |host, _| host.state.rows.set(2));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find(cell(2, 0)).is_none(), "少掉的行收回去");
    });
}

#[test]
fn a_row_click_reaches_the_app_and_the_selection_follows_the_app() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.rows.set(4));
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        window.click(row(2), cx);
        frames(window, cx);
    });
    assert_eq!(events(&f, &mut cx), [Event::Select(Some(2))]);
    with(&mut cx, &f, |window, _| {
        assert_eq!(selected_flag(window, 2), Some(true));
        assert_eq!(selected_flag(window, 1), Some(false));
    });
    // 应用从外面改了选中的行：表格跟着换，不再当成用户点的报回去。
    f.host
        .update(&mut cx, |host, _| host.state.selected.set(Some(1)));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert_eq!(selected_flag(window, 1), Some(true));
        assert_eq!(selected_flag(window, 2), Some(false));
    });
    f.host
        .update(&mut cx, |host, _| host.state.selected.set(None));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert_eq!(selected_flag(window, 1), Some(false));
    });
    assert_eq!(events(&f, &mut cx), [Event::Select(Some(2))]);
}

#[test]
fn clicking_a_header_sorts_and_clicking_again_reverses() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        state.rows.set(3);
        state.handles_sort.set(true);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        // 排序的图标只画在能排的列上。
        assert!(window.try_find(("icon-sort", 0usize)).is_none());
        assert!(window.try_find(("icon-sort", 1usize)).is_some());
        window.click(head(1), cx);
        frames(window, cx);
        window.click(head(1), cx);
        frames(window, cx);
        window.click(head(2), cx);
        frames(window, cx);
    });
    assert_eq!(
        events(&f, &mut cx),
        [
            Event::Sort(1, ColumnSort::Ascending),
            Event::Sort(1, ColumnSort::Descending),
            Event::Sort(2, ColumnSort::Ascending),
        ]
    );
}

#[test]
fn the_sort_icon_is_a_sort_button_too() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.handles_sort.set(true));
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        window.click(("icon-sort", 2usize), cx);
        frames(window, cx);
        window.click(("icon-sort", 2usize), cx);
        frames(window, cx);
    });
    assert_eq!(
        events(&f, &mut cx),
        [
            Event::Sort(2, ColumnSort::Ascending),
            Event::Sort(2, ColumnSort::Descending),
        ]
    );
}

/// 排序完全由应用说了算：应用不接，点了列头什么都没发生，箭头也不动。
#[test]
fn without_the_app_sorting_a_header_click_changes_nothing() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        state.rows.set(3);
        state.handles_sort.set(false);
        // 应用自己定着按第 2 列降序。
        state.sort.set(Some((2, ColumnSort::Descending)));
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        window.click(head(1), cx);
        frames(window, cx);
        window.click(("icon-sort", 2usize), cx);
        frames(window, cx);
    });
    assert!(events(&f, &mut cx).is_empty());
    assert_eq!(
        f.host.read_with(&cx, |host, _| host.state.sort.get()),
        Some((2, ColumnSort::Descending))
    );
}

/// 列头上的箭头跟着应用传回来的排序走；拖过的列宽重新读列的时候还在。
#[test]
fn the_delegate_reads_the_sort_and_the_kept_widths() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.rows.set(3));
    let shared = Rc::new(Shared {
        id: "orders".into(),
        snapshot: RefCell::new(Snapshot {
            columns: columns(),
            sort: Some((2, ColumnSort::Descending)),
            ..Snapshot::default()
        }),
        widths: RefCell::new(std::collections::HashMap::new()),
        reread: Cell::new(false),
    });
    let delegate = RecordDelegate {
        palette: crate::palette::test_palette(true),
        shared: Rc::clone(&shared),
    };
    with(&mut cx, &f, |window, cx| {
        assert_eq!(delegate.column(0, cx).sort, None, "不能排的列没有箭头");
        assert_eq!(delegate.column(1, cx).sort, Some(ColumnSort::Default));
        assert_eq!(delegate.column(2, cx).sort, Some(ColumnSort::Descending));
        // 用户拖完一列，gpui-kit 把每一列的新宽度报上来。
        shared.hear(
            &TableEvent::ColumnWidthsChanged(vec![px(150.0), px(120.0), px(100.0)]),
            window,
            cx,
        );
        assert_eq!(delegate.column(0, cx).width, px(150.0));
        assert_eq!(delegate.column(1, cx).width, px(120.0));
        assert_eq!(delegate.column(9, cx).width, Column::default().width);
    });
}

#[test]
fn loading_shows_skeleton_rows_and_hides_the_cells() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        state.rows.set(4);
        state.loading.set(true);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(window.try_find("orders-loading").is_some(), "骨架条在");
        assert!(window.try_find(cell(0, 0)).is_none(), "格子先不画");
        assert!(window.try_find(row(0)).is_none());
    });
    f.host
        .update(&mut cx, |host, _| host.state.loading.set(false));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert!(window.try_find("orders-loading").is_none());
        assert!(window.try_find(cell(3, 2)).is_some(), "加载完格子回来");
    });
}

#[test]
fn no_rows_shows_the_empty_block_and_its_button_reaches_the_app() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| {
        state.rows.set(0);
        state.empty.set(true);
    });
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        assert!(window.try_find("orders-empty").is_some());
        assert!(window.try_find(cell(0, 0)).is_none());
        window.click("orders-empty-action", cx);
        frames(window, cx);
    });
    assert_eq!(events(&f, &mut cx), [Event::Retry]);
    // 没给空状态就什么也不画，不替应用编一句话。
    let bare = open(&mut cx, true, |state| state.rows.set(0));
    with(&mut cx, &bare, |window, cx| {
        frames(window, cx);
        assert!(window.try_find("orders-empty").is_none());
        assert!(window.try_find("orders").is_some(), "表格自己还在");
    });
}

#[test]
fn long_text_is_cut_off_at_the_edge_of_its_column() {
    for (text_only, overflowing, what) in [
        (true, false, "只给文字"),
        (false, false, "自己画、加了 truncate"),
        (false, true, "自己画、没加 truncate"),
    ] {
        let mut cx = TestAppContext::single();
        cx.update(gpui_kit::init);
        let f = open(&mut cx, true, |state| {
            state.rows.set(3);
            state.long.set(true);
            state.text_only.set(text_only);
            state.overflowing.set(overflowing);
        });
        with(&mut cx, &f, |window, cx| {
            frames(window, cx);
            let table = window.find("orders").bounds();
            for (row, col, width) in [(0, 0, 100.0), (0, 1, 120.0), (0, 2, 100.0), (1, 2, 100.0)] {
                let bounds = window.find(cell(row, col)).bounds();
                assert_eq!(
                    bounds.size.width,
                    px(width),
                    "{what}：第 {row} 行第 {col} 列还是这么宽"
                );
                assert!(bounds.right() <= table.right(), "{what}：格子不出表格");
            }
            // 长字两边那条交界没被撑开。
            assert_eq!(
                window.find(cell(0, 2)).bounds().left(),
                window.find(cell(0, 1)).bounds().right()
            );
        });
    }
}

/// 键盘选中的行也报给应用。每一步单独一次更新：同一次更新里连着点、连着按键，gpui-kit 报出来的事
/// 要等更新结束才送到，挤在一起就对不上了。
#[test]
fn the_keyboard_moves_the_selection_and_escape_clears_it() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.rows.set(5));
    // 点一下把焦点给表格。
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        window.click(row(1), cx);
    });
    for key in ["down", "up", "escape", "down", "end", "home", "escape"] {
        with(&mut cx, &f, |window, cx| window.press(key, cx));
    }
    // 没选中的时候上下键都从头一行起；Home、End 跳到头尾。
    assert_eq!(
        events(&f, &mut cx),
        [
            Event::Select(Some(1)),
            Event::Select(Some(2)),
            Event::Select(Some(1)),
            Event::Select(None),
            Event::Select(Some(0)),
            Event::Select(Some(4)),
            Event::Select(Some(0)),
            Event::Select(None),
        ]
    );
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, _| {
        assert_eq!(selected_flag(window, 1), Some(false), "取消之后哪行都不亮");
    });
}

#[test]
fn a_double_click_reports_the_row() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.rows.set(3));
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        window.double_click(row(2), cx);
        frames(window, cx);
    });
    let (selects, doubles): (Vec<_>, Vec<_>) = events(&f, &mut cx)
        .into_iter()
        .partition(|event| matches!(event, Event::Select(_)));
    assert_eq!(doubles, [Event::DoubleClick(2)]);
    assert_eq!(selects.last(), Some(&Event::Select(Some(2))));
}

#[test]
fn a_new_batch_scrolls_back_to_the_top() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    let f = open(&mut cx, true, |state| state.rows.set(40));
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        window.scroll("orders", ScrollDelta::Pixels(point(px(0.0), px(-90.0))), cx);
        frames(window, cx);
    });
    // 窗口里放得下的头几行滚出去了，顶上换成了后面的行。
    let mut top_before = None;
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        top_before = window.try_find(row(0)).map(|row| row.bounds().top());
    });
    f.host.update(&mut cx, |host, _| host.state.page.set(1));
    redraw(&mut cx, &f);
    with(&mut cx, &f, |window, cx| {
        frames(window, cx);
        let first = window.find(row(0)).bounds();
        let second = window.find(row(1)).bounds();
        assert_eq!(
            first.top() + px(30.0),
            second.top(),
            "换了一批，第 0 行回来了"
        );
        assert!(
            top_before.is_none_or(|top| top < first.top()),
            "之前第 0 行在视野上面（{top_before:?}），现在在 {first:?}"
        );
    });
}

#[test]
fn it_fills_the_space_it_is_given() {
    let mut cx = TestAppContext::single();
    cx.update(gpui_kit::init);
    // 窗口 400×240，四周留 16。
    let wanted = size(px(368.0), px(208.0));
    for (flex, what) in [(true, "弹性容器"), (false, "定高的普通容器")] {
        let f = open(&mut cx, flex, |state| state.rows.set(2));
        with(&mut cx, &f, |window, cx| {
            frames(window, cx);
            assert_eq!(window.find("orders").bounds().size, wanted, "外层是{what}");
        });
    }
}
