//! What the computer is doing, read from /proc and /sys, and the one thing the
//! monitor can do about it: end an app.

mod gpu;

use gpu::Gpus;
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::process::Command;
use std::time::Instant;
use umfa_quick::kde_setting;

/// How many readings the graphs hold: a minute at one a second, and one more
/// at each end for the graphs to slide between.
pub const HISTORY: usize = 62;
const PAGE: u64 = 4096;

// ---------------------------------------------------------------- reading /proc

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Times {
    pub total: u64,
    pub idle: u64,
}

/// /proc/stat: the whole processor first, then each core
pub fn cpu_times(stat: &str) -> Vec<Times> {
    stat.lines()
        .filter(|l| l.starts_with("cpu"))
        .filter_map(|line| {
            // user nice system idle iowait irq softirq steal; the guest times are already in user
            let n: Vec<u64> = line.split_whitespace().skip(1).take(8).filter_map(|w| w.parse().ok()).collect();
            (n.len() >= 5).then(|| Times { total: n.iter().sum(), idle: n[3] + n[4] })
        })
        .collect()
}

pub fn busy(before: Times, now: Times) -> f64 {
    let total = now.total.saturating_sub(before.total);
    if total == 0 {
        return 0.0;
    }
    let idle = now.idle.saturating_sub(before.idle).min(total);
    (total - idle) as f64 * 100.0 / total as f64
}

#[derive(Debug, Default, PartialEq)]
pub struct Memory {
    pub total: u64,
    pub used: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    /// Files kept in memory, given up as soon as something needs the room
    pub cache: u64,
}

pub fn memory(meminfo: &str) -> Memory {
    let kb = |name: &str| {
        meminfo
            .lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok())
            .unwrap_or(0)
            * 1024
    };
    let (total, swap_total) = (kb("MemTotal"), kb("SwapTotal"));
    let cache = kb("Cached") + kb("Buffers") + kb("SReclaimable");
    Memory { total, used: total.saturating_sub(kb("MemAvailable")), swap_total, swap_used: swap_total.saturating_sub(kb("SwapFree")), cache }
}

/// Bytes received and sent by the real network devices, from /proc/net/dev
pub fn network_bytes(dev: &str) -> (u64, u64) {
    let virtual_ones = ["lo", "veth", "docker", "br-", "virbr", "vnet", "tun", "tap", "wg"];
    dev.lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(':')?;
            let name = name.trim();
            if virtual_ones.iter().any(|v| name == *v || (*v != "lo" && name.starts_with(v))) {
                return None;
            }
            let n: Vec<u64> = rest.split_whitespace().filter_map(|w| w.parse().ok()).collect();
            Some((*n.first()?, *n.get(8)?))
        })
        .fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1))
}

/// A whole disk, not one of its parts: sda, nvme0n1, mmcblk0, vda
fn whole_disk(name: &str) -> bool {
    let digits_end = name.ends_with(|c: char| c.is_ascii_digit());
    if let Some(rest) = name.strip_prefix("nvme") {
        return rest.contains('n') && !rest.contains('p');
    }
    if name.starts_with("mmcblk") {
        return !name["mmcblk".len()..].contains(|c: char| !c.is_ascii_digit());
    }
    ["sd", "vd", "hd", "xvd"].iter().any(|p| name.starts_with(p)) && !digits_end
}

/// Bytes read from and written to the disks, from /proc/diskstats
pub fn disk_bytes(stats: &str) -> (u64, u64) {
    stats
        .lines()
        .filter_map(|line| {
            let w: Vec<&str> = line.split_whitespace().collect();
            if !whole_disk(w.get(2)?) {
                return None;
            }
            Some((w.get(5)?.parse::<u64>().ok()? * 512, w.get(9)?.parse::<u64>().ok()? * 512))
        })
        .fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1))
}

/// `df -P -B1 /`: bytes used and in all
pub fn space(df: &str) -> Option<(u64, u64)> {
    let w: Vec<&str> = df.lines().nth(1)?.split_whitespace().collect();
    let (used, free): (u64, u64) = (w.get(2)?.parse().ok()?, w.get(3)?.parse().ok()?);
    Some((used, used + free))
}

