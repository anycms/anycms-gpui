//! 属性面板的行：名称加控件，行上还能挂说明、缩进、行首的开关、行尾的按钮。
//! 行一般不单独建，从分节上 `row` 下来：样式和 id 都由分节带着。

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled, TestSupportExt as _, Window, div, px,
};

use crate::palette::Palette;

use super::{
    PropertyFilter, PropertySection, PropertyStyle, RowLayout,
    shared::{CONTROL, ROW_GROUP, Run, icon_button, named},
};

/// 一行。从 `PropertySection::row` 下来；最后直接交给面板，画的时候归到分节里。
#[derive(IntoElement)]
pub struct PropertyRow {
    pub(crate) section: PropertySection,
    pub(crate) row: RowData,
}

/// 画一行要的、行自己不带的：所属分节的 id、奇偶、缩进从哪儿开始。
pub(crate) struct RowContext<'a> {
    pub(crate) palette: Palette,
    pub(crate) style: &'a PropertyStyle,
    /// 这一节派生名字用的前缀。
    pub(crate) prefix: &'a SharedString,
    /// 隔行铺底：这一行铺不铺。
    pub(crate) stripe: bool,
    /// 名称列从哪儿开始。
    pub(crate) left: f32,
    /// 行的悬停底色要不要圆角：通栏铺开的行不圆。
    pub(crate) rounded: bool,
    /// 卡片里的行上下多留一点。
    pub(crate) card: bool,
    /// 控件到右边留多少：通栏的行要让开滚动条。
    pub(crate) right: f32,
}

pub(crate) struct RowData {
    key: SharedString,
    label: SharedString,
    control: AnyElement,
    layout: Option<RowLayout>,
    hint: Option<SharedString>,
    indent: u8,
    leading: Option<AnyElement>,
    tools: Vec<RowTool>,
    keywords: SharedString,
    dimmed: bool,
    /// 画在这一行后面的内容：分割线、一块预览。
    after: Vec<AnyElement>,
}

struct RowTool {
    icon: SharedString,
    tip: SharedString,
    /// 不用悬停就显示。
    shown: bool,
    on_click: Run,
}

impl RowData {
    pub(crate) fn new(label: SharedString, control: AnyElement) -> Self {
        Self {
            key: label.clone(),
            label,
            control,
            layout: None,
            hint: None,
            indent: 0,
            leading: None,
            tools: Vec::new(),
            keywords: SharedString::default(),
            dimmed: false,
            after: Vec::new(),
        }
    }

    pub(crate) fn matches(&self, filter: &PropertyFilter) -> bool {
        let mut text = self.label.to_string();
        text.push(' ');
        text.push_str(&self.keywords);
        if let Some(hint) = &self.hint {
            text.push(' ');
            text.push_str(hint);
        }
        filter.matches(&text)
    }

