//! Recur runtime. Generated apps are the only intended user of this crate; see `docs/` for how the
//! pieces fit together.
#[cfg(feature = "reader-tree")]
pub mod access;
pub mod app;
pub mod bar;
mod color;
pub mod date;
pub mod dom;
mod edit;
pub mod images;
mod inline;
mod layers;
mod layout;
pub mod later;
#[cfg(feature = "live")]
pub mod live;
pub mod menu;
mod moves;
pub mod native;
#[cfg(feature = "pictures")]
pub mod outside;
pub mod paint;
pub mod path;
pub mod rows;
mod select;
pub mod store;
pub mod style;
mod sysfonts;
pub mod text;
mod thai;
pub mod value;
pub mod vector;
#[cfg(feature = "window")]
pub mod window;

pub use app::{App, Clipboard, Press, Session};
pub use dom::{Cx, Element, On};
pub use images::ImageFile;
pub use later::{Gate, Later, NodeRef, OnTrouble, Ref, Trouble, Turn, Wish};
pub use menu::MenuItem;
pub use native::{FileInfo, JobRef, LogPart, PickedFile, PickedFolder};
pub use recur_native::Update;
pub use store::{Dep, Dispatch, EffectFn, Event, Setter, Store, Task};
pub use date::JsDate;
pub use value::{JsMap, JsSet, Key, List, MapKey, Str};
#[cfg(feature = "window")]
pub use window::run;

/// `RECUR_TRACE=1` prints start-up and frame times.
pub fn tracing() -> bool {
    std::env::var_os("RECUR_TRACE").is_some()
}