fn text(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// The processor's temperature in °C, where the computer tells it
fn temperature() -> Option<f64> {
    for entry in fs::read_dir("/sys/class/hwmon").ok()?.flatten() {
        let folder = entry.path();
        let name = fs::read_to_string(folder.join("name")).unwrap_or_default();
        if ["coretemp", "k10temp", "zenpower", "cpu_thermal"].contains(&name.trim()) {
            let milli: f64 = fs::read_to_string(folder.join("temp1_input")).ok()?.trim().parse().ok()?;
            return Some(milli / 1000.0);
        }
    }
    None
}

// ---------------------------------------------------------------- processes

#[derive(Debug, Clone, Default)]
pub struct Process {
    pub pid: u32,
    pub parent: u32,
    pub uid: u32,
    /// What it is: the program's path where it may be read, else its name
    pub program: String,
    pub name: String,
    /// Processor time used so far, in ticks
    pub ticks: u64,
    /// When it started: tells it from a later process given the same number
    pub start: u64,
    pub private: u64,
    pub shared: u64,
}

/// /proc/<pid>/stat: name, parent, processor time and start. The name is in
/// brackets and may itself hold spaces and brackets.
pub fn process_stat(line: &str) -> Option<(String, u32, u64, u64)> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    let name = line.get(open + 1..close)?.to_string();
    let rest: Vec<&str> = line.get(close + 1..)?.split_whitespace().collect();
    let number = |at: usize| rest.get(at)?.parse::<u64>().ok();
    Some((name, number(1)? as u32, number(11)? + number(12)?, number(19)?))
}

fn process(pid: u32) -> Option<Process> {
    let at = format!("/proc/{pid}");
    let (comm, parent, ticks, start) = process_stat(&fs::read_to_string(format!("{at}/stat")).ok()?)?;
    let statm = fs::read_to_string(format!("{at}/statm")).ok()?;
    let mut pages = statm.split_whitespace().skip(1).filter_map(|w| w.parse::<u64>().ok());
    let (resident, shared) = (pages.next()?, pages.next()?);
    // The kernel's own workers hold no memory of their own: not apps
    if resident == 0 {
        return None;
    }
    let status = text(&format!("{at}/status"));
    let uid = status.lines().find_map(|l| l.strip_prefix("Uid:")?.split_whitespace().next()?.parse().ok())?;
    let path = fs::read_link(format!("{at}/exe")).ok().map(|p| p.to_string_lossy().trim_end_matches(" (deleted)").to_string());
    let name = match &path {
        Some(path) => path.rsplit('/').next().unwrap_or(&comm).to_string(),
        None => comm.clone(),
    };
    Some(Process {
        pid,
        parent,
        uid,
        program: path.unwrap_or(comm),
        name,
        ticks,
        start,
        private: resident.saturating_sub(shared) * PAGE,
        shared: shared * PAGE,
    })
}

fn processes() -> Vec<Process> {
    let Ok(entries) = fs::read_dir("/proc") else { return Vec::new() };
    entries.flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).filter_map(process).collect()
}

/// Ending these would end the session, or the screen, sound or messaging under it
const PARTS_OF_THE_SYSTEM: [&str; 19] = [
    // The desktop and deck, the session and its helpers: a clean end does not bring them back
    "plasmashell", "ksmserver", "kded6",
    "systemd", "(sd-pam)", "kwin_wayland", "kwin_wayland_wrapper", "kwin_x11", "Xorg", "Xwayland", "sddm",
    "gnome-shell", "gnome-session-binary", "dbus-daemon", "dbus-broker", "plasma_session", "startplasma-wayland", "pipewire", "wireplumber",
];

/// A program and the helpers it started of itself, as one
#[derive(Debug, Clone)]
pub struct App {
    pub pid: u32,
    pub start: u64,
    pub name: String,
    pub pids: Vec<u32>,
    pub ticks_delta: u64,
    pub memory: u64,
    pub uid: u32,
    pub system: bool,
}

