# Captures real pixel-accurate screenshots of the running Fovea desktop application on Windows.
param(
    [string]$ExePath = "C:\Users\YourOwner\.gemini\antigravity\scratch\fovea\target\release\fovea.exe",
    [string]$GalleryDir = "C:\Users\YourOwner\.gemini\antigravity\scratch\fovea\test_fixtures_local",
    [string]$OutDir = "C:\Users\YourOwner\.gemini\antigravity\scratch\fovea\screenshots"
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

Add-Type @"
using System;
using System.Runtime.InteropServices;

public static class WinCapture {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }

    public static readonly IntPtr HWND_TOPMOST = new IntPtr(-1);
    public static readonly IntPtr HWND_NOTOPMOST = new IntPtr(-2);
    public const uint SWP_SHOWWINDOW = 0x0040;
    public const uint SWP_NOMOVE = 0x0002;
    public const uint SWP_NOSIZE = 0x0001;

    [DllImport("user32.dll")]
    public static extern bool SetProcessDPIAware();

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

    [DllImport("user32.dll")]
    public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);

    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();
}
"@

# Enable DPI awareness so GetWindowRect & CopyFromScreen share exact physical pixel coordinates
[WinCapture]::SetProcessDPIAware() | Out-Null
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

function Capture-FoveaWindow {
    param(
        [string[]]$ArgsList,
        [string]$OutputName,
        [int]$WaitMs = 2600,
        [switch]$Fullscreen
    )

    Write-Host "Launching Fovea for $OutputName ..."
    $proc = Start-Process -FilePath $ExePath -ArgumentList $ArgsList -PassThru
    $deadline = (Get-Date).AddSeconds(15)
    $hwnd = [IntPtr]::Zero
    while ((Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 150
        $proc.Refresh()
        if ($proc.MainWindowHandle -ne [IntPtr]::Zero) {
            $hwnd = $proc.MainWindowHandle
            break
        }
    }
    if ($hwnd -eq [IntPtr]::Zero) {
        if (-not $proc.HasExited) { $proc.Kill() }
        throw "Timed out waiting for Fovea main window ($OutputName)"
    }

    if ($Fullscreen) {
        [WinCapture]::SetWindowPos($hwnd, [WinCapture]::HWND_TOPMOST, 0, 0, 0, 0, [WinCapture]::SWP_NOMOVE -bor [WinCapture]::SWP_NOSIZE -bor [WinCapture]::SWP_SHOWWINDOW) | Out-Null
        [WinCapture]::SetForegroundWindow($hwnd) | Out-Null
    } else {
        [WinCapture]::ShowWindow($hwnd, 9) | Out-Null
        # Center a crisp 1360x860 physical pixel window on primary display
        $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $tw = [Math]::Min(1360, $bounds.Width - 60)
        $th = [Math]::Min(860, $bounds.Height - 80)
        $tx = [int](($bounds.Width - $tw) / 2)
        $ty = [int](($bounds.Height - $th) / 2) - 10
        [WinCapture]::SetWindowPos($hwnd, [WinCapture]::HWND_TOPMOST, $tx, $ty, $tw, $th, [WinCapture]::SWP_SHOWWINDOW) | Out-Null
        [WinCapture]::SetForegroundWindow($hwnd) | Out-Null
    }

    Start-Sleep -Milliseconds $WaitMs

    $rect = New-Object WinCapture+RECT
    $foundRect = $false
    $rectDeadline = (Get-Date).AddSeconds(10)
    while ((Get-Date) -lt $rectDeadline) {
        [WinCapture]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
        if (($rect.Right - $rect.Left) -ge 400 -and ($rect.Bottom - $rect.Top) -ge 300) {
            $foundRect = $true
            break
        }
        Start-Sleep -Milliseconds 150
    }
    if (-not $foundRect) {
        if (-not $proc.HasExited) { $proc.Kill() }
        throw "Could not obtain valid window bounds for $OutputName"
    }

    if ($Fullscreen) {
        $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $x = $bounds.X; $y = $bounds.Y; $w = $bounds.Width; $h = $bounds.Height
    } else {
        # Trim Windows 10 invisible shadow border (~8px on sides/bottom at 125% DPI)
        $x = $rect.Left + 8
        $y = $rect.Top
        $w = [Math]::Max(400, ($rect.Right - $rect.Left) - 16)
        $h = [Math]::Max(300, ($rect.Bottom - $rect.Top) - 8)
    }

    $bmp = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($x, $y, 0, 0, (New-Object System.Drawing.Size($w, $h)))
    $g.Dispose()

    [WinCapture]::SetWindowPos($hwnd, [WinCapture]::HWND_NOTOPMOST, 0, 0, 0, 0, [WinCapture]::SWP_NOMOVE -bor [WinCapture]::SWP_NOSIZE) | Out-Null

    $outPath = Join-Path $OutDir $OutputName
    $bmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()

    $proc.Refresh()
    $ramMB = [math]::Round($proc.WorkingSet64 / 1MB, 1)
    Write-Host "Saved $OutputName (${w}x${h}, RAM: ${ramMB} MB)"

    if (-not $proc.HasExited) {
        $proc.CloseMainWindow() | Out-Null
        if (-not $proc.WaitForExit(2000)) { $proc.Kill() }
    }
    Start-Sleep -Milliseconds 400
}

$img1 = Join-Path $GalleryDir "01_dolomites_dusk.jpg"
$img2 = Join-Path $GalleryDir "02_courtyard_shadows.png"
$img3 = Join-Path $GalleryDir "03_optical_aperture_alpha.png"
$img4 = Join-Path $GalleryDir "04_nordic_lighthouse.webp"

Capture-FoveaWindow -ArgsList @("`"$img1`"", "--theme", "dark", "--panel", "none", "--filmstrip") -OutputName "main-dark.png" -WaitMs 2800
Capture-FoveaWindow -ArgsList @("`"$img1`"", "--theme", "dark", "--panel", "info", "--filmstrip") -OutputName "info-exif.png" -WaitMs 2800
Capture-FoveaWindow -ArgsList @("`"$img2`"", "--theme", "dark", "--panel", "edit", "--filmstrip") -OutputName "editor-panel.png" -WaitMs 2800
Capture-FoveaWindow -ArgsList @("`"$img3`"", "--theme", "dark", "--panel", "none", "--filmstrip") -OutputName "transparency-checkerboard.png" -WaitMs 2800
Capture-FoveaWindow -ArgsList @("`"$img4`"", "--theme", "light", "--panel", "none", "--filmstrip") -OutputName "main-light.png" -WaitMs 2800
Capture-FoveaWindow -ArgsList @("`"$img1`"", "--theme", "dark", "--settings") -OutputName "settings-modal.png" -WaitMs 2600
Capture-FoveaWindow -ArgsList @("`"$img1`"", "--theme", "dark", "--fullscreen") -OutputName "fullscreen.png" -WaitMs 3000 -Fullscreen

Write-Host "All pixel-accurate screenshots captured!"
