# anycms-gpui

**anycms-gpui** is a set of reusable UI components for desktop apps built with [gpui-kit](https://crates.io/crates/gpui-kit) 0.12. It knows nothing about any one application: the app brings its own colours and decides what each panel shows, and the crate supplies the layout, the inputs and the state that goes with them. The first user is open-stream-studio, whose workbench inspector is built from it.

- **Palette**: the colours and sizes every component reads, filled in once from the app's theme.
- **fields**: property value inputs — number, slider, text, select, segmented, toggle, colour field, colour wheel.
- **props**: the inspector layout — a scrolling column of collapsible sections whose rows share one label grid, plus the open/closed state.
- **floating**: a panel that can float out into its own window and dock back.
- **portal**: a freely divisible area — tab groups and splits nested any way you like, dragged, resized and persisted.
- **tabset**: a tab bar with a content frame — five built-in looks, tabs on any of the four sides, or your own look through `TabStyle`.

Run `cargo run --example gallery` to see every component in one window (add a page name such as `fields` to open on that page, `light` for the light theme, `split` for a layout with every dock open).

![gallery](docs/screenshots/gallery.png)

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
| [`portal`](src/portal/mod.rs) | 可以自由划分的区域：`Portal`、排布 `PortalLayout`、落点 `PortalTarget`、停靠区 `PortalDock`、面板约定 `PortalPanel` |
| [`tabset`](src/tabset/mod.rs) | 页签组：`TabSet`、页 `TabItem`、样式约定 `TabStyle`、内置样式 `TabVariant`、摆法 `TabPlacement` |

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

![调色板，浅色主题](docs/screenshots/gallery-light.png)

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

![属性面板](docs/screenshots/props.png)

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

![输入构件](docs/screenshots/fields.png)

## 可浮出的面板

一块内容平时画在主窗口里，`FloatablePanel::float` 之后画在单独的悬浮窗口里，同一时刻只画在一处；`dock` 收回来，从标题栏关掉窗口时内容也回到主窗口（经 `FloatingEvent::Closed` 通知）。窗口贴在主窗口旁边，放不下先收窄、再换边，摆放是纯函数 `place_floating`。标题行上的「浮出」按钮长什么样由应用自己画。

![可浮出的面板](docs/screenshots/floating.png)

## 页签组

`TabSet` 是一行页签加一块内容框。选中的是哪一页存在应用自己的视图里，构件只报出点击（`on_change`）和关闭（`on_close`：点了关闭按钮，或者在这一页上按了鼠标中键），页签本身由应用增删。样子全部交给 `TabStyle`，颜色都取自 `Palette`。

```rust
TabSet::new(
    palette,
    "settings",
    vec![
        TabItem::new("通用"),
        TabItem::new("外观").badge("新"),
        TabItem::new("快捷键").icon(icons.settings.clone()).closable(),
    ],
)
.selected(page)
.style(TabVariant::Raised)
.placement(TabPlacement::Left)
.leading(add_button)
.trailing(more_button)
.on_change(|ix, _, cx| { /* 记下选中的页 */ })
.on_close(|ix, _, cx| { /* 拿掉这一页 */ })
.content(|ix, _, _| pages[ix].clone().into_any_element())
```

| 写法 | 意思 |
| --- | --- |
| `TabItem::new("标题")` | 一页。`.icon(svg 路径)` 标题前的图标，`.badge("3")` 徽标，`.disabled()` 灰掉，`.closable()` 带关闭按钮，`.prefix(element)`、`.suffix(element)` 在标题前后放自己的东西 |
| `TabSet::new(palette, id, tabs)` | 页签组，`id` 在窗口里唯一 |
| `.selected(ix)` | 当前页的序号；没有页或者超出了页数，当作哪一页都没选 |
| `.style(..)` | 样式：内置的 `TabVariant`，或者自己实现的 `TabStyle` |
| `.placement(..)` | 页签行放在内容框的哪一边：`Top`（默认）、`Bottom`、`Left`、`Right` |
| `.even()` | 页签顺着排的方向平分整行；默认各占各的宽度 |
| `.fill()` | 占满外层给的高度（外层要是弹性容器）；默认只有内容那么大 |
| `.leading(element)`、`.trailing(element)` | 页签行两头放的东西：「新建」按钮、更多菜单 |
| `.content(..)` | 内容框，按当前页的序号画；不给就只有页签行 |
| `.close_icon(svg 路径)` | 关闭按钮的图标，默认取 gpui-kit 自带的那一套 |

内置的样式（`TabVariant`）：

| 样子 | 说明 |
| --- | --- |
| `Underline` | 平的一排字，当前页挨着内容的那条边上一条会滑动的主题色线（默认） |
| `Pill` | 一条凹下去的轨道，当前页是一枚会在页签之间滑动的药丸 |
| `Tint` | 一圈描边的轨道，当前页是着了主题色的色块 |
| `Card` | 像文件夹的标签：当前页凸出来，和内容框连成一体 |
| `Raised` | 每一页坐在一块圆角的底上，一样高；当前页的底是面板色，压在上层，贴着内容的那条边上两道内凹的弧弯出去盖住邻页的角，标题下一道短线，和内容框连成一体 |

![页签组：五种内置样式、一块自己写的样式，和在左、在下、在右三种摆法](docs/screenshots/tabset.png)

要自己写一套样子，实现 `TabStyle` 就行，几个函数各管一块：

| 函数 | 管什么 |
| --- | --- |
| `bar` | 页签行：多厚（`height` 横排时的高、`width` 竖排时的宽）、页签间距、挨着内容那条边上的细线、底色和内边距 |
| `tab` | 一个页签平时的样子（`base`），和悬停、当前页、不可点时叠上去的（`hover`、`selected`、`disabled`），都是 `StyleRefinement` |
| `indicator` | 选中标记：`Tab`（和页签一样大，垫在背后）、`Edge`（贴着挨着内容的那条边，和页签一样长）、`Label`（当前页标题旁边、和标题一样长的短线，画在上层）；换了页它会滑过去 |
| `frame` | 内容框：底色、边线、圆角，`joined` 是挨着页签行的那条边不描线 |
| `band` | 页签背后的底；可以不给。`per_tab` 是每个没选中的页签各坐一块圆角的底，一块挨着一块；不给是连成一整条，当前页把它截成前后两段。`fillet` 给了的话当前页两头各一道内凹的弧，弯出去盖住邻页的角 |

样子按两种朝向写：横着排的按「页签在上」写，竖着排的按「页签在左」写，拿到 `placement` 是为了各给各的尺寸。在下、在右的样子由构件把上下（或者左右）对调镜像出来，自写的样式一样受益。页面底色和 `panel_bg` 不同的时候，`Card`、`Raised` 的当前页才看得出它压在邻页上面。

![页签组，浅色主题](docs/screenshots/tabset-light.png)

其余的：

- **放不下的时候**：页签先收缩，标题用省略号截断，收到最窄（88 像素）才顺着排的方向滚动；换了页，当前页自动滚进视野。鼠标滚轮只有上下，横着排的页签拿它左右滚。
- **键盘**：`Tab` 进到页签行，箭头键顺着排的方向在页签间移动（跳过不可点的页），回车或空格选中；`Home` / `End` 跳到头尾。这些和无障碍语义取自 gpui-base 的 `Tab`、`Tabs`。
- 页签的元素 id 是 `tabset-tab-序号`，关闭按钮是 `tabset-close-序号`，内容框是 `tabset-content`，无头测试里按这个找。

## 可以自由划分的区域

`Portal` 是一块区域：面板装在页签组里，页签组和横排、竖排任意嵌套。拖页签到另一组的内容上并进去，拖到内容的四边就在那一侧新开一组，拖分割条调大小；左、右、下还可以各挂一条能收起的停靠区。布局、拖放、调大小、存取都在 gpui-kit 自带的 dock 引擎里，这里是一层按 `Palette` 上色的皮，加一套写排布、找落点的 API。

面板是应用自己的视图，实现 `PortalPanel`（在 gpui-kit 的 `Panel` 之上加了标题和标题行尾的 `toolbar` 控件），用 `cx.new` 建出来交给 portal：

```rust,ignore
let portal = Portal::new("workbench", palette, window, cx);

// 排布：横排、竖排、页签组任意嵌套；格位可以直接写一块面板。
portal.set_center(
    PortalLayout::row()
        .child_sized(PortalLayout::tabs().key("side").panel(sources).panel(layers), 260.0)
        .child(PortalLayout::column().child(preview).child_percent(inspector, 30.0)),
    window,
    cx,
);
portal.set_dock(
    DockPlacement::Bottom,
    PortalDock::new(PortalLayout::tabs().panel(log)).size(180.0).collapsed(),
    window,
    cx,
);
// 之后把面板放进已有的排布：并进一条区域、并进某个页签组、或者在它旁边新开一组。
portal.add_panel(timeline, PortalTarget::group("side"), window, cx);
portal.add_panel(stats, PortalTarget::beside("side", Placement::Right).sized(240.0), window, cx);

div().size_full().child(portal.view())
```

排布怎么写（`PortalLayout`）：

| 写法 | 意思 |
| --- | --- |
| `row()`、`column()` | 横排、竖排，`child` 任意嵌套 |
| `child(x)` | 弹性格位，和别的弹性格位平分余下的大小 |
| `child_sized(x, 260.0)` | 一开始 260 像素，之后可以拖 |
| `child_percent(x, 30.0)` | 占父容器的百分之几；同一层都写了大小才按比例分 |
| `tabs().panel(a).panel(b).active(1)` | 页签组，一开始显示第几页 |
| `.key("side")` | 给容器起名字，之后按名字找它 |

面板往哪儿放（`PortalTarget`）：`region(停靠区)` 并进一条区域的第一个页签组；`group(组)` 并进某个页签组，`at(0)` 指定插在第几页；`beside(组, Placement::Right)` 在某个容器旁边新开一组，`sized` 给新组的大小。「某个组」是 `PortalGroup`：按名字（`"side"`），或者按面板（`PortalGroup::of_panel(&preview)`）。

其余的：

- **停靠区**：`dock` 读它的大小、开没开、能不能收起；`set_dock_open`、`set_dock_size`、`set_dock_collapsible`、`remove_dock` 改。收起的底下那条留着一排页签，点一下重新打开。
- **查询和改动**：`find`（按名字或面板找容器）、`group_of`、`region_of`、`panels`、`group_panels`、`active_panel`；`move_panel`、`remove_panel`、`select_panel`、`set_split_sizes`；`zoom_in`、`zoom_out` 把一组放大到占满；`set_locked` 锁住不许拖动。没包到的直接读 `read(cx)` 拿到的 `DockArea`。
- **存取**：`dump(cx)` 写出排布，`load(state, window, cx)` 按它重建，面板靠 `register_panel` 登记的构造函数建；认不出的面板留一块写着自己名字的空面板，下次存盘原样写回去。`on_layout_changed` 在每次改动后通知，存盘的话自己攒一攒。
- **外观**：`set_palette` 换颜色，`set_options` 配 `PortalOptions`——要不要关闭按钮、放大按钮、停靠区的收起 / 展开按钮，以及页签行上的图标 `PortalIcons`（默认是 gpui-kit 自带的那套，每个都可以换成自己的 svg 路径）。面板自己的按钮放在 `PortalPanel::toolbar` 里，排在页签行的末尾。
- **名字跟着容器走**：面板被全拖走、分割只剩一格被并掉、排布被整体换掉，或者排布是从存盘恢复的，`PortalGroup::Named` 就找不到了，这时按面板找。
- 面板拖出窗口变成独立窗口还没做。

![portal：中间左右分栏、上下分栏，左、右、下各一条停靠区](docs/screenshots/portal.png)

## 约定

- 分节标题行上的折角箭头、页签行上的关闭 / 放大 / 停靠区图标、页签组关闭按钮的图标取自 gpui-kit 的默认图标资产（`gpui_kit::assets::Assets`），应用的 `AssetSource` 要像平常一样带上它。
- 无头测试用 gpui-kit 的 `test-support` 特性：`cargo test`。
- 界面文字由应用给，构件自己的只有箭头。

## 许可证

`MIT OR Apache-2.0`，两个许可证文件都在仓库里。