/// Puts each process with the one that began its family: the furthest parent
/// running the same program
pub fn group(processes: &[Process], deltas: &HashMap<u32, u64>) -> Vec<App> {
    let by_pid: HashMap<u32, &Process> = processes.iter().map(|p| (p.pid, p)).collect();
    let mut families: HashMap<u32, Vec<&Process>> = HashMap::new();
    for one in processes {
        let mut head = one;
        // A bound, in case the readings disagree among themselves
        for _ in 0..64 {
            match by_pid.get(&head.parent) {
                Some(up) if up.program == head.program && up.uid == head.uid && up.pid != head.pid => head = up,
                _ => break,
            }
        }
        families.entry(head.pid).or_default().push(one);
    }
    families
        .into_iter()
        .map(|(head, family)| {
            let first = by_pid[&head];
            App {
                pid: head,
                start: first.start,
                name: first.name.clone(),
                pids: family.iter().map(|p| p.pid).collect(),
                ticks_delta: family.iter().map(|p| deltas.get(&p.pid).copied().unwrap_or(0)).sum(),
                // What each holds alone, and what they share counted once
                memory: family.iter().map(|p| p.private).sum::<u64>() + family.iter().map(|p| p.shared).max().unwrap_or(0),
                uid: first.uid,
                system: head == 1 || family.iter().any(|p| PARTS_OF_THE_SYSTEM.contains(&p.name.as_str())),
            }
        })
        .collect()
}

/// A kinder name for the programs a person is likely to know by another
pub fn friendly(name: &str) -> &str {
    match name {
        "firefox" | "firefox-bin" => "Firefox",
        "thunderbird" | "thunderbird-bin" => "Thunderbird",
        "dolphin" => "Files",
        "konsole" => "Terminal",
        "plasmashell" => "Desktop and deck",
        "haruna" => "Haruna",
        "gwenview" => "Gwenview",
        "umfa-photos" => "Photos",
        "okular" => "Okular",
        "umfa-documents" => "Documents",
        "umfa-settings" => "Settings",
        "umfa-store" => "Store",
        "umfa-calculator" => "Calculator",
        "umfa-monitor" => "Monitor",
        other => other,
    }
}

/// Why this app may not be ended, or nothing if it may
pub fn refusal(app: &App, me: u32, own_pid: u32) -> Option<&'static str> {
    if app.pids.contains(&own_pid) {
        Some("This is the monitor itself")
    } else if app.system {
        Some("Part of the system")
    } else if app.uid != me {
        Some("Belongs to the system or another person")
    } else {
        None
    }
}

fn my_uid() -> u32 {
    let status = text("/proc/self/status");
    status.lines().find_map(|l| l.strip_prefix("Uid:")?.split_whitespace().next()?.parse().ok()).unwrap_or(u32::MAX)
}

/// Asks an app to close, or with `force` stops it where it is. It is looked for
/// afresh, so that a number since given to something else is left alone.
pub fn end(pid: u32, start: u64, force: bool) -> Result<(), String> {
    let now = group(&processes(), &HashMap::new());
    let app = now.iter().find(|a| a.pid == pid && a.start == start).ok_or("It has already closed.")?;
    if let Some(why) = refusal(app, my_uid(), std::process::id()) {
        return Err(format!("{why}: it was left running."));
    }
    let signal = if force { "-KILL" } else { "-TERM" };
    let status = Command::new("kill")
        .arg(signal)
        .arg("--")
        .args(app.pids.iter().map(u32::to_string))
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|_| "Could not ask it to close.".to_string())?;
    // A helper that left by itself in between is no failure
    if status.success() || !app.pids.iter().any(|p| process(*p).is_some()) {
        Ok(())
    } else {
        Err(format!("{} did not accept the request.", friendly(&app.name)))
    }
}

// ---------------------------------------------------------------- one reading after another

fn push(history: &mut VecDeque<f64>, value: f64) {
    if history.len() == HISTORY {
        history.pop_front();
    }
    history.push_back((value * 10.0).round() / 10.0);
}

