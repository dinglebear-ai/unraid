//! Fixed rules that turn the readings into findings.
//!
//! No rule states a cause as certain. A cause is there only when the evidence
//! points at one, and the evidence is always listed beside it.

use std::collections::BTreeMap;

use super::queries::{Array, ArrayDisk, Container, Docker, Metrics, Parity, Thresholds, Vars};
use super::syslog::{DiskEvents, Event, Syslog, whole_disk};
use super::{Evidence, Finding, Severity};
use crate::gql_typed::{
    ArrayDiskStatus, ArrayState, BigInt, ContainerState, NotificationImportance, NotificationRead,
    ParityCheckStatus, UpsDevice,
};

/// Unraid's defaults, used when its settings can't be read.
const DEFAULT_THRESHOLDS: Thresholds = Thresholds {
    warning: 70,
    critical: 90,
    hot: 45,
    max: Some(55),
};
/// Unraid keeps separate limits for SSDs, but its API doesn't return them. These
/// are its defaults.
const SSD_HOT: i32 = 60;
const SSD_MAX: i32 = 70;

/// Everything that was read. `None` means the source was skipped or failed.
#[derive(Default)]
pub(crate) struct Readings {
    pub array: Option<Array>,
    pub parity_history: Option<Vec<Parity>>,
    pub thresholds: Option<Thresholds>,
    pub vars: Option<Vars>,
    pub metrics: Option<Metrics>,
    pub notifications: Option<Vec<NotificationRead>>,
    pub docker: Option<Docker>,
    pub ups: Option<Vec<UpsDevice>>,
    pub syslog: Option<Syslog>,
}

pub(crate) fn findings(r: &Readings) -> Vec<Finding> {
    let mut out = Vec::new();
    if let Some(array) = &r.array {
        array_state(array, &mut out);
    }
    disk_errors(r, &mut out);
    if let (Some(array), Some(alerts)) = (&r.array, &r.notifications) {
        vanished_disks(array, alerts, &mut out);
    }
    let disk_trouble = out.iter().any(|finding| finding.severity < Severity::Info);
    unmountable(r, &mut out);
    if let Some(array) = &r.array {
        temperatures(array, r.thresholds.as_ref(), &mut out);
        space(array, r.thresholds.as_ref(), &mut out);
    }
    let hardware_errors = r.syslog.as_ref().is_some_and(|log| log.hardware.count > 0);
    parity(r, disk_trouble || hardware_errors, &mut out);
    if let Some(log) = &r.syslog {
        let boot = r
            .array
            .as_ref()
            .and_then(|a| a.boot.as_ref()?.device.as_deref());
        log_events(log, boot, &mut out);
    }
    if let Some(metrics) = &r.metrics {
        memory(metrics, &mut out);
    }
    if let Some(docker) = &r.docker {
        containers(docker, r.syslog.as_ref(), &mut out);
    }
    for ups in r.ups.iter().flatten() {
        ups_status(ups, &mut out);
    }
    if let Some(alerts) = &r.notifications {
        unread_alerts(alerts, &mut out);
    }
    // Stable, so findings of one severity keep the order above.
    out.sort_by_key(|finding| finding.severity);
    out
}

fn evidence(source: &'static str, detail: impl Into<String>) -> Evidence {
    Evidence {
        source,
        detail: detail.into(),
    }
}

/// A count with its time span, then the example lines.
fn event_evidence(what: &str, event: &Event, out: &mut Vec<Evidence>) {
    if event.count == 0 {
        return;
    }
    out.push(evidence(
        "syslog",
        if event.count == 1 {
            format!("{what}: once, at {}", event.last)
        } else {
            format!(
                "{what}: {} lines, from {} to {}",
                event.count, event.first, event.last
            )
        },
    ));
    out.extend(event.samples.iter().map(|line| evidence("syslog", line)));
}

fn number(value: &Option<BigInt>) -> f64 {
    value.as_ref().and_then(BigInt::as_f64).unwrap_or(0.0)
}

/// Whether the API gave the size of a disk's filesystem, but not what is free.
pub(super) fn lacks_free_space(disk: &ArrayDisk) -> bool {
    number(&disk.fs_size) > 0.0 && disk.fs_free.as_ref().and_then(BigInt::as_f64).is_none()
}

fn label(disk: &ArrayDisk) -> String {
    match (disk.name.as_deref(), disk.device.as_deref()) {
        (Some(name), Some(device)) if !device.is_empty() => format!("{name} ({device})"),
        (Some(name), _) => name.to_string(),
        (None, Some(device)) => device.to_string(),
        (None, None) => "unnamed disk".to_string(),
    }
}

fn all_disks(array: &Array) -> impl Iterator<Item = &ArrayDisk> {
    array
        .parities
        .iter()
        .chain(&array.disks)
        .chain(&array.caches)
}

/// Shorten a list for a sentence: `a, b, c and 4 more`.
fn listed(items: &[String]) -> String {
    const SHOWN: usize = 8;
    let shown = items[..items.len().min(SHOWN)].join(", ");
    match items.len().saturating_sub(SHOWN) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

pub(super) fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

// ── array ────────────────────────────────────────────────────────────────────

/// Unraid's API can keep serving an old array state after a change. A mounted
/// filesystem shows that the array runs, whatever the state says.
pub(super) fn is_running(array: &Array) -> bool {
    matches!(array.state, ArrayState::Started) || array.disks.iter().any(is_mounted)
}

fn is_mounted(disk: &ArrayDisk) -> bool {
    number(&disk.fs_size) > 0.0
}

fn array_state(array: &Array, out: &mut Vec<Finding>) {
    if is_running(array) {
        return;
    }
    let state = array.state;
    let detail = format!("array state is {}", enum_name(&state));
    match state {
        ArrayState::Started => {}
        ArrayState::Stopped => out.push(
            Finding::new(Severity::Warning, "Array", "The array is stopped, so shares, containers and VMs aren't available.")
                .evidence(evidence("array", detail))
                .next("Start the array if nobody stopped it on purpose."),
        ),
        _ => out.push(
            Finding::new(Severity::Critical, "Array", "The array isn't running, and its disk setup needs a decision first.")
                .evidence(evidence("array", detail))
                .next("Open the Main page in Unraid and read what it says about the disks before you start the array."),
        ),
    }
}

/// The name GraphQL uses for an enum value, such as `DISK_DSBL`.
fn enum_name<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_else(|| "unknown".to_string())
}