    pub(crate) fn draw(self, cx: &RowContext<'_>) -> AnyElement {
        let p = cx.palette;
        let style = cx.style;
        let left = px(cx.left + self.indent as f32 * 12.0);
        let stacked = self.layout.unwrap_or(style.rows) == RowLayout::Stacked;
        let label_id = named(cx.prefix, &format!("-row-{}-label", self.key));
        let label = div()
            .id(label_id)
            .test_support()
            .flex_1()
            .min_w(px(0.0))
            .truncate()
            .text_sm()
            .text_color(p.text_muted)
            .child(self.label.clone());
        let named_label = named(cx.prefix, &format!("-row-{}", self.key));
        let tools: Vec<_> = self
            .tools
            .iter()
            .enumerate()
            .map(|(ix, tool)| {
                let on_click = tool.on_click.clone();
                icon_button(
                    named(cx.prefix, &format!("-row-{}-tool-{ix}", self.key)),
                    tool.icon.clone(),
                    tool.tip.clone(),
                    p,
                    tool.shown,
                    move |window, cx| on_click(window, cx),
                )
                .into_any_element()
            })
            .collect();
        let stripe = match cx.stripe {
            true => Palette::tint(p.row_bg, 0.5),
            false => p.panel_bg,
        };
        let mut row = div()
            .id(named_label)
            .test_support()
            .group(ROW_GROUP)
            .flex_shrink_0()
            .min_h(px(CONTROL))
            .flex()
            .items_center()
            .gap(px(8.0))
            .pl(left)
            .pr(px(cx.right))
            .when(cx.rounded, |row| row.rounded(p.r_sm))
            .when(cx.stripe, |row| row.bg(stripe))
            .hover(move |style| style.bg(p.button_hover_bg))
            .when(self.dimmed, |row| row.opacity(0.5));
        if cx.card {
            row = row.py(px(5.0));
        }
        if stacked {
            row = row
                .flex_col()
                .items_stretch()
                .py(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .children(self.leading)
                        .child(label)
                        .children(tools),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(CONTROL))
                        .flex()
                        .flex_row()
                        .items_center()
                        .child(self.control),
                );
        } else {
            // 有名称的话按钮排在名称后面（Unreal 的做法）：各行的控件一样宽，右边对得齐。
            let labeled = !self.label.is_empty();
            let (label, trailing) = match labeled {
                true => (
                    Some(
                        div()
                            .w(px(style.label_width))
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(2.0))
                            .child(label)
                            .children(tools),
                    ),
                    None,
                ),
                false => (None, Some(tools)),
            };
            row = row
                .children(self.leading)
                .children(label)
                // 控件区定成一行高：输入框自带的内边距会把它撑高，不定高就压到上下行上。
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .h(px(CONTROL))
                        .flex()
                        .flex_row()
                        .items_center()
                        .child(self.control),
                );
            if let Some(trailing) = trailing {
                row = row.children(trailing);
            }
        }
        let mut block = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(row)
            .children(self.after);
        if let Some(hint) = self.hint {
            block = block.child(
                div()
                    .pl(left)
                    .pr(px(cx.right))
                    .pb(px(4.0))
                    .text_xs()
                    .text_color(p.text_faint)
                    .child(hint),
            );
        }
        block.into_any_element()
    }
}

impl PropertyRow {
    /// 不挂在分节上的一行：自己带着样式，id 要在窗口里唯一。
    pub fn new(
        palette: Palette,
        style: PropertyStyle,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Self {
        Self {
            section: PropertySection::detached(palette, style, id.into()),
            row: RowData::new(label.into(), control.into_any_element()),
        }
    }

    fn edit(self, change: impl FnOnce(&mut RowData)) -> Self {
        let mut row = self.row;
        change(&mut row);
        Self { row, ..self }
    }

    /// 这一行在测试里的名字，默认就是名称；同一节里名称重复了才要另起。
    pub fn key(self, key: impl Into<SharedString>) -> Self {
        self.edit(|row| row.key = key.into())
    }

    /// 名称放到控件上面，这一行不受面板的排法影响。
    pub fn stacked(self) -> Self {
        self.edit(|row| row.layout = Some(RowLayout::Stacked))
    }

    /// 名称在左、控件在右，这一行不受面板的排法影响。
    pub fn inline(self) -> Self {
        self.edit(|row| row.layout = Some(RowLayout::Inline))
    }

    /// 名称下面的一行小字，说明这一项是干什么的；搜索时也算在里面。
    pub fn hint(self, hint: impl Into<SharedString>) -> Self {
        self.edit(|row| row.hint = Some(hint.into()))
    }

    /// 往里缩几级：一个属性底下的子属性。
    pub fn indent(self, level: u8) -> Self {
        self.edit(|row| row.indent = level)
    }

    /// 名称前面的东西：勾选框、显示 / 隐藏的眼睛。
    pub fn leading(self, leading: impl IntoElement) -> Self {
        self.edit(|row| row.leading = Some(leading.into_any_element()))
    }

    /// 整行淡下去：这一项现在不起作用。
    pub fn dimmed(self) -> Self {
        self.edit(|row| row.dimmed = true)
    }

    /// 搜索时多匹配几个词。
    pub fn keywords(self, keywords: impl Into<SharedString>) -> Self {
        self.edit(|row| row.keywords = keywords.into())
    }

    /// 行尾的图标按钮，鼠标停在这一行上才出来。
    pub fn tool(
        self,
        icon: impl Into<SharedString>,
        tip: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let tool = RowTool {
            icon: icon.into(),
            tip: tip.into(),
            shown: false,
            on_click: std::rc::Rc::new(on_click),
        };
        self.edit(move |row| row.tools.push(tool))
    }

    /// 行尾的「恢复默认值」：`modified` 的时候一直显示，没改过的话悬停才出来
    /// （Unreal、Godot 的做法）。提示文字是写死的中文；界面不是中文的用
    /// [`PropertyRow::reset_with_tip`] 自己给。
    pub fn reset(self, modified: bool, on_reset: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.reset_with_tip(modified, "恢复默认值", on_reset)
    }

    /// 同 [`PropertyRow::reset`]，悬停提示自己给：库不管本地化，提示文字跟着界面走。
    pub fn reset_with_tip(
        self,
        modified: bool,
        tip: impl Into<SharedString>,
        on_reset: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let icon = self.section.style.icons.reset.clone();
        let tool = RowTool {
            icon,
            tip: tip.into(),
            shown: modified,
            on_click: std::rc::Rc::new(on_reset),
        };
        self.edit(move |row| row.tools.push(tool))
    }

    /// 这一行后面接一块任意内容：一条分割线、一块预览。
    pub fn child(self, element: impl IntoElement) -> Self {
        self.edit(|row| row.after.push(element.into_any_element()))
    }

    /// 这一行后面一条细线。
    pub fn separator(self) -> Self {
        let p = self.section.palette;
        self.child(
            div()
                .flex_shrink_0()
                .h(px(1.0))
                .mx(p.r_md)
                .mt(px(4.0))
                .mb(px(2.0))
                .bg(p.border),
        )
    }

    /// 下一行。
    pub fn row(self, label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        let Self { mut section, row } = self;
        section.entries.push(super::section::Entry::Row(row));
        Self {
            section,
            row: RowData::new(label.into(), control.into_any_element()),
        }
    }

    /// 下一节。分节上的设置（图标、徽标）要在它的第一行之前调。
    pub fn section(
        self,
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        open: bool,
        on_toggle: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> PropertySection {
        let Self { section, row } = self;
        PropertySection::start(section, id, title, open, on_toggle, Some(row))
    }
}

impl RenderOnce for PropertyRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mut section, row, ..
        } = self;
        section.entries.push(super::section::Entry::Row(row));
        section
    }
}

