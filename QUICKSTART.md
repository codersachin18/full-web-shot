# Quick Start Guide 🚀

## Installation (One-Time Setup)

```bash
# 1. Clone the repo
git clone https://github.com/codersachin18/full-web-shot.git
cd full-web-shot

# 2. Run setup (Windows)
setup.bat

# OR install manually (All platforms)
pip install playwright
python -m playwright install chromium
```

## Usage

```bash
# Simple usage
python full_web_shot.py https://codemultiverse.com

# Windows shortcut
run.bat https://codemultiverse.com

# Custom output folder
python full_web_shot.py https://example.com D:\Screenshots
```

## What It Does

1. ⏳ Launches headless Chromium browser
2. 🌐 Loads the full webpage
3. 📸 Captures entire page (top to bottom)
4. 💾 Saves to Downloads folder with timestamp
5. 👁️ Opens the screenshot automatically

## Output Example

```
screenshot_20240115_143022.png
```

Saved in: `C:\Users\YourName\Downloads\`

## Requirements

- Python 3.7+
- ~200MB for Chromium (one-time download)
- Internet connection

## Tested Successfully ✅

- **URL:** https://codemultiverse.com/
- **Output:** screenshot_20261217_193304.png
- **Size:** 3.15 MB
- **Status:** Working perfectly!

## Next Steps

- Read [README.md](README.md) for advanced usage
- Customize viewport size or timeout in `full_web_shot.py`
- Add your own features (PDF export, batch processing, etc.)

---

**That's it!** Start capturing full-page screenshots in seconds. 📸