/// What an Unraid disk status means, if it's a problem.
fn status_problem(status: ArrayDiskStatus) -> Option<(Severity, &'static str)> {
    use ArrayDiskStatus::*;
    match status {
        DiskOk | DiskNp => None,
        DiskDsbl => Some((
            Severity::Critical,
            "Unraid has disabled this disk after a failed write.",
        )),
        DiskNpDsbl => Some((
            Severity::Critical,
            "This disk is disabled and no disk is in its slot.",
        )),
        DiskNpMissing => Some((Severity::Critical, "This disk is missing.")),
        DiskWrong => Some((
            Severity::Critical,
            "The disk in this slot isn't the one Unraid expects.",
        )),
        DiskInvalid => Some((
            Severity::Warning,
            "This disk's contents aren't complete. Unraid is rebuilding it, or still has to.",
        )),
        DiskDsblNew | DiskNew => Some((
            Severity::Info,
            "This is a new disk that Unraid hasn't built yet.",
        )),
    }
}

/// A parity slot with no disk assigned. Unraid calls it `DISK_NP`, or
/// `DISK_NP_DSBL` when the array has run without that parity disk.
fn is_unused_parity(array: &Array, disk: &ArrayDisk) -> bool {
    use ArrayDiskStatus::{DiskNp, DiskNpDsbl};
    array
        .parities
        .iter()
        .any(|parity| std::ptr::eq(parity, disk))
        && matches!(disk.status, None | Some(DiskNp | DiskNpDsbl))
        && disk.device.as_deref().unwrap_or_default().is_empty()
}

pub(super) fn has_parity(array: &Array) -> bool {
    !array
        .parities
        .iter()
        .all(|disk| is_unused_parity(array, disk))
}

// ── disk errors ──────────────────────────────────────────────────────────────

fn disk_errors(r: &Readings, out: &mut Vec<Finding>) {
    let none = Syslog::default();
    let log = r.syslog.as_ref().unwrap_or(&none);
    let mut reported: Vec<String> = Vec::new();

    let disks = r
        .array
        .iter()
        .flat_map(|array| all_disks(array).filter(|disk| !is_unused_parity(array, disk)));
    for disk in disks {
        let device = whole_disk(disk.device.as_deref().unwrap_or_default());
        let slot = disk.name.as_deref().unwrap_or_default();
        let events = log.disks.get(device).cloned().unwrap_or_default();
        let slot_events = log.slots.get(slot).cloned().unwrap_or_default();
        reported.push(device.to_string());

        let errors = number(&disk.num_errors);
        let status = disk.status.and_then(status_problem);
        if status.is_none() && errors <= 0.0 && events.is_empty() && slot_events.is_empty() {
            continue;
        }

        let (severity, problem) = match status {
            Some((severity, text)) => (severity, text.to_string()),
            // A reset that lost no data is worth knowing, not worrying about.
            None if errors <= 0.0
                && events.media.count + events.io.count + slot_events.io.count == 0 =>
            {
                (
                    Severity::Info,
                    "The connection to this disk was reset, with no read or write errors."
                        .to_string(),
                )
            }
            None => (
                Severity::Warning,
                "This disk has had read or write errors.".to_string(),
            ),
        };
        let mut finding = Finding::new(severity, &label(disk), &problem);
        if let Some(status) = disk.status.filter(|s| status_problem(*s).is_some()) {
            finding = finding.evidence(evidence(
                "array",
                format!("status is {}", enum_name(&status)),
            ));
        }
        if errors > 0.0 {
            finding = finding.evidence(evidence(
                "array",
                format!(
                    "{} since the counters were last cleared",
                    plural(errors as usize, "error", "errors")
                ),
            ));
        }
        disk_log_evidence(&events, &slot_events, &mut finding.evidence);
        let finding = with_disk_cause(finding, disk, &events, errors, r.syslog.is_some());
        out.push(with_smart_alert(finding, r, device, &events));
    }

    // Disks outside the array and pools, such as unassigned devices.
    for (device, events) in &log.disks {
        if reported.contains(device) || events.media.count + events.io.count == 0 {
            continue;
        }
        let mut finding = Finding::new(
            Severity::Warning,
            &format!("{device} (not in the array or a pool)"),
            "This disk has had read or write errors.",
        );
        disk_log_evidence(events, &DiskEvents::default(), &mut finding.evidence);
        let finding = with_cause_from_log(finding, device, events);
        out.push(with_smart_alert(finding, r, device, events));
    }
    for (port, events) in &log.ports {
        let (severity, problem) = if events.media.count > 0 {
            (
                Severity::Warning,
                "A disk couldn't read some of its sectors, and the log doesn't say which disk it was.",
            )
        } else {
            (
                Severity::Info,
                "A disk connection was reset, and the log doesn't say which disk it was.",
            )
        };
        let mut finding = Finding::new(severity, &format!("Port {port}"), problem);
        disk_log_evidence(events, &DiskEvents::default(), &mut finding.evidence);
        out.push(finding.next("Find the disk on this port in the syslog's start-up lines."));
    }
}

