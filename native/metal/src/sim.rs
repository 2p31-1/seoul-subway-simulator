//! The running game behind a window or a view: `native` with the ported
//! code, `page` and `worker` with the web code as the reference.
#[cfg(target_vendor = "apple")]
mod about;
#[cfg(target_vendor = "apple")]
pub mod native;
pub mod order;
#[cfg(feature = "web-oracle")]
pub mod page;
#[cfg(feature = "web-oracle")]
pub mod worker;
