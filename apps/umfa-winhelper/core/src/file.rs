//! What a file really is, read from its first bytes rather than trusted from its name.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Program,
    /// DOS and 16-bit Windows programs
    OldProgram,
    /// A .msi package
    Installer,
    /// A .dll and its relatives: a part of a program, not one that can be started
    Library,
    /// Built for ARM processors, which Wine on an ordinary PC cannot run
    ForArm,
    /// The name says Windows, the contents do not
    NotWindows,
}

const COMPOUND_FILE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const IS_DLL: u16 = 0x2000;

/// Reads up to `buffer.len()` bytes at `offset` and says how many there were
fn read_at(file: &mut File, offset: u64, buffer: &mut [u8]) -> io::Result<usize> {
    file.seek(SeekFrom::Start(offset))?;
    let mut filled = 0;
    while filled < buffer.len() {
        match file.read(&mut buffer[filled..])? {
            0 => break,
            n => filled += n,
        }
    }
    Ok(filled)
}

pub fn kind(path: &Path) -> io::Result<Kind> {
    // Opening a pipe or a device could wait for ever
    if !std::fs::metadata(path)?.is_file() {
        return Err(io::Error::other("not a file"));
    }
    let mut file = File::open(path)?;
    let mut start = [0u8; 64];
    let length = read_at(&mut file, 0, &mut start)?;
    let msi = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("msi"));

    if length >= 8 && start[..8] == COMPOUND_FILE {
        // Old Office documents are packed the same way, so the name has to agree
        return Ok(if msi { Kind::Installer } else { Kind::NotWindows });
    }
    if length < 2 || &start[..2] != b"MZ" {
        return Ok(Kind::NotWindows);
    }
    if length < 64 {
        return Ok(Kind::OldProgram);
    }
    let header = u32::from_le_bytes([start[60], start[61], start[62], start[63]]);
    let mut pe = [0u8; 24];
    if read_at(&mut file, u64::from(header), &mut pe)? < pe.len() || &pe[..4] != b"PE\0\0" {
        return Ok(Kind::OldProgram);
    }
    let machine = u16::from_le_bytes([pe[4], pe[5]]);
    let traits = u16::from_le_bytes([pe[22], pe[23]]);
    Ok(if traits & IS_DLL != 0 {
        Kind::Library
    } else if matches!(machine, 0xAA64 | 0x01C0 | 0x01C4) {
        Kind::ForArm
    } else {
        Kind::Program
    })
}

/// "48 MB": rounded the way file managers round
pub fn size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} bytes"),
        1_000..1_000_000 => format!("{} KB", bytes / 1_000),
        1_000_000..1_000_000_000 => format!("{} MB", bytes / 1_000_000),
        _ => format!("{:.1} GB", bytes as f64 / 1e9),
    }
}