#[derive(Default)]
pub struct Monitor {
    sample: bool,
    cpu: Vec<Times>,
    ticks: HashMap<(u32, u64), u64>,
    network: (u64, u64),
    disk: (u64, u64),
    at: Option<Instant>,
    cores: Vec<VecDeque<f64>>,
    held: VecDeque<f64>,
    swapped: VecDeque<f64>,
    down: VecDeque<f64>,
    up: VecDeque<f64>,
    reading: VecDeque<f64>,
    writing: VecDeque<f64>,
    gpus: Option<Gpus>,
    gpu_history: Vec<VecDeque<f64>>,
    space: (u64, u64),
    model: String,
    turns: u64,
}

impl Monitor {
    /// With `sample` everything is made up and ending an app does nothing.
    pub fn new(sample: bool) -> Self {
        let model = text("/proc/cpuinfo").lines().find_map(|l| l.strip_prefix("model name")?.split_once(':').map(|(_, v)| v.trim().to_string())).unwrap_or_default();
        Monitor { sample, model, gpus: (!sample).then(Gpus::new), ..Default::default() }
    }

    pub fn end(&self, pid: u32, start: u64, force: bool) -> Result<(), String> {
        if self.sample {
            return Err("These are sample apps: nothing was ended.".into());
        }
        end(pid, start, force)
    }

