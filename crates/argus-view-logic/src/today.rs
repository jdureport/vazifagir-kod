//! The Today page: the machine's memory as a vessel, each program a bubble
//! in it, what each program is, and the one thing that slows the computer
//! down most right now.

use std::collections::HashMap;

use argus_core::{ProcessRow, Snapshot};

use crate::model::{AppKeys, lead_order, title};

/// Programs drawn as bubbles of their own; the rest share one.
pub const BUBBLES: usize = 11;

/// What ending a program does to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Care {
    /// Nothing is lost.
    Free,
    /// Work not saved is lost.
    Save,
    /// Windows needs it: not offered.
    Keep,
    /// Nothing is known of it: ask before ending.
    Unknown,
}

/// What a program is for. Its name is the key of its texts
/// (`today.kind.<name>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Browser,
    Design,
    Video,
    Office,
    Mail,
    Chat,
    Call,
    Cloud,
    Music,
    Player,
    Game,
    Code,
    Runtime,
    Machine,
    Remote,
    Torrent,
    Pdf,
    Assistant,
    Notes,
    Recorder,
    Archive,
    Explorer,
    Desktop,
    Defender,
    Own,
    App,
    System,
}

impl Kind {
    pub const ALL: [Kind; 27] = [
        Kind::Browser,
        Kind::Design,
        Kind::Video,
        Kind::Office,
        Kind::Mail,
        Kind::Chat,
        Kind::Call,
        Kind::Cloud,
        Kind::Music,
        Kind::Player,
        Kind::Game,
        Kind::Code,
        Kind::Runtime,
        Kind::Machine,
        Kind::Remote,
        Kind::Torrent,
        Kind::Pdf,
        Kind::Assistant,
        Kind::Notes,
        Kind::Recorder,
        Kind::Archive,
        Kind::Explorer,
        Kind::Desktop,
        Kind::Defender,
        Kind::Own,
        Kind::App,
        Kind::System,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Browser => "browser",
            Kind::Design => "design",
            Kind::Video => "video",
            Kind::Office => "office",
            Kind::Mail => "mail",
            Kind::Chat => "chat",
            Kind::Call => "call",
            Kind::Cloud => "cloud",
            Kind::Music => "music",
            Kind::Player => "player",
            Kind::Game => "game",
            Kind::Code => "code",
            Kind::Runtime => "runtime",
            Kind::Machine => "machine",
            Kind::Remote => "remote",
            Kind::Torrent => "torrent",
            Kind::Pdf => "pdf",
            Kind::Assistant => "assistant",
            Kind::Notes => "notes",
            Kind::Recorder => "recorder",
            Kind::Archive => "archive",
            Kind::Explorer => "explorer",
            Kind::Desktop => "desktop",
            Kind::Defender => "defender",
            Kind::Own => "own",
            Kind::App => "app",
            Kind::System => "system",
        }
    }

    pub const fn care(self) -> Care {
        match self {
            Kind::Browser
            | Kind::Chat
            | Kind::Music
            | Kind::Player
            | Kind::Pdf
            | Kind::Assistant
            | Kind::Torrent
            | Kind::Cloud
            | Kind::Own => Care::Free,
            Kind::Design
            | Kind::Video
            | Kind::Office
            | Kind::Mail
            | Kind::Call
            | Kind::Game
            | Kind::Code
            | Kind::Runtime
            | Kind::Machine
            | Kind::Remote
            | Kind::Notes
            | Kind::Recorder
            | Kind::Archive => Care::Save,
            Kind::Explorer | Kind::Desktop | Kind::Defender | Kind::System => Care::Keep,
            Kind::App => Care::Unknown,
        }
    }
}

