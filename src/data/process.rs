//! Per-process information from `/proc/<pid>/` (PROMT.md §2).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// One process entry.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)] // fields are rendered by the panels stage
pub struct Process {
    pub pid: u32,
    /// Parent PID from `status: PPid`; `0` when unreadable.
    pub ppid: u32,
    /// Program name (`/proc/<pid>/comm`).
    pub name: String,
    /// Full command line (`cmdline` with NUL separators → spaces); empty
    /// for kernel threads.
    pub command: String,
    /// User name from the `/etc/passwd` cache; empty when the UID is unknown.
    pub user: String,
    /// Real UID from `status: Uid`; `None` when unreadable.
    pub uid: Option<u32>,
    /// Resident set size in KiB (`status: VmRSS`, fallback `statm`).
    pub rss_kib: u64,
    pub vmsize_kib: Option<u64>,
    pub start_time: Option<u64>,
}

/// Reads one process. `None` when nothing is readable: the process has
/// vanished between listing and reading, or all its files are inaccessible.
pub fn read_process(pid: u32, dir: &Path, page_size: u64, users: &Users) -> Option<Process> {
    let start_time = read_start_time(dir);
    let status = fs::read_to_string(dir.join("status")).ok();
    let comm = fs::read_to_string(dir.join("comm")).ok();
    if status.is_none() && comm.is_none() {
        return None;
    }

    let name = match comm.as_deref() {
        Some(text) => text.trim().to_string(),
        None => status
            .as_deref()
            .and_then(|s| status_field(s, "Name"))
            .unwrap_or_default()
            .to_string(),
    };
    let command = fs::read_to_string(dir.join("cmdline"))
        .map(|text| parse_cmdline(&text))
        .unwrap_or_default();
    let uid = status.as_deref().and_then(parse_status_uid);
    let ppid = status.as_deref().and_then(parse_status_ppid).unwrap_or(0);
    let rss_kib = rss_kib(dir, status.as_deref(), page_size);
    let user = uid.map(|uid| users.name(uid)).unwrap_or_default();
    let vmsize_kib = status.as_deref().and_then(parse_status_vmsize);
    if start_time.is_some() && read_start_time(dir) != start_time { return None; }

    Some(Process {
        pid,
        ppid,
        name,
        command,
        user,
        uid,
        rss_kib,
        vmsize_kib,
        start_time,
    })
}

fn rss_kib(dir: &Path, status: Option<&str>, page_size: u64) -> u64 {
    if let Some(status) = status {
        if let Some(kib) = parse_status_vmrss(status) {
            return kib;
        }
    }
    // Fallback: `statm` reports RSS in pages.
    fs::read_to_string(dir.join("statm"))
        .ok()
        .and_then(|text| statm_rss_pages(&text))
        .map(|pages| pages.saturating_mul(page_size) / 1024)
        .unwrap_or(0)
}

/// Looks up `key` in a `/proc/<pid>/status` text (`"VmRSS:\t 1234 kB"`).
fn status_field<'a>(status: &'a str, key: &str) -> Option<&'a str> {
    status.lines().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix(':')?;
        Some(value.trim())
    })
}

/// Real UID (the first value of `Uid:`).
pub fn parse_status_uid(status: &str) -> Option<u32> {
    status_field(status, "Uid")?.split_whitespace().next()?.parse().ok()
}

/// PPid value from `status`.
pub fn parse_status_ppid(status: &str) -> Option<u32> {
    status_field(status, "PPid")?.split_whitespace().next()?.parse().ok()
}

/// VmRSS value from `status`, in KiB.
pub fn parse_status_vmrss(status: &str) -> Option<u64> {
    status_field(status, "VmRSS")?.split_whitespace().next()?.parse().ok()
}

/// Virtual memory size in KiB, if reported by the kernel.
pub fn parse_status_vmsize(status: &str) -> Option<u64> {
    status_field(status, "VmSize")?.split_whitespace().next()?.parse().ok()
}

/// Field 22 follows the parenthesized command, which can contain spaces or parentheses.
pub fn parse_start_time(stat: &str) -> Option<u64> {
    stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()
}
pub fn read_start_time(dir: &Path) -> Option<u64> {
    fs::read_to_string(dir.join("stat")).ok().and_then(|s| parse_start_time(&s))
}

/// RSS field of `statm` (`"total resident shared text lib data dt"`), in pages.
pub fn statm_rss_pages(statm: &str) -> Option<u64> {
    statm.split_whitespace().nth(1)?.parse().ok()
}

