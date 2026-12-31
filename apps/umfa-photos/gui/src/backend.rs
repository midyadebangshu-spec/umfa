//! The object the screens talk to. The work is in `umfa_photos_core`, on a
//! thread of its own.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, look)]
        #[qproperty(QString, told)]
        /// Empty on the Lite level, which has no glass
        #[qproperty(QString, glass_source, cxx_name = "glassSource")]
        type Backend = super::BackendRust;

        /// The photos and the sidebar. `start` is the photo to show, or -1
        #[qsignal]
        fn listed(self: Pin<&mut Backend>, list: &QString, start: i32);
        #[qsignal]
        fn detailed(self: Pin<&mut Backend>, details: &QString);
        #[qsignal]
        fn printers(self: Pin<&mut Backend>, list: &QString);
        /// More than one phone is connected: which one?
        #[qsignal]
        fn phones(self: Pin<&mut Backend>, list: &QString);
        /// An edit was written, or could not be
        #[qsignal]
        fn saved(self: Pin<&mut Backend>, done: bool);
        #[qsignal]
        fn words(self: Pin<&mut Backend>, found: &QString);

        #[qinvokable]
        fn start(self: Pin<&mut Self>);
        /// A folder, a photo, "favourites", or "" for Pictures
        #[qinvokable]
        fn open(self: Pin<&mut Self>, what: &QString);
        #[qinvokable]
        fn details(self: Pin<&mut Self>, index: i32);
        #[qinvokable]
        fn favourite(self: Pin<&mut Self>, index: i32);
        #[qinvokable]
        fn bin(self: Pin<&mut Self>, index: i32);
        #[qinvokable]
        #[cxx_name = "removeLocation"]
        fn remove_location(self: Pin<&mut Self>, index: i32);
        #[qinvokable]
        fn wallpaper(self: Pin<&mut Self>, index: i32);
        /// `device` is "" until one of several phones has been chosen
        #[qinvokable]
        #[cxx_name = "sendToPhone"]
        fn send_to_phone(self: Pin<&mut Self>, index: i32, device: &QString);
        /// Writes the photo, edited as `edit` says, beside the original
        #[qinvokable]
        #[cxx_name = "saveCopy"]
        fn save_copy(self: Pin<&mut Self>, index: i32, edit: &QString);
        /// Copies the words in the part of the photo dragged over
        #[qinvokable]
        #[cxx_name = "readWords"]
        fn read_words(self: Pin<&mut Self>, index: i32, edit: &QString);
        /// The Bin itself is looked into in Files
        #[qinvokable]
        #[cxx_name = "showBin"]
        fn show_bin(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "askPrinters"]
        fn ask_printers(self: Pin<&mut Self>);
        #[qinvokable]
        #[cxx_name = "printPhoto"]
        fn print_photo(self: Pin<&mut Self>, index: i32, printer: &QString, copies: i32);
        /// Called by a QML timer; passes on what the thread has to say
        #[qinvokable]
        fn poll(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::json;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use crate::codec;
use umfa_photos_core::edit::Edit;
use umfa_photos_core::session::{Session, FAVOURITES};
use umfa_photos_core::{from_argument, library, phone, print, words};

pub enum Ask {
    Open(String),
    Details(i32),
    Favourite(i32),
    Bin(i32),
    RemoveLocation(i32),
    Wallpaper(i32),
    Phone(i32, String),
    Save(i32, String),
    Read(i32, String),
    Printers,
    Print(i32, String, u32),
}

pub enum Reply {
    Look(String),
    Told(String),
    Listed(String, i32),
    Detailed(String),
    Phones(String),
    Printers(String),
    Saved(bool),
    Words(String),
}

pub struct BackendRust {
    look: QString,
    told: QString,
    glass_source: QString,
    asks: Option<Sender<Ask>>,
    replies: Option<Receiver<Reply>>,
}

const GLASS: &str = "qrc:/umfa/widgets/org.umfa.home/contents/ui/LiquidGlass.qml";

/// The person's chosen level in Settings
fn on_lite(config: &std::path::Path) -> bool {
    let text = std::fs::read_to_string(config.join("umfarc")).unwrap_or_default();
    let general = text.split("\n[").find(|part| part.starts_with("General]") || part.starts_with("[General]"));
    general.is_some_and(|part| part.lines().any(|line| line == "VisualLevel=Lite"))
}

fn folder(variable: &str, or: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(or))
}

