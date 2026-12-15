//! 页面骨架：业务页面通用的几块，拼在 gpui-kit 的构件之上——页头、状态标签、筛选条、页面状态，
//! 一个构件一个文件。
//!
//! 和别的构件一样：值存在应用自己的视图里，构件只报回调；带状态的构件一个窗口内一个唯一的 `id`；
//! 颜色和尺寸全取自 `Palette`；界面文字由应用给。
//!
//! ```no_run
//! use anycms_gpui::{FilterBar, Palette, Severity, StatusTag, select_field};
//!
//! fn toolbar(p: Palette, query: &str, status: Option<&str>) -> impl gpui_kit::IntoElement {
//!     FilterBar::new(p, "order-filters")
//!         .search("搜索", "订单号或客户", query, |_, _, _| {})
//!         .filter(
//!             "状态",
//!             select_field(p, "order-status", "", vec![(1u8, "待付款".into())], Some(1), |_, _, _| {}).bare(),
//!             status,
//!             |_, _| {},
//!         )
//!         .on_reset("清空筛选", |_, _| {})
//! }
//!
//! fn tags(p: Palette) -> Vec<gpui_kit::AnyElement> {
//!     use gpui_kit::IntoElement as _;
//!     vec![
//!         StatusTag::new(p, "已完成").ok().into_any_element(),
//!         StatusTag::new(p, "待付款").severity(Severity::Warn).dot().into_any_element(),
//!     ]
//! }
//! ```

mod filter;
mod header;
mod state;
mod status;

pub use filter::{FilterBar, FilterChip};
pub use header::PageHeader;
pub use state::{LoadState, StateView};
pub use status::{Severity, StatusTag};

#[cfg(test)]
mod tests;