    pub fn read(&mut self) -> Value {
        if self.sample {
            return self.pretend();
        }
        let now = Instant::now();
        let seconds = self.at.map(|a| now.duration_since(a).as_secs_f64()).filter(|s| *s > 0.0);
        self.at = Some(now);

        let cpu = cpu_times(&text("/proc/stat"));
        let usage: Vec<f64> = cpu.iter().enumerate().map(|(i, &t)| self.cpu.get(i).map_or(0.0, |&b| busy(b, t))).collect();
        let passed = cpu.first().zip(self.cpu.first()).map_or(0, |(n, b)| n.total.saturating_sub(b.total));
        self.cpu = cpu;

        let held = memory(&text("/proc/meminfo"));
        let network = network_bytes(&text("/proc/net/dev"));
        let disk = disk_bytes(&text("/proc/diskstats"));
        let rate = |now: u64, before: u64| seconds.map_or(0.0, |s| now.saturating_sub(before) as f64 / s);
        let (down, up) = (rate(network.0, self.network.0), rate(network.1, self.network.1));
        let (read, written) = (rate(disk.0, self.disk.0), rate(disk.1, self.disk.1));
        self.network = network;
        self.disk = disk;

        let found = processes();
        let deltas: HashMap<u32, u64> = found
            .iter()
            .map(|p| (p.pid, self.ticks.get(&(p.pid, p.start)).map_or(0, |&b| p.ticks.saturating_sub(b))))
            .collect();
        self.ticks = found.iter().map(|p| ((p.pid, p.start), p.ticks)).collect();
        let (me, own) = (my_uid(), std::process::id());
        let apps: Vec<Value> = group(&found, &deltas)
            .iter()
            .map(|a| {
                let share = if passed == 0 { 0.0 } else { (a.ticks_delta as f64 * 100.0 / passed as f64).min(100.0) };
                let why = refusal(a, me, own);
                json!({ "pid": a.pid, "start": a.start.to_string(), "name": friendly(&a.name), "program": a.name,
                    "processes": a.pids.len(), "cpu": (share * 10.0).round() / 10.0, "memory": a.memory,
                    "mine": a.uid == me, "why": why.unwrap_or("") })
            })
            .collect();

        let total = usage.first().copied().unwrap_or(0.0);
        let each = usage.get(1..).unwrap_or_default();
        let share = |used: u64, of: u64| if of == 0 { 0.0 } else { used as f64 * 100.0 / of as f64 };
        let (percent, swap) = (share(held.used, held.total), share(held.swap_used, held.swap_total));
        let chips = self.gpus.as_mut().map(|g| g.read(seconds.unwrap_or(0.0) * 1e9)).unwrap_or_default();
        // The first reading has nothing to compare with: not a point on the graphs
        if seconds.is_some() {
            self.cores.resize_with(each.len(), VecDeque::new);
            for (history, &value) in self.cores.iter_mut().zip(each) {
                push(history, value);
            }
            self.gpu_history.resize_with(chips.len(), VecDeque::new);
            for (history, chip) in self.gpu_history.iter_mut().zip(&chips) {
                // How busy it is where it says, else how fast it runs
                push(history, chip.percent.or(chip.mhz).unwrap_or(0.0));
            }
            push(&mut self.held, percent);
            push(&mut self.swapped, swap);
            push(&mut self.down, down);
            push(&mut self.up, up);
            push(&mut self.reading, read);
            push(&mut self.writing, written);
        }
        // How full the disk is changes slowly: not worth asking every second
        if self.turns % 10 == 0 {
            self.space = Command::new("df").args(["-P", "-B1", "/"]).output().ok().and_then(|o| space(&String::from_utf8_lossy(&o.stdout))).unwrap_or((0, 0));
        }
        self.turns += 1;
        let gpus: Vec<Value> = chips
            .iter()
            .enumerate()
            .map(|(i, g)| {
                json!({ "name": g.name, "percent": g.percent, "mhz": g.mhz, "maxMhz": g.max_mhz, "memoryUsed": g.memory_used,
                    "memoryTotal": g.memory_total, "temperature": g.temperature, "history": self.gpu_history.get(i) })
            })
            .collect();
        json!({
            "turn": self.turns,
            "cpu": { "percent": total, "cores": each, "histories": self.cores, "name": self.model, "temperature": temperature() },
            "memory": { "used": held.used, "total": held.total, "percent": percent, "history": self.held, "cache": held.cache,
                "swapUsed": held.swap_used, "swapTotal": held.swap_total, "swapPercent": swap, "swapHistory": self.swapped },
            "network": { "down": down, "up": up, "history": self.down, "upHistory": self.up, "received": network.0, "sent": network.1 },
            "disk": { "used": self.space.0, "total": self.space.1, "read": read, "write": written, "readHistory": self.reading,
                "writeHistory": self.writing, "readTotal": disk.0, "writtenTotal": disk.1 },
            "gpus": gpus,
            "uptime": text("/proc/uptime").split_whitespace().next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0),
            "load": text("/proc/loadavg").split_whitespace().next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0),
            "apps": apps,
        })
    }

    /// Made-up readings that move a little, for looking at the screens
    fn pretend(&mut self) -> Value {
        let wave = |t: u64, base: f64, swing: f64, pace: f64| (base + swing * ((t as f64 * pace).sin() + 0.5 * (t as f64 * pace * 2.7).sin())).max(0.0);
        let turn = self.turns;
        self.turns += 1;
        self.cores.resize_with(4, VecDeque::new);
        self.gpu_history.resize_with(1, VecDeque::new);
        // Filled from the first, so that the graphs have a past
        let from = if self.held.is_empty() { 0 } else { turn + HISTORY as u64 - 1 };
        for t in from..turn + HISTORY as u64 {
            for (i, history) in self.cores.iter_mut().enumerate() {
                push(history, wave(t + 17 * i as u64, 20.0 + 9.0 * i as f64, 11.0, 0.19 + 0.02 * i as f64).min(100.0));
            }
            push(&mut self.gpu_history[0], wave(t, 31.0, 17.0, 0.13));
            push(&mut self.held, wave(t, 58.0, 3.0, 0.07));
            push(&mut self.swapped, wave(t, 25.0, 0.6, 0.03));
            push(&mut self.down, wave(t, 900_000.0, 600_000.0, 0.17));
            push(&mut self.up, wave(t, 90_000.0, 60_000.0, 0.23));
            push(&mut self.reading, wave(t, 1_100_000.0, 900_000.0, 0.29));
            push(&mut self.writing, wave(t, 400_000.0, 250_000.0, 0.11));
        }
        let last = |h: &VecDeque<f64>| h.back().copied().unwrap_or(0.0);
        let cores: Vec<f64> = self.cores.iter().map(last).collect();
        let app = |pid: u32, name: &str, count: u32, share: f64, mb: u64, why: &str| {
            json!({ "pid": pid, "start": "1", "name": name, "program": name, "processes": count, "cpu": share, "memory": mb * 1_048_576, "mine": why.is_empty(), "why": why })
        };
        json!({
            "turn": self.turns,
            "cpu": { "percent": cores.iter().sum::<f64>() / cores.len() as f64, "cores": cores, "histories": self.cores, "name": "Sample processor, 4 cores", "temperature": 54.0 },
            "memory": { "used": 2_362_232_012u64, "total": 4_080_218_931u64, "percent": last(&self.held), "history": self.held, "cache": 1_288_490_189u64,
                "swapUsed": 536_870_912u64, "swapTotal": 2_147_483_648u64, "swapPercent": last(&self.swapped), "swapHistory": self.swapped },
            "network": { "down": last(&self.down), "up": last(&self.up), "history": self.down, "upHistory": self.up, "received": 191_889_408u64, "sent": 30_198_988u64 },
            "disk": { "used": 67_645_734_912u64, "total": 250_059_350_016u64, "read": last(&self.reading), "write": last(&self.writing), "readHistory": self.reading,
                "writeHistory": self.writing, "readTotal": 4_080_218_931u64, "writtenTotal": 1_288_490_189u64 },
            "gpus": [{ "name": "Sample graphics", "percent": last(&self.gpu_history[0]), "mhz": 1250.0, "maxMhz": 2100.0, "memoryUsed": 1_610_612_736u64,
                "memoryTotal": 8_589_934_592u64, "temperature": 61.0, "history": self.gpu_history[0] }],
            "uptime": 12_840.0 + turn as f64,
            "load": 0.84,
            "apps": [
                app(2101, "Firefox", 9, 11.2, 912, ""), app(2444, "Desktop and deck", 1, 3.1, 286, "Part of the system"), app(1630, "kwin_wayland", 2, 2.4, 190, "Part of the system"),
                app(2990, "Files", 1, 0.3, 96, ""), app(3012, "Settings", 1, 0.8, 84, ""), app(3200, "Terminal", 3, 0.2, 61, ""),
                app(1, "systemd", 1, 0.0, 12, "Part of the system"), app(3301, "Haruna", 1, 6.4, 142, ""), app(905, "NetworkManager", 1, 0.0, 18, "Belongs to the system or another person"),
                app(3411, "Monitor", 1, 1.1, 58, "This is the monitor itself"),
            ],
        })
    }
}