/// Unraid's own unread alert about this disk's SMART values, if there is one.
/// CRC errors are left out, because those come from the cable.
fn smart_alert<'a>(r: &'a Readings, device: &str) -> Option<&'a NotificationRead> {
    r.notifications.iter().flatten().find(|alert| {
        // Unraid's own alerts are in lower case, such as "udma crc error count is 12".
        let text =
            format!("{} {} {}", alert.title, alert.subject, alert.description).to_ascii_lowercase();
        let mut words = text.split(|c: char| !c.is_ascii_alphanumeric());
        !device.is_empty()
            && words.any(|word| word == device)
            && text.contains("smart")
            && !text.contains("crc")
    })
}

/// Don't blame only the cable while Unraid warns about the disk itself.
fn with_smart_alert(finding: Finding, r: &Readings, device: &str, events: &DiskEvents) -> Finding {
    let Some(alert) = smart_alert(r, device) else {
        return finding;
    };
    let mut finding = finding;
    let line = evidence(
        "notifications",
        format!(
            "unread since {}: {}. {}",
            alert.timestamp.as_deref().unwrap_or("an unknown date"),
            alert.subject,
            alert.description
        ),
    );
    // Near the top, because long evidence is cut.
    let at = finding.evidence.len().min(1);
    finding.evidence.insert(at, line);
    if finding.likely_cause.is_some() && events.link.count > 0 && events.media.count == 0 {
        finding = finding
            .cause("Could be the disk or its cable. The log has connection resets, and Unraid has an unread alert about this disk's SMART values.")
            .next("Check that your backup is current and swap the cable, then run an extended SMART test.");
    }
    finding
}

/// Disks that Unraid has an unread error alert about and its API no longer lists.
/// The API leaves out a slot whose disk is gone, so nothing else shows this.
fn vanished_disks(array: &Array, alerts: &[NotificationRead], out: &mut Vec<Finding>) {
    let listed: Vec<&str> = all_disks(array)
        .filter(|disk| disk.device.as_deref().is_some_and(|d| !d.is_empty()))
        .filter_map(|disk| disk.name.as_deref())
        .collect();
    let mut seen = Vec::new();
    for alert in alerts {
        // `Alert [TOWER] - Disk 2 in error state (disk dsbl)`
        let Some(name) = alert
            .subject
            .split_once(" - ")
            .and_then(|(_, rest)| rest.split_once(" in error state"))
            .map(|(name, _)| name)
        else {
            continue;
        };
        // Unraid also writes `Parity disk` and `Cache disk`.
        let name = name.strip_suffix(" disk").unwrap_or(name);
        let slot = name.to_ascii_lowercase().replace(' ', "");
        if listed.contains(&slot.as_str()) || seen.contains(&slot) {
            continue;
        }
        out.push(
            Finding::new(
                Severity::Critical,
                name,
                "Unraid reported this disk in error, and no longer lists it.",
            )
            .evidence(evidence(
                "notifications",
                format!(
                    "unread since {}: {}",
                    alert.timestamp.as_deref().unwrap_or("an unknown date"),
                    alert.subject
                ),
            ))
            .evidence(evidence("array", format!("{slot} isn't in the list of disks")))
            .cause("Likely a failed disk, or a cable, power or controller problem, unless somebody removed the disk.")
            .next("Look at the Main page in Unraid. Don't start a rebuild before you've checked the cable and power."),
        );
        seen.push(slot);
    }
}

fn disk_log_evidence(events: &DiskEvents, slot: &DiskEvents, out: &mut Vec<Evidence>) {
    event_evidence("sectors the disk couldn't read", &events.media, out);
    event_evidence(
        "connection resets or corrupted transfers",
        &events.link,
        out,
    );
    event_evidence("failed reads or writes", &events.io, out);
    event_evidence("errors Unraid's array driver logged", &slot.io, out);
}

fn with_disk_cause(
    finding: Finding,
    disk: &ArrayDisk,
    events: &DiskEvents,
    errors: f64,
    has_log: bool,
) -> Finding {
    let device = whole_disk(disk.device.as_deref().unwrap_or_default());
    if events.media.count + events.link.count > 0 {
        return with_cause_from_log(finding, device, events);
    }
    match disk.status {
        Some(ArrayDiskStatus::DiskDsbl) => finding.next(
            "Don't format or rebuild yet. Check the cable and run an extended SMART test first, because nothing that was read shows why the write failed.",
        ),
        Some(ArrayDiskStatus::DiskNpMissing | ArrayDiskStatus::DiskNpDsbl) => finding
            .cause("Likely a cable, power or controller problem if nobody removed the disk.")
            .next("Check that the disk is connected and has power."),
        Some(ArrayDiskStatus::DiskWrong) => {
            finding.next("Check the disk assignments on Unraid's Main page before you start the array.")
        }
        _ if errors > 0.0 && has_log => finding.next(
            "Run an extended SMART test and check the cable. The syslog that was read doesn't show what kind of errors these were.",
        ),
        _ if errors > 0.0 => finding.next("Run an extended SMART test and check the cable."),
        _ => finding,
    }
}

fn with_cause_from_log(finding: Finding, device: &str, events: &DiskEvents) -> Finding {
    if events.before_reconnect {
        return finding.next(
            "Check which disk these lines are about first. A disk was connected under this name after them, so they may belong to an earlier one.",
        );
    }
    let nvme = device.starts_with("nvme");
    match (events.media.count > 0, events.link.count > 0) {
        (true, false) => finding
            .cause("Likely the disk itself, because it reported sectors it can't read.")
            .next("Check that your backup is current, then run an extended SMART test."),
        (false, true) if nvme => finding
            .cause("Likely the drive's slot, power saving or firmware, because the drive stopped answering.")
            .next("Look for a firmware update and reseat the drive before you replace it."),
        (false, true) if events.crc => finding
            .cause("Likely the cable, power or port rather than the disk, because data arrived corrupted and the disk reported no unreadable sectors.")
            .next("Reseat or swap the data and power cables before you replace the disk."),
        (false, true) => finding
            .cause("Could be the cable, power, port or the disk itself. The connection was reset, and each of them can cause that.")
            .next("Check that your backup is current and swap the cable first, then run an extended SMART test."),
        (true, true) => finding
            .cause("Could be the disk or its cable. The log has unreadable sectors and connection resets.")
            .next("Check that your backup is current and swap the cable, then run an extended SMART test."),
        (false, false) => {
            finding.next("Run an extended SMART test and check the cable.")
        }
    }
}

