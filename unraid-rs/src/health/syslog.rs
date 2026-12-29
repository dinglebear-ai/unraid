//! Pulls hardware, filesystem and memory trouble out of Unraid's syslog.
//!
//! Only lines from the programs that report such trouble count. A web request or
//! an app that logs the text of a kernel error must not look like one.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How far apart a link error (`ata3`) and a disk error (`sdc`) may be to count
/// as the same event. The kernel logs them back to back.
const PAIRING_LINES: usize = 20;
const PAIRING_SECONDS: u32 = 30;
/// Example lines kept per event. The count covers the rest.
const SAMPLES: usize = 2;

/// Something that happened one or more times.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Event {
    pub count: usize,
    pub first: String,
    pub last: String,
    pub samples: Vec<String>,
}

impl Event {
    fn add(&mut self, line: &Line) {
        if self.count == 0 {
            self.first = line.time.to_string();
        }
        self.count += 1;
        self.last = line.time.to_string();
        if self.samples.len() < SAMPLES {
            self.samples.push(line.raw.to_string());
        }
    }

    fn merge(&mut self, other: Event) {
        if other.count == 0 {
            return;
        }
        if self.count == 0 {
            *self = other;
            return;
        }
        self.count += other.count;
        self.last = other.last;
        self.samples.extend(other.samples);
        self.samples.truncate(SAMPLES);
    }
}

/// What the log says about one disk.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct DiskEvents {
    /// The connection dropped, reset or corrupted data on the way.
    pub link: Event,
    /// Some of it arrived corrupted, which points at the cable. A disk that is
    /// slow to answer gets reset too, but its data has the right checksum.
    pub crc: bool,
    /// The disk itself couldn't read a sector.
    pub media: Event,
    /// A read or write failed, for a reason the line doesn't give.
    pub io: Event,
    /// A disk was connected under this name after these errors, so they may
    /// belong to the one that was there before.
    pub before_reconnect: bool,
}

impl DiskEvents {
    fn merge(&mut self, other: DiskEvents) {
        self.link.merge(other.link);
        self.media.merge(other.media);
        self.io.merge(other.io);
        self.crc |= other.crc;
        self.before_reconnect |= other.before_reconnect;
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.link.count + self.media.count + self.io.count == 0
    }
}

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Syslog {
    pub lines: usize,
    pub from: String,
    pub to: String,
    /// By device name, such as `sdc` or `nvme0n1`.
    pub disks: BTreeMap<String, DiskEvents>,
    /// By Unraid's own slot name, such as `disk1`.
    pub slots: BTreeMap<String, DiskEvents>,
    /// Link trouble on a port that no disk could be matched to, such as `ata3`.
    pub ports: BTreeMap<String, DiskEvents>,
    /// Filesystem errors by device, such as `md1p1` or `loop2`.
    pub filesystems: BTreeMap<String, Event>,
    /// Errors on FAT drives by device. Unraid's boot drive is one.
    pub fat: BTreeMap<String, Event>,
    /// Unraid's own system image couldn't be read.
    pub system_image: Event,
    pub out_of_memory: Event,
    pub no_space: Event,
    pub hardware: Event,
    pub throttled: Event,
    pub kernel_crash: Event,
    pub unclean_shutdown: Event,
    /// Sectors where a parity check found parity out of step.
    pub parity_errors: Event,
}

struct Line<'a> {
    time: &'a str,
    program: &'a str,
    message: &'a str,
    raw: &'a str,
}

