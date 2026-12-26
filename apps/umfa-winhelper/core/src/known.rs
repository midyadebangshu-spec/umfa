//! Common Windows programs and what to use instead. Matched by file name alone,
//! so the screen says "looks like" and running the file stays possible.
//!
//! Flathub IDs were checked against flathub.org on 2026-12-26.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Flathub(&'static str),
    /// Already part of Umfa: the name of its .desktop file
    Desktop(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Advice {
    /// The same program, made for Linux
    Same { name: &'static str, source: Source },
    /// A different program that does the job
    Other { name: &'static str, source: Source, does: &'static str },
    /// Nothing to install
    Unneeded(&'static str),
}

#[derive(Debug)]
pub struct Known {
    /// File names start with one of these, once reduced to lowercase letters and digits
    keys: &'static [&'static str],
    pub windows_name: &'static str,
    pub advice: Advice,
}

use Advice::{Other, Same, Unneeded};
use Source::{Desktop, Flathub};

const FIREFOX: Source = Desktop("firefox.desktop");
const DRIVERS: &str = "This looks like a Windows driver tool. Windows drivers do not work on Linux, which brings its own.";
const CARE: &str = "This looks like a tool for looking after Windows. There is nothing for it to do on Umfa.";

macro_rules! known {
    ($windows:literal, [$($key:literal),+], $advice:expr) => {
        Known { keys: &[$($key),+], windows_name: $windows, advice: $advice }
    };
}

const KNOWN: &[Known] = &[
    known!("Google Chrome", ["chrome", "googlechrome"], Other { name: "Firefox", source: FIREFOX, does: "browses the web" }),
    known!("Microsoft Edge", ["microsoftedge", "msedge"], Other { name: "Firefox", source: FIREFOX, does: "browses the web" }),
    known!("Opera", ["opera"], Other { name: "Firefox", source: FIREFOX, does: "browses the web" }),
    known!("Firefox", ["firefox"], Same { name: "Firefox", source: FIREFOX }),
    known!("Thunderbird", ["thunderbird"], Same { name: "Thunderbird", source: Flathub("org.mozilla.thunderbird") }),
    known!("Outlook", ["outlook"], Other { name: "Thunderbird", source: Flathub("org.mozilla.thunderbird"), does: "handles email and calendars" }),
    known!("Microsoft Office", ["office", "microsoftoffice", "officedeploymenttool"], Other { name: "ONLYOFFICE", source: Flathub("org.onlyoffice.desktopeditors"), does: "opens and saves Word, Excel and PowerPoint files" }),
    known!("LibreOffice", ["libreoffice"], Same { name: "LibreOffice", source: Flathub("org.libreoffice.LibreOffice") }),
    known!("Adobe Acrobat Reader", ["acrobat", "acrordr", "acrordrdc", "adobereader", "readerdc", "reader64"], Other { name: "Documents", source: Desktop("org.umfa.documents.desktop"), does: "reads and marks up PDF files" }),
    known!("Foxit Reader", ["foxit"], Other { name: "Documents", source: Desktop("org.umfa.documents.desktop"), does: "reads and marks up PDF files" }),
    known!("7-Zip", ["7z", "7zip"], Other { name: "Ark", source: Desktop("org.kde.ark.desktop"), does: "opens and makes zip, 7z and rar files" }),
    known!("WinRAR", ["winrar", "wrar"], Other { name: "Ark", source: Desktop("org.kde.ark.desktop"), does: "opens zip, 7z and rar files" }),
    known!("WinZip", ["winzip"], Other { name: "Ark", source: Desktop("org.kde.ark.desktop"), does: "opens and makes zip files" }),
    known!("Notepad++", ["npp", "notepad"], Other { name: "Kate", source: Desktop("org.kde.kate.desktop"), does: "edits text and code" }),
    known!("KeePass", ["keepass"], Other { name: "KeePassXC", source: Desktop("org.keepassxc.KeePassXC.desktop"), does: "opens the same password files" }),
    known!("PuTTY", ["putty"], Other { name: "Konsole", source: Desktop("org.kde.konsole.desktop"), does: "connects to other computers with the ssh command" }),
    known!("VLC", ["vlc", "vlcmediaplayer"], Same { name: "VLC", source: Flathub("org.videolan.VLC") }),
    known!("GIMP", ["gimp"], Same { name: "GIMP", source: Flathub("org.gimp.GIMP") }),
    known!("Photoshop", ["photoshop", "adobephotoshop"], Other { name: "GIMP", source: Flathub("org.gimp.GIMP"), does: "edits photos, though it works differently" }),
    known!("Paint.NET", ["paintnet"], Other { name: "Pinta", source: Flathub("com.github.PintaProject.Pinta"), does: "is a simple picture editor much like it" }),
    known!("Inkscape", ["inkscape"], Same { name: "Inkscape", source: Flathub("org.inkscape.Inkscape") }),
    known!("Illustrator", ["illustrator", "adobeillustrator"], Other { name: "Inkscape", source: Flathub("org.inkscape.Inkscape"), does: "draws vector graphics" }),
    known!("Krita", ["krita"], Same { name: "Krita", source: Flathub("org.kde.krita") }),
    known!("Blender", ["blender"], Same { name: "Blender", source: Flathub("org.blender.Blender") }),
    known!("Kdenlive", ["kdenlive"], Same { name: "Kdenlive", source: Flathub("org.kde.kdenlive") }),
    known!("Premiere Pro", ["premiere", "adobepremiere"], Other { name: "Kdenlive", source: Flathub("org.kde.kdenlive"), does: "edits video" }),
    known!("Audacity", ["audacity"], Same { name: "Audacity", source: Flathub("org.audacityteam.Audacity") }),
    known!("OBS Studio", ["obsstudio"], Same { name: "OBS Studio", source: Flathub("com.obsproject.Studio") }),
    known!("HandBrake", ["handbrake"], Same { name: "HandBrake", source: Flathub("fr.handbrake.ghb") }),
    known!("qBittorrent", ["qbittorrent"], Same { name: "qBittorrent", source: Flathub("org.qbittorrent.qBittorrent") }),
    known!("uTorrent", ["utorrent", "bittorrent"], Other { name: "qBittorrent", source: Flathub("org.qbittorrent.qBittorrent"), does: "downloads torrents, without adverts" }),
    known!("Steam", ["steam"], Same { name: "Steam", source: Flathub("com.valvesoftware.Steam") }),
    known!("Epic Games Launcher", ["epicinstaller", "epicgameslauncher"], Other { name: "Heroic", source: Flathub("com.heroicgameslauncher.hgl"), does: "plays games from your Epic library" }),
    known!("GOG Galaxy", ["goggalaxy"], Other { name: "Heroic", source: Flathub("com.heroicgameslauncher.hgl"), does: "plays games from your GOG library" }),
    known!("Discord", ["discord"], Same { name: "Discord", source: Flathub("com.discordapp.Discord") }),
    known!("Telegram", ["telegram", "tsetup"], Same { name: "Telegram", source: Flathub("org.telegram.desktop") }),
    known!("Signal", ["signal"], Same { name: "Signal", source: Flathub("org.signal.Signal") }),
    known!("Slack", ["slack"], Same { name: "Slack", source: Flathub("com.slack.Slack") }),
    known!("Zoom", ["zoom"], Same { name: "Zoom", source: Flathub("us.zoom.Zoom") }),
    known!("Microsoft Teams", ["teams", "msteams", "microsoftteams"], Other { name: "Portal for Teams", source: Flathub("com.github.IsmaelMartinez.teams_for_linux"), does: "opens Teams meetings and chats (it is not made by Microsoft)" }),
    known!("Spotify", ["spotify"], Same { name: "Spotify", source: Flathub("com.spotify.Client") }),
    known!("AnyDesk", ["anydesk"], Same { name: "AnyDesk", source: Flathub("com.anydesk.Anydesk") }),
    known!("Visual Studio Code", ["vscode"], Same { name: "Visual Studio Code", source: Flathub("com.visualstudio.code") }),
    known!("GeForce Experience", ["geforceexperience", "nvidiaapp"], Unneeded(DRIVERS)),
    known!("AMD Software", ["amdsoftware"], Unneeded(DRIVERS)),
    known!("Driver Booster", ["driverbooster"], Unneeded(DRIVERS)),
    known!("CCleaner", ["ccleaner", "ccsetup"], Unneeded(CARE)),
];

/// Words that may follow a program's name in an installer's file name
const FOLLOWERS: &[&str] = &[
    "setup", "install", "win", "x64", "x86", "amd64", "portable", "desktop", "standalone", "offline", "online", "web", "user",
    "full", "stable", "latest", "en",
];

/// The longest name that fits wins. Anything else may follow a name only as a
/// version number or an installer word, so "ZoomIt" is not taken for Zoom.
pub fn find(file_name: &str) -> Option<&'static Known> {
    let stem = file_name.rsplit_once('.').map_or(file_name, |(stem, _)| stem);
    let plain: String = stem.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect();
    KNOWN
        .iter()
        .flat_map(|known| known.keys.iter().map(move |key| (known, key)))
        .filter(|(_, key)| {
            plain.strip_prefix(**key).is_some_and(|rest| {
                rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_digit()) || FOLLOWERS.iter().any(|word| rest.starts_with(word))
            })
        })
        .max_by_key(|(_, key)| key.len())
        .map(|(known, _)| known)
}
