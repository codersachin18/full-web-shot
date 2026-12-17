use anyhow::{Result, Context};
use std::path::PathBuf;
use chrono::Local;
use std::fs;

pub fn capture_full_page(url: &str, output_dir: Option<PathBuf>) -> Result<PathBuf> {
    // Using screenshot API service
    let api_url = format!(
        "https://api.screenshotmachine.com/?key=demo&url={}&dimension=1920xfull&format=png",
        urlencoding::encode(url)
    );

    // Make request
    let response = reqwest::blocking::get(&api_url)
        .context("Failed to fetch screenshot")?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!("Screenshot service returned error: {}", response.status()));
    }

    let screenshot_data = response.bytes()
        .context("Failed to read screenshot data")?;

    // Determine output directory
    let output_dir = output_dir.unwrap_or_else(|| {
        dirs::download_dir().unwrap_or_else(|| std::env::current_dir().unwrap())
    });

    // Create filename with timestamp
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!("screenshot_{}.png", timestamp);
    let filepath = output_dir.join(filename);

    // Save screenshot
    fs::write(&filepath, screenshot_data)
        .context("Failed to save screenshot")?;

    Ok(filepath)
}


