# anycms-gpui

**anycms-gpui** is a set of reusable UI components for desktop apps built with [gpui-kit](https://crates.io/crates/gpui-kit) 1.0. It knows nothing about any one application: the app brings its own colours and decides what each panel shows, and the crate supplies the layout, the inputs and the state that goes with them. The first user is open-stream-studio, whose workbench inspector is built from it.

- **Palette**: the colours and sizes every component reads, filled in once from the app's theme.
- **fields**: property value inputs — number (drag to scrub), angle dial, slider, text, select, segmented, icon choice, toggle, colour field with a picker popover, colour wheel. The boxed ones take `invalid(true)` to draw their frame in the danger colour.
- **props**: the inspector — a panel with a header, a search box and collapsible sections whose rows share one label grid, in four layouts (engine inspector, designer tool, grouped settings, stacked form), plus the open/closed state. For business forms the same panel takes a required mark and an error note on each row, and `FormFooter` pins reset / cancel / submit to its bottom.
- **floating**: a panel that can float out into its own window and dock back.
- **portal**: a freely divisible area — tab groups and splits nested any way you like, dragged, resized and persisted.
- **tabset**: a tab bar with a content frame — five built-in looks, tabs on any of the four sides, or your own look through `TabStyle`.
- **table**: a record table for list pages — columns, a row count and cell renderers go in, selection, sorting and double-clicks come back out, with loading, empty and failed states on board.
- **page**: page skeleton pieces — `PageHeader` (breadcrumbs, title, a status tag, right-aligned actions and a description line), `StatusTag` (five severities whose text is tuned to a 4.5:1 contrast on its own tint), `FilterBar` (search, filters, right-aligned actions, removable condition chips) and `StateView` (loading, empty, failed and ready looks for a panel that is not a table).
- **console**: a log console — a row count and a line renderer go in; rows wrap instead of truncating, only the visible rows are painted, and the view follows the newest line until the user scrolls up (a "back to latest" button resumes).
- **stage**: a preview stage — a dark rounded frame that fills the space it is given; the picture is scaled to a ratio and centred (the `fit_aspect_size` helper is public), with a centred message while there is no picture, a `Scrim` overlay and HUD slots at the four corners and on the top and bottom edges (`HudPill`, `HudBar`, `HudCard`, `StatusTag::solid`). The HUD pieces and the stage frame take a `HudStyle`: five built-in looks (plain, capsule, broadcast, sci-fi, viewfinder) with a configurable background opacity and accent colour.

Run `cargo run --example gallery` to see every component in one window (add a page name such as `fields` to open on that page, `light` for the light theme, `split` for a layout with every dock open). The property panel page switches between the four layouts live.

![gallery](docs/screenshots/gallery.png)

```toml
[dependencies]
anycms-gpui = "0.3"
```

### Features

gpui-kit 的 feature 由 anycms-gpui 透传，`default` 保持桌面完整构建不变（等价于 gpui-kit 的默认 features）。

| feature | 说明 |
| --- | --- |
| `default` = `desktop` | 与旧版一致：`gpui-pre` + `component` + `assets` + `x11` + `web-threads` |
| `desktop` | 桌面完整构建（上面的组合） |
| `web` | wasm 单线程组合：`gpui-pre` + `component` + `assets`，不带 `x11` / `web-threads`，静态托管不需要 COOP/COEP |
| `gpui-pre` / `gpui-fast` / `component` / `assets` / `x11` / `web-threads` | 与 gpui-kit 同名，原样透传 |
| `decimal` / `inspector` / `profiler` / `driver` / `test-support` | 同上，透传 gpui-kit 对应 feature |

wasm 目标下按需关闭默认 feature，避免被隐式带上 `web-threads`：

```toml
[target.'cfg(target_family = "wasm")'.dependencies]
anycms-gpui = { version = "0.3", default-features = false, features = ["web"] }
```

The full documentation below is in Chinese.

---

## 简介

anycms-gpui 是给 GPUI 桌面应用用的通用界面组件，只依赖 `gpui-kit`、`image`（色盘位图）和 `tracing`，不依赖任何一个应用的业务。一个组件一个模块，都从 crate 根再导出。

| 模块 | 内容 |
| --- | --- |
| [`palette`](src/palette/mod.rs) | `Palette`：构件读的全部颜色和尺寸；`tint`（语义色的半透明底）、`on_color`（实心填充上该配黑字还是白字）、`over`（半透明的颜色铺在底上的实色）、`ensure_contrast`（把字色调到对底色够对比度）；压在画面上的次要文字、细线 `hud_muted`、`hud_line` |
| [`fields`](src/fields/mod.rs) | 属性值的输入构件：数值框、滑杆、文字框（含掩码）、下拉、分段、开关、颜色框、色盘；带框的能标成出错的（`invalid`） |
| [`props`](src/props/mod.rs) | 属性面板：滚动列、可折叠分节、成格的行、分节开合状态；当表单用时的必填标记、出错说明、提交栏 `FormFooter` |
| [`floating`](src/floating/mod.rs) | 可浮出的面板：`FloatablePanel`、窗口规格 `FloatingWindow`、摆放 `place_floating` |
| [`portal`](src/portal/mod.rs) | 可以自由划分的区域：`Portal`、排布 `PortalLayout`、落点 `PortalTarget`、停靠区 `PortalDock`、面板约定 `PortalPanel` |
| [`tabset`](src/tabset/mod.rs) | 页签组：`TabSet`、页 `TabItem`、样式约定 `TabStyle`、内置样式 `TabVariant`、摆法 `TabPlacement` |
| [`table`](src/table/mod.rs) | 列表表格：`RecordTable`、空状态 `RecordEmpty` |
| [`page`](src/page/mod.rs) | 页面骨架：页头 `PageHeader`；状态标签 `StatusTag`、`Severity`；筛选条 `FilterBar`、条件条 `FilterChip`；页面状态 `StateView`、`LoadState` |
| [`console`](src/console/mod.rs) | 日志控制台：`LogConsole`、级别 `LogLevel`、一行 `LogLine` |
| [`stage`](src/stage/mod.rs) | 预览舞台：`Stage`、算画面尺寸 `fit_aspect_size`；压在画面上的 HUD：提示 `HudPill`、横栏 `HudBar`、占位块 `HudCard`；遮罩 `Scrim`；HUD 的样式 `HudStyle` |

## 调色板

构件不带自己的颜色，每次调用都传入一份 `Palette`。它是普通的 `Copy` 结构，字段全公开，没有默认值：应用启动时按自己的主题把每个字段填好，深浅两套各一份，之后原样传给构件。

数值框、颜色框里借用的是 gpui-kit 的输入框，光标、选中的文字、下拉、开关、勾选框这些只有 gpui-kit 的主题管得到。`apply_kit_theme` 把调色板写给它，两边就对上了：启动时调一次，换主题时再调。不调也能用，只是那些地方跟着 gpui-kit 默认的主题走（深色的界面里会是浅色的输入框）。

应用里直接用的 gpui-kit 按钮也跟着走。按钮每个变体读的是自己的一组颜色，`apply_kit_theme` 一并写了：`Primary`、`Link` 用强调色，`Secondary` 用次按钮色，`Danger`、`Warning`、`Success` 用 `danger_fill`、`warn`、`ok_fill`，悬停、按下各比底色深一档。调色板里没有信息色，`Button::Info` 还是 gpui-kit 自己的颜色。

[日志控制台](#日志控制台)的底色是调色板的 `log_bg`，库里读它的只有这一个构件。

[预览舞台和 HUD](#预览舞台和-hud)读的是 `stage_bg`（画框的底色）、`hud_bg`（压在画面上的提示、横栏、占位块的底，半透明）、`hud_text`（它们上面的字）和 `scrim_bg`（遮罩）。HUD 上的次要文字和细线是 `hud_text` 掺淡的两档：`Palette::hud_muted`（留七成）和 `Palette::hud_line`（留两成多）。参考色板里 `hud_bg` 是半透明的，算上面的字够不够对比度要对着 `Palette::over(hud_bg, stage_bg)` 算：`hud_text` 深浅主题都在 17 以上，次要文字那一档在 9 以上。`toast_bg` 留给[提示](#提示)，它不另包构件，直接给 gpui-kit 的 `Notification`。

gpui-kit 的表格（[列表表格](#列表表格)包的就是它）读的是自己的一组颜色，`apply_kit_theme` 也一并写了：底是面板色，表头是行色，行线取 `border`；悬停的行是灰底，选中的行是强调色的淡底（深色掺 18%；浅色的白底上淡得快，掺 28%），两种分得开；骨架条、拖列时的提示线也取自调色板。滚动条不归它管，轨道和滑块是 gpui-kit 按深浅主题自带的颜色。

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

`PropertyPanel` 是一块属性面板：顶上一块固定的标题和搜索框，下面一根会滚动的列（有滚动条），一节一节可折叠的分节排下去，每节里是「名称 + 控件」的行；最底下还能再固定一块。照着 IDE 和游戏引擎的检查器做。当业务表单用的时候，行上标必填、写出错说明，底下放一条提交栏，见[表单校验和提交栏](#表单校验和提交栏)。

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

每一套都是这几个开关的组合，可以单独改：`sections`（`Band` / `Plain` / `Card`）、`rows`（`Inline` / `Stacked`）、`density`（`Compact` / `Comfortable` / `Spacious`，管行距和留白）、`chevron`（折角箭头在标题前还是末尾）、`label_width`（名称列宽）、`striped`（隔行浅底）、`inset`（四周留白）、`icons`（`PropertyIcons`，折角箭头、恢复默认、搜索、必填标记、出错说明的图标都能换成自己的）。

![属性面板：一块能点的面板，和四套样式](docs/screenshots/props.png)

分节和行上能挂的东西：

| 在哪儿 | 写法 | 作用 |
| --- | --- | --- |
| 面板 | `.header(PropertyHeader)` | 选中对象的名字、底下的小字、末尾的图标按钮 |
| 面板 | `.search(PropertySearch)` | 搜索框，固定在顶上不跟着滚；Esc 清空 |
| 面板 | `.footer(element)` | 底上固定的一块，上沿一条细线，不跟着滚，滚动条不压它：表单的提交栏放这儿。要在开第一节之前挂上 |
| 分节 | `.filter(PropertyFilter)` | 按搜索词筛：只留名称（和 `keywords`、`hint`）对得上的行，一行都不匹配的整节不画，匹配上的节收着也按展开画 |
| 分节 | `.badge("3")`、`.icon(path)`、`.tool(icon, 提示, on_click)` | 标题行上的计数、图标、按钮；点按钮不会连标题行一起触发 |
| 分节 | `.nested()`、`.child(element)` | 上一节底下的子分节；正文最前面的一块任意内容 |
| 行 | `.hint("…")` | 名称下面一行小字 |
| 行 | `.reset(改过没有, on_reset)`、`.reset_with_tip(改过没有, 提示, on_reset)` | 行尾的「恢复默认值」：改过一直显示，没改过要悬停才出来，位置一直留着。`reset` 的提示是写死的中文，界面不是中文的用 `reset_with_tip` 自己给 |
| 行 | `.tool(icon, 提示, on_click)` | 行尾别的图标按钮，悬停才出来 |
| 行 | `.stacked()`、`.inline()` | 这一行单独换排法 |
| 行 | `.required()` | 名称前面一颗星号，标出必填；名称再长也不挤走它 |
| 行 | `.invalid(Some("说明"))` | 这一行填错了：名称变成警示色，控件底下一行说明，长了换行、不出面板；`None` 是没错。控件自己的红框由控件画（输入构件的 `invalid(true)`） |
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

文字框、数值框、下拉、滑杆的数值框、分段能标成出错的：`invalid(true)` 把框描成警示色，红框盖在控件自己的框上，一样大、一样的圆角；文字框、数值框、下拉、滑杆的数值框拿到了焦点，外面的焦点环也跟着是警示色。开关、勾选框没有框，出错时靠名称和说明，见[表单校验和提交栏](#表单校验和提交栏)。

gpui-kit 的输入框高度只认尺寸档（不吃 `.h()`），默认档 32 像素，比一行高。这里的输入框都用了小号档（24 像素），装得进 `FIELD_HEIGHT`（26）的行；自己往行里放 gpui-kit 的 `Input` 时也要给它 `Size::Small`。

![输入构件](docs/screenshots/fields.png)

## 表单校验和提交栏

属性面板当业务表单用的时候，校验是应用的事：应用算出哪几项不对，再告诉面板。三处要写：

- 行上 `required()`：名称前面一颗星号，标出必填。
- 行上 `invalid(Some("说明"))`：名称变成警示色，控件底下写一行说明，长了换行、不出面板，也不压到下一行。
- 控件上 `invalid(true)`：带框的输入构件（文字框、数值框、下拉、滑杆的数值框、分段）把框描成警示色。红框盖在控件自己的框上，一样大、一样的圆角，看着是边框换了颜色，不是多出来一圈；文字框、数值框、下拉、滑杆的数值框拿到了焦点，外面的焦点环也是警示色的。开关、勾选框没有框，出错时靠名称和说明。

控件上和行上要各写一处：红框由控件自己画才对得齐，行拿不到控件内部的边。`PropertyRow::invalid` 收 `Option`，说明直接 `errors.name.clone()` 传进去；控件上传 `errors.name.is_some()`。

```rust
use anycms_gpui::{FormFooter, Palette, PropertyPanel, PropertyStyle, select_field, text_field};

fn order_form(p: Palette, draft: &Draft, errors: &Errors) -> impl IntoElement {
    PropertyPanel::new(p, PropertyStyle::form(), "order-form")
        .footer(
            FormFooter::new(p, "order-actions")
                .note(format!("还有 {} 项没填对", errors.count()))
                .note_color(p.danger)
                .reset("重置", |_, cx| { /* 回到打开时的值 */ })
                .cancel("取消", |_, cx| {})
                .submit("保存", |_, cx| { /* 校验，对了才提交 */ }),
        )
        .section("customer", "客户", true, |_, _, _| {})
        .row(
            "客户名称",
            text_field(p, "name", "", "", draft.name.clone(), |_, _, _| {})
                .bare()
                .invalid(errors.name.is_some()),
        )
        .required()
        .invalid(errors.name.clone())
        .row(
            "商品分类",
            select_field(p, "category", "", draft.options(), draft.category, |_, _, _| {})
                .bare()
                .invalid(errors.category.is_some()),
        )
        .required()
        .invalid(errors.category.clone())
}
```

![表单校验和提交栏](docs/screenshots/form.png)

提交栏固定在面板底上，不跟着滚，上沿一条细线，滚动条不压它。左边一行小字（可以不给，长了用省略号截断），右边从左到右是重置、取消、保存，哪个没给就不画。

| 写法 | 意思 |
| --- | --- |
| `PropertyPanel::footer(element)` | 底上固定的一块。要在开第一节之前挂上（和 `header`、`search` 一样，从行回不到面板）；上下的留白由放进来那块自己定，左右的和分节标题对齐 |
| `FormFooter::new(palette, id)` | 一条空的提交栏，`id` 在窗口里唯一。按钮的元素 id 是它加 `-reset`、`-cancel`、`-submit`，小字是它加 `-note` |
| `.note("…")`、`.note_color(color)` | 左边的小字和它的颜色；不给颜色是次要文字的颜色。有错的用 `danger`，保存好了用 `ok` |
| `.reset(label, on_click)`、`.cancel(label, on_click)`、`.submit(label, on_click)` | 三个按钮，各报各的回调。保存是主按钮，另外两个带框 |
| `.danger()` | 保存按钮是危险色的：删掉什么东西之前要填的表单 |
| `.busy(true)` | 提交中：按钮都点不动，保存那个转圈 |
| `.disabled(true)` | 整条都点不动 |

其余的：

- **什么时候标错**是应用的事：填的时候就标，还是点了保存才标，应用自己记着。gallery 的「表单」页两种能切换。
- **图标**：星号和出错说明前面的感叹号在 `PropertyIcons` 的 `required`、`invalid`，和折角箭头那些一样能换成自己的。
- **窄面板**：放不下时按钮换到下一行，靠右，不溢出面板。
- 回车提交、Esc 取消、表单弹窗都还没有。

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
- 按名称也找得到：页签的无障碍名称是它的标题，关闭按钮是「关闭」加标题。标题和徽标登记成测试文字。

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

## 列表表格

`RecordTable` 是业务系统里「一列数据排成表」的那个表，底下是 gpui-kit 的 `DataTable`，虚拟滚动、固定列、拖宽都是它的。应用不用自己实现 `TableDelegate`，也不用建和保管表格状态：数据是应用的，每帧给行数和画格子的闭包；点行、双击、点列头报给应用，应用记下的选中、排序每帧再传回来。加载中、没数据、出错的样子一并带着。

```rust
use gpui_kit::component::table::{Column, ColumnSort};

RecordTable::new(
    palette,
    "orders",
    vec![
        Column::new("id", "订单号").width(px(120.0)).fixed_left().sortable(),
        Column::new("customer", "客户").width(px(240.0)).sortable(),
        Column::new("amount", "金额").width(px(100.0)).text_right(),
    ],
)
.rows(orders.len())
.cell(|row, col, _, _| cell(&orders[row], col))
.selected(selected)
.sorted(sort)
.on_select(|row, _, cx| { /* 记下选中的行 */ })
.on_sort(|col, how: ColumnSort, _, cx| { /* 排好数据，再按 sorted 传回来 */ })
.loading(loading)
.empty(RecordEmpty::new(palette, "orders-empty", "还没有订单").action("新建订单", |_, _| {}))
```

![列表表格](docs/screenshots/table.png)

| 写法 | 意思 |
| --- | --- |
| `RecordTable::new(palette, id, columns)` | 一块空表格，`id` 在窗口里唯一。列用 gpui-kit 的 `Column` 写，宽度、`fixed_left()`、`text_right()`、`sortable()` 都是它的 |
| `.rows(n)` | 有几行。每帧问一次，行数变了表格跟着重排 |
| `.text(f)` | 格子里只有文字：`f(行, 列)` 给出这一格的文字，长了用省略号截断，按这一列的对齐方式排 |
| `.cell(f)` | 自己画格子：`f(行, 列, window, cx)`，状态的小色块、一排操作按钮用它。画出来的东西宽过列会被裁掉，文字要省略号得自己加 `truncate()`。给了它每格都由它画，`text` 只剩下给读屏软件报一行是什么 |
| `.selected(row)` | 选中的是第几行，`None` 哪行都没选 |
| `.sorted(Some((列, ColumnSort::Ascending)))` | 现在按哪一列、升还是降，`None` 是没排；列头上的箭头跟着它走 |
| `.batch(标记)` | 换了一批数据的标记，翻到另一页、换了筛选条件的时候值就变，表格回到最上面一行 |
| `.loading(true)` | 加载中：照着列宽画一排排的骨架条，格子先不画 |
| `.empty(RecordEmpty)` | 一行都没有的时候画的那块 |
| `.stripe()` | 隔行铺一层浅底 |
| `.on_select(f)` | 选中的行变了：点了哪一行、键盘挪到了哪一行，`None` 是取消了选中 |
| `.on_double_click(f)` | 双击了哪一行 |
| `.on_sort(f)` | 点了一个能排的列头：哪一列、升还是降。不接它的表格，列头点了没反应 |
| `RecordEmpty::new(palette, id, "还没有订单")` | 空状态：图标、一句话、一行小字，可以带一个按钮。`.icon(svg 路径)`、`.hint("…")`、`.action("新建订单", on_click)`；出错重试也是它，换句话、换个按钮 |

其余的：

- **排序**：标了 `sortable()` 的列，列头的名字和箭头都点得。头一回是升序，同一列再点是反向，换一列又从升序起。排不排、怎么排是应用的事，构件只报、只画箭头。
- **占满外层给的地方**：弹性容器（`div().flex().flex_col()`）里是剩下的那一块，定高的容器里是整个容器。外层既不定高、也不是弹性容器的话只剩一条表头，表格不会自己长到装下所有行。
- **滚动条常显**：静止的时候也看得出后面还有行、右边还有列。
- **键盘**：上下键挪选中的行，没选中的时候从头一行起；`Home` / `End` 跳到头尾；`Esc` 取消选中。
- **表格自己记着的**只有滚动位置和拖过的列宽，按 `id` 存在窗口里。列不能拖着换位，点列头也不选整列。
- 行的元素 id 是 `{id}-row-序号`，能排的列头是 `{id}-head-序号`，空状态上的按钮是它自己的 id 加 `-action`，格子是 gpui-kit 自己的 `("table-cell", 行序号 << 32 | 列序号)`，无头测试里按这个找。
- 表头和 `text(..)` 给的格子的文字登记成测试文字，`texts(window)` 读得到；空状态的标题、提示也是，上面的按钮按它的文字找得到。

截图里顶上的那块是[页头](#页头)，工具栏是[筛选条](#筛选条)，状态那一列是[状态标签](#状态标签)；底下的条数和分页不属于 `RecordTable`，是 gallery 的「列表页」自己摆的，分页用的是 gpui-kit 的 `Pagination`。gallery 设了 zh-CN，gpui-kit 自带构件的文字（分页、下拉的占位）跟着它的语言走，应用启动时自己设（`gpui_kit::component::set_locale`），不设是英文。

## 页面骨架

业务页面通用的几块，拼在 gpui-kit 的构件之上：页头、状态标签、筛选条、页面状态。

![页面骨架：页头、状态标签、筛选条、页面状态](docs/screenshots/page.png)

### 页头

`PageHeader` 是业务页面顶上的那一块：面包屑、标题、标题旁边的状态标签、靠右的操作按钮、底下一行说明。面包屑直接用 gpui-kit 的 `Breadcrumb`，操作按钮是 gpui-kit 的 `Button`，配色经主题跟调色板走。标题长了收缩、省略号截断，状态标签和操作按钮不被挤走。

```rust
use gpui_kit::component::breadcrumb::BreadcrumbItem;

PageHeader::new(p, "订单")
    .crumb(BreadcrumbItem::new("销售").on_click(|_, _, cx| { /* 回到销售页 */ }))
    .crumb("订单")
    .status(StatusTag::new(p, "进行中").warn())
    .description("本月一共 57 张")
    .actions([export_button, new_button])
```

| 写法 | 意思 |
| --- | --- |
| `PageHeader::new(palette, "订单")` | 只有标题的页头，其余的用下面的写法往上加。自己不带状态，不用 `id` |
| `.crumb(BreadcrumbItem::new("销售").on_click(f))`、`.crumb("订单")` | 面包屑的一项，从上往下加。给了 `on_click` 的点得中（一级一级往回走）；`"订单"` 这样的文字是点不动的当前页。最后一项的字是正文色，前面的是次要文字的颜色；特别长了在页头的右边裁掉，不出界 |
| `.status(StatusTag)` | 标题右边的一枚状态标签，不收缩 |
| `.description("…")` | 标题底下的一行说明，次要文字的颜色；长了用省略号截断 |
| `.actions([导出, 新建])` | 靠右的操作按钮，从左到右，gpui-kit 的 `Button`（列表页里多半是 `.small()` 的）。不收缩，标题再长也挤不走 |
| `.id("orders-header")` | 一个视图里画好几个页头时要给（比如在循环里）：不给的话面包屑的元素 id 取自代码位置，所有页头共用那一个，会重名。给了它，页头、面包屑那一行（加 `-crumbs`）、标题（加 `-title`）、操作按钮那一组（加 `-actions`）、说明（加 `-description`）就能在无头测试里按 id 找到 |

其余的：

- **三行**：面包屑（可不给）、标题行（标题和状态标签在左，操作按钮贴右）、说明（可不给）。标题 `text_lg`、半粗、正文色，行间取 `gap_sm`。
- **占满外层给的地方**：块容器里、弹性容器的竖排里都是整个宽度，操作按钮贴的是外层的右边。
- 状态标签要在无头测试里找，给它自己的 `id`（`StatusTag::new(..).id(..)`）。

### 状态标签

`StatusTag` 是业务状态的一枚小标签：「已完成」「待付款」。列表页状态那一列、页头标题旁边、别处枚举出来的几种状态都用它。字是这种状态的颜色，底是它掺淡的；字对自己底色的对比度不低于 4.5（深浅两套调色板都算过），不够的字色用 `Palette::ensure_contrast` 调到达标。压在预览画面上用时换成实底的 `.solid()`。两种都是文字长了收缩、省略号截断，待在底色块的正中，不把旁边的东西挤走。

```rust
StatusTag::new(p, "已完成").ok()
StatusTag::new(p, "待付款").warn().dot()
StatusTag::new(p, "草稿").color(rgb(0x6b7280))
StatusTag::new(p, "输出").solid().danger()      // 实底的小牌，压在预览画面上
```

| 写法 | 意思 |
| --- | --- |
| `StatusTag::new(palette, "已完成")` | 一枚中性的标签，颜色用下面的写法换 |
| `.severity(Severity::Ok)`，或者 `.neutral()`、`.info()`、`.ok()`、`.warn()`、`.danger()` | 五种深浅：中性用 `text_muted`，信息用强调色，成功、警告、危险用 `ok`、`warn`、`danger`；各有同名的写法 |
| `.color(rgb(0x6b7280))` | 五种以外自己给颜色：字是它，底是它掺淡的，字一样调到够 4.5 |
| `.solid()` | 实底的小牌（「输出」「直播中」），压在预览画面上用：底是状态色的实色、不透明，深浅画面上都看得清；字是黑白里对底色对比度高的那个，不够 4.5 再调。和 `.severity(..)`、`.color(..)`、`.dot()` 一起用，形状和淡底的一样 |
| `.dot()` | 字前面加一个实心的小圆点，和字一个颜色 |
| `.solid().hud(look)` | 实底的小牌摆在预览画面上、跟着 HUD 的样式走：形状、字重、字体、发光照 [`HudStyle`](#hud-的样式) 来，颜色还是状态色的。不给就是两头全圆的样子 |
| `.id("order-status-3")` | 标签自己不带状态，不用 `id`。给了它，标签、圆点（加 `-dot`）和文字（加 `-text`）就能在无头测试里按 id 找到 |
| `Severity::color(palette)` | 这种状态在调色板里的颜色；`Severity::all()` 是全部五种 |
| `Palette::over(淡底, panel_bg)` | 半透明的颜色铺在不透明底上之后的实色。算淡底上的字够不够对比度，要对着它算 |
| `Palette::ensure_contrast(字色, 底色, 4.5)` | 字色对底色的对比度已经不低于 4.5 就原样返回；不够的话往离底色远的那个方向一档一档地掺，掺到刚够为止。浅色的底往黑里走，深色的底往白里走 |

其余的：

- **对比度是硬指标**：参考色板里浅色的 `ok`、`warn`、`danger` 对自己的淡底只有 2.7 到 3.9，深色的强调色是 3.0，标签的字色都是调过的；底色还是原来那个状态色的淡底，所以五种在深浅主题下都肉眼分得开。别处要往淡底上画带色的字，也拿 `ensure_contrast` 过一遍。
- **放进表格的格子里**照样只有文字那么大，不会撑满格子；格子窄了文字截断，不出格子。

### 筛选条

`FilterBar` 是列表页工具栏的现成写法：搜索框、几个筛选项、靠右的操作按钮；有生效的条件时，底下一行能删的条件条和「清空筛选」。gpui-kit 的 `Tag` 不能删，条件条自己画。值是应用的：`search` 给当前的搜索词，`filter` 给每一项现在选中的那段文字，用户改了调回调报回去，应用写回状态再传进来。

```rust
FilterBar::new(p, "order-filters")
    .search("搜索", "订单号或客户", query, |text, _, cx| { /* 记下搜索词 */ })
    .filter(
        "状态",
        select_field(p, "order-status", "", options, selected, |_, _, _| {}).bare(),
        status.map(Status::name),     // Option<impl Into<SharedString>>，None 是这一项没选
        |_, cx| { /* 清掉这一项 */ },
    )
    .actions([refresh_button, new_button])
    .on_reset("清空筛选", |_, cx| { /* 全部清掉 */ })
```

| 写法 | 意思 |
| --- | --- |
| `FilterBar::new(palette, id)` | 一条空的筛选条，`id` 在窗口里唯一（搜索框的输入状态按它存在窗口里） |
| `.search("搜索", "订单号或客户", query, on_change)` | 搜索框：带放大镜，有内容的时候能一键清空。第一个参数是条件条上这一条的名字（「搜索：云岫」）；每敲一个字调一次 `on_change` |
| `.filter("状态", control, value, on_clear)` | 一个筛选项。`name` 是条件条上的名字；`control` 是它的控件，`select_field(..).bare()` 这样不带名称列的至少 132 像素宽，自己更宽就照它的；`value` 是现在选中的那段文字，`None`（或者空的）是这一项没选；条件条上点了叉调 `on_clear` |
| `.actions([刷新, 新建])` | 靠右的操作按钮，从左到右。放不下的时候整组换到下一行，还是靠右 |
| `.on_reset("清空筛选", on_reset)` | 「清空筛选」：有生效的条件的时候才画在条件条的末尾，点了调它。搜索框里有字的话框也一起清掉；筛选项的控件由应用在 `on_reset` 里改了值，下一帧自己对回去 |
| `FilterChip::new(palette, id, "状态：待付款").on_remove(\|_, _\| {})` | 单独一枚能删的条件条，字是正文色，别处要用直接拿；不给 `on_remove` 就没有叉 |

其余的：

- **条件条跟着值走**：搜索词非空是一条，每个有值的筛选项一条，文字是「名字：值」；一条都没有就不画那一行。点哪条的叉清哪一项，「清空筛选」全部清掉，都是经应用的手：构件只调回调，应用改了值再传进来。
- **放不下就换行**：搜索框最窄压到 120，再窄就把后面的东西挤到下一行；筛选项和操作按钮不收缩，操作按钮整组换到下一行时还是靠右。搜索框和操作按钮那一组分余下的宽度，搜索框最宽 320。
- **搜索框**：框正编辑着的时候，外面改了 `value` 不写进框里（和 `text_field` 一样，免得把没敲完的字盖掉）；点了条件条的叉或者「清空筛选」，框当场清掉。按 Esc 不清空，要的话自己在 `on_reset` 之外处理。
- 操作按钮用 gpui-kit 的 `Button::new(..).small()`，和搜索框、下拉一样是 24 像素高。
- 元素 id：搜索框是 `{id}-search`，输入框是 `{id}-search-input`，每个筛选项的控件是 `{id}-filter-序号`，条件条那一行是 `{id}-chips`，条件条是 `{id}-chip-search`、`{id}-chip-序号`（叉加 `-remove`、文字加 `-text`），「清空筛选」是 `{id}-reset`，无头测试里按这个找。
- 按名称也找得到：搜索框的名字是 `search` 给的 `label`，「清空筛选」是 `on_reset` 给的那段文字，条件条的叉是「移除」加条上的字。条上的字和「清空筛选」登记成测试文字。

### 页面状态

`StateView` 管一块内容（详情页、仪表盘上的卡片）的四种样子：加载中、没数据、出错重试、正常，一个入口。表格自己带着这几种状态，不用套它。没数据和出错直接用 `RecordEmpty`，不另写空状态。

```rust
StateView::new(p, "order-detail", LoadState::Failed)
    .loading(skeleton)                   // 不给：居中一个转圈
    .empty(RecordEmpty::new(p, "order-detail-empty", "还没有数据"))
    .failed(RecordEmpty::new(p, "order-detail-failed", "加载失败").action("重试", |_, cx| { /* 再取一次 */ }))
    .content(detail)
```

| 写法 | 意思 |
| --- | --- |
| `StateView::new(palette, id, LoadState::Failed)` | 一块现在处于这个状态的内容，`id` 在窗口里唯一 |
| `LoadState::Ready`、`Loading`、`Empty`、`Failed` | 正常、加载中、没数据、出错。应用自己记着，每帧传进来；`Ready` 是默认值 |
| `.loading(element)` | 加载中自己画的那块，多半是一列 gpui-kit 的 `Skeleton`。不给就居中一个转圈 |
| `.empty(RecordEmpty)` | 没数据的时候画的那块：「还没有数据」，可以带一个按钮 |
| `.failed(RecordEmpty)` | 出错的时候画的那块：一句「加载失败」，按钮多半是「重试」，点了调它的回调 |
| `.content(element)` | 正常的时候画的内容 |

其余的：

- **没给对应的那一块就什么都不画**：连外层都不占地方（`display: none`），弹性容器里也不算间距里的一个。只有加载中例外：没给骨架也有默认的转圈。
- **占满外层给的地方**：和 `RecordTable` 一样，弹性容器（`div().flex().flex_col()`）里是剩下的那一块，定高的容器里是整个容器，空状态和转圈在里头居中。外层不定高（摆在会滚的页面里）时，默认的转圈那一块至少 120 高。
- **骨架条的颜色** gpui-kit 读主题的 `skeleton`，`apply_kit_theme` 把它写成了 `button_bg`；自己画骨架时给 `Skeleton` 加 `.bg(p.button_bg)`，不调 `apply_kit_theme` 也对得上。
- 元素 id：`id` 是外层，加载中那一块是它加 `-loading`；没数据、出错和「重试」按钮是 `RecordEmpty` 自己的 id 和它加 `-action`。

## 日志控制台

`LogConsole` 是运行日志、推流日志、任务输出这类一行一条的文字的那块：运行中不断有新行，要看最新的，也要能翻回去找。底下是 gpui 的 `list`（行高可以不一样、只画看得见的行），数据是应用的，和 `RecordTable` 一样每帧给行数和一个取行的闭包；贴着最新的一行、长的行换行、常显的滚动条都带着。

```rust
use anycms_gpui::{LogConsole, LogLine, LogLevel};

LogConsole::new(p, "run-log")
    .rows(entries.len())
    .line(|ix| LogLine::new(entries[ix].level, entries[ix].message.clone()).time(&entries[ix].timestamp))
    .follow(true)                        // 贴着最新的一行，默认就开着
    .empty("暂无运行日志")
    .actions([clear_button, copy_button])
```

![日志控制台](docs/screenshots/console.png)

| 写法 | 意思 |
| --- | --- |
| `LogConsole::new(palette, "run-log")` | 一块空的控制台，`id` 在窗口里唯一。默认贴着最新的一行 |
| `.rows(n)` | 有几行。每帧问一次，行数变了列表跟着改：多了接在后面，少了截掉，清空了从头来 |
| `.line(f)` | 怎么取一行：`f(行)` 给出一个 `LogLine`。每帧只对看得见的行调，一万行也不卡 |
| `.follow(true)` | 贴着最新的一行：视图在最底下时来了新行就跟着滚到底；用户往上翻了就不跟，右下角出「回到最新」，点了滚回最底下并继续跟；自己翻回最底下也一样继续跟。默认开着；关了来了新行不动、也没有那颗按钮 |
| `.batch(标记)` | 换了一批数据的标记：换了筛选条件的时候值就变，列表整个重来，量过的行高和列宽归零，贴底的回到最底下 |
| `.empty("暂无运行日志")` | 一行都没有的时候居中写的一句话；不给就什么都不画 |
| `.actions([清空, 复制])` | 顶上一条工具栏，按钮靠右，从左到右，gpui-kit 的 `Button`（多半是 `.small()` 的）。不给就没有工具栏 |
| `.back_to_latest("回到最新")` | 「回到最新」那颗按钮上的字 |
| `.font_family("Menlo")` | 等宽字体的名字；默认取 gpui-kit 主题的 `mono_font_family` |
| `LogLine::new(LogLevel::Warn, "码率偏高").time("12:34:56")` | 一行：级别、文字、可选的时间。`LogLine::trace` / `debug` / `info` / `warn` / `error` 是同名的简写；`.label("警告")` 让级别那一格写别的字，不给是级别的名字 |
| `LogLevel::Trace`、`Debug`、`Info`、`Warn`、`Error` | 五种级别。级别那一格的字色跟级别走：出错 `danger`、警告 `warn`、信息正文色、调试 `text_muted`、跟踪比 `text_faint` 再淡一档。`LogLevel::name` 是画出来的名字，`LogLevel::color` 是那种颜色，`LogLevel::all` 是全部五种 |

其余的：

- **一行是「时间 级别 文字」**，等宽字体：时间是淡的，级别着色，文字是正文色。时间、级别两列一样宽（按见过的最宽的留，只长不缩；没有时间的行也照着留空），各行的文字对得齐；文字长了换行，不出界，时间和级别待在第一行上。
- **只画看得见的行**：没量过的行先按一行高估，滚动条一开始就是对的，滚到了再量，所以行数再多也不卡。
- **占满外层给的地方**：弹性容器（`div().flex().flex_col()`）里是剩下的那一块，定高的容器里是整个容器；内容比地方短的时候从顶上排起。外层既不定高、也不是弹性容器的话，列表没有高度，只剩工具栏。
- **底色是调色板的 `log_bg`**，一圈 `border` 的边、`r_md` 的圆角；滚动条细、灰，滑块是 `text_faint`，常显。
- **构件自己记着的**只有滚动位置、每行量过的高度和两列的宽度，按 `id` 存在窗口里。筛选、搜索由应用做：过滤完把行数和闭包给进来，换了条件记得换 `batch`。
- 元素 id：滚动区是 `{id}-list`，工具栏是 `{id}-toolbar`，空状态是 `{id}-empty`，「回到最新」是 `{id}-latest`，行是 `{id}-row-序号`，行里的三格各加 `-time`、`-level`、`-text`，无头测试里按这个找。

截图里工具栏上的按钮是 gallery 自己的 gpui-kit 按钮；底下「空的」「窄的」两块也是 gallery 摆的样例。

## 预览舞台和 HUD

`Stage` 是预览画面、缩略图、拖动中的画面那一块「深色的画框，画面摆在中间，上面压着几样东西」。画框多大由外层定，圆角带边、底色是 `stage_bg`，里面的东西出不了框；画面按给的比例缩放、居中，放不下的地方露出舞台的底色，没有画面时正中写一段话。画面是应用的：舞台每帧把算好的宽、高交给应用的一个闭包。压在画面上的几样小东西都是不带状态的构件，颜色只取调色板的 `hud_bg`、`hud_text`。它们和画框的样子都能换，见下面的[HUD 的样式](#hud-的样式)。

```rust
use anycms_gpui::{HudBar, HudPill, Palette, Scrim, Stage, StatusTag};

Stage::new(p, "program")
    .fit(16.0 / 9.0)                     // 画面按这个比例缩放、居中，两边留舞台的底色
    .picture(|w, h, _, _| img(frame).w(w).h(h))
    .message("预览已暂停", "点击下方视图栏的「恢复预览」重新启动画面渲染")   // 没有画面时居中
    .top_left(StatusTag::new(p, "输出").solid().danger())
    .top_right(StatusTag::new(p, "直播中").solid().ok().dot())
    .top(HudPill::new(p, "按 Esc 或 F 退出全屏"))
    .bottom(HudBar::new(p).child("1920×1080").child("60 fps"))

// 盖在画面上的遮罩，用 Stage 的 .scrim(..) 给进去
Scrim::new(p).id("stop-scrim").on_click(close).child(confirm_box)
```

![预览舞台和 HUD](docs/screenshots/stage.png)

| 写法 | 意思 |
| --- | --- |
| `Stage::new(palette, "program")` | 一块空的画框，占满外层给的地方。`id` 用给它里面的元素起名，同一个窗口里别重名 |
| `.fit(16.0 / 9.0)` | 画面按这个比例（宽比高）缩放、居中，放不下的地方露出舞台的底色。不给就铺满画框 |
| `.picture(f)` | 怎么画画面：每一帧调一次 `f(宽, 高, window, cx)`，宽、高已经按 `.fit` 算好，多半给的是 `img(..).w(w).h(h)`。画框多大要到布局之后才知道，所以也是布局之后才调，同一帧画出来的尺寸就是准的。画面还没来的时候不给 `.picture`，才画 `.message` 那段话 |
| `.message("预览已暂停", "提示")` | 没有画面时正中写的一段话：一行标题、一段提示（次要文字的颜色，长了换行，最多三行）。提示可以给空的 |
| `.scrim(scrim)` | 盖在画面（或者中间那段话）上的遮罩，压在 HUD 的下面 |
| `Stage::new(palette, "program").style(look)` | 换一套 HUD 的样式，画框跟着走：圆角、切角，或者四个角上画括号。见[HUD 的样式](#hud-的样式) |
| `.top_left(东西)`、`.top(东西)`、`.top_right(东西)` | HUD 钉在上边：左上角、正中、右上角，离边 6 像素。`bottom_left`、`bottom`、`bottom_right` 是下边同名的三个写法 |
| `.top_left(a).top_left(b)` | 同一个槽里放几样，从左到右排。窄了放不下时长的先截断，短的还是原样，都不出框 |
| `.backdrop(rgb(0x1c2028))` | 舞台底下那块的颜色。画面铺到角上时，圆弧外面会露出画面的方角，舞台在四个角上拿这个颜色盖住。默认是 `panel_bg`（页签页内容框的底色），舞台摆在别的底色上（浮出的窗口、自己画的卡片）就告诉它 |
| `fit_aspect_size(avail_w, avail_h, aspect)` | 在可用区域里保持比例能放下的最大 `(宽, 高)`，舞台给画面算尺寸用的；自己摆一块按比例缩放的东西也能用。宽、高不到 1 的当成 1，比例不到 0.05 的当成 0.05，NaN、无穷也照下限算 |
| `HudPill::new(palette, "按 Esc 或 F 退出全屏")` | 一枚提示：`hud_bg` 的底、细线的边、`hud_text` 的字。`.icon("icons/keyboard.svg")` 在字前面加一个小图标；文字长了截断，字待在牌子的正中 |
| `HudBar::new(palette).child("1920×1080").child("60 fps")` | 一条横栏，放几个数字：等宽字体，格子之间一根细线，窄了长的格子先截断。`.font_family("Menlo")` 换字体，默认取 gpui-kit 主题的等宽字体 |
| `HudPill::new(..).style(look)`、`HudBar::new(palette).style(look)`、`HudCard::new(..).style(look)` | 换一套 HUD 的样式（形状、边线、底色的透明度、发光、记号）。不给就是上表的样子。见[HUD 的样式](#hud-的样式) |
| `HudCard::new(palette, "摄像头").icon(path).hint("等待首帧")` | 画面还没出来时的占位块：图标、标题、一行提示。占满外层给的地方，外层要定宽高；文字长了截断 |
| `HudCard::new(..).selected(true)` | 选中的描一圈强调色，没选中的是一圈细线，占位块的大小不跟着变 |
| `HudCard::new(..).hint_color(palette.warn)` | 提示换成别的颜色（「窗口关了」用警告色）；默认是次要文字那一档 |
| `Scrim::new(palette)` | 一块遮罩：盖住外层（外层要是 `relative` 的），底色 `scrim_bg`，正中摆 `.child(..)` 给的内容，内容离遮罩的四边至少留 12。不限于舞台，页面上盖一个放大的二维码、一个确认框也用它 |
| 遮罩里的内容 `.max_w_full()` | 内容可能比遮罩还宽时（盖在一块不大的舞台上）给它：内容收到遮罩里头那么宽；不给就两边裁掉 |
| `Scrim::new(palette).on_click(close)` | 点了遮罩本身（内容以外的地方）调的回调，多半是收起；点正中的内容不报。不给的话就是一块点不动的遮罩 |
| `.id("stop-scrim")` | `HudPill`、`HudBar`、`HudCard`、`Scrim` 都不带状态，不用 `id`。给了它，无头测试里就能按 id 找到 |
| `Palette::hud_muted()`、`Palette::hud_line()` | 压在画面上的次要文字、细线：`hud_text` 掺淡的两档。HUD 的第二行字、分隔线、没选中时的边用的就是它们，别处压在画面上的字也用这两档 |

其余的：

- **从下往上**是画面（或者没有画面时中间那段话）、遮罩、HUD。舞台自己在窗口里什么都不记：画面有没有、遮罩盖不盖、占位块选没选中，都由应用每帧给。
- **压在画面上的字看得清**：实底的小牌不透明；`HudPill`、`HudBar`、`HudCard` 的底是半透明的 `hud_bg`，铺在 `stage_bg` 上是一块深色，字是 `hud_text`，亮画面、暗画面上都读得出。
- **占满外层给的地方**：弹性容器（`div().flex().flex_col()`）里是剩下的那一块，定高的容器里是整个容器，和 `RecordTable`、`LogConsole` 一样。
- 元素 id：画框是 `id`，画面层是它加 `-picture`，中间那段话是 `-message`（标题 `-title`、提示 `-hint`），上下两条 HUD 是 `-hud-top`、`-hud-bottom`；`HudPill` 的图标和文字各加 `-icon`、`-text`；`HudBar` 的格子是 `-cell-序号`；`HudCard` 的图标、标题、提示、选中时那圈边各加 `-icon`、`-title`、`-hint`、`-ring`；遮罩正中的内容是 `Scrim` 的 `id` 加 `-content`。

截图里画面是 gallery 用色块画的样例（应用给的是自己的一帧），遮罩里的确认框和它上面的按钮、第三行三张带边框的卡片也是 gallery 摆的。第三行左边卡片里那块窄舞台摆在应用背景色上（不是页面的底色），调了 `.backdrop(p.app_bg)`。

### HUD 的样式

压在画面上的东西有好几套样子，由 `HudStyle` 说：边角的形状、边线、底色多透明、外面发不发光、字前面的记号、字体和字重。五套现成的，也能拿一套来改几个字段。颜色还是都从调色板取（`hud_bg`、`hud_text`），强调色和底色的透明度可以另给。不给样式的构件还是以前那个样子。

```rust
use anycms_gpui::{HudBar, HudPill, HudStyle, Palette, Stage, StatusTag};
use gpui_kit::rgb;

// 现成的科幻那套，强调色另给了青色。
let hud = HudStyle { accent: Some(rgb(0x22d3ee)), ..HudStyle::sci_fi() };
Stage::new(p, "program").style(hud)                    // 画框跟着走
    .top_left(StatusTag::new(p, "输出").solid().danger().hud(hud))
    .top(HudPill::new(p, "按 Esc 或 F 退出全屏").style(hud))
    .bottom(HudBar::new(p).style(hud).child("1920×1080").child("60 fps"))

// 拿一套来改：底色只留四成，能看见底下的画面；换成 Some(0.0) 就一点都不铺。
let glass = HudStyle { opacity: Some(0.4), ..HudStyle::viewfinder() };
```

![HUD 的样式](docs/screenshots/hud.png)

| 写法 | 长相 |
| --- | --- |
| `HudStyle::plain()` | 默认的那一套：小圆角、一圈细线、调色板给的那个底 |
| `HudStyle::capsule()` | 胶囊：两头全圆、不描边 |
| `HudStyle::broadcast()` | 导播：直角、不透明的底、左边一条强调色的竖线 |
| `HudStyle::sci_fi()` | 科幻：切角（左上、右下各切掉一个 45° 的角）、强调色的描边、外面一圈发光、字前一截短线 |
| `HudStyle::viewfinder()` | 取景器：只画四个角的括号、底留七成半、等宽字体 |
| `HudStyle { accent: Some(rgb(0x22d3ee)), ..HudStyle::sci_fi() }` | 拿一套来改：只动写出来的字段 |

| 字段 | 意思 |
| --- | --- |
| `shape: HudShape` | 边角的形状：`Rounded`（默认）、`Capsule`、`Square`、`Cut`、`Bracket` |
| `line: HudLine` | 边线：`Hairline`（默认，`hud_text` 掺淡的细线）、`Accent`（强调色）、`None`。括号的形状下不起作用，括号永远是强调色的 |
| `opacity: Option<f32>` | 底色多不透明：`Some(0.0)` 全透明（一点底都不铺，只有边线、括号和字压在画面上），`Some(1.0)` 不透明，中间是小数；`None`（默认）照调色板的 `hud_bg`，它自带多少透明就多少。只动透明度、不动颜色；超出的截到 0、1，不是一个数的当作没给 |
| `glow: bool` | 外面一圈发光：强调色的，小牌上是状态色。默认没有 |
| `marker: HudMarker` | 字前面的记号：`None`（默认）、`Tick`（一截短线）、`Stripe`（贴着左边的一整条竖线） |
| `font: HudFont`、`weight: FontWeight` | 字体是 `Ui`（默认，gpui-kit 主题的界面字体）还是 `Mono`（等宽）；字重默认是平常的 |
| `accent: Option<Rgba>` | 强调色：边线、括号、记号、发光用的；`None`（默认）用调色板的 `accent_bg` |

哪儿认它：

| 构件 | 写法 | 跟着样式走的 |
| --- | --- | --- |
| 提示 `HudPill`、横栏 `HudBar` | `.style(look)` | 形状、边线、底色（连同透明度）、发光、记号、字重、字体（横栏里永远是等宽的） |
| 占位块 `HudCard` | `.style(look)` | 形状、边线、底色、记号里的竖线、字体、字重。占位块一排排贴着摆，不发光；选中时那圈粗边是强调色 |
| 实底的小牌 | `StatusTag::new(..).solid().hud(look)` | 形状、字重、字体、发光；颜色还是状态色的，发光也是。样式里的边线、底色（透明度）、记号对小牌不起作用，它有自己的 |
| 舞台 `Stage` | `.style(look)` | 画框：圆角跟着形状走（胶囊在画框上是大圆角）；切角的画框左上、右下各切一个 16 像素的角；括号的画框四个角上画 18 像素长的括号。边线是 `Accent` 的时候画框的细线换成强调色，别的都是调色板的 `border`。`opacity`、`glow`、记号只管压在上面的东西，不管画框 |

其余的：

- **压在上面的东西是应用给的**：舞台换了样式，它们不会自己跟着换，各自再调 `.style(look)`、`.hud(look)`。
- **透明**：`opacity` 越低字越依赖画面，压在亮画面上要自己掂量；全透明的配暗画面最好看（截图右下角那块）。发光只画在底色块外头，底色调得再透明也不会被它染上一层。
- **发光占的地方在底色块外头**：发光的构件在 HUD 离画框的边上、相邻两样之间各多让出 4 像素，自己的大小不变。
- **切角的画框**上 HUD 离边 16 像素（默认 6），不让切掉的角压着；切掉的两个角拿 `Stage::backdrop` 的颜色盖住。
- **括号的形状**下小牌的括号用字色画（红、橙、绿的小牌上是黑的）：它是小牌上对比度最高的那个颜色。
- **大小不随样式变**：字体、字重、记号一样的话，换形状、换边线、换透明度，构件的宽高都不变。
- 切角、括号和发光是拿 gpui 的路径、色块自己画的（`canvas`），圆角矩形的底和边还是普通的 `div`。

截图是 gallery 的「HUD 样式」页：五套现成的加一块透明的，每块里一座舞台和摆在深色底上的几样散件；科幻、取景器、透明那三块的强调色另给了青色，透明那块配的是暗画面。

## 提示

提示（toast）不另包：gpui-kit 的 `Notification` 该有的都有（信息、成功、警告、出错，标题、一个操作按钮、放在哪个角、自动消失、点了干什么），它自己实现了 `Styled`，调色板留给提示的 `toast_bg` 用 `.bg(..)` 给它就行。

```rust
use anycms_gpui::Palette;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::notification::Notification;
use gpui_kit::{Anchor, Styled as _};

window.push_notification(
    Notification::success("订单 SO-2026-0057 已保存")
        .title("已保存")
        .placement(Anchor::BottomRight)
        .bg(p.toast_bg)
        .text_color(Palette::on_color(p.toast_bg))
        .action(|_, _, _| Button::new("view-order").small().outline().label("查看")),
    cx,
);
```

- **字色要跟着给**：`Notification` 自己只定底色（gpui-kit 主题的浮层色）和边色，字色是跟着外面走的。参考色板的 `toast_bg` 深浅主题都是深色，字色不给的话浅色主题下是深字压在深底上。关闭按钮和级别的小图标还是 gpui-kit 主题的颜色。
- **带了操作按钮的提示不会自动消失**：`.action(..)` 一给，gpui-kit 就不再给它计时，要用户点关闭，或者应用自己收；不带操作按钮的过一会儿自己走（`.autohide(false)` 能关掉）。
- **窗口要用 gpui-kit 的方式开**：提示画在窗口根上带着的一层里。开窗口之前调一次 `gpui_kit::init(cx)`，窗口用 `gpui_kit::open_window(..)` 开（它给内容套上了 gpui-kit 的 `Root`），之后 `window.push_notification(提示, cx)` 往里加。直接用 `cx.open_window(..)` 开的窗口根上没有它，加提示会 panic。

这一节的示例在 crate 根的文档测试里编过，没有在真窗口里弹出来看过。

## 约定

- 分节标题行上的折角箭头、恢复默认值、必填的星号、出错说明的感叹号、页签行上的关闭 / 放大 / 停靠区图标、页签组关闭按钮的图标取自 gpui-kit 的默认图标资产（`gpui_kit::assets::Assets`），应用的 `AssetSource` 要像平常一样带上它；应用自己的 svg（`icon_choice` 的图标、`PropertyIcons` 换上的图标）也从这个 `AssetSource` 里取，gallery 的 `GalleryAssets` 是两者拼在一起的写法。
- 无头测试用 gpui-kit 的 `test-support` 特性：`cargo test`。
- 画出来的文字都登记成了测试文字：应用的无头测试里 `gpui_kit::base::test_support::texts(window)` 读得到组件画出来的每一句
  （表头和格子、空状态、行的名称、提示和出错说明、分节标题和徽标、提交栏的小字、页签标题、名称列、分段和图标选项的文字）。
  新画的文字照页头的写法：`text.clone().test_text(text)`。
- 画出来的字都挂成了 `Label` 节点（包着它的元素带 `id`、角色 `Label`、值是那句话，和 gpui-kit 的 `Label` 一个写法）：
  gpui 0.3.0 里光秃秃的一行字不在无障碍树里，读屏软件念不到。构件有 `id` 的从它派生（空状态 `{id}-title`、`{id}-hint`，
  表格 `{id}-heading-列`、`{id}-cell-行-列`，分节 `{id}-title`、`{id}-badge`，行 `{id}-label`、`-hint`、`-invalid`，
  页签和名称列加 `-label`）；没有 `id` 的（页头、状态标签、HUD 的几样、`PropertyEmpty`、`field_row`、`property_row` 这些）
  节点的 id 取自调用处，循环里在同一个父节点下画好几个的要给 `id`，不然重名。`src/a11y.rs` 的测试摆了一页守着这条。
  排版没变：样式还在原来那层上，只在字没有自己的一层时多包了一层 `div()`。
- 库里自己画的、点得动或填得了的东西都有无障碍名称，`find_by_label` 按名称找得到：分节标题行（名称是标题，带展开状态）、
  带提示的图标按钮（名称是提示）、筛选条的搜索框、「清空筛选」和条件条的叉、页签和它的关闭按钮、分段和图标选项的每一项；
  带名称的输入构件（文字框、数值框、下拉、开关、滑杆）名称就是 `label`，`label` 空着就没有。这两条由 `src/registered.rs` 的测试守着。
- 同一个窗口里名称别重复：`find_by_label` 遇到两个同名的会 panic。
- 界面文字由应用给，构件自己的只有箭头。

## 许可证

`MIT OR Apache-2.0`，两个许可证文件都在仓库里。