impl Default for BackendRust {
    fn default() -> Self {
        let lite = on_lite(&folder("XDG_CONFIG_HOME", ".config"));
        BackendRust { look: QString::default(), told: QString::default(), glass_source: QString::from(if lite { "" } else { GLASS }), asks: None, replies: None }
    }
}

fn work(asks: Receiver<Ask>, replies: Sender<Reply>) {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let pictures = library::pictures(&home, &folder("XDG_CONFIG_HOME", ".config"));
    let store = folder("XDG_DATA_HOME", ".local/share").join("umfa/photos.json");
    let mut session = Session::new(pictures, store);
    let here = std::env::current_dir().unwrap_or_else(|_| "/".into());
    // What Files hands over is a path or a file:// address
    let named = |what: &str| {
        if what.is_empty() || what == FAVOURITES {
            what.to_string()
        } else {
            from_argument(&OsString::from(what), &here).to_string_lossy().into_owned()
        }
    };
    let look = umfa_monitor_core::look(std::env::var("UMFA_THEME").ok().as_deref());
    let _ = replies.send(Reply::Look(look.to_string()));
    let list = |session: &Session, start: Option<usize>| Reply::Listed(session.list().to_string(), start.map_or(-1, |s| s as i32));

    let first = std::env::args_os().nth(1).map(|a| from_argument(&a, &here).to_string_lossy().into_owned()).unwrap_or_default();
    let start = session.open(&first);
    let _ = replies.send(list(&session, start));
    let mut told = 0;
    loop {
        let said = session.told();
        if said["told"] != told {
            told = said["told"].as_u64().unwrap_or(0);
            let _ = replies.send(Reply::Told(said.to_string()));
        }
        let Ok(ask) = asks.recv() else { return };
        let sent = match ask {
            Ask::Open(what) => {
                let start = session.open(&named(&what));
                replies.send(list(&session, start))
            }
            Ask::Details(index) => replies.send(Reply::Detailed(session.details(index).to_string())),
            Ask::Favourite(index) => {
                session.favourite(index);
                replies.send(list(&session, None))
            }
            Ask::Bin(index) => {
                session.bin(index, library::bin);
                replies.send(list(&session, None))
            }
            Ask::RemoveLocation(index) => {
                session.remove_location(index);
                replies.send(Reply::Detailed(session.details(index).to_string()))
            }
            Ask::Wallpaper(index) => {
                session.wallpaper(index);
                Ok(())
            }
            Ask::Phone(index, device) => {
                let several = session.send_to_phone(index, &device, phone::connected, phone::send);
                if several.is_empty() {
                    Ok(())
                } else {
                    let list: Vec<_> = several.iter().map(|p| json!({ "id": p.id, "name": p.name })).collect();
                    replies.send(Reply::Phones(json!(list).to_string()))
                }
            }
            Ask::Save(index, edit) => {
                let edit = Edit::from_json(&serde_json::from_str(&edit).unwrap_or_default());
                let made = session.save_copy(index, &edit, codec::load, codec::save);
                // The copy is what is shown next
                let shown = made.as_ref().map_or(Ok(()), |path| {
                    let start = session.open(&path.to_string_lossy());
                    replies.send(list(&session, start))
                });
                shown.and_then(|()| replies.send(Reply::Saved(made.is_some())))
            }
            Ask::Read(index, edit) => {
                let edit = Edit::from_json(&serde_json::from_str(&edit).unwrap_or_default());
                // The person's own, and emptied when they log out
                let scratch = folder("XDG_RUNTIME_DIR", ".cache");
                let keyboards = std::fs::read_to_string(folder("XDG_CONFIG_HOME", ".config").join("kxkbrc")).unwrap_or_default();
                let found = session.read_words(index, &edit, &scratch, codec::load, codec::save, |cut| words::read(cut, &keyboards));
                replies.send(Reply::Words(found.unwrap_or_default()))
            }
            Ask::Printers => {
                let (all, usual) = print::printers();
                replies.send(Reply::Printers(json!({ "all": all, "usual": usual }).to_string()))
            }
            Ask::Print(index, printer, copies) => {
                session.print(index, &printer, copies);
                Ok(())
            }
        };
        if sent.is_err() {
            return;
        }
    }
}

