mod gather;
mod llm;
mod models;
mod pdf_report;

use anyhow::Result;
use chrono::Local;
use models::SystemReport;

#[tokio::main]
async fn main() -> Result<()> {
    println!("Rustodian — gathering system data...");

    let home = std::env::var("HOME").unwrap_or_else(|_| "/Users".to_string());
    let hostname = hostname();
    let now = Local::now();
    let timestamp = now.format("%Y-%m-%d_%H-%M-%S").to_string();
    let report_date = now.format("%Y-%m-%d %H:%M:%S").to_string();

    // ── Gather raw data ────────────────────────────────────────────────────
    println!("  → Scanning disks and RAM...");
    let disks = gather::gather_disks();
    let ram = gather::gather_ram();

    println!("  → Scanning top directories (this may take a moment)...");
    let mut directories = gather::gather_top_directories(&home, 15).unwrap_or_default();

    println!("  → Scanning processes...");
    let mut processes = gather::gather_top_processes(20);

    // ── Check Ollama ───────────────────────────────────────────────────────
    let llm = llm::LlmClient::new();
    let llm_available = llm.is_available().await;

    if llm_available {
        println!("  → Ollama available — generating explanations...");

        for dir in directories.iter_mut() {
            print!("      Explaining: {} ...", dir.name);
            let (expl, rec) = llm.explain_directory(&dir.name, dir.size_gb).await;
            dir.explanation = Some(expl);
            dir.recommendation = Some(rec);
            println!(" done");
        }

        for proc in processes.iter_mut() {
            print!("      Explaining: {} ...", proc.name);
            proc.explanation = Some(
                llm.explain_process(&proc.name, proc.memory_mb, &proc.command)
                    .await,
            );
            println!(" done");
        }
    } else {
        println!("  ⚠  Ollama not reachable at localhost:11434 — skipping explanations.");
        println!("     To enable: run `ollama serve` and `ollama pull llama3.2:1b`");
    }

    // ── Potential recovery estimate ────────────────────────────────────────
    // Heuristic: dirs that commonly contain safe-to-delete files
    let recovery_keywords = ["Downloads", "Trash", ".Trash", "cache", "tmp", "Caches"];
    let potential_recovery_gb: f64 = directories
        .iter()
        .filter(|d| recovery_keywords.iter().any(|k| d.name.contains(k)))
        .map(|d| d.size_gb * 0.5) // assume ~50% is recoverable
        .sum();

    // ── Assemble report ────────────────────────────────────────────────────
    let report = SystemReport {
        generated_at: report_date,
        hostname,
        disks,
        ram,
        top_directories: directories,
        top_processes: processes,
        potential_recovery_gb: (potential_recovery_gb * 100.0).round() / 100.0,
    };

    // ── Output PDF ─────────────────────────────────────────────────────────
    let report_dir = format!("{}/Documents/Disk_Reports", home);
    std::fs::create_dir_all(&report_dir)?;
    let pdf_path = format!("{}/{}_disk_report.pdf", report_dir, timestamp);

    println!("  → Generating PDF...");
    match pdf_report::generate_pdf(&report, &pdf_path) {
        Ok(_) => {
            println!("\nReport saved to:");
            println!("  {}\n", pdf_path);
            // Auto-open the report
            let _ = std::process::Command::new("open").arg(&pdf_path).spawn();
        }
        Err(e) => {
            eprintln!("PDF generation failed: {}", e);
            eprintln!("Saving JSON fallback...");
            let json_path = format!("{}/{}_disk_report.json", report_dir, timestamp);
            let json = serde_json::to_string_pretty(&report)?;
            std::fs::write(&json_path, json)?;
            println!("JSON report saved to: {}", json_path);
        }
    }

    Ok(())
}

fn hostname() -> String {
    std::process::Command::new("hostname")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}