/// Disks without a mounted filesystem while the array runs.
///
/// `vars` names the disks that can't be mounted, but Unraid's API can keep serving
/// it from before a change, so each disk's own size has to agree.
fn unmountable(r: &Readings, out: &mut Vec<Finding>) {
    if let Some(array) = r.array.as_ref().filter(|array| is_running(array)) {
        // Slot numbers, such as `1,2,30`.
        let named: Vec<i32> = r
            .vars
            .as_ref()
            .filter(|vars| vars.fs_num_unmountable.unwrap_or(0) > 0)
            .and_then(|vars| vars.fs_unmountable_mask.as_deref())
            .map(|mask| {
                mask.split(',')
                    .filter_map(|n| n.trim().parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        let others_mounted = array.disks.iter().any(is_mounted);
        // The other disks of a pool, such as `cache2`, never have a size.
        let is_pool_member = |disk: &ArrayDisk| {
            let name = disk.name.as_deref().unwrap_or_default();
            name.ends_with(|c: char| c.is_ascii_digit())
        };
        let empty = |disk: &&ArrayDisk| disk.fs_size.is_some() && !is_mounted(disk);
        let unmounted: Vec<String> = array
            .disks
            .iter()
            .filter(|_| others_mounted)
            .chain(array.caches.iter().filter(|disk| !is_pool_member(disk)))
            .chain(all_disks(array).filter(|disk| named.contains(&disk.idx)))
            .filter(empty)
            .map(|disk| (disk.idx, label(disk)))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect();
        if !unmounted.is_empty() {
            out.push(
                Finding::new(
                    Severity::Critical,
                    "Unmounted disks",
                    &format!(
                        "Unraid hasn't mounted {}, so any files there aren't available.",
                        plural(unmounted.len(), "disk", "disks")
                    ),
                )
                .evidence(evidence(
                    "array",
                    format!("no filesystem size for {}", listed(&unmounted)),
                ))
                .cause("Likely a damaged or missing filesystem, or a new disk that hasn't been formatted.")
                .next("Format it only if it's new and empty, because that erases it. Otherwise check its filesystem from the disk's page in Unraid with the array in maintenance mode."),
            );
        } else if !others_mounted && array.disks.iter().any(|disk| empty(&disk)) {
            out.push(
                Finding::new(
                    Severity::Info,
                    "Array",
                    "No array disk has a mounted filesystem, so the array may be stopped or in maintenance mode.",
                )
                .evidence(evidence("array", "no array disk has a filesystem size")),
            );
        }
    }
    let Some(vars) = &r.vars else { return };
    if vars.config_valid == Some(false) {
        out.push(
            Finding::new(
                Severity::Warning,
                "Unraid configuration",
                "Unraid says its configuration isn't valid.",
            )
            .evidence(evidence("vars", "configValid is false"))
            .next("Check the licence and the boot drive on Unraid's Registration page."),
        );
    }
}

// ── temperature and space ────────────────────────────────────────────────────

fn temperatures(array: &Array, thresholds: Option<&Thresholds>, out: &mut Vec<Finding>) {
    let limits = thresholds.unwrap_or(&DEFAULT_THRESHOLDS);
    let mut severity = Severity::Info;
    let mut hot = Vec::new();
    for disk in all_disks(array) {
        let Some(temp) = disk.temp else { continue };
        let (warm, max) = if disk.rotational == Some(false) {
            (SSD_HOT, SSD_MAX)
        } else {
            (limits.hot, limits.max.unwrap_or(i32::MAX))
        };
        // Unraid treats 0 as "no limit", for each of them.
        let over_max = max > 0 && temp >= max;
        if !over_max && (warm <= 0 || temp < warm) {
            continue;
        }
        severity = severity.min(if over_max {
            Severity::Critical
        } else {
            Severity::Warning
        });
        let line = format!(
            "{} is at {temp}°C, and its {} is {}°C",
            label(disk),
            if over_max { "maximum" } else { "warning level" },
            if over_max { max } else { warm }
        );
        hot.push((!over_max, line));
    }
    if hot.is_empty() {
        return;
    }
    // The worst first, because long evidence is cut.
    hot.sort_by_key(|(under_max, _)| *under_max);
    let count = hot.len();
    let mut finding = Finding::new(
        severity,
        "Disk temperature",
        &format!(
            "{} hotter than Unraid's limit.",
            plural(count, "disk is", "disks are")
        ),
    );
    finding.evidence = hot
        .into_iter()
        .map(|(_, line)| evidence("array", line))
        .collect();
    if is_checking(&array.parity_check_status) {
        finding = finding
            .evidence(evidence("array", "a parity check is running"))
            .cause("Likely the parity check, which keeps every disk busy.")
            .next("Look again once it finishes. Pause it if a disk keeps getting hotter.");
    } else if count > 1 {
        finding = finding
            .cause("Likely airflow, because more than one disk is hot.")
            .next("Check the fans and dust filters.");
    } else {
        finding = finding.next("Check the airflow around this disk.");
    }
    out.push(finding);
}

fn space(array: &Array, thresholds: Option<&Thresholds>, out: &mut Vec<Finding>) {
    let limits = thresholds.unwrap_or(&DEFAULT_THRESHOLDS);
    let nearly_full = |disk: &ArrayDisk| -> Option<(bool, String)> {
        let size = number(&disk.fs_size);
        if size <= 0.0 {
            return None;
        }
        let free = disk.fs_free.as_ref().and_then(BigInt::as_f64)?;
        let used = (100.0 * (size - free) / size).clamp(0.0, 100.0);
        // A disk's own limit wins, and 0 turns a limit off.
        let critical = disk.critical.unwrap_or(limits.critical);
        let warning = disk.warning.unwrap_or(limits.warning);
        let at_critical = critical > 0 && used >= f64::from(critical);
        let at_warning = warning > 0 && used >= f64::from(warning);
        (at_critical || at_warning).then(|| {
            (
                at_critical,
                format!(
                    "{} is {used:.0}% full, with {:.1} GB free",
                    label(disk),
                    // The API reports these in units of 1000 bytes.
                    free * 1000.0 / 1e9
                ),
            )
        })
    };

    if let Some(boot) = &array.boot {
        let (size, free) = (number(&boot.fs_size), number(&boot.fs_free));
        if boot.fs_free.is_some() && size > 0.0 && free / size < 0.05 {
            out.push(
                Finding::new(
                    Severity::Warning,
                    "Boot drive space",
                    "The boot drive is almost full, so Unraid may fail to save settings or to upgrade.",
                )
                .evidence(evidence(
                    "array",
                    format!("{:.0} MB free of {:.0} MB", free / 1e3, size / 1e3),
                ))
                .next("Look for old files there, such as the \"previous\" folder of an earlier upgrade."),
            );
        }
    }

    let pools: Vec<_> = array.caches.iter().filter_map(nearly_full).collect();
    if !pools.is_empty() {
        let critical = pools.iter().any(|(at_critical, _)| *at_critical);
        let mut finding = Finding::new(
            if critical {
                Severity::Warning
            } else {
                Severity::Info
            },
            "Pool space",
            if critical {
                "A pool is almost full. Apps that keep their data there can fail when it runs out."
            } else {
                "A pool is past Unraid's warning level for space."
            },
        );
        finding.evidence = pools
            .into_iter()
            .map(|(_, line)| evidence("array", line))
            .collect();
        out.push(finding.next("Check whether the mover is keeping up and what's using the space."));
    }

    // Filling array disks to the brim is common and often deliberate.
    let data: Vec<_> = array
        .disks
        .iter()
        .filter_map(nearly_full)
        .filter(|(at_critical, _)| *at_critical)
        .collect();
    if !data.is_empty() {
        let mut finding = Finding::new(
            Severity::Info,
            "Array space",
            &format!(
                "{} almost full.",
                plural(data.len(), "array disk is", "array disks are")
            ),
        );
        finding.evidence = data
            .into_iter()
            .map(|(_, line)| evidence("array", line))
            .collect();
        out.push(finding);
    }
}

// ── parity ───────────────────────────────────────────────────────────────────

fn parity_line(check: &Parity) -> String {
    format!(
        "{}: {} with {}",
        check
            .date
            .as_ref()
            .map_or("undated check", |date| date.0.as_str()),
        enum_name(&check.status),
        plural(check.errors.unwrap_or(0).max(0) as usize, "error", "errors")
    )
}

/// The API leaves `running` empty on some versions, so the status counts too.
pub(super) fn is_checking(check: &Parity) -> bool {
    check.running == Some(true) || matches!(check.status, ParityCheckStatus::Running)
}

pub(super) fn is_paused(check: &Parity) -> bool {
    matches!(check.status, ParityCheckStatus::Paused)
}

fn is_unfinished_with_errors(check: &Parity) -> bool {
    check.errors.unwrap_or(0) > 0
        && !matches!(
            check.status,
            ParityCheckStatus::Completed | ParityCheckStatus::Failed
        )
}

/// `disk_trouble`: a disk, the CPU or memory is a suspect already.
fn parity(r: &Readings, disk_trouble: bool, out: &mut Vec<Finding>) {
    if let Some(array) = &r.array
        && !has_parity(array)
    {
        // A parity disk that died isn't listed either.
        let died = out
            .iter()
            .any(|finding| finding.subject.starts_with("Parity"));
        // Any other state means that Unraid is asking about a missing disk.
        let settled = matches!(array.state, ArrayState::Started | ArrayState::Stopped);
        if settled && !array.disks.is_empty() && !died {
            out.push(
                Finding::new(
                    Severity::Info,
                    "Parity",
                    "The array has no parity disk, so a failed disk can't be rebuilt.",
                )
                .evidence(evidence("array", "no parity disk is listed"))
                .next("If it should have one, open the Main page in Unraid. Its API leaves out a disk that's gone, a failed parity disk too."),
            );
        }
        return;
    }
    let current = r
        .array
        .as_ref()
        .map(|array| &array.parity_check_status)
        .filter(|check| check.errors.unwrap_or(0) > 0);
    let is_paused = current.is_some_and(is_paused);
    if let Some(current) = current.filter(|check| is_paused || is_checking(check)) {
        let (problem, next) = if is_paused {
            (
                "The parity check that's paused has found errors.",
                "Resume it and let it finish, then look at the total.",
            )
        } else {
            (
                "The parity check that's running has found errors.",
                "Let it finish, then look at the total.",
            )
        };
        out.push(
            Finding::new(Severity::Warning, "Parity", problem)
                .evidence(evidence(
                    "array",
                    format!(
                        "{} errors at {}%",
                        current.errors.unwrap_or(0),
                        current.progress.unwrap_or(0)
                    ),
                ))
                .next(next),
        );
    }

    // The history has a stopped check too, unless it couldn't be read or is behind.
    let in_history = r
        .parity_history
        .iter()
        .flatten()
        .any(is_unfinished_with_errors);
    if let Some(current) = current
        && matches!(current.status, ParityCheckStatus::Cancelled)
        && !in_history
    {
        out.push(
            Finding::new(
                Severity::Warning,
                "Parity",
                "A parity check that was stopped had found errors.",
            )
            .evidence(evidence("array", parity_line(current)))
            .next("Look for disk errors, then let a check run to its end."),
        );
    }

    let from_log = r.syslog.as_ref().map(|log| &log.parity_errors);
    let from_log = from_log.filter(|event| event.count > 0);
    let Some(history) = r
        .parity_history
        .as_ref()
        .filter(|history| !history.is_empty())
    else {
        if let Some(event) = from_log {
            let mut finding =
                Finding::new(Severity::Warning, "Parity", "A parity check found errors.");
            event_evidence("parity errors", event, &mut finding.evidence);
            out.push(with_parity_cause(finding, r, disk_trouble, None));
        } else if r.parity_history.is_some() {
            out.push(
                Finding::new(
                    Severity::Info,
                    "Parity",
                    "No finished parity check is on record.",
                )
                .evidence(evidence("parity_history", "the history is empty")),
            );
        }
        return;
    };
    // ISO dates sort as text. The API doesn't promise an order.
    let mut checks: Vec<&Parity> = history.iter().collect();
    checks.sort_by(|a, b| {
        let date = |check: &Parity| check.date.as_ref().map(|d| d.0.clone());
        date(b).cmp(&date(a))
    });
    let finished: Vec<&&Parity> = checks
        .iter()
        .filter(|check| matches!(check.status, ParityCheckStatus::Completed))
        .collect();
    if let Some(last) = checks
        .first()
        .filter(|check| matches!(check.status, ParityCheckStatus::Failed))
    {
        out.push(
            Finding::new(Severity::Warning, "Parity", "The last parity check failed.")
                .evidence(evidence("parity_history", parity_line(last)))
                .next("Look for disk errors before you run the check again."),
        );
    }
    let unfinished = checks
        .iter()
        .take_while(|check| !matches!(check.status, ParityCheckStatus::Completed))
        .find(|check| {
            // A paused one with errors is reported from the array already.
            is_unfinished_with_errors(check) && !(is_paused && self::is_paused(check))
        });
    if let Some(check) = unfinished {
        out.push(
            Finding::new(
                Severity::Warning,
                "Parity",
                "A parity check that didn't finish had found errors.",
            )
            .evidence(evidence("parity_history", parity_line(check)))
            .next("Look for disk errors, then let a check run to its end."),
        );
    }
    let Some(last) = finished.first().filter(|last| last.errors.unwrap_or(0) > 0) else {
        if let Some(event) = from_log {
            let mut finding = Finding::new(
                Severity::Warning,
                "Parity",
                "The syslog has parity errors that no finished check accounts for. They can be from one that's running, was stopped, or is older.",
            );
            event_evidence("parity errors", event, &mut finding.evidence);
            out.push(with_parity_cause(finding, r, disk_trouble, None));
        } else if finished.is_empty() && unfinished.is_none() {
            out.push(
                Finding::new(
                    Severity::Info,
                    "Parity",
                    "No finished parity check is on record.",
                )
                .evidence(evidence("parity_history", "none of them is completed")),
            );
        }
        return;
    };
    let mut finding = Finding::new(
        Severity::Warning,
        "Parity",
        "The last finished parity check found errors.",
    )
    .evidence(evidence("parity_history", parity_line(last)));
    let previous = finished
        .get(1)
        .filter(|check| check.errors.unwrap_or(0) > 0);
    if let Some(previous) = previous {
        finding = finding.evidence(evidence("parity_history", parity_line(previous)));
    }
    if let Some(event) = from_log {
        event_evidence("parity errors", event, &mut finding.evidence);
    }
    out.push(with_parity_cause(
        finding,
        r,
        disk_trouble,
        previous.map(|check| **check),
    ));
}

/// `previous`: the check before the last one, if it found errors too.
fn with_parity_cause(
    mut finding: Finding,
    r: &Readings,
    disk_trouble: bool,
    previous: Option<&Parity>,
) -> Finding {
    if disk_trouble {
        finding.next("Fix the disk or hardware problem in this report first. Until then, don't run a check that corrects errors, because it could write bad data into parity.")
    } else if let Some(log) = r.syslog.as_ref().filter(|l| l.unclean_shutdown.count > 0) {
        event_evidence(
            "unclean shutdown",
            &log.unclean_shutdown,
            &mut finding.evidence,
        );
        finding
            .cause("May come from the unclean shutdown, which can leave parity out of step.")
            .next("Run a check that corrects errors, then one more. The second should find none.")
    } else if previous.is_some_and(|check| check.correcting == Some(true)) {
        finding
            .cause("Likely hardware, such as memory, a cable or a disk, because errors came back after a check that corrected them.")
            .next("Test the memory and look at each disk's errors before you run another correcting check.")
    } else {
        // A check that doesn't correct finds the same errors every time.
        finding.next("Look at each disk's SMART values and test the memory first. If they're fine, run a check that corrects errors, then one more, which should find none.")
    }
}

// ── syslog ───────────────────────────────────────────────────────────────────

fn log_events(log: &Syslog, boot: Option<&str>, out: &mut Vec<Finding>) {
    for (device, event) in &log.filesystems {
        let image = device.starts_with("loop");
        let mut finding = Finding::new(
            Severity::Warning,
            &format!("Filesystem on {device}"),
            "The kernel logged filesystem errors here.",
        );
        event_evidence("filesystem errors", event, &mut finding.evidence);
        out.push(if image {
            finding
                .cause("Likely Docker's or the VM manager's image file, which is damaged or full.")
                .next("Check the image's size and state on the Docker and VM Manager settings pages.")
        } else {
            finding.next("Check that your backup is current, then check this filesystem with the array in maintenance mode.")
        });
    }
    let boot = boot.map(whole_disk).filter(|device| !device.is_empty());
    for (device, event) in &log.fat {
        let mut finding = if boot == Some(device.as_str()) {
            Finding::new(
                Severity::Critical,
                &format!("Boot drive ({device})"),
                "Unraid has had trouble reading or writing its boot drive.",
            )
            .cause("Likely the drive or its USB port.")
            .next("Back up the boot drive now, while it still reads.")
        } else {
            Finding::new(
                Severity::Warning,
                &format!("{device} (FAT drive)"),
                "The kernel logged filesystem errors on this drive.",
            )
            .next("Check whether this is Unraid's boot drive. If it is, back it up now.")
        };
        event_evidence("filesystem errors", event, &mut finding.evidence);
        out.push(finding);
    }
    let mut push = |event: &Event, what: &str, finding: Finding| {
        if event.count > 0 {
            let mut finding = finding;
            event_evidence(what, event, &mut finding.evidence);
            out.push(finding);
        }
    };
    push(
        &log.system_image,
        "failed reads",
        Finding::new(
            Severity::Critical,
            "Unraid system image",
            "Part of Unraid's own system files couldn't be read.",
        )
        .cause("Likely the boot drive, which holds them.")
        .next("Back up the boot drive now, while it still reads."),
    );
    push(
        &log.hardware,
        "hardware errors",
        Finding::new(
            Severity::Warning,
            "CPU or memory",
            "The CPU reported a hardware error.",
        )
        .next("Run a memory test, and check temperatures and any overclocking."),
    );
    push(
        &log.kernel_crash,
        "kernel errors",
        Finding::new(
            Severity::Warning,
            "Kernel",
            "Part of the kernel crashed, so the server may be unstable until it restarts.",
        )
        .next("Save the diagnostics from Unraid's Tools page before you restart."),
    );
    push(
        &log.out_of_memory,
        "processes killed for memory",
        Finding::new(
            Severity::Warning,
            "Memory",
            "The kernel stopped a process because memory ran out.",
        )
        .cause("Either the server ran out, or a container reached its own memory limit. A line that says \"Memory cgroup\" means the container's limit.")
        .next("Find which app the process belongs to and check its memory use or limit."),
    );
    push(
        &log.no_space,
        "writes that failed for space",
        Finding::new(
            Severity::Warning,
            "Disk space",
            "Something couldn't be written because its disk was full.",
        )
        .next("The log line names the path. Check the free space there."),
    );
    push(
        &log.throttled,
        "CPU slowed down for heat",
        Finding::new(
            Severity::Warning,
            "CPU temperature",
            "The CPU slowed itself down because it got too hot.",
        )
        .cause("Likely cooling, such as a fan, dust or the cooler's contact.")
        .next("Check the CPU cooler and case fans."),
    );
    push(
        &log.unclean_shutdown,
        "unclean shutdown",
        Finding::new(
            Severity::Info,
            "Last shutdown",
            "The server didn't shut down cleanly before it last started.",
        )
        .next("If nobody cut the power, look at the UPS and at apps that are slow to stop."),
    );
}

// ── memory ───────────────────────────────────────────────────────

fn memory(metrics: &Metrics, out: &mut Vec<Finding>) {
    if let Some(memory) = &metrics.memory {
        let total = memory.total.as_f64().unwrap_or(0.0);
        let available = memory.available.as_f64().unwrap_or(total);
        if total > 0.0 && available / total < 0.05 {
            out.push(
                Finding::new(
                    Severity::Warning,
                    "Memory",
                    "Less than 5% of memory is available, so the kernel may start stopping processes.",
                )
                .evidence(evidence(
                    "metrics",
                    format!(
                        "{:.1} GB of {:.1} GB available",
                        available / 1e9,
                        total / 1e9
                    ),
                ))
                .next("Look for the app or VM that's using the most memory."),
            );
        }
    }
}

// ── containers ───────────────────────────────────────────────────────────────

fn container_name(container: &Container) -> String {
    container
        .names
        .first()
        .map_or(container.id.0.as_str(), |name| name.trim_start_matches('/'))
        .to_string()
}

/// `Exited (137) 2 hours ago` → 137
fn exit_code(status: &str) -> Option<i32> {
    status
        .strip_prefix("Exited (")?
        .split_once(')')?
        .0
        .parse()
        .ok()
}

fn containers(docker: &Docker, log: Option<&Syslog>, out: &mut Vec<Finding>) {
    let killed_for_memory = log.map(|l| &l.out_of_memory).filter(|e| e.count > 0);
    let mut others = Vec::new();
    for container in &docker.containers {
        let status = container.status.as_str();
        let state = evidence("docker", format!("status is \"{status}\""));
        let new = |severity, problem: &str| {
            Finding::new(severity, &container_name(container), problem)
                .id(&container.id.0)
                .evidence(state.clone())
        };
        if status.starts_with("Restarting") {
            out.push(
                new(
                    Severity::Warning,
                    "This container keeps stopping and restarting.",
                )
                .next("Read its logs. The last lines before each restart usually say why."),
            );
            continue;
        }
        if status.contains("(unhealthy)") {
            out.push(
                new(
                    Severity::Warning,
                    "This container is running, but its own health test is failing.",
                )
                .next("Read its logs."),
            );
            continue;
        }
        if !matches!(container.state, ContainerState::Exited) {
            continue;
        }
        let code = exit_code(status);
        // 137 is a forced stop, by a person, Docker or the kernel.
        if code == Some(137)
            && container.auto_start
            && let Some(event) = killed_for_memory
        {
            let mut finding = new(Severity::Warning, "This container was forced to stop.")
                .cause("May have run out of memory, if the times match. The syslog shows the kernel stopping a process for that, but not which container it was in.")
                .next("Compare the process name and time with this container, then check its memory limit.");
            event_evidence("processes killed for memory", event, &mut finding.evidence);
            out.push(finding);
            continue;
        }
        if !container.auto_start {
            if code.is_some_and(|code| !matches!(code, 0 | 130 | 137 | 143)) {
                others.push(format!("{} ({status})", container_name(container)));
            }
            continue;
        }
        let state = "it's set to start automatically";
        out.push(match code {
            Some(0 | 130 | 143) => new(
                Severity::Info,
                "This container is stopped, although it's set to start automatically.",
            )
            .cause("Likely stopped on purpose, or it finished by itself. It ended without an error."),
            Some(137) => new(Severity::Warning, "This container was forced to stop.")
                .evidence(evidence("docker", state))
                .cause(if log.is_some() {
                    "Likely stopped by someone, or it took too long to stop. The syslog that was read shows no process stopped for memory."
                } else {
                    "Stopped by someone, by Docker or by the kernel for memory. The syslog wasn't read, so this can't say which."
                }),
            Some(code) => new(Severity::Warning, &format!("This container stopped with error code {code}."))
                .evidence(evidence("docker", state))
                .next("Read its logs. The last lines usually say why."),
            None => new(
                Severity::Warning,
                "This container has never started, although it's set to start automatically.",
            )
            .next("Start it in Unraid and read the error. A port that another container already uses is a common reason."),
        });
    }
    if !others.is_empty() {
        out.push(
            Finding::new(
                Severity::Info,
                "Stopped containers",
                &format!(
                    "{} stopped with an error. None of them is set to start automatically.",
                    plural(others.len(), "container", "containers")
                ),
            )
            .evidence(evidence("docker", listed(&others))),
        );
    }
}

// ── UPS and alerts ───────────────────────────────────────────────────────────

fn ups_status(ups: &UpsDevice, out: &mut Vec<Finding>) {
    // `On Battery`, `ONBATT` and `LOWBATT` all occur.
    let status: String = ups
        .status
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|needle| status.contains(needle));
    let new = |severity, problem: &str| {
        Finding::new(severity, &format!("UPS {}", ups.name), problem).evidence(evidence(
            "ups",
            format!(
                "status is \"{}\", battery at {}%, about {} minutes left",
                ups.status,
                ups.battery.charge_level,
                ups.battery.estimated_runtime / 60
            ),
        ))
    };
    if has(&["lowbatt", "shuttingdown"]) {
        out.push(
            new(Severity::Critical, "The UPS battery is almost empty.")
                .next("Shut the server down now if the power isn't back."),
        );
    } else if has(&["onbatt"]) {
        out.push(
            new(Severity::Critical, "The server is running on battery.")
                .cause("Likely a power cut, or the UPS is unplugged."),
        );
    } else if has(&["commlost", "nobatt"]) || (has(&["offline"]) && !has(&["online"])) {
        out.push(
            new(
                Severity::Warning,
                "Unraid can't talk to the UPS, so it won't shut down safely in a power cut.",
            )
            .cause("Likely the UPS's data cable, or the UPS is off."),
        );
    } else if has(&["overload"]) {
        out.push(
            new(Severity::Warning, "The UPS is overloaded.")
                .evidence(evidence(
                    "ups",
                    format!("load is {}%", ups.power.load_percentage),
                ))
                .next("Move something else to another outlet."),
        );
    }
    if has(&["replacebatt"]) || ups.battery.health.eq_ignore_ascii_case("replace") {
        out.push(
            new(
                Severity::Warning,
                "The UPS says its battery needs replacing.",
            )
            .evidence(evidence(
                "ups",
                format!("battery health is \"{}\"", ups.battery.health),
            )),
        );
    }
}

fn unread_alerts(notifications: &[NotificationRead], out: &mut Vec<Finding>) {
    const SHOWN: usize = 5;
    let count = |importance: fn(&NotificationImportance) -> bool| {
        notifications
            .iter()
            .filter(|n| importance(&n.importance))
            .count()
    };
    let alerts = count(|i| matches!(i, NotificationImportance::Alert));
    let warnings = count(|i| matches!(i, NotificationImportance::Warning));
    if alerts + warnings == 0 {
        return;
    }
    let mut finding = Finding::new(
        if alerts > 0 {
            Severity::Warning
        } else {
            Severity::Info
        },
        "Unraid notifications",
        &format!(
            "Unraid has {} that nobody has read. Some may repeat findings here or be out of date.",
            [
                (alerts, plural(alerts, "alert", "alerts")),
                (warnings, plural(warnings, "warning", "warnings"))
            ]
            .into_iter()
            .filter(|(count, _)| *count > 0)
            .map(|(_, text)| text)
            .collect::<Vec<_>>()
            .join(" and ")
        ),
    );
    // Alerts first, and the API lists the newest first.
    let mut shown: Vec<&NotificationRead> = notifications
        .iter()
        .filter(|n| !matches!(n.importance, NotificationImportance::Info))
        .collect();
    shown.sort_by_key(|n| !matches!(n.importance, NotificationImportance::Alert));
    finding.evidence = shown
        .iter()
        .take(SHOWN)
        .map(|n| {
            evidence(
                "notifications",
                format!(
                    "{} {}: {}. {}",
                    n.timestamp.as_deref().unwrap_or("undated"),
                    enum_name(&n.importance),
                    n.subject,
                    n.description
                ),
            )
        })
        .collect();
    out.push(finding);
}