/// The kind of a program by its executable's name, when it is a known one.
pub fn known(exe: &str) -> Option<Kind> {
    let exe = exe.to_ascii_lowercase();
    let exe = exe.strip_suffix(".exe").unwrap_or(&exe);
    Some(match exe {
        "chrome" | "msedge" | "firefox" | "opera" | "brave" | "browser" | "vivaldi" | "arc"
        | "iexplore" | "tor" => Kind::Browser,
        "photoshop" | "illustrator" | "indesign" | "figma" | "coreldrw" | "xd" | "lightroom"
        | "krita" | "inkscape" | "blender" | "canva" | "mspaint" | "sketchup" | "acad"
        | "affinity" | "clo" | "marvelousdesigner" => Kind::Design,
        "gimp" => Kind::Design,
        "adobe premiere pro"
        | "afterfx"
        | "resolve"
        | "capcut"
        | "vegas"
        | "adobe audition"
        | "adobe media encoder" => Kind::Video,
        "winword" | "excel" | "powerpnt" | "soffice.bin" | "soffice" | "wps" | "et" | "wpp" => {
            Kind::Office
        }
        "outlook" | "olk" | "thunderbird" | "hxoutlook" => Kind::Mail,
        "telegram" | "whatsapp" | "whatsapp.root" | "signal" | "viber" | "slack" => Kind::Chat,
        "zoom" | "ms-teams" | "teams" | "discord" | "skype" | "webex" => Kind::Call,
        "onedrive" | "googledrivefs" | "dropbox" | "yandexdisk" | "yandexdisk2" => Kind::Cloud,
        "spotify" | "itunes" | "applemusic" | "aimp" | "winamp" => Kind::Music,
        "vlc" | "mpc-hc64" | "potplayermini64" | "kmplayer64" | "microsoft.media.player" => {
            Kind::Player
        }
        "steam" | "steamwebhelper" | "epicgameslauncher" | "battle.net" | "eadesktop" => Kind::Game,
        "code" | "cursor" | "devenv" | "idea64" | "pycharm64" | "studio64" | "webstorm64"
        | "sublime_text" | "notepad++" => Kind::Code,
        "node" | "python" | "pythonw" | "java" | "javaw" | "cargo" | "rustc" => Kind::Runtime,
        "vmmemwsl" | "vmmem" | "docker desktop" | "com.docker.backend" | "vmware"
        | "vmware-vmx" | "virtualboxvm" => Kind::Machine,
        "anydesk" | "teamviewer" | "rustdesk" | "mstsc" => Kind::Remote,
        "utorrent" | "bittorrent" | "qbittorrent" | "transmission-qt" => Kind::Torrent,
        "acrobat" | "acrord32" | "foxitpdfreader" | "sumatrapdf" => Kind::Pdf,
        "claude" | "chatgpt" | "copilot" => Kind::Assistant,
        "notion" | "obsidian" | "onenote" | "evernote" | "notepad" => Kind::Notes,
        "obs64" | "obs32" | "bandicam" | "camtasia" => Kind::Recorder,
        "winrar" | "7zfm" | "7zg" => Kind::Archive,
        "explorer" => Kind::Explorer,
        "dwm" => Kind::Desktop,
        "msmpeng" => Kind::Defender,
        "argus" | "vazifagir" => Kind::Own,
        _ => return None,
    })
}

/// How the computer shares its power out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Every program alike.
    #[default]
    Normal,
    /// Power for a call.
    Meeting,
    /// Power for design programs.
    Design,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Normal, Mode::Meeting, Mode::Design];

    pub const fn as_str(self) -> &'static str {
        match self {
            Mode::Normal => "normal",
            Mode::Meeting => "meeting",
            Mode::Design => "design",
        }
    }

    /// Whether programs of this kind run in efficiency mode meanwhile.
    pub const fn eases(self, kind: Kind) -> bool {
        match self {
            Mode::Normal => false,
            Mode::Meeting => matches!(
                kind,
                Kind::Design | Kind::Video | Kind::Game | Kind::Cloud | Kind::Torrent
            ),
            Mode::Design => matches!(
                kind,
                Kind::Browser | Kind::Chat | Kind::Cloud | Kind::Torrent
            ),
        }
    }
}

