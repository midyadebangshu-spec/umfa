//! The engine of Umfa Tools: one screen for one job of a terminal program.
//! A *card* (a JSON file) says which program, what to ask, and the command.
//! [`card`] reads it, [`plan`] fills the command in, [`run`] carries it out.
//! The rules are in `docs/TOOL-CARDS.md`; they are kept here, not by the cards.

pub mod card;
pub mod plan;
pub mod run;

pub use card::{cards, Card, Field, Kind, CARDS, PROGRAMS};
pub use plan::{free_name, plan, shown, suggest, Job, Value, Values};
pub use run::{run, Done, Failed};

#[cfg(test)]
mod tests;
