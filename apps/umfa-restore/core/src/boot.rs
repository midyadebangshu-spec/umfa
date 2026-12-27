//! The startup files, where `/boot` is a partition of its own, as on an
//! encrypted install. A restore point covers only the main partition, so a copy
//! of these is kept inside it, and put back when the system goes back.
//!
//! Only the kernels, the files that go with them and GRUB's menu are touched.
//! GRUB's own program files stay as they are: they must match what the firmware
//! starts, which no restore changes.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Where the copy lies, from the top of a system
pub const KEPT: &str = "var/lib/umfa-restore/boot";

const MENU: &str = "grub/grub.cfg";
/// Beside its place until all are written. Not a name `is_startup_file` knows
const NEW: &str = ".umfa-new-";

fn is_startup_file(name: &str) -> bool {
    ["vmlinuz", "initrd.img", "System.map", "config-"].iter().any(|start| name.starts_with(start))
}

fn failed(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

/// What a folder holds of these, named from its top; the menu last
fn listed(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(failed(folder)(e)),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(failed(folder))?;
        let kind = entry.file_type().map_err(failed(folder))?;
        if !kind.is_dir() && entry.file_name().to_str().is_some_and(is_startup_file) {
            found.push(PathBuf::from(entry.file_name()));
        }
    }
    found.sort();
    if folder.join(MENU).is_file() {
        found.push(MENU.into());
    }
    Ok(found)
}

/// The same link, or a file of the same size written at the same time
fn same(a: &Path, b: &Path) -> bool {
    let (Ok(x), Ok(y)) = (a.symlink_metadata(), b.symlink_metadata()) else { return false };
    if x.is_symlink() || y.is_symlink() {
        return x.is_symlink() && y.is_symlink() && fs::read_link(a).ok() == fs::read_link(b).ok();
    }
    x.len() == y.len() && x.modified().ok() == y.modified().ok()
}

fn beside(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!("{NEW}{name}"))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    match fs::remove_file(to) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(to)(e)),
        _ => {}
    }
    if from.symlink_metadata().map_err(failed(from))?.is_symlink() {
        let target = fs::read_link(from).map_err(failed(from))?;
        return std::os::unix::fs::symlink(target, to).map_err(failed(to));
    }
    // Keeps who may read it; the time is kept too, to tell later that it is the same
    fs::copy(from, to).map_err(failed(to))?;
    let written = from.metadata().and_then(|m| m.modified()).map_err(failed(from))?;
    let file = fs::File::options().write(true).open(to).map_err(failed(to))?;
    file.set_modified(written).and_then(|()| file.sync_all()).map_err(failed(to))
}

/// What is ready to be put in place. Dropped without `commit`, it leaves no trace
pub struct Staged {
    to: PathBuf,
    changed: Vec<PathBuf>,
    gone: Vec<PathBuf>,
}

impl Staged {
    pub fn commit(mut self) -> Result<(), String> {
        for name in std::mem::take(&mut self.changed) {
            let place = self.to.join(name);
            fs::rename(beside(&place), &place).map_err(failed(&place))?;
        }
        for name in &self.gone {
            let place = self.to.join(name);
            fs::remove_file(&place).map_err(failed(&place))?;
        }
        Ok(())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        for name in &self.changed {
            let _ = fs::remove_file(beside(&self.to.join(name)));
        }
    }
}

/// Write what differs in `from` beside its place in `to`, changing nothing yet.
/// A `from` with no kernel is refused, so that nothing is ever emptied by mistake
pub fn stage(from: &Path, to: &Path) -> Result<Staged, String> {
    let wanted = listed(from)?;
    if !wanted.iter().any(|name| name.to_string_lossy().starts_with("vmlinuz-")) {
        return Err("There is no copy of the startup files to go back to".into());
    }
    let gone = listed(to)?.into_iter().filter(|name| !wanted.contains(name) && name != Path::new(MENU)).collect();
    let mut staged = Staged { to: to.to_path_buf(), changed: Vec::new(), gone };
    for name in wanted {
        let (source, place) = (from.join(&name), to.join(&name));
        if same(&source, &place) {
            continue;
        }
        if let Some(folder) = place.parent() {
            fs::create_dir_all(folder).map_err(failed(folder))?;
        }
        // Noted first, so a half-written file is cleared away if this fails
        staged.changed.push(name);
        copy(&source, &beside(&place))?;
    }
    Ok(staged)
}