/// A program's name without its maker and year, for a bubble: "Photoshop"
/// for "Adobe Photoshop 2026".
pub fn short_name(name: &str) -> &str {
    const MAKERS: [&str; 5] = ["Adobe ", "Google ", "Microsoft ", "Mozilla ", "Windows "];
    let mut short = name.trim();
    if let Some(rest) = MAKERS.iter().find_map(|maker| short.strip_prefix(maker)) {
        short = rest;
    }
    if let Some((rest, year)) = short.rsplit_once(' ')
        && year.len() == 4
        && year.bytes().all(|digit| digit.is_ascii_digit())
    {
        short = rest;
    }
    let short = short.strip_suffix(".exe").unwrap_or(short);
    let short = short.strip_suffix(" Desktop").unwrap_or(short);
    if short.is_empty() { name } else { short }
}

/// A program with all its processes.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// The key of its row in the process list.
    pub key: String,
    pub name: String,
    pub company: Option<String>,
    pub icon: Option<u32>,
    pub kind: Kind,
    /// Its processes in the sample, the leading one first.
    pub members: Vec<usize>,
    /// Private memory, bytes.
    pub memory: u64,
    /// Percent of the machine.
    pub cpu: f32,
    /// Bytes a second read and written.
    pub disk: u64,
    /// Every process that can be is suspended.
    pub frozen: bool,
}

/// The machine's memory, shared out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vessel {
    pub total: u64,
    pub used: u64,
    /// What Windows and its services hold, and the memory no program owns.
    pub system: u64,
    /// The user's programs, the heaviest first.
    pub programs: Vec<Program>,
}

impl Vessel {
    pub fn of(snapshot: &Snapshot) -> Self {
        let total = snapshot.system.mem_total;
        let used = total.saturating_sub(snapshot.system.mem_available);
        let mut programs = programs(&snapshot.processes);
        // Memory of the system's own processes is not a bubble to press.
        programs.retain(|program| program.kind != Kind::System);
        let claimed: u64 = programs.iter().map(|program| program.memory).sum();
        Self {
            total,
            used,
            system: used.saturating_sub(claimed),
            programs,
        }
    }

    pub fn program(&self, key: &str) -> Option<&Program> {
        self.programs.iter().find(|program| program.key == key)
    }

    /// The heaviest program the user may close to make room.
    pub fn closable(&self) -> Option<&Program> {
        self.programs.iter().find(|program| {
            !matches!(program.kind.care(), Care::Keep)
                && program.kind != Kind::Own
                && !program.frozen
        })
    }

    /// Free memory as a share of all, 0–1; none before the first reading.
    pub fn free(&self) -> Option<f64> {
        (self.total > 0).then(|| 1. - self.used as f64 / self.total as f64)
    }
}

fn programs(processes: &[ProcessRow]) -> Vec<Program> {
    let keys = AppKeys::of(processes);
    let mut groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, process) in processes.iter().enumerate() {
        // The idle process and the kernel are no programs.
        if process.pid > 4 {
            groups.entry(keys.get(index)).or_default().push(index);
        }
    }
    let mut programs: Vec<Program> = groups
        .into_iter()
        .map(|(key, mut members)| {
            members.sort_by_key(|&index| lead_order(&processes[index]));
            let lead = &processes[members[0]];
            let of = |read: fn(&ProcessRow) -> u64| -> u64 {
                members.iter().map(|&index| read(&processes[index])).sum()
            };
            let kind = known(&lead.name).unwrap_or(if lead.windows_core || lead.windows_process {
                Kind::System
            } else {
                Kind::App
            });
            Program {
                key: key.to_owned(),
                name: title(lead),
                company: lead.company.as_deref().map(str::to_owned),
                icon: lead
                    .web_view
                    .as_ref()
                    .and_then(|web| web.host_icon)
                    .or(lead.icon),
                kind,
                memory: of(|p| p.private_ws),
                cpu: members
                    .iter()
                    .map(|&index| processes[index].cpu)
                    .filter(|cpu| cpu.is_finite())
                    .sum(),
                disk: of(|p| p.disk_read.unwrap_or(0) + p.disk_write.unwrap_or(0)),
                frozen: members.iter().all(|&index| processes[index].suspended),
                members,
            }
        })
        .collect();
    programs.sort_by(|a, b| b.memory.cmp(&a.memory).then_with(|| a.key.cmp(&b.key)));
    programs
}

