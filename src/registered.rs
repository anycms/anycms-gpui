//! 两条约定，各有一组测试守着：
//!
//! - 组件库画出来的文字都登记成了测试文字，无头测试里 `texts(window)` 读得到；
//! - 库里自己画的、点得动的和填得了的东西都有无障碍名称，按名称找得到。
//!
//! 应用那边的无头测试靠这两条读页面上的字、按名称点控件。新画的文字照页头的写法
//! （`text.clone().test_text(text)`），新画的控件带上 `role` 和 `aria_label`。

use gpui_kit::component::table::Column;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use std::rc::Rc;

use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, IntoElement, ParentElement as _,
    Render, Role, SharedString, Styled as _, TestAppContext, Window, div, px, size,
};

use crate::palette::test_palette;
use crate::{
    FilterBar, FormFooter, PropertyHeader, PropertyPanel, PropertyStyle, RecordEmpty, RecordTable,
    TabItem, TabSet, icon_choice, segmented, select_field, text_field, toggle_field,
};

/// 这一帧登记过的文字里有没有这句。
pub(crate) fn says(window: &Window, text: &str) -> bool {
    gpui_kit::base::test_support::texts(window)
        .into_iter()
        .any(|said| said.text() == text)
}

/// 测试窗口的根：只放一样东西。窗口每画一帧都重新调一次 `build`。
pub(crate) struct Shown(pub(crate) Rc<dyn Fn() -> AnyElement>);

impl Render for Shown {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(16.0)).child(self.0())
    }
}

/// 开一扇 `width` × `height` 的窗口，里面只放 `build` 画的那样东西，画几帧再查。
fn show(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    build: impl Fn() -> AnyElement + 'static,
    check: impl FnOnce(&mut Window, &mut App),
) {
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(width), px(height)), move |_, _| {
        Shown(Rc::new(build))
    });
    let window: AnyWindowHandle = window.into();
    cx.update_window(window, |_, window, cx| {
        // 表格、页签、输入框这些带状态的要画几帧才把内容画出来。
        for _ in 0..4 {
            window.render_frame(cx);
        }
        check(window, cx);
    })
    .expect("窗口还开着");
}

fn role_of(window: &Window, name: &str) -> Option<Role> {
    window.find_by_label(name).role()
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Right,
}

#[test]
fn a_table_registers_its_headings_and_cells() {
    let mut cx = TestAppContext::single();
    let p = test_palette(true);
    show(
        &mut cx,
        600.0,
        300.0,
        move || {
            RecordTable::new(
                p,
                "orders",
                vec![
                    Column::new("name", "品名").width(px(300.0)),
                    Column::new("amount", "数量").width(px(120.0)),
                ],
            )
            .rows(2)
            .text(|row, col| format!("r{row}c{col}").into())
            .into_any_element()
        },
        |window, _| {
            for text in ["品名", "数量", "r0c0", "r0c1", "r1c0", "r1c1"] {
                assert!(says(window, text), "{text} 读得到");
            }
        },
    );
}

#[test]
fn an_empty_block_registers_its_words_and_names_its_button() {
    let mut cx = TestAppContext::single();
    let p = test_palette(true);
    show(
        &mut cx,
        400.0,
        240.0,
        move || {
            RecordEmpty::new(p, "orders-empty", "还没有订单")
                .hint("点「新建订单」")
                .action("重试", |_, _| {})
                .into_any_element()
        },
        |window, _| {
            assert!(says(window, "还没有订单"), "标题读得到");
            assert!(says(window, "点「新建订单」"), "提示读得到");
            assert_eq!(role_of(window, "重试"), Some(Role::Button));
        },
    );
}

#[test]
fn a_form_registers_its_words_and_names_what_can_be_clicked_or_filled() {
    let mut cx = TestAppContext::single();
    let p = test_palette(true);
    let add = PropertyStyle::form().icons.reset.clone();
    show(
        &mut cx,
        480.0,
        560.0,
        move || {
            PropertyPanel::new(p, PropertyStyle::form(), "order-form")
                .header(PropertyHeader::new(p, "订单 SO-2026-0057").subtitle("草稿"))
                .footer(
                    FormFooter::new(p, "order-actions")
                        .note("还有 1 项没填对")
                        .cancel("取消", |_, _| {})
                        .submit("保存", |_, _| {}),
                )
                .section("basic", "基本信息", true, |_, _, _| {})
                .badge("3")
                .tool(add.clone(), "加一项", |_, _| {})
                .row(
                    "客户",
                    text_field(p, "customer", "客户", "下单的人", "云岫", |_, _, _| {}).bare(),
                )
                .hint("下单的人")
                .required()
                .invalid(Some("必填"))
                .into_any_element()
        },
        |window, _| {
            for text in [
                "订单 SO-2026-0057",
                "草稿",
                "基本信息",
                "3",
                "客户",
                "下单的人",
                "必填",
                "还有 1 项没填对",
            ] {
                assert!(says(window, text), "{text} 读得到");
            }
            let section = window.find_by_label("基本信息");
            assert_eq!(section.role(), Some(Role::Button));
            assert_eq!(section.expanded(), Some(true));
            assert_eq!(role_of(window, "加一项"), Some(Role::Button));
            assert_eq!(role_of(window, "取消"), Some(Role::Button));
            assert_eq!(role_of(window, "保存"), Some(Role::Button));
            assert_eq!(window.find_by_label("客户").value(), Some("云岫"));
        },
    );
}