/// Make `to` hold the startup files of `from`
pub fn mirror(from: &Path, to: &Path) -> Result<(), String> {
    stage(from, to)?.commit()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// A `/boot` with one kernel, and things that are not to be touched
    pub fn boot(folder: &Path, version: &str) {
        fs::create_dir_all(folder.join("grub/x86_64-efi")).unwrap();
        for name in ["vmlinuz", "initrd.img", "System.map", "config"] {
            fs::write(folder.join(format!("{name}-{version}")), format!("{name} {version}")).unwrap();
        }
        let link = folder.join("vmlinuz");
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(format!("vmlinuz-{version}"), link).unwrap();
        fs::write(folder.join(MENU), format!("menu {version}")).unwrap();
        fs::write(folder.join("grub/x86_64-efi/normal.mod"), format!("grub {version}")).unwrap();
        fs::write(folder.join("memtest86+x64.bin"), version).unwrap();
        // Two kernels are installed days apart. Written by a test, the files of
        // one length would share a time and be taken for the same
        let written = std::time::UNIX_EPOCH + std::time::Duration::from_secs(version.bytes().map(u64::from).sum::<u64>() * 86_400);
        for file in ["vmlinuz", "initrd.img", "System.map", "config"].map(|name| format!("{name}-{version}")).iter().map(String::as_str).chain([MENU]) {
            fs::File::options().write(true).open(folder.join(file)).unwrap().set_modified(written).unwrap();
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("umfa-boot-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    fn read(path: PathBuf) -> String {
        fs::read_to_string(path).unwrap_or_default()
    }

    #[test]
    fn keeps_kernels_and_the_menu_and_nothing_else() {
        let top = scratch("keeps");
        let (from, to) = (top.join("boot"), top.join("kept"));
        boot(&from, "7.0-1");
        mirror(&from, &to).unwrap();
        assert_eq!(listed(&to).unwrap(), listed(&from).unwrap());
        assert_eq!(listed(&to).unwrap().len(), 6);
        assert_eq!(fs::read_link(to.join("vmlinuz")).unwrap(), Path::new("vmlinuz-7.0-1"));
        assert!(!to.join("grub/x86_64-efi").exists() && !to.join("memtest86+x64.bin").exists());
        // What has not changed is not written again, so restore points share it
        let before = to.join("vmlinuz-7.0-1").metadata().unwrap().ino();
        mirror(&from, &to).unwrap();
        assert_eq!(to.join("vmlinuz-7.0-1").metadata().unwrap().ino(), before);
        fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn going_back_removes_newer_kernels_and_leaves_grub_itself() {
        let top = scratch("back");
        let (old, live) = (top.join("old"), top.join("boot"));
        boot(&old, "7.0-1");
        boot(&live, "7.0-2");
        let staged = stage(&old, &live).unwrap();
        // Nothing is different until it is committed
        assert_eq!(read(live.join(MENU)), "menu 7.0-2");
        staged.commit().unwrap();
        assert_eq!(read(live.join(MENU)), "menu 7.0-1");
        assert_eq!(read(live.join("initrd.img-7.0-1")), "initrd.img 7.0-1");
        assert!(!live.join("vmlinuz-7.0-2").exists() && !live.join("initrd.img-7.0-2").exists());
        assert_eq!(read(live.join("grub/x86_64-efi/normal.mod")), "grub 7.0-2");
        assert_eq!(read(live.join("memtest86+x64.bin")), "7.0-2");
        fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn leaves_no_trace_when_dropped_and_never_empties_anything() {
        let top = scratch("trace");
        let (old, live) = (top.join("old"), top.join("boot"));
        boot(&old, "7.0-1");
        boot(&live, "7.0-2");
        drop(stage(&old, &live).unwrap());
        assert!(fs::read_dir(&live).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(NEW)));
        assert!(stage(&top.join("nothing"), &live).is_err());
        assert_eq!(read(live.join("vmlinuz-7.0-2")), "vmlinuz 7.0-2");
        fs::remove_dir_all(top).unwrap();
    }
}
