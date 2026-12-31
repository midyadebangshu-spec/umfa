//! Looking at photos: the folders, what each photo says about itself, the
//! favourites and the Bin. No Qt here.

pub mod edit;
pub mod exif;
pub mod library;
pub mod phone;
pub mod session;
pub mod words;

// The same printing as Documents: the file is handed to CUPS
#[path = "../../../umfa-documents/core/src/print.rs"]
pub mod print;

pub use umfa_quicklook_core::{address, from_argument};

#[cfg(test)]
pub(crate) mod test;
