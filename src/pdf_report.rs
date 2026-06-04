use anyhow::Result;
use genpdf::{elements, fonts, style, Document, Element, SimplePageDecorator};

use crate::models::SystemReport;

// Palette
const BLUE: style::Color = style::Color::Rgb(30, 90, 180);
const DARK: style::Color = style::Color::Rgb(30, 30, 30);
const GREY: style::Color = style::Color::Rgb(100, 100, 100);
const GREEN: style::Color = style::Color::Rgb(34, 139, 34);
const AMBER: style::Color = style::Color::Rgb(210, 130, 0);
const RED: style::Color = style::Color::Rgb(190, 30, 30);
const KILL: style::Color = style::Color::Rgb(150, 40, 40);

// Font sizes
const S_TITLE: u8 = 22;
const S_HEAD: u8 = 14;
const S_BODY: u8 = 11;
const S_SMALL: u8 = 9;

pub fn generate_pdf(report: &SystemReport, output_path: &str) -> Result<()> {
    let font_family = load_font_family()?;
    let mut doc = Document::new(font_family);
    doc.set_title("Rustodian Disk Report");
    doc.set_font_size(S_BODY);

    let mut decorator = SimplePageDecorator::new();
    decorator.set_margins(20);
    doc.set_page_decorator(decorator);

    // Title block
    doc.push(
        elements::Paragraph::new("Rustodian")
            .styled(style::Style::new().bold().with_font_size(S_TITLE).with_color(BLUE)),
    );
    doc.push(
        elements::Paragraph::new("System Disk & Memory Report")
            .styled(style::Style::new().with_font_size(S_BODY).with_color(GREY)),
    );
    doc.push(
        elements::Paragraph::new(format!(
            "Host: {}     Generated: {}",
            report.hostname, report.generated_at
        ))
        .styled(style::Style::new().with_font_size(S_SMALL).with_color(GREY)),
    );
    doc.push(gap(2));

    // ── Executive Summary ────────────────────────────────────────────────
    doc.push(section("Summary"));

    if let Some(d) = report.disks.iter().find(|d| d.mount == "/") {
        let (status_text, status_color) = disk_status(d.used_percent);
        doc.push(
            elements::Paragraph::new(format!(
                "Disk:  {:.1} GB used  /  {:.1} GB total  —  {:.0}% used  ({:.1} GB free)",
                d.used_gb, d.total_gb, d.used_percent, d.available_gb
            ))
            .styled(style::Style::new().with_font_size(S_BODY).with_color(DARK)),
        );
        doc.push(
            elements::Paragraph::new(status_text)
                .styled(style::Style::new().bold().with_font_size(S_BODY).with_color(status_color)),
        );
    }

    let ram = &report.ram;
    let (ram_text, ram_color) = disk_status(ram.used_percent);
    doc.push(
        elements::Paragraph::new(format!(
            "RAM:   {:.1} GB used  /  {:.1} GB total  —  {:.0}% used  ({:.1} GB free)",
            ram.used_gb, ram.total_gb, ram.used_percent, ram.available_gb
        ))
        .styled(style::Style::new().with_font_size(S_BODY).with_color(DARK)),
    );
    doc.push(
        elements::Paragraph::new(ram_text)
            .styled(style::Style::new().bold().with_font_size(S_BODY).with_color(ram_color)),
    );

    if report.potential_recovery_gb > 0.1 {
        doc.push(gap(1));
        doc.push(
            elements::Paragraph::new(format!(
                "Potential recoverable space: ~{:.1} GB",
                report.potential_recovery_gb
            ))
            .styled(style::Style::new().with_font_size(S_BODY).with_color(AMBER)),
        );
    }
    doc.push(gap(2));

    // ── Disk Volumes ─────────────────────────────────────────────────────
    doc.push(section("Disk Volumes"));

    for disk in &report.disks {
        let (_, color) = disk_status(disk.used_percent);
        doc.push(
            elements::Paragraph::new(format!(
                "{}   {:.1} GB / {:.1} GB   ({:.0}% used   {:.1} GB free)",
                disk.mount, disk.used_gb, disk.total_gb, disk.used_percent, disk.available_gb
            ))
            .styled(style::Style::new().bold().with_font_size(S_BODY).with_color(color)),
        );
    }
    doc.push(gap(2));

    // ── Largest Directories ───────────────────────────────────────────────
    doc.push(section("Largest Directories"));

    for (i, dir) in report.top_directories.iter().enumerate() {
        doc.push(
            elements::Paragraph::new(format!("{}. {}", i + 1, dir.name))
                .styled(style::Style::new().bold().with_font_size(S_BODY).with_color(BLUE)),
        );
        doc.push(
            elements::Paragraph::new(format!("   Size: {:.2} GB     Path: {}", dir.size_gb, dir.path))
                .styled(style::Style::new().with_font_size(S_SMALL).with_color(GREY)),
        );
        if let Some(expl) = &dir.explanation {
            doc.push(
                elements::Paragraph::new(format!("   {}", expl))
                    .styled(style::Style::new().with_font_size(S_BODY).with_color(DARK)),
            );
        }
        if let Some(rec) = &dir.recommendation {
            doc.push(
                elements::Paragraph::new(format!("   -> {}", rec))
                    .styled(style::Style::new().with_font_size(S_BODY).with_color(AMBER)),
            );
        }
        doc.push(gap(1));
    }
    doc.push(gap(1));

    // ── Processes ─────────────────────────────────────────────────────────
    doc.push(section("Top Memory-Consuming Processes"));

    for (i, proc) in report.top_processes.iter().enumerate() {
        doc.push(
            elements::Paragraph::new(format!("{}. {}", i + 1, proc.name))
                .styled(style::Style::new().bold().with_font_size(S_BODY).with_color(DARK)),
        );
        doc.push(
            elements::Paragraph::new(format!(
                "   PID {}     Memory: {:.0} MB     CPU: {:.1}%",
                proc.pid, proc.memory_mb, proc.cpu_percent
            ))
            .styled(style::Style::new().with_font_size(S_SMALL).with_color(GREY)),
        );
        if let Some(expl) = &proc.explanation {
            doc.push(
                elements::Paragraph::new(format!("   {}", expl))
                    .styled(style::Style::new().with_font_size(S_BODY).with_color(DARK)),
            );
        }
        doc.push(
            elements::Paragraph::new(format!("   Kill: {}", proc.kill_command))
                .styled(style::Style::new().with_font_size(S_SMALL).with_color(KILL)),
        );
        doc.push(gap(1));
    }

    // Footer
    doc.push(gap(2));
    doc.push(
        elements::Paragraph::new(
            "This report is read-only. No changes have been made to your system.",
        )
        .styled(style::Style::new().with_font_size(S_SMALL).with_color(GREY)),
    );

    doc.render_to_file(output_path)
        .map_err(|e| anyhow::anyhow!("PDF render error: {}", e))?;

    Ok(())
}