/// Split `Dec 28 23:01:02 Tower kernel: message`.
fn split_line(raw: &str) -> Option<Line<'_>> {
    let time = raw.get(..15)?;
    let bytes = time.as_bytes();
    if !(bytes[0].is_ascii_uppercase()
        && bytes[3] == b' '
        && bytes[6] == b' '
        && bytes[9] == b':'
        && bytes[12] == b':')
    {
        return None;
    }
    let rest = raw.get(15..)?.trim_start();
    let (_host, rest) = rest.split_once(' ')?;
    let (tag, message) = rest.split_once(':')?;
    // A tag is one word: `kernel`, `shfs[1234]`.
    if tag.contains(' ') {
        return None;
    }
    let program = tag.split('[').next().unwrap_or(tag);
    let mut message = message.trim_start();
    // Drop a kernel uptime stamp: `[  123.456789] ata3: ...`.
    if program == "kernel"
        && let Some((stamp, rest)) = message.strip_prefix('[').and_then(|m| m.split_once(']'))
        && stamp.trim().parse::<f64>().is_ok()
    {
        message = rest.trim_start();
    }
    Some(Line {
        time,
        program,
        message,
        raw,
    })
}

fn contains_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

/// `ata3.00: exception` → `ata3`
fn ata_port(message: &str) -> Option<&str> {
    let digits = message
        .strip_prefix("ata")?
        .bytes()
        .take_while(u8::is_ascii_digit)
        .count();
    let end = 3 + digits;
    (digits > 0 && matches!(message.as_bytes().get(end), Some(b'.' | b':')))
        .then(|| &message[..end])
}

/// The text between `(` and the closing `)` that follows `prefix`.
fn in_parens<'a>(message: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = message.strip_prefix(prefix)?.trim_start();
    rest.strip_prefix('(')?.split(')').next()
}

/// Whole-disk name for a disk or partition: `sdc1` → `sdc`, `nvme0n1p1` → `nvme0n1`.
pub(crate) fn whole_disk(name: &str) -> &str {
    let name = name.strip_prefix("/dev/").unwrap_or(name);
    if name.starts_with("nvme") {
        // Only a `p<digits>` after the namespace is a partition.
        return match name.rfind('p') {
            Some(at) if at > 4 && name[at + 1..].bytes().all(|b| b.is_ascii_digit()) => &name[..at],
            _ => name,
        };
    }
    if name.starts_with("sd") {
        return name.trim_end_matches(|c: char| c.is_ascii_digit());
    }
    name
}

/// Seconds since midnight in `Dec 28 23:01:02`.
fn second_of_day(time: &str) -> Option<u32> {
    let mut parts = time.get(7..)?.split(':').map(str::parse::<u32>);
    let mut next = || parts.next()?.ok();
    Some(next()? * 3600 + next()? * 60 + next()?)
}

/// Were these logged on the same day, within [`PAIRING_SECONDS`]?
fn close_in_time(a: &str, b: &str) -> bool {
    a.get(..6) == b.get(..6)
        && second_of_day(a)
            .zip(second_of_day(b))
            .is_some_and(|(a, b)| a.abs_diff(b) <= PAIRING_SECONDS)
}

/// Text that names the process behind it, so the process chose part of it:
/// `plex[991]: segfault at ...`, `traps: plex[991] general protection fault ...`.
fn quotes_a_process(message: &str) -> bool {
    message.starts_with("traps: ") || message.contains("]: segfault at ")
}

enum DiskLine {
    Media,
    Io,
    /// Connected, or connected again.
    Attached,
    Other,
}

