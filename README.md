# Full Web Shot 📸

A fast, lightweight tool for capturing full-page website screenshots. Uses Playwright for reliable, high-quality screenshots.

## What It Does

Full Web Shot captures complete webpage screenshots - from top to bottom - including content below the fold. Perfect for:
- Archiving web pages
- Creating documentation
- Portfolio showcases
- Bug reports
- Research and reference

## Features

- **Full Page Capture** - Captures entire webpage, not just visible area
- **High Quality** - Uses real Chromium browser via Playwright
- **Fast & Reliable** - Headless browser automation
- **Auto Save** - Screenshots saved directly to Downloads folder
- **Auto Open** - Automatically opens screenshot after capture
- **Cross-platform** - Works on Windows, macOS, and Linux

## Stack

- **Language:** Python 3
- **Browser Automation:** Playwright (Chromium)
- **Dependencies:** Minimal (just Playwright)

## Installation

### Quick Setup (Windows)

1. **Clone the repository:**
   ```bash
   git clone https://github.com/codersachin18/full-web-shot.git
   cd full-web-shot
   ```

2. **Run setup:**
   ```bash
   setup.bat
   ```

   This will:
   - Install Playwright
   - Download Chromium browser
   - Test the installation

3. **Start capturing screenshots!**

### Manual Setup (All Platforms)

```bash
# Install dependencies
pip install playwright

# Install Chromium browser
python -m playwright install chromium

# Test it out
python full_web_shot.py https://example.com
```

## How to Use

### Basic Usage

```bash
python full_web_shot.py <URL>
```

**Examples:**
```bash
# Full URL
python full_web_shot.py https://codemultiverse.com

# Short form (https:// added automatically)
python full_web_shot.py codemultiverse.com

# Custom output directory
python full_web_shot.py codemultiverse.com C:\Screenshots
```

### Windows Quick Launch

```bash
run.bat https://codemultiverse.com
```

### Output

Screenshots are saved as: `screenshot_YYYYMMDD_HHMMSS.png`

Example: `screenshot_20240115_143022.png`

**Default location:** Your Downloads folder

## Requirements

- **Python 3.7+**
- **Internet connection** (for downloading pages)
- **~200MB** disk space (for Chromium browser)
- **5-10MB** per screenshot

## Troubleshooting

**"python is not recognized":**
- Install Python from https://www.python.org/downloads/
- Make sure to check "Add Python to PATH" during installation

**"Playwright is not installed":**
```bash
pip install playwright
python -m playwright install chromium
```

**Screenshot fails:**
- Check internet connection
- Verify URL is correct and accessible
- Some websites may block automated browsers
- Try different websites to test

**Chromium not found:**
```bash
python -m playwright install chromium
```

**Can't open screenshot automatically:**
- File is still saved in Downloads folder
- Open manually from there

## Advanced Usage

### Custom Viewport Size

Edit `full_web_shot.py` and modify the viewport:
```python
page = browser.new_page(viewport={'width': 1920, 'height': 1080})
```

### Wait for Specific Elements

```python
page.goto(url, wait_until='networkidle', timeout=30000)
page.wait_for_selector('.content')  # Wait for specific element
```

### Screenshot Quality

```python
page.screenshot(path=str(filepath), full_page=True, type='png', quality=90)
```

## Examples

```bash
# Capture a blog post
python full_web_shot.py https://codemultiverse.com/blog/post

# Capture a documentation page
python full_web_shot.py https://docs.example.com/guide

# Save to specific folder
python full_web_shot.py https://example.com D:\Work\Screenshots
```

## Development

**Test the script:**
```bash
python full_web_shot.py google.com
```

**Modify for your needs:**
- Edit `full_web_shot.py` to change viewport, timeouts, or screenshot options
- Simple, readable code - easy to customize

**Add features:**
- PDF export instead of PNG
- Multiple URLs at once
- Custom wait conditions
- Cookie/auth handling

## Performance

- **Cold start:** ~3-5 seconds (browser launch)
- **Warm capture:** ~2-4 seconds per page
- **File size:** 1-5MB typical (depends on page length)
- **Memory usage:** ~200-300MB (Chromium process)

## Why Playwright?

- ✅ Real browser - renders exactly like users see it
- ✅ Handles JavaScript, dynamic content, lazy loading
- ✅ Reliable and maintained by Microsoft
- ✅ Cross-platform support
- ✅ No API rate limits or external dependencies

## License

MIT License - feel free to use and modify!

## Contributing

Pull requests welcome! For major changes, please open an issue first.

---

Made with 🐍 Python + 🎭 Playwright for reliable screenshots

