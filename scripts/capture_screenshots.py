"""Captures pixel-accurate real screenshots and a demo GIF of the running Fovea Windows app."""

import ctypes
from ctypes import wintypes
import os
import subprocess
import time
from PIL import Image, ImageGrab

# Force Per-Monitor DPI awareness BEFORE querying window rects or screen grabs
try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    try:
        ctypes.windll.user32.SetProcessDPIAware()
    except Exception:
        pass

user32 = ctypes.windll.user32
dwmapi = ctypes.windll.dwmapi

DWMWA_EXTENDED_FRAME_BOUNDS = 9
HWND_TOPMOST = -1
HWND_NOTOPMOST = -2
SWP_SHOWWINDOW = 0x0040
SWP_NOMOVE = 0x0002
SWP_NOSIZE = 0x0001
SW_RESTORE = 9

EXE = r"C:\Users\YourOwner\.gemini\antigravity\scratch\fovea\target\release\fovea.exe"
GALLERY = r"C:\Users\YourOwner\.gemini\antigravity\scratch\fovea\test_fixtures_local"
OUT_DIR = r"C:\Users\YourOwner\.gemini\antigravity\scratch\fovea\screenshots"
os.makedirs(OUT_DIR, exist_ok=True)


def find_hwnd_for_pid(pid, timeout=15.0):
    found = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    def enum_cb(hwnd, _):
        if not user32.IsWindowVisible(hwnd):
            return True
        wpid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(wpid))
        if wpid.value == pid:
            length = user32.GetWindowTextLengthW(hwnd)
            if length > 0:
                rect = wintypes.RECT()
                user32.GetWindowRect(hwnd, ctypes.byref(rect))
                if (rect.right - rect.left) >= 300 and (rect.bottom - rect.top) >= 200:
                    found.append(hwnd)
        return True

    deadline = time.time() + timeout
    while time.time() < deadline:
        found.clear()
        user32.EnumWindows(enum_cb, 0)
        if found:
            return found[0]
        time.sleep(0.15)
    raise TimeoutError(f"Window for PID {pid} not found within {timeout}s")


def get_frame_rect(hwnd):
    rect = wintypes.RECT()
    res = dwmapi.DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        ctypes.byref(rect),
        ctypes.sizeof(rect),
    )
    if res != 0:
        user32.GetWindowRect(hwnd, ctypes.byref(rect))
    return (rect.left, rect.top, rect.right, rect.bottom)


def capture(args, out_name, wait_s=2.6, fullscreen=False):
    print(f"Capturing {out_name} ...", flush=True)
    proc = subprocess.Popen([EXE] + args)
    try:
        hwnd = find_hwnd_for_pid(proc.pid)
        if fullscreen:
            user32.SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW)
            user32.SetForegroundWindow(hwnd)
        else:
            sw = user32.GetSystemMetrics(0)
            sh = user32.GetSystemMetrics(1)
            tw, th = min(1440, sw - 80), min(900, sh - 100)
            tx, ty = (sw - tw) // 2, max(16, (sh - th) // 2 - 20)
            user32.ShowWindow(hwnd, SW_RESTORE)
            user32.SetWindowPos(hwnd, HWND_TOPMOST, tx, ty, tw, th, SWP_SHOWWINDOW)
            user32.SetForegroundWindow(hwnd)

        time.sleep(wait_s)
        # Re-assert foreground right before capture
        user32.SetForegroundWindow(hwnd)
        time.sleep(0.25)

        if fullscreen:
            sw = user32.GetSystemMetrics(0)
            sh = user32.GetSystemMetrics(1)
            bbox = (0, 0, sw, sh)
        else:
            bbox = get_frame_rect(hwnd)

        img = ImageGrab.grab(bbox=bbox, all_screens=True)
        out_path = os.path.join(OUT_DIR, out_name)
        img.save(out_path)
        print(f"  Saved {out_name}: {img.size[0]}x{img.size[1]} bbox={bbox}", flush=True)
        user32.SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE)
        return out_path
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            proc.kill()
        time.sleep(0.4)


def build_demo_gif(frame_paths, out_gif):
    frames = []
    target_w = 960
    for p in frame_paths:
        im = Image.open(p).convert("RGB")
        ratio = target_w / im.width
        im = im.resize((target_w, int(im.height * ratio)), Image.Resampling.LANCZOS)
        # Quantize smoothly for crisp compact portfolio GIF
        frames.append(im.quantize(colors=192, method=Image.Quantize.MEDIANCUT))
    frames[0].save(
        out_gif,
        save_all=True,
        append_images=frames[1:],
        duration=1600,
        loop=0,
        optimize=True,
    )
    size_mb = os.path.getsize(out_gif) / (1024 * 1024)
    print(f"Saved demo GIF: {out_gif} ({size_mb:.2f} MB, {len(frames)} frames)", flush=True)


def main():
    img1 = os.path.join(GALLERY, "01_dolomites_dusk.jpg")
    img2 = os.path.join(GALLERY, "02_courtyard_shadows.png")
    img3 = os.path.join(GALLERY, "03_optical_aperture_alpha.png")
    img4 = os.path.join(GALLERY, "04_nordic_lighthouse.webp")

    # Clear old pngs
    for f in os.listdir(OUT_DIR):
        if f.endswith((".png", ".gif")):
            os.remove(os.path.join(OUT_DIR, f))

    p_main = capture([img1, "--theme", "dark", "--panel", "none", "--filmstrip"], "main-dark.png", 2.8)
    p_info = capture([img1, "--theme", "dark", "--panel", "info", "--filmstrip"], "info-exif.png", 2.8)
    p_edit = capture([img2, "--theme", "dark", "--panel", "edit", "--filmstrip"], "editor-panel.png", 2.8)
    p_alpha = capture([img3, "--theme", "dark", "--panel", "none", "--filmstrip"], "transparency-checkerboard.png", 2.6)
    p_light = capture([img4, "--theme", "light", "--panel", "none", "--filmstrip"], "main-light.png", 2.8)
    p_settings = capture([img1, "--theme", "dark", "--settings"], "settings-modal.png", 2.4)
    capture([img1, "--theme", "dark", "--fullscreen"], "fullscreen.png", 2.8, fullscreen=True)

    build_demo_gif(
        [p_main, p_info, p_edit, p_alpha, p_light, p_settings],
        os.path.join(OUT_DIR, "demo.gif"),
    )


if __name__ == "__main__":
    main()