fn section(title: &str) -> elements::StyledElement<elements::Paragraph> {
    elements::Paragraph::new(title)
        .styled(style::Style::new().bold().with_font_size(S_HEAD).with_color(BLUE))
}

fn gap(n: u8) -> elements::Break {
    elements::Break::new(n)
}

fn disk_status(percent: f64) -> (&'static str, style::Color) {
    if percent > 90.0 {
        ("Critical — disk nearly full. Take action now.", RED)
    } else if percent > 75.0 {
        ("Caution — usage is high. Consider a cleanup soon.", AMBER)
    } else {
        ("Healthy — no immediate action required.", GREEN)
    }
}

fn load_font_family() -> Result<fonts::FontFamily<fonts::FontData>> {
    let base = "/System/Library/Fonts/Supplemental";

    // Pass None so the font is actually embedded — fixes the choppy spacing
    // that happens when builtin PDF fonts are used with mismatched TTF metrics.
    let r = fonts::FontData::load(format!("{}/Arial.ttf", base), None)
        .map_err(|e| anyhow::anyhow!("{}", e))?;
    let b = fonts::FontData::load(format!("{}/Arial Bold.ttf", base), None)
        .map_err(|e| anyhow::anyhow!("{}", e))?;
    let i = fonts::FontData::load(format!("{}/Arial Italic.ttf", base), None)
        .map_err(|e| anyhow::anyhow!("{}", e))?;
    let bi = fonts::FontData::load(format!("{}/Arial Bold Italic.ttf", base), None)
        .map_err(|e| anyhow::anyhow!("{}", e))?;

    Ok(fonts::FontFamily {
        regular: r,
        bold: b,
        italic: i,
        bold_italic: bi,
    })
}