/// Readings of the last several samples, so that one busy second is not
/// called a slow computer.
#[derive(Clone, Debug, Default)]
pub struct Pulse {
    seen: Option<u64>,
    /// Percent of all processors.
    pub cpu: f64,
    /// Active time of the busiest disk, percent.
    pub disk: f64,
    /// Each program's processor share and disk bytes a second.
    shares: HashMap<String, (f64, f64)>,
}

impl Pulse {
    /// The weight of the newest sample.
    const NEW: f64 = 0.3;
    /// Samples missed after which it starts afresh.
    const STALE: u64 = 10;

    /// Takes in a sample once, however often the page is drawn.
    pub fn follow(&mut self, snapshot: &Snapshot, vessel: &Vessel) {
        if self.seen == Some(snapshot.seq) {
            return;
        }
        // After a while unread, the old readings say nothing of now.
        let first = self
            .seen
            .is_none_or(|seen| snapshot.seq < seen || snapshot.seq - seen > Self::STALE);
        self.seen = Some(snapshot.seq);
        let ease = |old: f64, new: f64| {
            if first {
                new
            } else {
                old + (new - old) * Self::NEW
            }
        };
        self.cpu = ease(self.cpu, f64::from(snapshot.system.cpu));
        let disk = snapshot
            .hardware
            .disks
            .iter()
            .filter_map(|disk| disk.active)
            .fold(0_f32, f32::max);
        self.disk = ease(self.disk, f64::from(disk));
        self.shares = vessel
            .programs
            .iter()
            .map(|program| {
                let (cpu, disk) = self.shares.get(&program.key).copied().unwrap_or_default();
                let share = (
                    ease(cpu, f64::from(program.cpu)),
                    ease(disk, program.disk as f64),
                );
                (program.key.clone(), share)
            })
            .collect();
    }