/// `cmdline` content → human command line: NUL separators become spaces,
/// empty segments are dropped.
pub fn parse_cmdline(raw: &str) -> String {
    raw.split('\0')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Cached user names by UID, parsed from `/etc/passwd` once at startup.
pub struct Users {
    names: HashMap<u32, String>,
}

impl Users {
    /// Loads `/etc/passwd`; falls back to an empty cache on read errors.
    pub fn load() -> Users {
        match fs::read_to_string("/etc/passwd") {
            Ok(text) => Users::from_passwd_text(&text),
            Err(_) => Users {
                names: HashMap::new(),
            },
        }
    }

    /// Pure parser for `/etc/passwd` content; malformed lines are skipped.
    pub fn from_passwd_text(text: &str) -> Users {
        let mut names = HashMap::new();
        for line in text.lines() {
            let fields: Vec<&str> = line.split(':').collect();
            if fields.len() >= 3 {
                if let Ok(uid) = fields[2].parse::<u32>() {
                    names.insert(uid, fields[0].to_string());
                }
            }
        }
        Users { names }
    }

    /// Name for a UID; the numeric UID string when the cache has no entry.
    pub fn name(&self, uid: u32) -> String {
        self.names
            .get(&uid)
            .cloned()
            .unwrap_or_else(|| uid.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUS: &str = "\
Name:\tvi
Umask:\t0022
State:\tS (sleeping)
Tgid:\t4321
Pid:\t4321
PPid:\t2456
Uid:\t1000\t1000\t1000\t1000
Gid:\t1000\t1000\t1000\t1000
VmPeak:\t    8192 kB
VmSize:\t    8192 kB
VmRSS:\t    1234 kB
Threads:\t1
";

    #[test]
    fn parses_status_fields() {
        assert_eq!(parse_status_uid(STATUS), Some(1000));
        assert_eq!(parse_status_ppid(STATUS), Some(2456));
        assert_eq!(parse_status_vmrss(STATUS), Some(1234));
        assert_eq!(parse_status_vmsize(STATUS), Some(8192));
    }

    #[test]
    fn start_time_handles_parentheses_in_comm() {
        let stat = format!("123 (name ) with spaces) S {} 456 0", vec!["0"; 18].join(" "));
        assert_eq!(parse_start_time(&stat), Some(456));
        assert_eq!(parse_start_time("bad"), None);
        assert_eq!(parse_status_vmsize("VmSize: invalid kB"), None);
    }

    #[test]
    fn does_not_confuse_pid_and_ppid() {
        let text = "Pid:\t4321\nPPid:\t2456\n";
        assert_eq!(parse_status_ppid(text), Some(2456));
        let text = "PPid:\t2456\n";
        assert_eq!(parse_status_uid(text), None);
    }

    #[test]
    fn missing_status_fields_are_none() {
        assert_eq!(parse_status_uid("State:\tS (sleeping)\n"), None);
        assert_eq!(parse_status_vmrss(""), None);
    }

    #[test]
    fn parses_statm_rss_pages() {
        assert_eq!(statm_rss_pages("12345 567 449 12 0 567 0"), Some(567));
        assert_eq!(statm_rss_pages("12345"), None);
        assert_eq!(statm_rss_pages(""), None);
    }

    #[test]
    fn joins_cmdline_arguments() {
        assert_eq!(parse_cmdline("vi\0--noplugin\0"), "vi --noplugin");
        assert_eq!(parse_cmdline("kthreadd"), "kthreadd");
        assert_eq!(parse_cmdline(""), "");
        // Empty segments (double NUL) are dropped.
        assert_eq!(parse_cmdline("vi\0\0-x\0"), "vi -x");
    }

    #[test]
    fn parses_passwd_users() {
        let users = Users::from_passwd_text(
            "root:x:0:0:root:/root:/bin/bash\n\
             skadi:x:1000:1000::/home/skadi:/bin/zsh\n\
             malformed_line\n\
             broken:uid:x:notanumber:0\n",
        );
        assert_eq!(users.name(0), "root");
        assert_eq!(users.name(1000), "skadi");
    }

    #[test]
    fn unknown_uid_falls_back_to_number() {
        let users = Users::from_passwd_text("root:x:0:0::/root:/bin/bash\n");
        assert_eq!(users.name(4242), "4242");
    }
}
