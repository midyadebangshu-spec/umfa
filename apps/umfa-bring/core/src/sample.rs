//! Made-up drives with made-up files, for trying the screens. Nothing of this
//! computer's is read, and what is copied goes into a made-up Home.

use crate::drives::Drive;
use crate::session::Computer;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Sample {
    at: PathBuf,
}

/// Each file takes no room on the disk, however large it says it is
fn file(at: &Path, size: u64) {
    fs::create_dir_all(at.parent().unwrap_or(at)).expect("the sample's folders");
    fs::File::create(at).and_then(|f| f.set_len(size)).expect("the sample's files");
}

impl Sample {
    /// Lays the drives out under `at`, which is made anew
    pub fn new(at: &Path) -> Sample {
        let _ = fs::remove_dir_all(at);
        let asha = at.join("c/Users/Asha");
        for (name, size) in [
            ("Documents/Tax/return 2025.pdf", 420_000),
            ("Documents/Résumé.docx", 38_000),
            ("Documents/ঠিকানা.txt", 120),
            ("Documents/draft.docx", 0),
            ("Pictures/Puja 2025/IMG_0001.jpg", 4_200_000),
            ("Pictures/Puja 2025/IMG_0002.jpg", 3_900_000),
            ("Music/song.mp3", 5_100_000),
            ("Videos/wedding.mp4", 48_000_000),
            ("OneDrive/Desktop/to do.txt", 300),
            ("Downloads/setup.exe", 12_000_000),
            ("Projects/site/index.html", 900),
        ] {
            file(&asha.join(name), size);
        }
        crate::browsers::made_up(&asha);
        file(&at.join("c/Users/Ravi/Documents/notes.txt"), 2_000);
        for (name, size) in [("Films/Holiday.mp4", 70_000_000), ("College/thesis.pdf", 2_400_000), ("fees.xlsx", 14_000)] {
            file(&at.join("d").join(name), size);
        }
        fs::create_dir_all(at.join("home")).expect("the sample's Home");
        Sample { at: at.into() }
    }

    pub fn home(&self) -> PathBuf {
        self.at.join("home")
    }
}

impl Computer for Sample {
    fn drives(&mut self) -> Vec<Drive> {
        let drive = |device: &str, label: &str, model: &str, size, locked| Drive {
            device: device.into(),
            label: label.into(),
            model: model.into(),
            size,
            locked,
            mounted: None,
        };
        vec![
            drive("c", "Windows", "Samsung SSD", 255_000_000_000, false),
            drive("d", "Data", "Samsung SSD", 500_000_000_000, false),
            drive("e", "", "SanDisk Ultra", 64_000_000_000, true),
        ]
    }

    fn open(&mut self, drive: &Drive) -> Option<PathBuf> {
        Some(self.at.join(&drive.device))
    }

    fn close(&mut self) {}

    fn free(&self, _: &Path) -> u64 {
        80_000_000_000
    }
}