// ---------------------------------------------------------------- the look

/// Dark, accent and whether things move, as the person has set them
pub fn look(theme: Option<&str>) -> Value {
    let dark = match theme {
        Some("light") => false,
        Some("dark") => true,
        _ => kde_setting("kdeglobals", "General", "ColorScheme").filter(|s| !s.is_empty()).map_or(true, |s| s.to_lowercase().contains("dark")),
    };
    let accent = kde_setting("kdeglobals", "General", "AccentColor")
        .and_then(|c| {
            let n: Vec<u8> = c.split(',').take(3).filter_map(|p| p.trim().parse().ok()).collect();
            (n.len() == 3).then(|| format!("#{:02x}{:02x}{:02x}", n[0], n[1], n[2]))
        })
        .unwrap_or_else(|| "#ffcc00".into());
    let still = kde_setting("kdeglobals", "KDE", "AnimationDurationFactor").and_then(|f| f.parse::<f64>().ok()).is_some_and(|f| f <= 0.0);
    json!({ "dark": dark, "accent": accent, "motion": !still })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_out_how_busy_the_processor_was() {
        let before = cpu_times("cpu  100 0 100 800 0 0 0 0 0 0\ncpu0 50 0 50 400 0\nintr 5\n");
        let now = cpu_times("cpu  150 0 150 900 0 0 0 0 0 0\ncpu0 100 0 50 450 0\n");
        assert_eq!(before.len(), 2);
        assert_eq!(busy(before[0], now[0]), 50.0);
        assert_eq!(busy(before[1], now[1]), 50.0);
        assert_eq!(busy(now[0], now[0]), 0.0);
    }

    #[test]
    fn reads_memory_network_and_disks() {
        let m = memory("MemTotal:       1000 kB\nMemFree: 1 kB\nMemAvailable:    400 kB\nSwapTotal: 100 kB\nSwapFree: 75 kB\n");
        assert_eq!(m, Memory { total: 1_024_000, used: 614_400, swap_total: 102_400, swap_used: 25_600, cache: 0 });
        let dev = "Inter-|   Receive\n    lo: 9 0 0 0 0 0 0 0 9 0\n  wlp2s0: 1000 0 0 0 0 0 0 0 200 0\ndocker0: 5 0 0 0 0 0 0 0 5 0\n";
        assert_eq!(network_bytes(dev), (1000, 200));
        let disks = "8 0 sda 1 0 10 0 1 0 20 0\n8 1 sda1 1 0 10 0 1 0 20 0\n259 0 nvme0n1 1 0 2 0 1 0 4 0\n259 1 nvme0n1p1 1 0 2 0 1 0 4 0\n7 0 loop0 1 0 99 0 1 0 99 0\n";
        assert_eq!(disk_bytes(disks), (12 * 512, 24 * 512));
        assert_eq!(space("Filesystem 1B-blocks Used Available Capacity Mounted\n/dev/sda1 100 30 60 34% /\n"), Some((30, 90)));
    }

    #[test]
    fn a_name_with_spaces_and_brackets_is_still_read() {
        let line = "42 (Web (Content) x) S 7 42 42 0 -1 4194304 1 0 0 0 30 12 0 0 20 0 1 0 5555 100 5";
        assert_eq!(process_stat(line), Some(("Web (Content) x".into(), 7, 42, 5555)));
    }

    fn one(pid: u32, parent: u32, uid: u32, name: &str, private: u64, shared: u64) -> Process {
        Process { pid, parent, uid, program: format!("/usr/bin/{name}"), name: name.into(), start: pid as u64, private, shared, ..Default::default() }
    }

    #[test]
    fn keeps_a_program_and_its_helpers_together() {
        let all = [
            one(1, 0, 0, "systemd", 1, 1),
            one(10, 1, 1000, "firefox", 100, 50),
            one(11, 10, 1000, "firefox", 30, 40),
            one(12, 11, 1000, "firefox", 20, 10),
            // Two scripts from two shells stay two
            one(20, 1, 1000, "bash", 1, 0),
            one(21, 20, 1000, "python3", 1, 0),
            one(30, 1, 1000, "bash", 1, 0),
            one(31, 30, 1000, "python3", 1, 0),
        ];
        let apps = group(&all, &HashMap::from([(10, 3), (12, 4)]));
        let firefox = apps.iter().find(|a| a.pid == 10).unwrap();
        assert_eq!((firefox.pids.len(), firefox.memory, firefox.ticks_delta), (3, 200, 7));
        assert_eq!(apps.iter().filter(|a| a.name == "python3").count(), 2);
        assert_eq!(refusal(firefox, 1000, 999), None);
        assert!(refusal(firefox, 1001, 999).is_some());
        assert!(refusal(firefox, 1000, 11).is_some());
        assert!(refusal(apps.iter().find(|a| a.pid == 1).unwrap(), 0, 999).is_some());
    }

    #[test]
    fn ends_only_the_very_process_asked_for() {
        let mut child = Command::new("sleep").arg("30").spawn().unwrap();
        // Its program is not "sleep" until it has finished starting
        let found = loop {
            match process(child.id()) {
                Some(p) if p.name == "sleep" => break p,
                _ => std::thread::sleep(std::time::Duration::from_millis(10)),
            }
        };
        assert!(end(found.pid, found.start + 1, false).is_err());
        assert!(child.try_wait().unwrap().is_none());
        end(found.pid, found.start, false).unwrap();
        assert!(!child.wait().unwrap().success());
    }

    #[test]
    fn sample_readings_have_a_past_and_end_nothing() {
        let mut monitor = Monitor::new(true);
        let first = monitor.read();
        assert_eq!(first["cpu"]["histories"][3].as_array().unwrap().len(), HISTORY);
        assert_eq!(monitor.read()["memory"]["history"].as_array().unwrap().len(), HISTORY);
        assert!(monitor.end(2101, 1, true).is_err());
    }
}