/// The disk a kernel line is about and what it says. Only lines that start the
/// way the kernel's disk drivers start theirs count.
fn disk_line(message: &str) -> Option<(&str, DiskLine)> {
    let name_at = |text: &'_ str| {
        text.find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(text.len())
    };
    let message = message
        .strip_prefix("blk_update_request: ")
        .unwrap_or(message);
    let (name, kind) = if let Some(rest) = message.strip_prefix("critical medium error, dev ") {
        (&rest[..name_at(rest)], DiskLine::Media)
    } else if let Some(rest) = IO_ERRORS
        .iter()
        .find_map(|start| message.strip_prefix(start))
    {
        // A drive or controller that refuses TRIM hasn't lost anything.
        let kind = if contains_any(rest, &["(DISCARD)", "(WRITE_ZEROES)"]) {
            DiskLine::Other
        } else {
            DiskLine::Io
        };
        (&rest[..name_at(rest)], kind)
    } else {
        scsi_address(message)?;
        let (_, rest) = message.split_once(": [")?;
        let (name, rest) = rest.split_once("] ")?;
        let kind = if contains_any(rest, &["Medium Error", "Unrecovered read error"]) {
            DiskLine::Media
        } else if rest.starts_with("Attached SCSI") {
            DiskLine::Attached
        } else {
            DiskLine::Other
        };
        (name, kind)
    };
    let name = whole_disk(name);
    (name.starts_with("sd") && name.len() > 2 || name.starts_with("nvme")).then_some((name, kind))
}

/// `sd 2:0:0:0: [sdc] ...` → `2:0:0:0`
fn scsi_address(message: &str) -> Option<&str> {
    let (address, _) = message.strip_prefix("sd ")?.split_once(": ")?;
    (address.split(':').count() == 4 && address.bytes().all(|b| b.is_ascii_digit() || b == b':'))
        .then_some(address)
}

/// `md: disk1 read error, sector=8` → `disk1`, using Unraid's names for parity.
fn array_slot(message: &str) -> Option<String> {
    let (slot, _) = message
        .strip_prefix("md: disk")?
        .split_once(" read error")
        .or_else(|| message.strip_prefix("md: disk")?.split_once(" write error"))?;
    let slot: u32 = slot.parse().ok()?;
    Some(match slot {
        0 => "parity".to_string(),
        29 => "parity2".to_string(),
        n => format!("disk{n}"),
    })
}

/// `nvme nvme0: I/O 12 QID 3 timeout` → `nvme0n1`
fn nvme_controller(message: &str) -> Option<String> {
    let name = message.strip_prefix("nvme ")?.split(':').next()?;
    (name.starts_with("nvme") && !name.contains(' ')).then(|| format!("{name}n1"))
}

/// How the kernel's block layer starts a line about a failed read or write.
const IO_ERRORS: &[&str] = &[
    "I/O error, dev ",
    "critical target error, dev ",
    "device offline error, dev ",
    "timeout error, dev ",
];
const LINK_TEXT: &[&str] = &[
    "hard resetting link",
    "COMRESET failed",
    "limiting SATA link speed",
];
const CRC_TEXT: &[&str] = &["BadCRC", "ICRC", "Interface CRC error"];