impl qobject::Backend {
    pub fn start(mut self: Pin<&mut Self>) {
        let (asks, waiting) = channel();
        let (finished, replies) = channel();
        std::thread::spawn(move || work(waiting, finished));
        self.as_mut().rust_mut().asks = Some(asks);
        self.as_mut().rust_mut().replies = Some(replies);
    }

    fn ask(&self, ask: Ask) {
        if let Some(asks) = &self.rust().asks {
            let _ = asks.send(ask);
        }
    }

    pub fn open(self: Pin<&mut Self>, what: &QString) {
        self.ask(Ask::Open(what.to_string()));
    }

    pub fn details(self: Pin<&mut Self>, index: i32) {
        self.ask(Ask::Details(index));
    }

    pub fn favourite(self: Pin<&mut Self>, index: i32) {
        self.ask(Ask::Favourite(index));
    }

    pub fn bin(self: Pin<&mut Self>, index: i32) {
        self.ask(Ask::Bin(index));
    }

    pub fn remove_location(self: Pin<&mut Self>, index: i32) {
        self.ask(Ask::RemoveLocation(index));
    }

    pub fn wallpaper(self: Pin<&mut Self>, index: i32) {
        self.ask(Ask::Wallpaper(index));
    }

    pub fn send_to_phone(self: Pin<&mut Self>, index: i32, device: &QString) {
        self.ask(Ask::Phone(index, device.to_string()));
    }

    pub fn save_copy(self: Pin<&mut Self>, index: i32, edit: &QString) {
        self.ask(Ask::Save(index, edit.to_string()));
    }

    pub fn read_words(self: Pin<&mut Self>, index: i32, edit: &QString) {
        self.ask(Ask::Read(index, edit.to_string()));
    }

    pub fn show_bin(self: Pin<&mut Self>) {
        std::thread::spawn(|| std::process::Command::new("xdg-open").arg("trash:/").status());
    }

    pub fn ask_printers(self: Pin<&mut Self>) {
        self.ask(Ask::Printers);
    }

    pub fn print_photo(self: Pin<&mut Self>, index: i32, printer: &QString, copies: i32) {
        self.ask(Ask::Print(index, printer.to_string(), copies.clamp(1, 99) as u32));
    }

    pub fn poll(mut self: Pin<&mut Self>) {
        let arrived: Vec<Reply> = self.rust().replies.as_ref().map(|r| r.try_iter().collect()).unwrap_or_default();
        for reply in arrived {
            match reply {
                Reply::Look(look) => self.as_mut().set_look(QString::from(&look)),
                Reply::Told(told) => self.as_mut().set_told(QString::from(&told)),
                Reply::Listed(list, start) => self.as_mut().listed(&QString::from(&list), start),
                Reply::Detailed(details) => self.as_mut().detailed(&QString::from(&details)),
                Reply::Phones(list) => self.as_mut().phones(&QString::from(&list)),
                Reply::Printers(list) => self.as_mut().printers(&QString::from(&list)),
                Reply::Saved(done) => self.as_mut().saved(done),
                Reply::Words(found) => self.as_mut().words(&QString::from(found.as_str())),
            }
        }
    }
}
