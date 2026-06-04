use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DiskInfo {
    pub mount: String,
    pub total_gb: f64,
    pub used_gb: f64,
    pub available_gb: f64,
    pub used_percent: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RamInfo {
    pub total_gb: f64,
    pub used_gb: f64,
    pub available_gb: f64,
    pub used_percent: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DirectoryEntry {
    pub path: String,
    pub name: String,
    pub size_gb: f64,
    pub explanation: Option<String>,
    pub recommendation: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub memory_mb: f64,
    pub cpu_percent: f32,
    pub command: String,
    pub explanation: Option<String>,
    pub kill_command: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SystemReport {
    pub generated_at: String,
    pub hostname: String,
    pub disks: Vec<DiskInfo>,
    pub ram: RamInfo,
    pub top_directories: Vec<DirectoryEntry>,
    pub top_processes: Vec<ProcessEntry>,
    pub potential_recovery_gb: f64,
}
