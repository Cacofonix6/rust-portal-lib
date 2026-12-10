mod origin;
mod require;

pub(crate) use origin::same_origin;
pub(crate) use require::{Guard, require};
