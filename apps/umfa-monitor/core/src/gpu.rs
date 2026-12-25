//! The graphics chips. What each tells differs: AMD reports how busy it is,
//! NVIDIA through its own tool, newer Intel through what each program has used of
//! it, and older Intel only its clock speed. Nothing is guessed.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Default, Clone)]
pub struct Reading {
    pub name: String,
    pub percent: Option<f64>,
    pub mhz: Option<f64>,
    pub max_mhz: Option<f64>,
    pub memory_used: Option<u64>,
    pub memory_total: Option<u64>,
    pub temperature: Option<f64>,
}

struct Card {
    vendor: u16,
    folder: PathBuf,
    /// Its place on the PCI bus, such as 0000:00:02.0
    slot: String,
}

const INTEL: u16 = 0x8086;
const AMD: u16 = 0x1002;
const NVIDIA: u16 = 0x10de;

/// Time each program has spent on one engine of one chip, in nanoseconds
type Used = HashMap<(String, String, String), u64>;

#[derive(Default)]
pub struct Gpus {
    cards: Vec<Card>,
    used: Used,
}

fn number<T: std::str::FromStr>(path: &Path) -> Option<T> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn cards() -> Vec<Card> {
    let Ok(entries) = fs::read_dir("/sys/class/drm") else { return Vec::new() };
    let mut found: Vec<Card> = entries
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| n.strip_prefix("card").is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))))
        .filter_map(|e| {
            let folder = e.path();
            let text = fs::read_to_string(folder.join("device/vendor")).ok()?;
            let vendor = u16::from_str_radix(text.trim().trim_start_matches("0x"), 16).ok()?;
            // Screens of virtual machines and the like have nothing to tell
            if ![INTEL, AMD, NVIDIA].contains(&vendor) {
                return None;
            }
            let slot = fs::canonicalize(folder.join("device")).ok()?.file_name()?.to_string_lossy().into_owned();
            Some(Card { vendor, folder, slot })
        })
        .collect();
    found.sort_by(|a, b| a.slot.cmp(&b.slot));
    found
}

/// /proc/<pid>/fdinfo of a graphics file: which chip, which client, and the time on each engine
pub fn fdinfo(text: &str) -> Option<(String, String, Vec<(String, u64)>)> {
    let (mut chip, mut client, mut engines) = (None, None, Vec::new());
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim();
        if key == "drm-pdev" {
            chip = Some(value.to_string());
        } else if key == "drm-client-id" {
            client = Some(value.to_string());
        } else if let Some(engine) = key.strip_prefix("drm-engine-") {
            if let Some(ns) = value.strip_suffix(" ns").and_then(|n| n.parse().ok()) {
                engines.push((engine.to_string(), ns));
            }
        }
    }
    Some((chip?, client?, engines))
}

/// How busy a chip was: the fullest of its engines over the time that passed.
/// Nothing if no program says what it used.
pub fn busiest(chip: &str, before: &Used, now: &Used, passed_ns: f64) -> Option<f64> {
    if passed_ns <= 0.0 || !now.keys().any(|k| k.0 == chip) {
        return None;
    }
    let mut engines: HashMap<&str, u64> = HashMap::new();
    for (key, &ns) in now.iter().filter(|(k, _)| k.0 == chip) {
        let spent = before.get(key).map_or(0, |&was| ns.saturating_sub(was));
        *engines.entry(key.2.as_str()).or_default() += spent;
    }
    Some((engines.values().copied().max().unwrap_or(0) as f64 * 100.0 / passed_ns).min(100.0))
}

/// The time every program that may be read has spent on the chips
fn engine_times() -> Used {
    let mut used = Used::new();
    let mut seen = HashSet::new();
    let Ok(processes) = fs::read_dir("/proc") else { return used };
    for process in processes.flatten() {
        let at = process.path();
        let Ok(files) = fs::read_dir(at.join("fd")) else { continue };
        for file in files.flatten() {
            if !fs::read_link(file.path()).is_ok_and(|to| to.starts_with("/dev/dri")) {
                continue;
            }
            let Ok(text) = fs::read_to_string(at.join("fdinfo").join(file.file_name())) else { continue };
            let Some((chip, client, engines)) = fdinfo(&text) else { continue };
            // One client may hold many files, and be shared by processes
            if !seen.insert((chip.clone(), client.clone())) {
                continue;
            }
            for (engine, ns) in engines {
                used.insert((chip.clone(), client.clone(), engine), ns);
            }
        }
    }
    used
}

