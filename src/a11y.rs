//! 画出来的字都是读屏软件念得到的 `Label` 节点。gpui 0.3.0 里光秃秃的一行字不在无障碍树里，得包在
//! 带 `id`、角色 `Label`、值是那句话的元素里；两句话挤在同一条节点路径下，读屏软件只念得到第一句，
//! 节点重名的话 gpui 在调试构建里直接 panic（"Duplicate a11y node id"）。
//!
//! 这里把库里每个画字的构件摆在一页上，查三件事：每句话都画出来了；没有两句字落在同一条节点路径下；
//! 每句话的路径上就是一个带着它的 `Label` 节点。最后让读屏软件接上来再画一帧，gpui 自己的断言说了算。

use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::base::test_support::{snapshots, texts};
use gpui_kit::component::table::Column;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyElement, ElementId, IntoElement, ParentElement as _, Role, Styled as _, TestAppContext,
    VisualTestContext, div, px, size,
};

use crate::palette::test_palette;
use crate::registered::{Shown, says};
use crate::{
    FilterBar, FormFooter, HudBar, HudCard, HudPill, LogConsole, LogLine, PageHeader,
    PropertyEmpty, PropertyHeader, PropertyPanel, PropertyStyle, RecordEmpty, RecordTable, Stage,
    StatusTag, TabItem, TabSet, field_row, icon_choice, number_field, property_row,
    property_segments, property_toggle, segmented, select_field, slider_field, text_field,
    toggle_field,
};

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Right,
}

/// 页面上每一句由这个库画的字。gpui-kit 的按钮、下拉、输入框自己画的字不在里头：它们归 gpui-kit 管。
const SAID: &[&str] = &[
    // 空状态
    "还没有订单",
    "点「新建订单」",
    "没有选中图层",
    "在画布上选一个图层",
    // 表格
    "品名",
    "数量",
    "r0c0",
    "r0c1",
    "r1c0",
    "r1c1",
    // 属性面板：标题、分节、行、提交栏
    "订单 SO-2026-0057",
    "草稿",
    "基本信息",
    "3",
    "客户",
    "下单的人",
    "必填",
    "还有 1 项没填对",
    // 输入构件的名称列和后缀
    "收货人",
    "X",
    "px",
    "音量",
    "%",
    "公开",
    "左",
    "右",
    "状态",
    "备注",
    "旋转",
    "锁定",
    "编辑",
    "播放",
    // 页签
    "常规设置",
    "5",
    "主题",
    // 页头和状态标签
    "订单",
    "进行中",
    "本月一共 57 张",
    // 筛选条
    "搜索：茶",
    "状态：待付款",
    "清空筛选",
    // 日志控制台
    "12:00:00",
    "12:00:01",
    "INFO",
    "第 0 行：推流正常",
    "第 1 行：推流正常",
    // 舞台和 HUD
    "等待画面",
    "正在连接…",
    "摄像头",
    "正在等待画面帧",
    "1920×1080",
    "60 fps",
    "按 Esc 或 F 退出全屏",
];

/// 定高的一块：占满外层的构件（表格、控制台、舞台）放进去才有地方。
fn boxed(height: f32, item: impl IntoElement) -> AnyElement {
    div()
        .h(px(height))
        .flex()
        .flex_col()
        .child(item)
        .into_any_element()
}