#[test]
fn tabs_are_named_by_their_titles_and_their_close_buttons_by_the_title_too() {
    let mut cx = TestAppContext::single();
    let p = test_palette(true);
    show(
        &mut cx,
        480.0,
        240.0,
        move || {
            TabSet::new(
                p,
                "tabs",
                vec![TabItem::new("常规设置").closable(), TabItem::new("主题")],
            )
            .selected(0)
            .on_close(|_, _, _| {})
            .into_any_element()
        },
        |window, _| {
            assert!(says(window, "常规设置"));
            assert!(says(window, "主题"));
            assert_eq!(role_of(window, "常规设置"), Some(Role::Tab));
            assert_eq!(window.find_by_label("常规设置").selected(), Some(true));
            assert_eq!(window.find_by_label("主题").selected(), Some(false));
            assert_eq!(role_of(window, "关闭 常规设置"), Some(Role::Button));
        },
    );
}

#[test]
fn the_filter_bar_names_its_search_box_its_reset_and_the_chip_crosses() {
    let mut cx = TestAppContext::single();
    let p = test_palette(true);
    show(
        &mut cx,
        640.0,
        240.0,
        move || {
            FilterBar::new(p, "orders")
                .search("搜索", "品名", "茶", |_, _, _| {})
                .on_reset("清空筛选", |_, _| {})
                .into_any_element()
        },
        |window, _| {
            assert_eq!(window.find_by_label("搜索").value(), Some("茶"));
            assert!(says(window, "搜索：茶"), "条件条上的字读得到");
            assert_eq!(role_of(window, "移除 搜索：茶"), Some(Role::Button));
            assert_eq!(role_of(window, "清空筛选"), Some(Role::Button));
        },
    );
}

#[test]
fn fields_are_named_by_their_labels() {
    let mut cx = TestAppContext::single();
    let p = test_palette(true);
    let path: SharedString = PropertyStyle::form().icons.reset.clone();
    show(
        &mut cx,
        480.0,
        400.0,
        move || {
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(text_field(
                    p,
                    "customer",
                    "客户",
                    "下单的人",
                    "云岫",
                    |_, _, _| {},
                ))
                .child(select_field(
                    p,
                    "status",
                    "状态",
                    vec![(1, "待付款".into()), (2, "已付款".into())],
                    Some(1),
                    |_, _, _| {},
                ))
                .child(toggle_field(p, "公开", true, |_, _, _| {}))
                .child(segmented(
                    p,
                    "align",
                    vec![(Align::Left, "左".into()), (Align::Right, "右".into())],
                    Some(Align::Left),
                    |_, _, _| {},
                ))
                .child(icon_choice(
                    p,
                    "align-icon",
                    vec![
                        (Align::Left, path.clone(), "左对齐".into()),
                        (Align::Right, path.clone(), "右对齐".into()),
                    ],
                    Some(Align::Left),
                    |_, _, _| {},
                ))
                .into_any_element()
        },
        |window, _| {
            for text in ["客户", "状态", "公开", "左", "右"] {
                assert!(says(window, text), "{text} 读得到");
            }
            assert_eq!(window.find_by_label("客户").value(), Some("云岫"));
            assert!(
                window.try_find_by_label("状态").is_some(),
                "下拉框按名称找得到"
            );
            assert_eq!(window.find_by_label("公开").checked(), Some(true));
            for (name, checked) in [("左", true), ("右", false)] {
                let option = window.find_by_label(name);
                assert_eq!(option.role(), Some(Role::RadioButton));
                assert_eq!(option.checked(), Some(checked));
            }
            assert_eq!(role_of(window, "左对齐"), Some(Role::RadioButton));
            assert_eq!(role_of(window, "右对齐"), Some(Role::RadioButton));
        },
    );
}