pub(crate) fn read(content: &str) -> Syslog {
    let mut log = Syslog::default();
    let mut ports: BTreeMap<String, DiskEvents> = BTreeMap::new();
    // Which disks each port's errors were logged next to.
    let mut port_disks: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut recent_ports: VecDeque<(usize, &str, String)> = VecDeque::new();
    let mut addresses: BTreeMap<String, String> = BTreeMap::new();
    let mut address_events: BTreeMap<String, Event> = BTreeMap::new();

    for (index, raw) in content.lines().enumerate() {
        let Some(line) = split_line(raw) else {
            continue;
        };
        if log.lines == 0 {
            log.from = line.time.to_string();
        }
        log.lines += 1;
        log.to = line.time.to_string();
        let message = line.message;

        match line.program {
            // `copy_file: /mnt/cache/a /mnt/disk1/a (28) No space left on device`
            "shfs" if message.ends_with("(28) No space left on device") => log.no_space.add(&line),
            "rsyslogd" if message.contains("No space left on device") => log.no_space.add(&line),
            "emhttpd" if message.contains("unclean shutdown detected") => {
                log.unclean_shutdown.add(&line);
            }
            _ => {}
        }
        if line.program != "kernel" || quotes_a_process(message) {
            continue;
        }

        while recent_ports.front().is_some_and(|(at, time, _)| {
            index - at > PAIRING_LINES || !close_in_time(time, line.time)
        }) {
            recent_ports.pop_front();
        }

        if let Some(port) = ata_port(message) {
            let events = ports.entry(port.to_string()).or_default();
            if message.contains("{ UNC }") {
                events.media.add(&line);
            } else if contains_any(message, CRC_TEXT) {
                events.crc = true;
                events.link.add(&line);
            } else if contains_any(message, LINK_TEXT) {
                events.link.add(&line);
            } else if !message.contains("exception Emask") {
                continue;
            }
            recent_ports.push_back((index, line.time, port.to_string()));
        } else if let Some(rest) = message.strip_prefix("md: recovery thread: ") {
            // `P incorrect, sector=6144512`, or `P corrected, sector=...`
            if contains_any(rest, &["incorrect, sector=", "corrected, sector="]) {
                log.parity_errors.add(&line);
            }
        } else if let Some(slot) = array_slot(message) {
            log.slots.entry(slot).or_default().io.add(&line);
        } else if let Some(disk) = nvme_controller(message) {
            if message.contains("controller is down")
                || (message.contains(": I/O ") && message.contains("timeout"))
            {
                log.disks.entry(disk).or_default().link.add(&line);
            }
        } else if let Some(device) = in_parens(message, "XFS") {
            if contains_any(
                message,
                &[
                    "orruption",
                    "metadata I/O error",
                    "log I/O error",
                    "hutting down filesystem",
                ],
            ) {
                log.filesystems
                    .entry(device.to_string())
                    .or_default()
                    .add(&line);
            }
        } else if let Some(device) = in_parens(message, "BTRFS error")
            .or_else(|| in_parens(message, "BTRFS: error"))
            .or_else(|| {
                in_parens(message, "BTRFS info").filter(|_| message.contains("forced readonly"))
            })
            .or_else(|| in_parens(message, "BTRFS critical"))
            .or_else(|| in_parens(message, "EXT4-fs error"))
            .or_else(|| {
                in_parens(message, "BTRFS warning").filter(|_| message.contains("csum failed"))
            })
        {
            // `device nvme0n1p1: state EA` and `device sdb1` both appear.
            let device = device.strip_prefix("device ").unwrap_or(device);
            let device = device.split([':', ' ']).next().unwrap_or(device);
            log.filesystems
                .entry(device.to_string())
                .or_default()
                .add(&line);
        } else if message.starts_with("SQUASHFS error: ") {
            log.system_image.add(&line);
        } else if let Some(device) = in_parens(message, "FAT-fs") {
            if contains_any(message, &["error", "read-only"]) {
                log.fat
                    .entry(whole_disk(device).to_string())
                    .or_default()
                    .add(&line);
            }
        } else if message.starts_with("Out of memory: Killed process")
            || message.starts_with("Memory cgroup out of memory: Killed process")
        {
            log.out_of_memory.add(&line);
        } else if message.starts_with("mce: [Hardware Error]") {
            log.hardware.add(&line);
        } else if message
            .strip_prefix("mce: ")
            .unwrap_or(message)
            .starts_with("CPU")
            && contains_any(
                message,
                &[
                    "temperature above threshold",
                    "temperature is above threshold",
                ],
            )
        {
            log.throttled.add(&line);
        } else if [
            "BUG: ",
            "Oops: ",
            "general protection fault",
            "watchdog: BUG: soft lockup",
        ]
        .iter()
        .any(|start| message.starts_with(start))
        {
            log.kernel_crash.add(&line);
        } else if let Some((disk, kind)) = disk_line(message) {
            if let Some(address) = scsi_address(message) {
                addresses.insert(address.to_string(), disk.to_string());
            }
            let events = log.disks.entry(disk.to_string()).or_default();
            match kind {
                DiskLine::Media => events.media.add(&line),
                DiskLine::Io => events.io.add(&line),
                DiskLine::Attached => {
                    events.before_reconnect = !events.is_empty();
                    for (port, disks) in &mut port_disks {
                        if disks.contains(disk)
                            && let Some(earlier) = ports.get_mut(port)
                        {
                            earlier.before_reconnect = true;
                        }
                    }
                    continue;
                }
                DiskLine::Other => continue,
            }
            // Errors from two ports at once can't be told apart, so only a lone
            // port is matched.
            let near: BTreeSet<&String> = recent_ports.iter().map(|(_, _, port)| port).collect();
            if near.len() == 1
                && let Some(port) = near.first()
            {
                port_disks
                    .entry((*port).clone())
                    .or_default()
                    .insert(disk.to_string());
            }
        } else if message.contains("attempting task abort")
            && let Some(address) = scsi_address(message)
        {
            address_events
                .entry(address.to_string())
                .or_default()
                .add(&line);
        }
    }
    log.disks.retain(|_, events| !events.is_empty());

    for (port, events) in ports {
        if events.is_empty() {
            continue;
        }
        match port_disks.get(&port).filter(|disks| disks.len() == 1) {
            Some(disks) => {
                for disk in disks {
                    log.disks
                        .entry(disk.clone())
                        .or_default()
                        .merge(events.clone());
                }
            }
            None => {
                log.ports.insert(port, events);
            }
        }
    }
    for (address, link) in address_events {
        if let Some(disk) = addresses.get(&address) {
            log.disks.entry(disk.clone()).or_default().link.merge(link);
        } else {
            log.ports.entry(address).or_default().link.merge(link);
        }
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    const CABLE: &str = "\
Dec 28 02:11:04 Tower kernel: ata3.00: exception Emask 0x10 SAct 0x40 SErr 0x280100 action 0x6 frozen
Dec 28 02:11:04 Tower kernel: ata3: SError: { UnrecovData 10B8B BadCRC }
Dec 28 02:11:04 Tower kernel: ata3.00: failed command: READ FPDMA QUEUED
Dec 28 02:11:04 Tower kernel: ata3: hard resetting link
Dec 28 02:11:05 Tower kernel: sd 2:0:0:0: [sdc] tag#6 FAILED Result: hostbyte=DID_OK driverbyte=DRIVER_OK cmd_age=1s
Dec 28 02:11:05 Tower kernel: I/O error, dev sdc, sector 1953525160 op 0x0:(READ) flags 0x0 phys_seg 1 prio class 2
Dec 28 02:11:05 Tower kernel: md: disk1 read error, sector=1953525096
";

    #[test]
    fn link_errors_are_matched_to_the_disk_logged_beside_them() {
        let log = read(CABLE);
        let disk = &log.disks["sdc"];
        assert_eq!(disk.link.count, 2);
        assert_eq!(disk.media.count, 0);
        assert_eq!(disk.io.count, 1);
        assert_eq!(log.slots["disk1"].io.count, 1);
        assert!(log.ports.is_empty(), "{:?}", log.ports);
    }

    #[test]
    fn two_ports_failing_together_are_not_guessed_at() {
        let log = read(
            "\
Dec 28 02:11:04 Tower kernel: ata3: hard resetting link
Dec 28 02:11:04 Tower kernel: ata4: hard resetting link
Dec 28 02:11:05 Tower kernel: I/O error, dev sdc, sector 8 op 0x0:(READ)
",
        );
        assert_eq!(log.disks["sdc"].link.count, 0);
        assert_eq!(log.ports.len(), 2);
    }

    #[test]
    fn unreadable_sectors_count_as_media_errors() {
        let log = read(
            "\
Dec 28 02:11:04 Tower kernel: ata3.00: error: { UNC }
Dec 28 02:11:05 Tower kernel: sd 2:0:0:0: [sdc] tag#6 Sense Key : Medium Error [current]
Dec 28 02:11:05 Tower kernel: critical medium error, dev sdc, sector 8 op 0x0:(READ)
",
        );
        assert_eq!(log.disks["sdc"].media.count, 3);
        assert_eq!(log.disks["sdc"].link.count, 0);
    }

    #[test]
    fn controller_resets_follow_the_scsi_address() {
        let log = read(
            "\
Dec 28 01:00:00 Tower kernel: sd 1:0:3:0: [sdf] Attached SCSI disk
Dec 28 02:00:00 Tower kernel: sd 1:0:3:0: attempting task abort!scmd(0x00000000), outstanding for 30000 ms
",
        );
        assert_eq!(log.disks["sdf"].link.count, 1);
    }

    #[test]
    fn text_from_other_programs_is_ignored() {
        let log = read(
            "\
Dec 28 02:11:04 Tower nginx: kernel: critical medium error, dev sdc, sector 8
Dec 28 02:11:04 Tower php-fpm[22]: Out of memory: Killed process 1 (x)
Dec 28 02:11:04 Tower my app says kernel: critical medium error, dev sdc
",
        );
        assert!(log.disks.is_empty());
        assert_eq!(log.out_of_memory.count, 0);
    }

    #[test]
    fn a_normal_boot_reports_nothing() {
        let log = read(
            "\
Dec 28 00:00:01 Tower kernel: ata5: SATA link down (SStatus 0 SControl 300)
Dec 28 00:00:01 Tower kernel: ata1: SATA link up 6.0 Gbps (SStatus 133 SControl 300)
Dec 28 00:00:01 Tower kernel: ata1.00: configured for UDMA/133
Dec 28 00:00:01 Tower kernel: ata2: link is slow to respond, please be patient (ready=0)
Dec 28 00:00:01 Tower kernel: sd 0:0:0:0: [sda] 60062500 512-byte logical blocks: (30.8 GB/28.6 GiB)
Dec 28 00:00:02 Tower kernel: XFS (md1p1): Mounting V5 Filesystem
Dec 28 00:00:02 Tower kernel: XFS (md1p1): Ending clean mount
Dec 28 00:00:02 Tower kernel: BTRFS info (device nvme0n1p1): using crc32c
Dec 28 00:00:02 Tower kernel: mce: CPU0: Thermal monitoring enabled (TM1)
Dec 28 00:00:02 Tower kernel: nvme nvme0: 8/0/0 default/read/poll queues
Dec 28 00:00:02 Tower kernel: nvme nvme0: Shutdown timeout set to 10 seconds
Dec 28 00:00:02 Tower kernel: sd 1:0:0:0: Power-on or device reset occurred
Dec 28 00:00:03 Tower kernel: sd 1:0:0:0: [sdb] Attached SCSI disk
Dec 28 00:00:04 Tower kernel: sd 1:0:0:0: [sdb] tag#1 FAILED Result: hostbyte=DID_OK driverbyte=DRIVER_OK cmd_age=0s
Dec 28 00:00:04 Tower kernel: sd 1:0:0:0: [sdb] tag#1 Sense Key : Illegal Request [current]
Dec 28 00:00:04 Tower kernel: critical target error, dev sdb, sector 0 op 0x3:(DISCARD) flags 0x800
Dec 28 00:00:05 Tower kernel: pcieport 0000:00:1c.0: AER: Corrected error message received
Dec 28 00:00:05 Tower move: move: file: /mnt/cache/media/No space left on device.txt [10301,1]
",
        );
        let expected = Syslog {
            lines: 18,
            from: "Dec 28 00:00:01".into(),
            to: "Dec 28 00:00:05".into(),
            ..Syslog::default()
        };
        assert_eq!(log, expected);
    }

    #[test]
    fn filesystem_and_memory_errors_are_grouped() {
        let log = read(
            "\
Dec 28 00:00:02 Tower kernel: [  123.456789] XFS (md1p1): Metadata corruption detected at xfs_buf
Dec 28 00:00:02 Tower kernel: BTRFS error (device loop2: state EA): bdev /dev/loop2 errs: wr 1, rd 0
Dec 28 00:00:02 Tower kernel: BTRFS warning (device nvme0n1p1): csum failed root 5 ino 257
Dec 28 03:00:02 Tower kernel: Memory cgroup out of memory: Killed process 991 (Plex Media Serv) total-vm:1kB
Dec 28 03:00:02 Tower shfs: copy_file: /mnt/cache/a /mnt/disk1/a (28) No space left on device
Dec 28 03:00:02 Tower emhttpd: unclean shutdown detected
",
        );
        assert_eq!(
            log.filesystems.keys().collect::<Vec<_>>(),
            ["loop2", "md1p1", "nvme0n1p1"]
        );
        assert_eq!(log.out_of_memory.count, 1);
        assert_eq!(log.no_space.count, 1);
        assert_eq!(log.unclean_shutdown.count, 1);
    }

    #[test]
    fn a_process_cannot_name_itself_into_a_finding() {
        let log = read(
            "\
Dec 28 02:11:04 Tower kernel: SQUASHFS error[4321]: segfault at 0 ip 0 sp 0 error 4 in x
Dec 28 02:11:04 Tower kernel: BUG: x[4321]: segfault at 0 ip 0 sp 0 error 4 in critical medium error, dev sdc, sector 8[7f]
Dec 28 02:11:04 Tower kernel: traps: ffmpeg[12345] general protection fault ip:7f sp:7f error:0 in libc.so
Dec 28 02:11:04 Tower kernel: app says critical medium error, dev sdc, sector 8
",
        );
        assert_eq!(
            log,
            Syslog {
                lines: 4,
                from: "Dec 28 02:11:04".into(),
                to: "Dec 28 02:11:04".into(),
                ..Syslog::default()
            }
        );
    }

    #[test]
    fn errors_hours_apart_are_not_paired() {
        let log = read(
            "\
Dec 28 01:00:00 Tower kernel: ata3: hard resetting link
Dec 28 09:30:00 Tower kernel: I/O error, dev sdc, sector 8 op 0x0:(READ)
",
        );
        assert_eq!(log.disks["sdc"].link.count, 0);
        assert!(log.ports.contains_key("ata3"));
    }

    #[test]
    fn errors_before_a_disk_was_connected_again_are_marked() {
        let log = read(
            "\
Dec 28 01:00:00 Tower kernel: critical medium error, dev sdc, sector 8 op 0x0:(READ)
Dec 28 03:00:00 Tower kernel: sd 2:0:0:0: [sdc] Attached SCSI disk
",
        );
        assert!(log.disks["sdc"].before_reconnect);
    }

    #[test]
    fn partitions_map_to_their_disk() {
        assert_eq!(whole_disk("/dev/sdc1"), "sdc");
        assert_eq!(whole_disk("nvme0n1p1"), "nvme0n1");
        assert_eq!(whole_disk("nvme0n1"), "nvme0n1");
        assert_eq!(whole_disk("md1p1"), "md1p1");
    }

    #[test]
    fn odd_lines_do_not_panic() {
        for text in [
            "",
            "\n\n",
            "x",
            "Dec 28 00:00:02",
            "Dec 28 00:00:02 Tower",
            "Dec 28 00:00:02 Tower kernel:",
            "Dec 28 00:00:02 Tower kernel: ata",
            "Dec 28 00:00:02 Tower kernel: ata:",
            "Dec 28 00:00:02 Tower kernel: [sd",
            "Dec 28 00:00:02 Tower kernel: nvme ",
            "Dec 28 00:00:02 Tower kernel: XFS (",
            "Dec 28 00:00:02 Tower kernel: md: disk read error",
            "ééééééééééééééééééé kernel: x",
            "Dec 28 00:00:0é Tower kernel: x",
        ] {
            read(text);
        }
    }
}