/// 什么都有的一页。
fn page(p: crate::Palette) -> AnyElement {
    let column = || div().flex_1().min_w(px(0.0)).flex().flex_col().gap(px(8.0));
    let icon: gpui_kit::SharedString = PropertyStyle::form().icons.reset.clone();
    div()
        .flex()
        .flex_row()
        .items_start()
        .gap(px(12.0))
        .child(
            column()
                .child(boxed(
                    110.0,
                    RecordEmpty::new(p, "orders-empty", "还没有订单")
                        .hint("点「新建订单」")
                        .action("重试", |_, _| {}),
                ))
                .child(boxed(
                    104.0,
                    RecordTable::new(
                        p,
                        "orders",
                        vec![
                            Column::new("name", "品名").width(px(160.0)),
                            Column::new("amount", "数量").width(px(80.0)),
                        ],
                    )
                    .rows(2)
                    .text(|row, col| format!("r{row}c{col}").into()),
                ))
                .child(boxed(
                    90.0,
                    PropertyEmpty::new(p, "没有选中图层").hint("在画布上选一个图层"),
                ))
                .child(boxed(
                    84.0,
                    LogConsole::new(p, "run-log").rows(2).line(|ix| {
                        LogLine::info(format!("第 {ix} 行：推流正常")).time(format!("12:00:0{ix}"))
                    }),
                ))
                .child(boxed(
                    90.0,
                    Stage::new(p, "stage").message("等待画面", "正在连接…"),
                ))
                .child(boxed(
                    64.0,
                    HudCard::new(p, "摄像头").hint("正在等待画面帧"),
                ))
                .child(HudBar::new(p).child("1920×1080").child("60 fps"))
                .child(HudPill::new(p, "按 Esc 或 F 退出全屏")),
        )
        .child(
            column()
                .child(boxed(
                    380.0,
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
                        .row(
                            "客户",
                            text_field(p, "customer", "客户", "下单的人", "云岫", |_, _, _| {})
                                .bare(),
                        )
                        .hint("下单的人")
                        .required()
                        .invalid(Some("必填")),
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(text_field(
                            p,
                            "recipient",
                            "收货人",
                            "收货的人",
                            "云岫",
                            |_, _, _| {},
                        ))
                        .child(number_field(
                            p,
                            "x",
                            "X",
                            10.0,
                            0.0,
                            100.0,
                            1.0,
                            Some("px".into()),
                            |_, _, _| {},
                        ))
                        .child(slider_field(
                            p,
                            "volume",
                            "音量",
                            0.5,
                            0.0,
                            1.0,
                            0.1,
                            Some("%".into()),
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
                                (Align::Left, icon.clone(), "左对齐".into()),
                                (Align::Right, icon, "右对齐".into()),
                            ],
                            Some(Align::Left),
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
                        .child(field_row(p, "备注".into(), div().into_any_element()))
                        .child(property_row(p, "旋转", div()))
                        .child(property_toggle(p, "锁定", true, |_, _, _| {}))
                        .child(property_segments(
                            p,
                            "mode",
                            [("edit", "编辑", 1), ("play", "播放", 2)],
                            |_| false,
                            |_, _, _| {},
                        )),
                ),
        )
        .child(
            column()
                .child(
                    TabSet::new(
                        p,
                        "tabs",
                        vec![
                            TabItem::new("常规设置").closable().badge("5"),
                            TabItem::new("主题"),
                        ],
                    )
                    .selected(0)
                    .on_close(|_, _, _| {}),
                )
                .child(
                    PageHeader::new(p, "订单")
                        .id("orders-header")
                        .status(StatusTag::new(p, "进行中").info())
                        .description("本月一共 57 张"),
                )
                .child(
                    FilterBar::new(p, "order-filters")
                        .search("搜索", "品名", "茶", |_, _, _| {})
                        .filter(
                            "状态",
                            select_field(
                                p,
                                "order-status",
                                "",
                                vec![(1u8, "待付款".into())],
                                Some(1),
                                |_, _, _| {},
                            )
                            .bare(),
                            Some("待付款"),
                            |_, _| {},
                        )
                        .on_reset("清空筛选", |_, _| {}),
                ),
        )
        .into_any_element()
}

#[test]
fn every_painted_string_is_a_label_node_of_its_own() {
    let mut cx = TestAppContext::single();
    let p = test_palette(true);
    cx.update(gpui_kit::init);
    let window = cx.open_window(size(px(1440.0), px(1280.0)), move |_, _| {
        Shown(Rc::new(move || page(p)))
    });
    let mut cx = VisualTestContext::from_window(window.into(), &cx);

    cx.update(|window, cx| {
        // 带状态的（表格、页签、输入框）要画几帧才把内容画出来。
        for _ in 0..4 {
            window.render_frame(cx);
        }
        let painted = texts(window);
        for text in SAID {
            assert!(says(window, text), "{text} 读得到");
        }

        // 没有两句不同的字落在同一条节点路径下。
        let mut under: HashMap<Vec<ElementId>, Vec<&str>> = HashMap::new();
        for text in &painted {
            under
                .entry(text.path().to_vec())
                .or_default()
                .push(text.text());
        }
        let crowded: Vec<_> = under
            .iter()
            .filter(|(_, said)| {
                let distinct: std::collections::HashSet<_> = said.iter().collect();
                distinct.len() > 1
            })
            .map(|(path, said)| (format!("{path:?}"), said.join(" / ")))
            .collect();
        assert!(crowded.is_empty(), "一条节点路径下挤了好几句：{crowded:?}");

        // 每句话的路径上就是一个带着它的 `Label` 节点。
        let nodes = snapshots(window);
        for text in SAID {
            let said: Vec<_> = painted.iter().filter(|said| said.text() == *text).collect();
            assert!(!said.is_empty(), "{text} 画出来了");
            for said in said {
                let node = nodes
                    .iter()
                    .find(|node| node.path() == said.path())
                    .unwrap_or_else(|| panic!("{text} 的路径 {:?} 上没有登记的节点", said.path()));
                assert_eq!(node.role(), Some(Role::Label), "{text} 是个 Label 节点");
                assert_eq!(node.value(), Some(*text), "{text} 节点的值就是它");
            }
        }
    });

    // 读屏软件接上来再画一帧：节点重名的话 gpui 的调试断言在这儿 panic。
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.render_frame(cx));
}