    fn busiest<'v>(
        &self,
        vessel: &'v Vessel,
        read: impl Fn(&(f64, f64)) -> f64,
        least: f64,
    ) -> Option<(&'v Program, f64)> {
        vessel
            .programs
            .iter()
            .filter_map(|program| Some((program, read(self.shares.get(&program.key)?))))
            .filter(|(_, share)| *share >= least)
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

/// Why the computer is slow, the weightiest reason alone.
#[derive(Clone, Debug, PartialEq)]
pub enum Cause<'v> {
    /// Little memory is left; the heaviest program that may be ended.
    Memory(Option<&'v Program>),
    /// The processors are busy, and with whom.
    Processor(Option<(&'v Program, f64)>),
    /// A disk is busy, and with whom (bytes a second).
    Disk(Option<(&'v Program, f64)>),
    /// Nothing is short, but Windows has run this many days on end.
    Uptime(u64),
    Calm,
}

const MEMORY_SHORT: f64 = 0.12;
const PROCESSOR_BUSY: f64 = 75.;
const DISK_BUSY: f64 = 80.;
const LONG_DAYS: u64 = 7;

pub fn diagnose<'v>(snapshot: &Snapshot, vessel: &'v Vessel, pulse: &Pulse) -> Cause<'v> {
    if vessel.free().is_some_and(|free| free < MEMORY_SHORT) {
        return Cause::Memory(vessel.closable());
    }
    if pulse.cpu >= PROCESSOR_BUSY {
        return Cause::Processor(pulse.busiest(vessel, |share| share.0, pulse.cpu / 4.));
    }
    if pulse.disk >= DISK_BUSY {
        return Cause::Disk(pulse.busiest(vessel, |share| share.1, 1_048_576.));
    }
    let days = snapshot.system.uptime_ms / 86_400_000;
    if days >= LONG_DAYS {
        return Cause::Uptime(days);
    }
    Cause::Calm
}

/// A bubble in the water, in the water's own units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

/// The least a bubble measures, to be seen and pressed.
const LEAST: f32 = 13.;
/// Between bubbles, and to the water's edges.
const GAP: f32 = 4.;

/// Places bubbles of these weights in a box of `width` by `height`. `starts`
/// are the places they had (as shares of the box): a bubble moves only as
/// far as it must, so a new sample does not stir the water. New ones start
/// at a place their name gives.
pub fn pack(
    items: &[(&str, f64)],
    starts: &HashMap<String, (f32, f32)>,
    width: f32,
    height: f32,
) -> Vec<Drop> {
    let whole: f64 = items.iter().map(|item| item.1.max(0.)).sum();
    if items.is_empty() || whole <= 0. || width < 4. * LEAST || height < 2. * LEAST {
        return Vec::new();
    }
    let places: Vec<(f32, f32)> = items
        .iter()
        .map(|(key, _)| starts.get(*key).copied().unwrap_or_else(|| place(key)))
        .map(|(x, y)| (x.clamp(0., 1.) * width, y.clamp(0., 1.) * height))
        .collect();
    let most = (width.min(height) / 2. - GAP).max(LEAST / 2.);
    // Less of the water is filled until every bubble has room.
    let mut fill = 0.5_f32;
    loop {
        let area = width * height * fill;
        let least = LEAST.min(most) * (fill / 0.5).sqrt();
        let mut drops: Vec<Drop> = items
            .iter()
            .zip(&places)
            .map(|((_, weight), &(x, y))| {
                let share = (weight.max(0.) / whole) as f32;
                Drop {
                    x,
                    y,
                    r: (area * share / std::f32::consts::PI)
                        .sqrt()
                        .clamp(least, most),
                }
            })
            .collect();
        if settle(&mut drops, width, height) || fill < 0.02 {
            return drops;
        }
        fill *= 0.88;
    }
}

/// Pushes overlapping bubbles apart; whether none is left.
fn settle(drops: &mut [Drop], width: f32, height: f32) -> bool {
    for _ in 0..400 {
        let mut clear = true;
        for i in 0..drops.len() {
            for j in i + 1..drops.len() {
                let (a, b) = (drops[i], drops[j]);
                let need = a.r + b.r + GAP;
                let (mut dx, mut dy) = (b.x - a.x, b.y - a.y);
                let mut far = dx.hypot(dy);
                if far >= need - 0.05 {
                    continue;
                }
                clear = false;
                if far < 0.01 {
                    (dx, dy, far) = (1., 0.3 * j as f32, 1_f32.hypot(0.3 * j as f32));
                }
                let push = need - (b.x - a.x).hypot(b.y - a.y);
                // The heavier one gives way less.
                let light = b.r * b.r / (a.r * a.r + b.r * b.r);
                let (ux, uy) = (dx / far, dy / far);
                drops[i].x -= ux * push * light;
                drops[i].y -= uy * push * light;
                drops[j].x += ux * push * (1. - light);
                drops[j].y += uy * push * (1. - light);
            }
        }
        for drop in drops.iter_mut() {
            let edge = drop.r + GAP;
            drop.x = drop.x.min(width - edge).max(edge.min(width / 2.));
            drop.y = drop.y.min(height - edge).max(edge.min(height / 2.));
        }
        if clear {
            return true;
        }
    }
    false
}

/// Where a bubble not seen before starts, by its name (FNV-1a).
fn place(key: &str) -> (f32, f32) {
    let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    (
        (hash >> 48) as f32 / 65535.,
        ((hash >> 24) & 0xffff) as f32 / 65535.,
    )
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use argus_core::{ProcessBirthMs, ProcessRow, Snapshot, SystemStats};

    use super::{
        Care, Cause, Drop, GAP, Kind, Mode, Pulse, Vessel, diagnose, known, pack, short_name,
    };

    const GB: u64 = 1 << 30;

    fn process(pid: u32, name: &str, memory: u64, cpu: f32) -> ProcessRow {
        ProcessRow {
            pid,
            create_time: ProcessBirthMs(i64::from(pid)),
            name: name.into(),
            path: Some(format!("C:\\Apps\\{name}").into()),
            private_ws: memory,
            cpu,
            ..Default::default()
        }
    }

    fn machine(available: u64, cpu: f32, processes: Vec<ProcessRow>) -> Snapshot {
        Snapshot {
            seq: 1,
            processes,
            system: SystemStats {
                mem_total: 16 * GB,
                mem_available: available,
                cpu,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn a_known_program_is_told_by_its_executable() {
        assert_eq!(known("Photoshop.exe"), Some(Kind::Design));
        assert_eq!(known("chrome.exe"), Some(Kind::Browser));
        assert_eq!(known("strange.exe"), None);
        assert_eq!(Kind::Defender.care(), Care::Keep);
        let mut names: Vec<_> = Kind::ALL.iter().map(|kind| kind.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Kind::ALL.len());
    }

    #[test]
    fn a_bubble_names_the_program_not_its_maker() {
        for (name, short) in [
            ("Adobe Photoshop 2026", "Photoshop"),
            ("Google Chrome", "Chrome"),
            ("Telegram Desktop", "Telegram"),
            ("node.exe", "node"),
            ("Microsoft ", "Microsoft"),
        ] {
            assert_eq!(short_name(name), short);
        }
    }

    #[test]
    fn a_mode_never_eases_what_windows_needs() {
        for mode in Mode::ALL {
            for kind in Kind::ALL {
                assert!(!(mode.eases(kind) && kind.care() == Care::Keep));
            }
        }
        assert!(!Mode::Meeting.eases(Kind::Call));
        assert!(!Mode::Design.eases(Kind::Design));
    }

    #[test]
    fn the_vessel_adds_up_to_the_memory_in_use() {
        let mut service = process(20, "svchost.exe", GB, 0.);
        service.windows_process = true;
        let snapshot = machine(
            6 * GB,
            5.,
            vec![
                process(10, "chrome.exe", 2 * GB, 1.),
                process(11, "Photoshop.exe", 3 * GB, 2.),
                service,
            ],
        );
        let vessel = Vessel::of(&snapshot);
        assert_eq!(vessel.used, 10 * GB);
        assert_eq!(vessel.programs.len(), 2);
        assert_eq!(vessel.programs[0].kind, Kind::Design);
        let programs: u64 = vessel.programs.iter().map(|p| p.memory).sum();
        assert_eq!(vessel.system + programs, vessel.used);
    }

    #[test]
    fn the_diagnosis_names_the_weightiest_reason() {
        let ask = |available, cpu, days: u64| {
            let mut snapshot = machine(
                available,
                cpu,
                vec![
                    process(10, "chrome.exe", 4 * GB, cpu * 0.8),
                    process(11, "MsMpEng.exe", 5 * GB, 0.),
                ],
            );
            snapshot.system.uptime_ms = days * 86_400_000;
            let vessel = Vessel::of(&snapshot);
            let mut pulse = Pulse::default();
            pulse.follow(&snapshot, &vessel);
            match diagnose(&snapshot, &vessel, &pulse) {
                Cause::Memory(program) => format!("memory {}", program.unwrap().name),
                Cause::Processor(program) => format!("processor {}", program.unwrap().0.name),
                Cause::Disk(_) => "disk".into(),
                Cause::Uptime(days) => format!("uptime {days}"),
                Cause::Calm => "calm".into(),
            }
        };
        assert!(ask(GB, 90., 0).starts_with("memory chrome"));
        assert!(ask(8 * GB, 90., 0).starts_with("processor chrome"));
        assert_eq!(ask(8 * GB, 10., 9), "uptime 9");
        assert_eq!(ask(8 * GB, 10., 1), "calm");
    }

    #[test]
    fn room_is_made_with_a_program_that_may_be_closed() {
        let mut frozen = process(12, "Figma.exe", 4 * GB, 0.);
        frozen.suspended = true;
        let vessel = Vessel::of(&machine(
            GB,
            5.,
            vec![
                process(10, "MsMpEng.exe", 5 * GB, 0.),
                frozen,
                process(13, "argus.exe", 3 * GB, 0.),
                process(11, "chrome.exe", GB, 0.),
            ],
        ));
        assert_eq!(vessel.closable().unwrap().kind, Kind::Browser);
    }

    #[test]
    fn readings_long_past_are_forgotten() {
        let mut snapshot = machine(8 * GB, 100., vec![process(10, "chrome.exe", GB, 1.)]);
        let vessel = Vessel::of(&snapshot);
        let mut pulse = Pulse::default();
        pulse.follow(&snapshot, &vessel);
        snapshot.seq = 500;
        snapshot.system.cpu = 4.;
        pulse.follow(&snapshot, &vessel);
        assert_eq!(pulse.cpu, 4.);
    }

    #[test]
    fn one_busy_sample_is_no_slow_computer() {
        let mut snapshot = machine(8 * GB, 5., vec![process(10, "chrome.exe", GB, 1.)]);
        let vessel = Vessel::of(&snapshot);
        let mut pulse = Pulse::default();
        pulse.follow(&snapshot, &vessel);
        snapshot.seq = 2;
        snapshot.system.cpu = 100.;
        pulse.follow(&snapshot, &vessel);
        // Drawn again without a new sample.
        pulse.follow(&snapshot, &vessel);
        assert_eq!(diagnose(&snapshot, &vessel, &pulse), Cause::Calm);
    }

    fn apart(drops: &[Drop], width: f32, height: f32) {
        for (i, a) in drops.iter().enumerate() {
            assert!(a.x - a.r >= -0.5 && a.x + a.r <= width + 0.5, "{a:?}");
            assert!(a.y - a.r >= -0.5 && a.y + a.r <= height + 0.5, "{a:?}");
            for b in &drops[i + 1..] {
                let far = (a.x - b.x).hypot(a.y - b.y);
                assert!(far >= a.r + b.r + GAP - 0.5, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn bubbles_never_overlap_and_stay_in_the_water() {
        let names: Vec<String> = (0..12).map(|i| format!("g:c:\\apps\\{i}.exe")).collect();
        for (width, height) in [(600., 300.), (380., 160.), (900., 90.), (300., 500.)] {
            for heavy in [1., 4., 40.] {
                let items: Vec<(&str, f64)> = names
                    .iter()
                    .enumerate()
                    .map(|(i, name)| (name.as_str(), heavy / (i + 1) as f64 + 0.1))
                    .collect();
                let drops = pack(&items, &HashMap::new(), width, height);
                assert_eq!(drops.len(), items.len());
                apart(&drops, width, height);
                assert!(drops[0].r >= drops[11].r);
            }
        }
        assert!(pack(&[], &HashMap::new(), 600., 300.).is_empty());
        assert!(pack(&[("a", 1.)], &HashMap::new(), 600., 5.).is_empty());
    }

    #[test]
    fn a_small_change_hardly_moves_the_bubbles() {
        let names = ["a", "b", "c", "d", "e", "f"];
        let mut items: Vec<(&str, f64)> = names.iter().map(|n| (*n, 1.)).collect();
        let (width, height) = (600., 300.);
        let first = pack(&items, &HashMap::new(), width, height);
        let starts = names
            .iter()
            .zip(&first)
            .map(|(n, d)| ((*n).to_owned(), (d.x / width, d.y / height)))
            .collect();
        items[0].1 = 1.05;
        let second = pack(&items, &starts, width, height);
        for (a, b) in first.iter().zip(&second) {
            assert!((a.x - b.x).hypot(a.y - b.y) < 12., "{a:?} {b:?}");
        }
    }
}
