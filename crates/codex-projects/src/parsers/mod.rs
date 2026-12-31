//! Readers of other writing programs' projects, from Cindrix Catalyst and before it Kindling (MIT, see the notices).
//! They give chapters, scenes, beats and people; `manuscript_import.rs` turns those into project files.
#![allow(dead_code)]
pub mod longform;
pub mod markdown;
pub mod plottr;
pub mod scrivener;
pub mod ywriter;

pub use longform::*;
pub use markdown::*;
pub use plottr::*;
pub use scrivener::*;
pub use ywriter::*;

pub mod novelwriter;

pub(crate) mod html;
pub(crate) mod xml_text;
