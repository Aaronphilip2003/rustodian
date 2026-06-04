use anyhow::Result;
use std::process::Command;
use sysinfo::{Disks, System};

use crate::models::{DiskInfo, DirectoryEntry, ProcessEntry, RamInfo};

pub fn gather_disks() -> Vec<DiskInfo> {
    let disks = Disks::new_with_refreshed_list();
    let mut result = Vec::new();

    for disk in disks.list() {
        let total = disk.total_space() as f64 / 1_073_741_824.0;
        let available = disk.available_space() as f64 / 1_073_741_824.0;
        let used = total - available;
        let percent = if total > 0.0 { (used / total) * 100.0 } else { 0.0 };

        if total < 1.0 {
            continue;
        }

        result.push(DiskInfo {
            mount: disk.mount_point().to_string_lossy().to_string(),
            total_gb: round2(total),
            used_gb: round2(used),
            available_gb: round2(available),
            used_percent: round2(percent),
        });
    }

    result.sort_by(|a, b| b.total_gb.partial_cmp(&a.total_gb).unwrap());
    result.dedup_by(|a, b| a.mount == b.mount);
    result
}

pub fn gather_ram() -> RamInfo {
    let mut sys = System::new();
    sys.refresh_memory();

    let total = sys.total_memory() as f64 / 1_073_741_824.0;
    let used = sys.used_memory() as f64 / 1_073_741_824.0;
    let available = sys.available_memory() as f64 / 1_073_741_824.0;
    let percent = if total > 0.0 { (used / total) * 100.0 } else { 0.0 };

    RamInfo {
        total_gb: round2(total),
        used_gb: round2(used),
        available_gb: round2(available),
        used_percent: round2(percent),
    }
}

pub fn gather_top_directories(home: &str, limit: usize) -> Result<Vec<DirectoryEntry>> {
    let output = Command::new("du")
        .args(["-sk", "--", &format!("{}/*/", home), &format!("{}/.*/", home)])
        .output()
        .unwrap_or_else(|_| Command::new("du").args(["-sk", home]).output().unwrap());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut entries: Vec<(u64, String)> = stdout
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(2, '\t');
            let kb: u64 = parts.next()?.trim().parse().ok()?;
            let path = parts.next()?.trim().trim_end_matches('/').to_string();
            let name = path.split('/').last().unwrap_or("").to_string();
            if name.starts_with('.')
                && !matches!(
                    name.as_str(),
                    ".Trash" | ".cache" | ".gradle" | ".docker"
                )
            {
                return None;
            }
            Some((kb, path))
        })
        .collect();

    entries.sort_by(|a, b| b.0.cmp(&a.0));
    entries.truncate(limit);

    let dirs = entries
        .into_iter()
        .map(|(kb, path)| {
            let name = path.split('/').last().unwrap_or(&path).to_string();
            DirectoryEntry {
                name,
                path: path.clone(),
                size_gb: round2(kb as f64 / 1_048_576.0),
                explanation: None,
                recommendation: None,
            }
        })
        .collect();

    Ok(dirs)
}

pub fn gather_top_processes(limit: usize) -> Vec<ProcessEntry> {
    let mut sys = System::new_all();
    sys.refresh_all();

    let mut processes: Vec<ProcessEntry> = sys
        .processes()
        .values()
        .map(|p| {
            let pid = p.pid().as_u32();
            let name = p.name().to_string_lossy().to_string();
            let memory_mb = p.memory() as f64 / 1_048_576.0;
            let cpu = p.cpu_usage();
            let cmd: Vec<String> = p
                .cmd()
                .iter()
                .map(|s| s.to_string_lossy().to_string())
                .collect();
            let command = if cmd.is_empty() {
                name.clone()
            } else {
                cmd.join(" ")
            };

            ProcessEntry {
                pid,
                name,
                memory_mb: round2(memory_mb),
                cpu_percent: cpu,
                command: command.chars().take(120).collect(),
                explanation: None,
                kill_command: format!("kill {}", pid),
            }
        })
        .collect();

    processes.retain(|p| p.memory_mb > 10.0);
    processes.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap());
    processes.truncate(limit);
    processes
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
