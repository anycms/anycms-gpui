#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::print_stdout,
        clippy::print_stderr
    )
)]

//! 给 GPUI 桌面应用用的通用界面组件，不依赖任何一个应用的业务。
//! 一个组件一个模块，从这里再导出。

pub mod fields;
pub mod floating;
pub mod palette;
pub mod props;

pub use fields::{
    COLOR_WHEEL_RING, COLOR_WHEEL_SIZE, COLOR_WHEEL_SQUARE, ColorField, ColorWheel, ColorWheelHit,
    ColorWheelZone, FIELD_GAP, FIELD_HEIGHT, FIELD_LABEL_WIDTH, FIELD_NUMBER_WIDTH, NumberField,
    SelectField, SliderField, TextField, clamp_to_step, color_field, color_wheel,
    color_wheel_color, color_wheel_drag_hit, color_wheel_hit, field_label, field_row,
    format_hex_color, hsv_to_rgb, number_field, parse_field_value, parse_hex_color,
    resolve_field_value, rgb_to_hsv, secret_field, segmented, segmented_index, segmented_prefixed,
    select_field, slider_field, text_field, toggle_field,
};
pub use floating::{
    FloatablePanel, FloatingContent, FloatingEvent, FloatingWindow, beside_main_window,
    place_floating,
};
pub use palette::Palette;
pub use props::{
    PropertySections, property_cells, property_pair, property_panel, property_row,
    property_section, property_section_body, property_segments, property_span, property_toggle,
};
