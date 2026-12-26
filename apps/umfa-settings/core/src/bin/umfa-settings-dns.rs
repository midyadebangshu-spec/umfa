//! The one thing Settings does as administrator: switching Private DNS.
//!
//!     umfa-settings-dns off|quad9|cloudflare|adguard|nextdns:<ID>     (with pkexec)

fn main() {
    let choice: Vec<String> = std::env::args().skip(1).collect();
    let done = match choice.as_slice() {
        [choice] => umfa_settings_core::dns::switch(choice),
        _ => Err("Use: umfa-settings-dns off|quad9|cloudflare|adguard|nextdns:<ID>".into()),
    };
    if let Err(error) = done {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
