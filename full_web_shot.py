#!/usr/bin/env python3
"""
Full Web Shot - Capture full-page website screenshots using Playwright
"""

import sys
import os
from pathlib import Path
from datetime import datetime

def get_downloads_folder():
    """Get the user's Downloads folder path"""
    if os.name == 'nt':  # Windows
        import winreg
        sub_key = r'SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders'
        downloads_guid = '{374DE290-123F-4565-9164-39C4925E467B}'
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, sub_key) as key:
                location = winreg.QueryValueEx(key, downloads_guid)[0]
            return Path(location)
        except:
            return Path.home() / 'Downloads'
    else:
        return Path.home() / 'Downloads'

def capture_screenshot(url, output_dir=None):
    """Capture a full-page screenshot of the given URL"""
    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        print('\n✗ Playwright is not installed!\n')
        print('Please run the setup script first:')
        print('  setup.bat')
        print('\nOr install manually:')
        print('  pip install playwright')
        print('  playwright install chromium')
        return None
    
    # Normalize URL
    if not url.startswith(('http://', 'https://')):
        url = f'https://{url}'
    
    print(f'\n{"━" * 50}')
    print(f'  Full Web Shot 📸')
    print(f'  Capture entire webpages in seconds')
    print(f'{"━" * 50}\n')
    print(f'URL: {url}\n')
    print('⏳ Launching browser...')
    
    try:
        with sync_playwright() as p:
            # Launch browser
            browser = p.chromium.launch(headless=True)
            page = browser.new_page(viewport={'width': 1920, 'height': 1080})
            
            print('⏳ Loading page...')
            page.goto(url, wait_until='networkidle', timeout=30000)
            
            # Determine output directory
            if output_dir is None:
                output_dir = get_downloads_folder()
            else:
                output_dir = Path(output_dir)
            
            # Create filename with timestamp
            timestamp = datetime.now().strftime('%Y%m%d_%H%M%S')
            filename = f'screenshot_{timestamp}.png'
            filepath = output_dir / filename
            
            print('⏳ Capturing screenshot...')
            page.screenshot(path=str(filepath), full_page=True)
            
            browser.close()
        
        print('✓ Screenshot saved successfully!\n')
        print(f'Location: {filepath}\n')
        print(f'Size: {filepath.stat().st_size / 1024:.1f} KB\n')
        
        # Try to open the image
        print('Opening image...')
        open_image(filepath)
        
        return filepath
        
    except Exception as e:
        print(f'✗ Error: {e}\n')
        print('Tips:')
        print('  • Check your internet connection')
        print('  • Verify the URL is correct and accessible')
        print('  • Make sure Playwright browsers are installed (run: playwright install chromium)')
        print('  • Some websites may block automated browsers')
        return None

def open_image(filepath):
    """Open the image in the default viewer"""
    import subprocess
    try:
        if os.name == 'nt':  # Windows
            os.startfile(filepath)
        elif sys.platform == 'darwin':  # macOS
            subprocess.run(['open', filepath])
        else:  # Linux
            subprocess.run(['xdg-open', filepath])
    except Exception:
        pass  # Silently fail if can't open

def main():
    """Main entry point"""
    if len(sys.argv) < 2:
        print(f'\n{"━" * 50}')
        print(f'  Full Web Shot 📸')
        print(f'{"━" * 50}\n')
        print('Usage: python full_web_shot.py <URL> [output_dir]\n')
        print('Examples:')
        print('  python full_web_shot.py https://example.com')
        print('  python full_web_shot.py example.com')
        print('  python full_web_shot.py example.com C:\\Screenshots\n')
        sys.exit(1)
    
    url = sys.argv[1]
    output_dir = sys.argv[2] if len(sys.argv) > 2 else None
    
    capture_screenshot(url, output_dir)

if __name__ == '__main__':
    main()
