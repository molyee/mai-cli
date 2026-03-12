pub mod xdg;
pub mod registry;

pub use xdg::{XdgPaths, ensure_dirs};
pub use registry::Registry;
