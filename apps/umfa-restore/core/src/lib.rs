//! Restore points, made by Snapper, and going back to one of them.
//!
//! The disk is Btrfs: the system is the subvolume `@`, the restore points lie in
//! `@snapshots`, and Home is apart in `@home`, so going back never touches a
//! person's files. To go back, `@` is moved aside and a copy of the restore point
//! takes its name; it is what starts at the next restart. Where `/boot` is apart,
//! a copy of it goes along (see `boot`). No Qt here.

pub mod boot;
pub mod disk;
pub mod history;
pub mod menu;
pub mod points;
pub mod setup;
