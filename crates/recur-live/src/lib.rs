//! `recur dev`: runs an app straight from its source, without Rust on the computer, and goes on with the
//! new version whenever a file changes.
mod data;
mod link;
mod lower;
mod run;
mod value;
#[cfg(feature = "window")]
pub mod watch;

pub use link::{Build, Builder};
pub use run::{LOOP, STACK, TROUBLE};
use value::intern;

/// Unpacks a picture from outside, if this program was started for that. Then it does not return.
pub fn serve() {
    recur_runtime::outside::serve()
}
