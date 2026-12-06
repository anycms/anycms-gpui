# anycms-gpui

**anycms-gpui** is a set of reusable UI components for desktop apps built with [gpui-kit](https://crates.io/crates/gpui-kit) 0.12. It knows nothing about any one application: the app brings its own colours and decides what each panel shows, and the crate supplies the layout, the inputs and the state that goes with them. The first user is open-stream-studio, whose workbench inspector is built from it.

- **Palette**: the colours and sizes every component reads, filled in once from the app's theme.
- **fields**: property value inputs — number, slider, text, select, segmented, toggle, colour field, colour wheel.
- **props**: the inspector layout — a scrolling column of collapsible sections whose rows share one label grid, plus the open/closed state.
- **floating**: a panel that can float out into its own window and dock back.

```toml
[dependencies]
anycms-gpui = "0.1"
```

The full documentation below is in Chinese.

---

## 简介

anycms-gpui 是给 GPUI 桌面应用用的通用界面组件，只依赖 `gpui-kit`、`image`（色盘位图）和 `tracing`，不依赖任何一个应用的业务。一个组件一个模块，都从 crate 根再导出。

| 模块 | 内容 |
| --- | --- |
| [`palette`](src/palette/mod.rs) | `Palette`：构件读的全部颜色和尺寸；`tint`（语义色的半透明底）、`on_color`（实心填充上该配黑字还是白字） |
| [`fields`](src/fields/mod.rs) | 属性值的输入构件：数值框、滑杆、文字框（含掩码）、下拉、分段、开关、颜色框、色盘 |
| [`props`](src/props/mod.rs) | 属性面板：滚动列、可折叠分节、成格的行、分节开合状态 |
| [`floating`](src/floating/mod.rs) | 可浮出的面板：`FloatablePanel`、窗口规格 `FloatingWindow`、摆放 `place_floating` |

## 调色板

构件不带自己的颜色，每次调用都传入一份 `Palette`。它是普通的 `Copy` 结构，字段全公开，没有默认值：应用启动时按自己的主题把每个字段填好，深浅两套各一份，之后原样传给构件。

```text
Palette {
    dark: true,
    app_bg: rgb(0x111318),
    panel_bg: rgb(0x1c2028),
    text_primary: rgb(0xf3f5f8),
    text_muted: rgb(0x9aa4b4),
    accent_bg: rgb(0x2c70e6),
    r_sm: px(4.0),
    gap_sm: px(6.0),
    …其余字段
}
```

一份填全了的深色调色板在 `Palette` 的文档示例里。

## 属性面板

`property_panel` 是一根可滚动的列。里面一节一节排下去：`property_section` 是可点的标题行，`property_section_body` 是展开时的正文（收起时返回 `None`，正文不渲染）。分节开没开由应用记着，`PropertySections` 是现成的状态类型。

正文里用 `property_row`（名称列加控件）排一行。控件区是三个格位：`property_pair` 放两个等宽的控件，`property_span` 放一个占满两格的，行尾都留着一个正方形的按钮位，可以空着。`property_segments` 是一排等宽的文字按钮，`property_toggle` 是开关行。所有行的名称列同宽、控件从同一条竖线开始，这是面板对齐的基础。

下面是一个完整的视图。示例也作为文档测试放在 crate 根的文档里，是编得过的：

```rust
use anycms_gpui::{
    Palette, PropertySections, number_field, property_pair, property_panel, property_row,
    property_section, property_section_body,
};
use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div};

struct Inspector {
    palette: Palette,
    x: f32,
    sections: PropertySections,
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let open = self.sections.is_open("transform");
        let mut panel = property_panel("inspector").child(property_section(
            p,
            "section-transform",
            "变换",
            open,
            cx.listener(|this, _, _, cx| {
                this.sections.toggle("transform");
                cx.notify();
            }),
        ));
        let body = div().flex().flex_col().child(property_row(
            p,
            "位置",
            property_pair(
                number_field(p, "x", "X", self.x, -960.0, 1920.0, 1.0, Some("px".into()), {
                    let view = cx.entity();
                    move |value, _, cx| {
                        view.update(cx, |this, cx| {
                            this.x = value;
                            cx.notify();
                        })
                    }
                }),
                number_field(p, "y", "Y", 0.0, -540.0, 1080.0, 1.0, Some("px".into()), |_, _, _| {}),
                None,
            ),
        ));
        if let Some(body) = property_section_body(open, body) {
            panel = panel.child(body);
        }
        panel
    }
}
```

要点：

- 值存在应用自己的视图里。构件不存值，只在用户改了的时候调回调报出新值，应用写回状态再 `notify`。
- 每个带输入状态的构件（数值框、滑杆、文字框、下拉、颜色框、色盘）都要一个 `id`，输入状态按它存在窗口里，同一个窗口里别重名。
- 一开始就收起的分节用 `PropertySections::collapsed(["transform"])` 建。

## 输入构件

| 构件 | 函数 | 说明 |
| --- | --- | --- |
| 数值框 | `number_field` | 可键入，回车或失焦提交；上下键加减一步（Shift 十步）；在名称上左右拖动改值；设了默认值的（`default_value`），双击名称回去。`wraps()` 让它到上限绕回下限（角度） |
| 滑杆 | `slider_field` | 滑块加数值框，一行，带名称列；`disabled()` 置灰不响应 |
| 文字框 | `text_field`、`secret_field` | 单行输入，每敲一个字报一次；掩码版本给密钥用 |
| 下拉 | `select_field` | 名称列加下拉框，可搜索 |
| 分段 | `segmented`、`segmented_prefixed` | 并排的几段文字，选中的一段有底色 |
| 开关 | `toggle_field` | 文字在左，开关在右 |
| 颜色框 | `color_field` | 色块加十六进制输入，回车或失焦提交，非法输入恢复原值 |
| 色盘 | `color_wheel` | 外圈色相、中间饱和度亮度。拖出盘外还在拖时由外层接着算：`color_wheel_drag_hit` 加 `color_wheel_color` |

数值框和颜色框不带名称列，放进面板的行里；滑杆、文字框、下拉、开关自带名称列，是一整行。表单里自己排行用 `field_label`、`field_row` 和 `FIELD_LABEL_WIDTH`、`FIELD_GAP`、`FIELD_HEIGHT`。

## 可浮出的面板

一块内容平时画在主窗口里，`FloatablePanel::float` 之后画在单独的悬浮窗口里，同一时刻只画在一处；`dock` 收回来，从标题栏关掉窗口时内容也回到主窗口（经 `FloatingEvent::Closed` 通知）。窗口贴在主窗口旁边，放不下先收窄、再换边，摆放是纯函数 `place_floating`。标题行上的「浮出」按钮长什么样由应用自己画。

## 约定

- 分节标题行上的折角箭头取自 gpui-kit 的默认图标资产（`gpui_kit::assets::Assets`），应用的 `AssetSource` 要像平常一样带上它。
- 无头测试用 gpui-kit 的 `test-support` 特性：`cargo test`。
- 界面文字由应用给，构件自己的只有箭头。

## 许可证

`MIT OR Apache-2.0`，两个许可证文件都在仓库里。