/// One line of nvidia-smi, asked for bus id, name, use, memory used and in all,
/// temperature and clock. What a card does not tell reads "[N/A]".
pub fn nvidia(line: &str) -> Option<(String, Reading)> {
    let f: Vec<&str> = line.split(',').map(str::trim).collect();
    if f.len() < 7 {
        return None;
    }
    let number = |at: usize| f[at].parse::<f64>().ok();
    let mib = |at: usize| number(at).map(|v| (v * 1_048_576.0) as u64);
    // "00000000:01:00.0" there, "0000:01:00.0" here: the end of it is the same
    let place = f[0].get(f[0].len().checked_sub(7)?..)?.to_lowercase();
    let reading = Reading { name: f[1].to_string(), percent: number(2), memory_used: mib(3), memory_total: mib(4), temperature: number(5), mhz: number(6), max_mhz: None };
    Some((place, reading))
}

fn nvidia_cards() -> Vec<(String, Reading)> {
    let asked = "--query-gpu=pci.bus_id,name,utilization.gpu,memory.used,memory.total,temperature.gpu,clocks.gr";
    let Ok(out) = Command::new("nvidia-smi").args([asked, "--format=csv,noheader,nounits"]).output() else { return Vec::new() };
    String::from_utf8_lossy(&out.stdout).lines().filter_map(nvidia).collect()
}

fn heat(card: &Card) -> Option<f64> {
    let sensors = fs::read_dir(card.folder.join("device/hwmon")).ok()?;
    sensors.flatten().find_map(|s| number::<f64>(&s.path().join("temp1_input"))).map(|m| m / 1000.0)
}

impl Gpus {
    pub fn new() -> Self {
        Gpus { cards: cards(), used: Used::new() }
    }

    /// One reading of each chip; `passed_ns` is the time since the one before
    pub fn read(&mut self, passed_ns: f64) -> Vec<Reading> {
        if self.cards.is_empty() {
            return Vec::new();
        }
        let told = if self.cards.iter().any(|c| c.vendor == NVIDIA) { nvidia_cards() } else { Vec::new() };
        let used = if self.cards.iter().any(|c| c.vendor != AMD) { engine_times() } else { Used::new() };
        let readings = self
            .cards
            .iter()
            .map(|card| {
                if card.vendor == NVIDIA {
                    if let Some((_, reading)) = told.iter().find(|(place, _)| card.slot.to_lowercase().ends_with(place.as_str())) {
                        return reading.clone();
                    }
                }
                let device = card.folder.join("device");
                let name = match card.vendor {
                    INTEL => "Intel graphics",
                    AMD => "AMD graphics",
                    _ => "NVIDIA graphics",
                };
                let percent = number::<f64>(&device.join("gpu_busy_percent")).or_else(|| busiest(&card.slot, &self.used, &used, passed_ns));
                Reading {
                    name: name.into(),
                    percent,
                    // The i915 driver's files, then the newer xe driver's
                    mhz: number(&card.folder.join("gt_act_freq_mhz")).or_else(|| number(&device.join("tile0/gt0/freq0/act_freq"))),
                    max_mhz: number(&card.folder.join("gt_max_freq_mhz")).or_else(|| number(&device.join("tile0/gt0/freq0/max_freq"))),
                    memory_used: number(&device.join("mem_info_vram_used")),
                    memory_total: number(&device.join("mem_info_vram_total")),
                    temperature: heat(card),
                }
            })
            .collect();
        self.used = used;
        readings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_a_program_used_of_the_chip() {
        let text = "pos:\t0\ndrm-driver:\ti915\ndrm-pdev:\t0000:00:02.0\ndrm-client-id:\t7\ndrm-engine-render:\t5000000 ns\ndrm-engine-copy:\t0 ns\ndrm-engine-capacity-video:\t2\n";
        let (chip, client, engines) = fdinfo(text).unwrap();
        assert_eq!((chip.as_str(), client.as_str()), ("0000:00:02.0", "7"));
        assert_eq!(engines, vec![("render".to_string(), 5_000_000), ("copy".to_string(), 0)]);
        assert!(fdinfo("pos:\t0\nflags:\t02\n").is_none());
    }

    #[test]
    fn a_chip_is_as_busy_as_its_fullest_engine() {
        let key = |client: &str, engine: &str| ("a".to_string(), client.to_string(), engine.to_string());
        let before = Used::from([(key("1", "render"), 100), (key("2", "render"), 100), (key("1", "video"), 0)]);
        let now = Used::from([(key("1", "render"), 300), (key("2", "render"), 400), (key("1", "video"), 100), (key("3", "video"), 900)]);
        assert_eq!(busiest("a", &before, &now, 1000.0), Some(50.0));
        assert_eq!(busiest("b", &before, &now, 1000.0), None);
    }

    #[test]
    fn reads_nvidias_own_report() {
        let (place, r) = nvidia("00000000:01:00.0, NVIDIA GeForce RTX 3060, 37, 1024, 12288, 51, [N/A]").unwrap();
        assert_eq!(place, "01:00.0");
        assert_eq!((r.percent, r.memory_used, r.temperature, r.mhz), (Some(37.0), Some(1_073_741_824), Some(51.0), None));
        assert!(nvidia("No devices were found").is_none());
    }
}
