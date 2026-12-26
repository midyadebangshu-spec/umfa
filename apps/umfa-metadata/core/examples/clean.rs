//! Clean files from a terminal, to check the engine against real ones:
//! `cargo run --example clean -- photo.jpg`
fn main() {
    for path in std::env::args_os().skip(1) {
        let path = std::path::PathBuf::from(path);
        match umfa_metadata_core::inspect(&path) {
            Ok(report) => println!("{}: found {:?}, stays {:?}", path.display(), report.found, report.stays),
            Err(why) => println!("{}: {why}", path.display()),
        }
        match umfa_metadata_core::clean(&path, false) {
            Ok(copy) => println!("  saved {}", copy.display()),
            Err(why) => println!("  {why}"),
        }
    }
}
