use anyhow::{Result, Context};
use clap::Parser;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::PathBuf;

mod screenshot;

#[derive(Parser)]
#[command(name = "Full Web Shot")]
#[command(about = "Capture full-page website screenshots", long_about = None)]
struct Args {
    /// URL to capture
    #[arg(value_name = "URL")]
    url: String,
    
    /// Output directory (default: Downloads folder)
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    
    // Print banner
    println!("\n{}", "━".repeat(50).bright_black());
    println!("{}", "  Full Web Shot 📸".bright_white().bold());
    println!("{}", "  Capture entire webpages in seconds".bright_black());
    println!("{}", "━".repeat(50).bright_black());
    println!();

    // Normalize URL
    let url = if !args.url.starts_with("http://") && !args.url.starts_with("https://") {
        format!("https://{}", args.url)
    } else {
        args.url
    };

    println!("{} {}", "URL:".bright_blue().bold(), url.white());
    println!();

    // Show progress
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.blue} {msg}")
            .unwrap()
    );
    pb.set_message("Capturing screenshot...");
    pb.enable_steady_tick(std::time::Duration::from_millis(100));

    // Capture screenshot
    let result = screenshot::capture_full_page(&url, args.output);
    
    pb.finish_and_clear();

    match result {
        Ok(path) => {
            println!("{}", "✓".green().bold());
            println!("{} Screenshot saved successfully!", "".green());
            println!();
            println!("{} {}", "Location:".bright_blue().bold(), path.display().to_string().white());
            println!();
            
            // Try to open the image
            println!("{}", "Opening image...".bright_black());
            open_image(&path);
            
            Ok(())
        }
        Err(e) => {
            println!("{}", "✗".red().bold());
            println!("{} {}", "Error:".red().bold(), e.to_string().white());
            println!();
            println!("{}", "Tips:".yellow().bold());
            println!("  • Check your internet connection");
            println!("  • Verify the URL is correct");
            println!("  • Some websites may block screenshot services");
            Err(e)
        }
    }
}

fn open_image(path: &PathBuf) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(&["/C", "start", "", path.to_str().unwrap()])
            .spawn();
    }
    
    #[cfg(not(target_os = "windows"))]
    {
        let _ = std::process::Command::new("xdg-open")
            .arg(path)
            .spawn();
    }
}

