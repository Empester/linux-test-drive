//! Memory housekeeping: give freed memory back to the system, make this app the first thing the kernel
//! ends when memory runs out (never War Thunder), and show which programs use the most.
use std::path::Path;

/// Hands memory the allocator is holding but nobody uses back to the system.
pub fn trim() {
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Programs never offered for closing: the desktop itself and the game.
const PROTECTED: &[&str] = &[
    "systemd", "dbus-daemon", "dbus-broker", "kwin_wayland", "kwin_x11", "plasmashell", "Xorg", "Xwayland", "sddm",
    "kded6", "kglobalacceld", "pipewire", "wireplumber", "pulseaudio", "aces", "launcher", "bwrap", "gnome-shell",
    "mutter", "login", "bash", "sh", "zsh", "fish", "sudo", "ksmserver", "polkitd", "NetworkManager",
];

/// This app and the web engines it started: they are the cheapest thing to lose, so the kernel picks them before
/// anything else (including the game). Only ever raises the value, which needs no privileges.
pub fn prefer_to_be_ended_first() {
    set_oom_adj(&Path::new("/proc").join(std::process::id().to_string()), 500);
}

fn set_oom_adj(proc_dir: &Path, want: i32) -> bool {
    let f = proc_dir.join("oom_score_adj");
    let now: i32 = std::fs::read_to_string(&f).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    now >= want || std::fs::write(&f, want.to_string()).is_ok()
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Group {
    pub name: String,
    pub mb: u64,
    pub count: usize,
    pub pids: Vec<u32>,
    /// the program may be offered for closing (not this app, the game or the desktop)
    pub closable: bool,
    /// already marked as "end me first"
    pub first: bool,
}

fn own_tree(root: &Path, me: u32) -> Vec<u32> {
    let mut out = vec![me];
    let mut grew = true;
    while grew {
        grew = false;
        if let Ok(rd) = std::fs::read_dir(root) {
            for e in rd.flatten() {
                let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else { continue };
                if out.contains(&pid) {
                    continue;
                }
                let stat = std::fs::read_to_string(e.path().join("stat")).unwrap_or_default();
                // "pid (comm) S ppid ..." and comm may hold spaces/parens, so split after the last ')'
                let ppid = stat.rsplit_once(')').and_then(|(_, r)| r.split_whitespace().nth(1)?.parse::<u32>().ok());
                if ppid.is_some_and(|p| out.contains(&p)) {
                    out.push(pid);
                    grew = true;
                }
            }
        }
    }
    out
}

/// The programs of the current user ordered by the memory they hold, same-named processes (a browser's tabs)
/// added together. `root` is `/proc` (a folder of the same shape in tests).
pub fn top_groups(root: &Path, uid: u32, me: u32, limit: usize) -> Vec<Group> {
    let page_kb = 4u64;
    let mine = own_tree(root, me);
    let mut by: std::collections::HashMap<String, Group> = Default::default();
    let Ok(rd) = std::fs::read_dir(root) else { return vec![] };
    for e in rd.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else { continue };
        let p = e.path();
        use std::os::unix::fs::MetadataExt;
        if std::fs::metadata(&p).map(|m| m.uid()).ok() != Some(uid) {
            continue;
        }
        let name = std::fs::read_to_string(p.join("comm")).unwrap_or_default().trim().to_string();
        let rss = std::fs::read_to_string(p.join("statm")).ok().and_then(|t| t.split_whitespace().nth(1)?.parse::<u64>().ok());
        let (Some(rss), false) = (rss, name.is_empty()) else { continue };
        let adj: i32 = std::fs::read_to_string(p.join("oom_score_adj")).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
        let is_mine = mine.contains(&pid);
        let g = by.entry(if is_mine { "Empester Test Drive".into() } else { name.clone() }).or_insert_with(|| Group {
            name: if is_mine { "Empester Test Drive".into() } else { name.clone() },
            mb: 0,
            count: 0,
            pids: vec![],
            closable: !is_mine && !PROTECTED.contains(&name.as_str()),
            first: true,
        });
        g.mb += rss * page_kb / 1024;
        g.count += 1;
        g.pids.push(pid);
        g.first &= adj >= 500;
    }
    let mut v: Vec<Group> = by.into_values().filter(|g| g.mb >= 20).collect();
    v.sort_by(|a, b| b.mb.cmp(&a.mb));
    v.truncate(limit);
    v
}

/// Asks every process of the program to close (SIGTERM: it may still ask to save), or marks them as the
/// first to go when memory runs out. Only the user's own, never protected ones.
pub fn act_on(root: &Path, uid: u32, me: u32, name: &str, close: bool) -> Result<usize, String> {
    if PROTECTED.contains(&name) || name == "Empester Test Drive" {
        return Err(format!("{name} is not touched."));
    }
    let mine = own_tree(root, me);
    let mut n = 0;
    for e in std::fs::read_dir(root).map_err(|e| e.to_string())?.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else { continue };
        use std::os::unix::fs::MetadataExt;
        let p = e.path();
        if mine.contains(&pid) || std::fs::metadata(&p).map(|m| m.uid()).ok() != Some(uid) {
            continue;
        }
        if std::fs::read_to_string(p.join("comm")).unwrap_or_default().trim() != name {
            continue;
        }
        let ok = if close { unsafe { libc::kill(pid as i32, libc::SIGTERM) == 0 } } else { set_oom_adj(&p, 800) };
        n += ok as usize;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(root: &Path, pid: u32, comm: &str, ppid: u32, rss_pages: u64) {
        let d = root.join(pid.to_string());
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("comm"), format!("{comm}\n")).unwrap();
        std::fs::write(d.join("stat"), format!("{pid} ({comm}) S {ppid} 1 1 0\n")).unwrap();
        std::fs::write(d.join("statm"), format!("100 {rss_pages} 1 1 0 1 0\n")).unwrap();
        std::fs::write(d.join("oom_score_adj"), "0\n").unwrap();
    }

    #[test]
    fn groups_add_up_and_mark_what_may_be_closed() {
        let t = tempfile::tempdir().unwrap();
        let uid = std::fs::metadata(t.path()).unwrap().uid_for_test();
        fake(t.path(), 10, "empester", 1, 25600); // 100 MB, this app
        fake(t.path(), 11, "WebKitWebProces", 10, 51200); // 200 MB, its child
        fake(t.path(), 20, "firefox", 1, 51200);
        fake(t.path(), 21, "firefox", 1, 12800);
        fake(t.path(), 30, "plasmashell", 1, 51200);
        fake(t.path(), 40, "tiny", 1, 100);
        let g = top_groups(t.path(), uid, 10, 10);
        let names: Vec<_> = g.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["Empester Test Drive", "firefox", "plasmashell"]);
        assert_eq!(g[0].mb, 300);
        assert!(!g[0].closable);
        assert_eq!((g[1].mb, g[1].count, g[1].closable), (250, 2, true));
        assert!(!g[2].closable, "the desktop is never offered");
    }

    #[test]
    fn the_desktop_and_this_app_refuse_to_be_acted_on() {
        let t = tempfile::tempdir().unwrap();
        assert!(act_on(t.path(), 0, 1, "plasmashell", true).is_err());
        assert!(act_on(t.path(), 0, 1, "Empester Test Drive", true).is_err());
    }

    #[test]
    fn oom_value_only_goes_up() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("oom_score_adj"), "700\n").unwrap();
        assert!(set_oom_adj(t.path(), 500));
        assert_eq!(std::fs::read_to_string(t.path().join("oom_score_adj")).unwrap(), "700\n");
        std::fs::write(t.path().join("oom_score_adj"), "0\n").unwrap();
        assert!(set_oom_adj(t.path(), 500));
        assert_eq!(std::fs::read_to_string(t.path().join("oom_score_adj")).unwrap().trim(), "500");
    }

    trait UidForTest {
        fn uid_for_test(&self) -> u32;
    }
    impl UidForTest for std::fs::Metadata {
        fn uid_for_test(&self) -> u32 {
            std::os::unix::fs::MetadataExt::uid(self)
        }
    }
}
