# anycms-gpui

**anycms-gpui** is a set of reusable UI components for desktop apps built with [gpui-kit](https://crates.io/crates/gpui-kit) 1.0. It knows nothing about any one application: the app brings its own colours and decides what each panel shows, and the crate supplies the layout, the inputs and the state that goes with them. The first user is open-stream-studio, whose workbench inspector is built from it.

- **Palette**: the colours and sizes every component reads, filled in once from the app's theme.
- **fields**: property value inputs — number (drag to scrub), angle dial, slider, text, select, segmented, icon choice, toggle, colour field with a picker popover, colour wheel.
- **props**: the inspector — a panel with a header, a search box and collapsible sections whose rows share one label grid, in four layouts (engine inspector, designer tool, grouped settings, stacked form), plus the open/closed state.
- **floating**: a panel that can float out into its own window and dock back.
- **portal**: a freely divisible area — tab groups and splits nested any way you like, dragged, resized and persisted.
- **tabset**: a tab bar with a content frame — five built-in looks, tabs on any of the four sides, or your own look through `TabStyle`.

Run `cargo run --example gallery` to see every component in one window (add a page name such as `fields` to open on that page, `light` for the light theme, `split` for a layout with every dock open). The property panel page switches between the four layouts live.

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

数值框、颜色框里借用的是 gpui-kit 的输入框，光标、选中的文字、下拉、开关、勾选框这些只有 gpui-kit 的主题管得到。`apply_kit_theme` 把调色板写给它，两边就对上了：启动时调一次，换主题时再调。不调也能用，只是那些地方跟着 gpui-kit 默认的主题走（深色的界面里会是浅色的输入框）。

应用里直接用的 gpui-kit 按钮也跟着走。按钮每个变体读的是自己的一组颜色，`apply_kit_theme` 一并写了：`Primary`、`Link` 用强调色，`Secondary` 用次按钮色，`Danger`、`Warning`、`Success` 用 `danger_fill`、`warn`、`ok_fill`，悬停、按下各比底色深一档。调色板里没有信息色，`Button::Info` 还是 gpui-kit 自己的颜色。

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

`PropertyPanel` 是一块属性面板：顶上一块固定的标题和搜索框，下面一根会滚动的列（有滚动条），一节一节可折叠的分节排下去，每节里是「名称 + 控件」的行。照着 IDE 和游戏引擎的检查器做。

```rust
use anycms_gpui::{
    Palette, PropertyHeader, PropertyPanel, PropertySections, PropertyStyle, angle_field,
    number_field, property_group,
};
use gpui_kit::{Context, IntoElement, ParentElement as _, Render, Window, div};

struct Inspector {
    palette: Palette,
    x: f32,
    rotation: f32,
    sections: PropertySections,
}

impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        PropertyPanel::new(p, PropertyStyle::inspector(), "inspector")
            .header(PropertyHeader::new(p, "矩形").subtitle("位图图层 · 640 × 480"))
            .section("transform", "变换", self.sections.is_open("transform"), {
                cx.listener(|this, _: &gpui_kit::ClickEvent, _, cx| {
                    this.sections.toggle("transform");
                    cx.notify();
                })
            })
            .row(
                "位置",
                property_group(p, [
                    number_field(p, "x", "X", self.x, 0.0, 1920.0, 1.0, None, |_, _, _| {})
                        .bare()
                        .axis('X'),
                    number_field(p, "y", "Y", 0.0, 0.0, 1080.0, 1.0, None, |_, _, _| {})
                        .bare()
                        .axis('Y'),
                ]),
            )
            .row("旋转", angle_field(p, "rotation", self.rotation, |_, _, _| {}))
            .section("color", "颜色", self.sections.is_open("color"), |_, _, _| {})
            .row("填充", div())
    }
}
```

一块面板从头到尾是一条链：`PropertyPanel::new` → `section`（分节）→ `row`（行）→ `row` … → `section` → …。链上最后那个东西直接交给容器就行。分节自己的设置（`badge` 计数、`tool` 标题行上的按钮、`nested` 子分节、`filter` 搜索）在它的第一行之前调。

**样式（`PropertyStyle`）** 定形状，四套现成的，也能拿一套来改（`PropertyStyle { striped: true, ..PropertyStyle::inspector() }`）：

| 样式 | 像什么 | 分节标题行 | 行 |
| --- | --- | --- | --- |
| `PropertyStyle::inspector()` | Unity、Blender、Unreal 的检查器 | 铺一条有底色的横带 | 名称和标题文字对齐，通栏铺开，悬停整行变色 |
| `PropertyStyle::designer()` | Figma、Sketch | 折角箭头加文字，分节之间一条细线 | 紧凑，四周留白 |
| `PropertyStyle::settings()` | macOS 的设置、Xcode | 每一节是一张带边框的卡片，折角箭头在末尾 | 卡片里行与行之间一条细线 |
| `PropertyStyle::form()` | 表单、Unreal 的堆叠视图 | 同设计工具 | 名称在上、控件在下 |

每一套都是这几个开关的组合，可以单独改：`sections`（`Band` / `Plain` / `Card`）、`rows`（`Inline` / `Stacked`）、`density`（`Compact` / `Comfortable` / `Spacious`，管行距和留白）、`chevron`（折角箭头在标题前还是末尾）、`label_width`（名称列宽）、`striped`（隔行浅底）、`inset`（四周留白）、`icons`（`PropertyIcons`，折角箭头、恢复默认、搜索的图标都能换成自己的）。

![属性面板：一块能点的面板，和四套样式](docs/screenshots/props.png)

分节和行上能挂的东西：

| 在哪儿 | 写法 | 作用 |
| --- | --- | --- |
| 面板 | `.header(PropertyHeader)` | 选中对象的名字、底下的小字、末尾的图标按钮 |
| 面板 | `.search(PropertySearch)` | 搜索框，固定在顶上不跟着滚；Esc 清空 |
| 分节 | `.filter(PropertyFilter)` | 按搜索词筛：只留名称（和 `keywords`、`hint`）对得上的行，一行都不匹配的整节不画，匹配上的节收着也按展开画 |
| 分节 | `.badge("3")`、`.icon(path)`、`.tool(icon, 提示, on_click)` | 标题行上的计数、图标、按钮；点按钮不会连标题行一起触发 |
| 分节 | `.nested()`、`.child(element)` | 上一节底下的子分节；正文最前面的一块任意内容 |
| 行 | `.hint("…")` | 名称下面一行小字 |
| 行 | `.reset(改过没有, on_reset)`、`.reset_with_tip(改过没有, 提示, on_reset)` | 行尾的「恢复默认值」：改过一直显示，没改过要悬停才出来，位置一直留着。`reset` 的提示是写死的中文，界面不是中文的用 `reset_with_tip` 自己给 |
| 行 | `.tool(icon, 提示, on_click)` | 行尾别的图标按钮，悬停才出来 |
| 行 | `.stacked()`、`.inline()` | 这一行单独换排法 |
| 行 | `.indent(1)`、`.leading(element)`、`.dimmed()`、`.child(element)` | 缩进的子属性；名称前面的勾选框、眼睛；整行淡下去；行后面接一块内容或一条分割线（`separator`） |

有名称的行，按钮排在名称后面、控件前面（Unreal 的做法），各行的控件一样宽，右边对得齐。`PropertyEmpty` 是没选中东西时画的那块：一个图标、一句话、一行提示。

值存在应用自己的视图里。构件不存值，只在用户改了的时候调回调报出新值，应用写回状态再 `notify`。每个带输入状态的构件都要一个 `id`，输入状态按它存在窗口里，同一个窗口里别重名。

老的自由函数（`property_panel`、`property_section`、`property_section_body`、`property_row`、`property_pair`、`property_span`、`property_segments`、`property_toggle`）都还在，签名没变，照旧能用。想给它们配上滚动条、搜索这些，就换成 `PropertyPanel::new(p, PropertyStyle::classic(), id)`，样子和老的一样，原来的元素用 `.content(..)` 一个个放进去；单独的一行用 `PropertyRow::new`。

面板里放得下的行控件还有：`property_group`（拼在一起的一组：一个框，中间细线隔开，X / Y / Z 各占一格）、`property_switch`（靠右的开关）、`property_check`（靠右的勾选框）。

## 输入构件

| 构件 | 函数 | 说明 |
| --- | --- | --- |
| 数值框 | `number_field` | 在数值上左右拖就改值（光标是双向箭头，Shift 一步十格），在名称上拖也一样；点一下才进输入：全选，直接打字就替掉，回车或失焦提交；上下键加减一步（Shift 十步）。设了默认值的（`default_value`），双击回去。`wraps()` 让它到上限绕回下限（角度）。`axis('X')` 给名称按坐标轴上色 |
| 角度框 | `angle_field` | 一个小表盘加一个带度数的数值框。拖着表盘转就改角度（0 度朝上，顺时针增加，Shift 吸到 15 度的倍数，拖出表盘也照着中心算）；数值框能打字、能拖，过了 359 绕回 0，双击数值回到 0 |
| 滑杆 | `slider_field` | 滑块加数值框，一行，带名称列；`disabled()` 置灰不响应 |
| 文字框 | `text_field`、`secret_field` | 单行输入，每敲一个字报一次；掩码版本给密钥用 |
| 下拉 | `select_field` | 名称列加下拉框，可搜索 |
| 分段 | `segmented`、`segmented_prefixed` | 并排的几段文字，选中的一段有底色。整组在键盘上是一个停靠点：方向键挪待选段，空格或回车才确认，鼠标点哪段选哪段 |
| 图标选项 | `icon_choice` | 一排图标按钮拼在同一个框里，选中的那个有底色；对齐、排布方向这种一目了然的选项用它，每个图标带提示 |
| 开关 | `toggle_field` | 文字在左，开关在右 |
| 勾选框 | `property_check` | 靠右的勾选框，给面板的行用 |
| 颜色框 | `color_field` | 色块加十六进制输入，回车或失焦提交，非法输入恢复原值。`picker(..)` 让点色块弹出一只色盘：色盘、拼在一起的十六进制和透明度、一排常用的颜色（那排颜色由应用给）；带透明度的颜色，色块下面衬一层灰 |
| 色盘 | `color_wheel` | 外圈色相、中间饱和度亮度。拖出盘外还在拖时由外层接着算：`color_wheel_drag_hit` 加 `color_wheel_color` |

数值框和颜色框不带名称列，放进面板的行里；滑杆、文字框、下拉、开关自带名称列，是一整行，加 `bare()` 就只剩控件本身。表单里自己排行用 `field_label`、`field_row` 和 `FIELD_LABEL_WIDTH`、`FIELD_GAP`、`FIELD_HEIGHT`。

gpui-kit 的输入框高度只认尺寸档（不吃 `.h()`），默认档 32 像素，比一行高。这里的输入框都用了小号档（24 像素），装得进 `FIELD_HEIGHT`（26）的行；自己往行里放 gpui-kit 的 `Input` 时也要给它 `Size::Small`。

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
| `.fill()` | 占满外层给的地方；**外层必须是弹性容器**，见下文。默认只有内容那么大 |
| `.leading(element)`、`.trailing(element)` | 页签行两头放的东西：「新建」按钮、更多菜单 |
| `.content(..)` | 内容框，按当前页的序号画；不给就只有页签行 |
| `.close_icon(svg 路径)` | 关闭按钮的图标，默认取 gpui-kit 自带的那一套 |

`.fill()` 只在弹性容器里管用：它给页签组加的是 `flex_1`，`div().flex()`、`div().flex_col()` 这样的父元素才认；放进普通的块容器（没设布局的 `div()`）里等于没加，页签组还是只有内容那么大。要页签组占满一层，外层这样写：

```rust
div()
    .flex_col()
    .size_full()
    .child(
        TabSet::new(palette, "settings", tabs)
            .fill()
            .content(|ix, _, _| pages[ix].clone().into_any_element()),
    )
```

内置的样式（`TabVariant`）：

| 样子 | 说明 |
| --- | --- |
| `Underline` | 平的一排字，当前页挨着内容的那条边上一条会滑动的主题色线（默认） |
| `Pill` | 一条凹下去的轨道，当前页是一枚会在页签之间滑动的药丸 |
| `Tint` | 一圈描边的轨道，当前页是着了主题色的色块 |
| `Card` | 像文件夹的标签：当前页凸出来，和内容框连成一体 |
| `Raised` | 每一页坐在一块底上，一样高，上头圆角、下沿是直的；当前页的底是面板色，压在上层，贴着内容的那条边上两道内凹的弧弯出去盖住邻页的角，标题下一道短线，和内容框连成一体 |

![页签组：五种内置样式、一块自己写的样式，和在左、在下、在右三种摆法](docs/screenshots/tabset.png)

要自己写一套样子，实现 `TabStyle` 就行，几个函数各管一块：

| 函数 | 管什么 |
| --- | --- |
| `bar` | 页签行：多厚（`height` 横排时的高、`width` 竖排时的宽）、页签间距、挨着内容那条边上的细线、底色和内边距 |
| `tab` | 一个页签平时的样子（`base`），和悬停、当前页、不可点时叠上去的（`hover`、`selected`、`disabled`），都是 `StyleRefinement` |
| `indicator` | 选中标记：`Tab`（和页签一样大，垫在背后）、`Edge`（贴着挨着内容的那条边，和页签一样长）、`Label`（当前页标题旁边、和标题一样长的短线，画在上层）；换了页它会滑过去 |
| `frame` | 内容框：底色、边线、圆角，`joined` 是挨着页签行的那条边不描线 |
| `band` | 页签背后的底；可以不给。`per_tab` 是每个没选中的页签各坐一块底，一块挨着一块，离内容远的那头是圆角；不给是连成一整条，当前页把它截成前后两段。`fillet` 给了的话当前页两头各一道内凹的弧，弯出去盖住邻页的角 |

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
- **外观**：`set_palette` 换颜色，`set_options` 配 `PortalOptions`——要不要关闭按钮、放大按钮、浮出按钮、停靠区的收起 / 展开按钮，以及页签行上的图标 `PortalIcons`（默认是 gpui-kit 自带的那套，每个都可以换成自己的 svg 路径）。面板自己的按钮放在 `PortalPanel::toolbar` 里，排在页签行的末尾。
- **页签行的样式**：和[页签组](#页签组)共用一套 `TabStyle`。`PortalOptions::tab_style` 传内置的 `TabVariant`，或者自己实现的样式；默认是 `TabVariant::Underline`。内容框跟着样式的 `frame` 走。页签多了先收缩、标题截断，再放不下就顺着滚，换了页当前页自己滚进视野。

```rust
use std::rc::Rc;

let options = PortalOptions {
    tab_style: Rc::new(TabVariant::Pill),
    ..PortalOptions::default()
};
portal.set_options(options, cx);
```
- **名字跟着容器走**：面板被全拖走、分割只剩一格被并掉、排布被整体换掉，或者排布是从存盘恢复的，`PortalGroup::Named` 就找不到了，这时按面板找。
- **浮出去**：拖着页签出了窗口，或者点页签行尾的浮出按钮（只在当前页上），面板离开排布、画进自己的一扇窗口，用的是[可浮出的面板](#可浮出的面板)那套机制。标题行照页签行的样子画，行尾是收回的按钮；从标题栏关掉那扇窗口、点收回，面板回到原来那一页，单独一组的面板回到原来那一格、还是那么宽。`float_panel`、`dock_panel` 是同一件事的代码写法，`is_floating`、`floating_window` 查。浮出去时面板被告知 `on_removed`，回来时 `on_added_to`。
- 浮出去的窗口多大、标题栏写什么由 `PortalPanel::floating_window` 定。`PortalPanel::floatable` 和 `PortalOptions::floating` 管的是页签行上给不给浮，`float_panel` 不看它们；区域锁住或放大着的时候页签浮不出去。存盘时浮着的面板写在原来的页签组里，下次启动排在原处、不浮着。从悬浮窗口里拖着页签拖回来停靠还没做。

![portal：中间左右分栏、上下分栏，左、右、下各一条停靠区](docs/screenshots/portal.png)

## 约定

- 分节标题行上的折角箭头、恢复默认值、页签行上的关闭 / 放大 / 停靠区图标、页签组关闭按钮的图标取自 gpui-kit 的默认图标资产（`gpui_kit::assets::Assets`），应用的 `AssetSource` 要像平常一样带上它；应用自己的 svg（`icon_choice` 的图标、`PropertyIcons` 换上的图标）也从这个 `AssetSource` 里取，gallery 的 `GalleryAssets` 是两者拼在一起的写法。
- 无头测试用 gpui-kit 的 `test-support` 特性：`cargo test`。
- 界面文字由应用给，构件自己的只有箭头。

## 许可证

`MIT OR Apache-2.0`，两个许可证文件都在仓库里。