/// 拼在一起的一组控件：外面一个框，中间细线隔开。里面放不带框的控件
/// （`NumberField::bare`、`ColorField::bare`），各自的名称留在自己那一格的头上。
///
/// ```no_run
/// use anycms_gpui::{Palette, number_field, property_group};
/// use gpui_kit::IntoElement;
///
/// fn position(p: Palette, x: f32, y: f32) -> impl IntoElement {
///     property_group(
///         p,
///         [
///             number_field(p, "x", "X", x, -960.0, 1920.0, 1.0, None, |_, _, _| {}).bare().axis('X'),
///             number_field(p, "y", "Y", y, -540.0, 1080.0, 1.0, None, |_, _, _| {}).bare().axis('Y'),
///         ],
///     )
/// }
/// ```
#[derive(IntoElement)]
pub struct PropertyGroup {
    palette: Palette,
    fields: Vec<AnyElement>,
}

/// 拼在一起的一组控件。
pub fn property_group(
    palette: Palette,
    fields: impl IntoIterator<Item = impl IntoElement>,
) -> PropertyGroup {
    PropertyGroup {
        palette,
        fields: fields
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect(),
    }
}

impl RenderOnce for PropertyGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = self.palette;
        let mut group = div()
            .flex_1()
            .min_w(px(0.0))
            .h(px(CONTROL))
            .flex()
            .flex_row()
            .items_stretch()
            .rounded(p.r_sm)
            .border_1()
            .border_color(p.border)
            .bg(p.field_bg)
            .overflow_hidden();
        for (ix, field) in self.fields.into_iter().enumerate() {
            if ix > 0 {
                group = group.child(
                    div()
                        .flex_shrink_0()
                        .w(px(1.0))
                        .my(px(7.0))
                        .bg(p.border_strong),
                );
            }
            group = group.child(field);
        }
        group
    }
}

/// 一个靠右的勾选框，放进属性面板的行里；`id` 要在窗口里唯一。
pub fn property_check(
    id: impl Into<ElementId>,
    checked: bool,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let check = Checkbox::new(id.into())
        .checked(checked)
        .on_click(move |next: &bool, window, cx| on_toggle(*next, window, cx));
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_end()
        .child(check)
}

/// 一个靠右的开关，放进属性面板的行里；`id` 要在窗口里唯一。
pub fn property_switch(
    palette: Palette,
    id: impl Into<ElementId>,
    checked: bool,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let switch = Switch::new(id.into())
        .checked(checked)
        .color(Hsla::from(palette.accent_bg))
        .on_click(move |next: &bool, window, cx| on_toggle(*next, window, cx));
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_end()
        .child(switch)
}
