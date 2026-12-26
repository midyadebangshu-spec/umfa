use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use umfa_winhelper_core::{dark, file, known, outcome, screen, Action, Outcome, Places, State, PATIENCE};

/// A folder of its own for each test, removed afterwards
struct Sandbox(PathBuf);

impl Sandbox {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("umfa-winhelper-{}-{name}", std::process::id()));
        fs::create_dir_all(path.join("bin")).unwrap();
        fs::create_dir_all(path.join("apps")).unwrap();
        fs::create_dir_all(path.join("flatpak")).unwrap();
        Sandbox(path)
    }

    fn write(&self, name: &str, contents: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, contents).unwrap();
        path
    }

    fn places(&self) -> Places {
        Places { path: vec![self.0.join("bin")], applications: vec![self.0.join("apps")], flatpaks: vec![self.0.join("flatpak")] }
    }

    fn with_wine(&self) -> &Self {
        let wine = self.write("bin/wine", b"#!/bin/sh\n");
        fs::set_permissions(wine, fs::Permissions::from_mode(0o755)).unwrap();
        self
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The smallest file that reads as a Windows program
fn pe(machine: u16, traits: u16) -> Vec<u8> {
    let mut bytes = vec![0u8; 128];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[60..64].copy_from_slice(&64u32.to_le_bytes());
    bytes[64..68].copy_from_slice(b"PE\0\0");
    bytes[68..70].copy_from_slice(&machine.to_le_bytes());
    bytes[86..88].copy_from_slice(&traits.to_le_bytes());
    bytes
}

const X64: u16 = 0x8664;
const MSI: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

#[test]
fn files_are_judged_by_their_contents() {
    let sandbox = Sandbox::new("kinds");
    let kind = |name: &str, contents: &[u8]| file::kind(&sandbox.write(name, contents)).unwrap();
    assert_eq!(kind("a.exe", &pe(X64, 0x22)), file::Kind::Program);
    assert_eq!(kind("b.exe", &pe(0x014C, 0x102)), file::Kind::Program);
    assert_eq!(kind("c.dll", &pe(X64, 0x2022)), file::Kind::Library);
    assert_eq!(kind("d.exe", &pe(0xAA64, 0x22)), file::Kind::ForArm);
    assert_eq!(kind("e.exe", b"MZ"), file::Kind::OldProgram);
    assert_eq!(kind("f.msi", &MSI), file::Kind::Installer);
    // The same packaging is used by old Office documents
    assert_eq!(kind("g.doc", &MSI), file::Kind::NotWindows);
    assert_eq!(kind("h.exe", b"<html>not found</html>"), file::Kind::NotWindows);
    assert_eq!(kind("i.exe", b""), file::Kind::NotWindows);
}

#[test]
fn a_header_that_points_past_the_end_is_not_trusted() {
    let sandbox = Sandbox::new("short");
    let mut bytes = pe(X64, 0x22);
    bytes[60..64].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(file::kind(&sandbox.write("a.exe", &bytes)).unwrap(), file::Kind::OldProgram);
}

#[test]
fn common_installers_are_recognised() {
    for (name, expected) in [
        ("ChromeSetup.exe", "Google Chrome"),
        ("vlc-3.0.21-win64.exe", "VLC"),
        ("npp.8.7.Installer.x64.exe", "Notepad++"),
        ("7z2408-x64.msi", "7-Zip"),
        ("winrar-x64-701.exe", "WinRAR"),
        ("OfficeSetup.exe", "Microsoft Office"),
        ("LibreOffice_25.2.0_Win_x86-64.msi", "LibreOffice"),
        ("SteamSetup.exe", "Steam"),
        ("Discord Setup.exe", "Discord"),
        ("ZoomInstallerFull.exe", "Zoom"),
        ("tsetup-x64.5.9.exe", "Telegram"),
        ("AcroRdrDC2500120.exe", "Adobe Acrobat Reader"),
        ("paint.net.5.1.install.x64.exe", "Paint.NET"),
        ("VSCodeUserSetup-x64-1.96.exe", "Visual Studio Code"),
        ("ccsetup630.exe", "CCleaner"),
    ] {
        assert_eq!(known::find(name).map(|k| k.windows_name), Some(expected), "{name}");
    }
}

#[test]
fn look_alike_names_are_left_alone() {
    for name in ["setup.exe", "install.msi", "ZoomIt.exe", "Steamless.exe", "officetool-crack.exe", "signalgen.exe", "operation.exe", "game.exe"] {
        assert_eq!(known::find(name).map(|k| k.windows_name), None, "{name}");
    }
}

#[test]
fn a_program_can_be_run_only_through_the_button() {
    let sandbox = Sandbox::new("run");
    let path = sandbox.with_wine().write("My Game.exe", &pe(X64, 0x22));
    let shown = screen(&path, &sandbox.places());
    assert_eq!(shown.state, State::Ready);
    assert_eq!(shown.detail, format!("Windows program · 128 bytes · in {}", sandbox.0.file_name().unwrap().to_string_lossy()));
    assert!(shown.suggestion.is_none());
    let run = shown.run.unwrap();
    assert_eq!(run.program, sandbox.0.join("bin/wine"));
    // The whole name is one argument, spaces and all
    assert_eq!(run.args, [path.clone().into_os_string()]);
    assert_eq!(run.folder.as_deref(), path.parent());
}

#[test]
fn an_installer_package_goes_through_wine_start() {
    let sandbox = Sandbox::new("msi");
    let path = sandbox.with_wine().write("tool.msi", &MSI);
    let run = screen(&path, &sandbox.places()).run.unwrap();
    assert_eq!(run.args, [OsString::from("start"), "/wait".into(), "/unix".into(), path.into()]);
}

#[test]
fn a_missing_wine_is_said_out_loud() {
    let sandbox = Sandbox::new("nowine");
    let path = sandbox.write("game.exe", &pe(X64, 0x22));
    let shown = screen(&path, &sandbox.places());
    assert_eq!(shown.state, State::NoWine);
    assert!(shown.message.contains("Wine"));
    assert!(shown.run.is_none());
}

#[test]
fn a_wine_that_cannot_be_executed_does_not_count() {
    let sandbox = Sandbox::new("notexec");
    sandbox.write("bin/wine", b"");
    assert_eq!(sandbox.places().wine(), None);
}

#[test]
fn what_cannot_run_is_not_offered() {
    let sandbox = Sandbox::new("stopped");
    sandbox.with_wine();
    for path in [
        sandbox.write("VLC.exe", b"not a program"),
        sandbox.write("part.dll", &pe(X64, 0x2000)),
        sandbox.0.join("gone.exe"),
        // A folder with a program's name
        sandbox.0.join("apps"),
    ] {
        let shown = screen(&path, &sandbox.places());
        assert_eq!(shown.state, State::Stopped, "{path:?}");
        assert!(!shown.message.is_empty());
        assert!(shown.run.is_none());
        assert!(shown.suggestion.is_none());
    }
}

#[test]
fn an_alternative_is_fetched_or_opened() {
    let sandbox = Sandbox::new("flatpak");
    let path = sandbox.with_wine().write("vlc-3.0.21-win64.exe", &pe(X64, 0x22));
    let shown = screen(&path, &sandbox.places()).suggestion.unwrap();
    assert_eq!((shown.title.as_str(), shown.button.as_str()), ("Use VLC instead", "Get VLC"));
    assert_eq!(shown.action.unwrap().args, [OsString::from("appstream://org.videolan.VLC")]);

    fs::create_dir_all(sandbox.0.join("flatpak/org.videolan.VLC/current")).unwrap();
    let shown = screen(&path, &sandbox.places()).suggestion.unwrap();
    assert_eq!((shown.title.as_str(), shown.button.as_str()), ("VLC is already here", "Open VLC"));
    assert_eq!(shown.action.unwrap().args, [OsString::from("run"), "org.videolan.VLC".into()]);
}

#[test]
fn a_part_of_umfa_is_opened_only_if_it_is_there() {
    let sandbox = Sandbox::new("desktop");
    let path = sandbox.with_wine().write("winrar-x64.exe", &pe(X64, 0x22));
    let shown = screen(&path, &sandbox.places()).suggestion.unwrap();
    assert!(shown.button.is_empty() && shown.action.is_none());

    let entry = sandbox.write("apps/org.kde.ark.desktop", b"[Desktop Entry]\n");
    let shown = screen(&path, &sandbox.places()).suggestion.unwrap();
    assert_eq!(shown.button, "Open Ark");
    assert_eq!(shown.action.unwrap().args, [OsString::from("exec"), entry.into()]);
}

#[test]
fn a_relative_name_cannot_pose_as_an_option() {
    let shown = screen(Path::new("-h.exe"), &Sandbox::new("relative").places());
    assert_eq!(shown.file_name, "-h.exe");
}

#[test]
fn colours_start_dark() {
    assert!(dark(""));
    assert!(dark("[General]\nColorScheme=UmfaDark\n"));
    assert!(!dark("[General]\nColorScheme=UmfaLight\n"));
    assert!(dark("[Other]\nColorScheme=UmfaLight\n"));
}

#[test]
fn the_desktop_file_and_the_defaults_name_the_same_types() {
    let entry = include_str!("../../data/org.umfa.winhelper.desktop");
    let listed: Vec<&str> = entry.lines().find_map(|l| l.strip_prefix("MimeType=")).unwrap().split(';').filter(|t| !t.is_empty()).collect();
    let defaults: Vec<&str> =
        include_str!("../../data/mimeapps.list").lines().filter_map(|l| l.strip_suffix("=org.umfa.winhelper.desktop")).collect();
    assert_eq!(listed, defaults);
}

#[test]
fn only_an_early_error_counts_as_a_failure() {
    let early = Duration::from_secs(2);
    assert_eq!(outcome(None, early), Outcome::Waiting);
    assert_eq!(outcome(None, PATIENCE), Outcome::Close);
    assert_eq!(outcome(Some(true), early), Outcome::Close);
    assert_eq!(outcome(Some(false), early), Outcome::Failed);
    assert_eq!(outcome(Some(false), PATIENCE), Outcome::Close);
}

#[test]
fn starting_passes_the_file_and_its_folder_to_wine() {
    let sandbox = Sandbox::new("start");
    let wine = sandbox.write("bin/wine", b"#!/bin/sh\nprintf '%s\\n' \"$PWD\" \"$@\" > started\n");
    fs::set_permissions(wine, fs::Permissions::from_mode(0o755)).unwrap();
    let path = sandbox.write("a b.exe", &pe(X64, 0x22));
    let run: Action = screen(&path, &sandbox.places()).run.unwrap();
    assert!(run.start().unwrap().wait().unwrap().success());
    let said = fs::read_to_string(sandbox.0.join("started")).unwrap();
    assert_eq!(said, format!("{}\n{}\n", fs::canonicalize(&sandbox.0).unwrap().display(), path.display()));
}
