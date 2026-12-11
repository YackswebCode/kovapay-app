#!/usr/bin/env python3
"""Put the KovaPay logo on the Android launcher icon and splash theme.

`dx build --platform android` re-copies the stock Android project (robot icon)
into target/dx on every build, so the launcher keeps showing the default icon.
This script rewrites that generated project *after* `dx build` and *before*
Gradle packages the APK:

    dx build --platform android --target aarch64-linux-android --package kovapay-app
    python3 scripts/android_branding.py
    cd target/dx/kovapay/debug/android/app && ./gradlew assembleDebug

It writes its own resource names (`ic_launcher_kova*`) instead of replacing
`ic_launcher`, so the template resources that `dx` restores never clash:

  * mipmap-*/ic_launcher_kova.png            legacy icon (48..192 px)
  * mipmap-*/ic_launcher_kova_round.png      round icon (48..192 px)
  * mipmap-*/ic_launcher_kova_foreground.png adaptive foreground (108dp)
  * mipmap-*/ic_launcher_kova_background.png adaptive background plate
  * mipmap-anydpi-v26/ic_launcher_kova.xml   adaptive icon
  * AndroidManifest.xml                      android:icon / android:roundIcon
  * values/styles.xml                        Android 12 splash background

The adaptive icon points at PNG resources only: `dx` rewrites `values/*.xml`
(colors, styles) on every build, so a `@color` reference would break the build.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

try:
    from PIL import Image, ImageDraw
except ImportError:  # pragma: no cover - clear message beats a traceback
    sys.exit("Pillow is required: python3 -m pip install --user pillow")

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SOURCE = ROOT / "app" / "assets" / "icon.png"
DEFAULT_PROJECT = ROOT / "target" / "dx" / "kovapay" / "debug" / "android" / "app" / "app" / "src" / "main"

ICON = "ic_launcher_kova"
ROUND = "ic_launcher_kova_round"
FOREGROUND = "ic_launcher_kova_foreground"
BACKGROUND_RES = "ic_launcher_kova_background"
BACKGROUND = "#FFFFFF"
# Matches the green edge of app/assets/splash.png so the system splash and
# the in-app splash blend without a dark band.
SPLASH_BACKGROUND = "#0F7E43"

# Android launcher icon sizes per density bucket.
LEGACY = {
    "mipmap-mdpi": 48,
    "mipmap-hdpi": 72,
    "mipmap-xhdpi": 96,
    "mipmap-xxhdpi": 144,
    "mipmap-xxxhdpi": 192,
}

# Adaptive icons are 108dp; the safe zone is the inner 66% (72dp).
FOREGROUND_SIZES = {
    "mipmap-mdpi": 108,
    "mipmap-hdpi": 162,
    "mipmap-xhdpi": 216,
    "mipmap-xxhdpi": 324,
    "mipmap-xxxhdpi": 432,
}


def fitted(image: Image.Image, size: int, pad_ratio: float) -> Image.Image:
    """Fit `image` onto a transparent square, centred, with a padding ratio."""
    image = image.convert("RGBA")
    inner = max(1, int(size * (1 - pad_ratio)))
    scale = min(inner / image.width, inner / image.height)
    resized = image.resize(
        (max(1, round(image.width * scale)), max(1, round(image.height * scale))),
        Image.LANCZOS,
    )
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    canvas.paste(resized, ((size - resized.width) // 2, (size - resized.height) // 2), resized)
    return canvas


def round_mask(size: int, radius_ratio: float = 0.22) -> Image.Image:
    big = size * 4
    mask = Image.new("L", (big, big), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, big - 1, big - 1), radius=int(big * radius_ratio), fill=255
    )
    return mask.resize((size, size), Image.LANCZOS)


def write_density_icons(icon: Image.Image, res: Path) -> None:
    for folder, size in LEGACY.items():
        target = res / folder
        target.mkdir(parents=True, exist_ok=True)
        # Only our own names are touched; the template ic_launcher stays as-is.
        for stale in target.glob(f"{ICON}*"):
            stale.unlink()

        square = Image.new("RGBA", (size, size), BACKGROUND)
        art = fitted(icon, size, 0.10)
        square.paste(art, (0, 0), art)
        square.convert("RGB").save(target / f"{ICON}.png")

        rounded = square.copy()
        rounded.putalpha(round_mask(size))
        rounded.save(target / f"{ROUND}.png", "PNG")

        fitted(icon, FOREGROUND_SIZES[folder], 0.34).save(target / f"{FOREGROUND}.png", "PNG")
        Image.new("RGB", (FOREGROUND_SIZES[folder],) * 2, BACKGROUND).save(
            target / f"{BACKGROUND_RES}.png"
        )


def write_adaptive(res: Path) -> None:
    anydpi = res / "mipmap-anydpi-v26"
    anydpi.mkdir(parents=True, exist_ok=True)
    body = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        f'    <background android:drawable="@mipmap/{BACKGROUND_RES}" />\n'
        f'    <foreground android:drawable="@mipmap/{FOREGROUND}" />\n'
        f'    <monochrome android:drawable="@mipmap/{FOREGROUND}" />\n'
        "</adaptive-icon>\n"
    )
    (anydpi / f"{ICON}.xml").write_text(body, encoding="utf-8")
    (anydpi / f"{ROUND}.xml").write_text(body, encoding="utf-8")
    # The template icons stay in place (dx restores them), so repoint them too
    # instead of leaving XML that references resources we replaced.
    (anydpi / "ic_launcher.xml").write_text(body, encoding="utf-8")
    (anydpi / "ic_launcher_round.xml").write_text(body, encoding="utf-8")


def patch_manifest(project: Path) -> bool:
    manifest = project / "AndroidManifest.xml"
    if not manifest.exists():
        return False
    text = manifest.read_text(encoding="utf-8")
    updated = re.sub(r'android:icon="@[^"]*"', f'android:icon="@mipmap/{ICON}"', text)
    if "android:roundIcon=" in updated:
        updated = re.sub(
            r'android:roundIcon="@[^"]*"', f'android:roundIcon="@mipmap/{ROUND}"', updated
        )
    else:
        updated = updated.replace(
            f'android:icon="@mipmap/{ICON}"',
            f'android:icon="@mipmap/{ICON}"\n        android:roundIcon="@mipmap/{ROUND}"',
            1,
        )
    manifest.write_text(updated, encoding="utf-8")
    return updated != text


def patch_network_config(project: Path) -> None:
    """Allow cleartext HTTP so a debug build can reach the backend over the LAN.

    `dx` only permits cleartext to 127.0.0.1, which a phone on the Wi-Fi cannot
    use. Debug builds talk to this machine's LAN address, so open it up.
    """
    config = project / "res" / "xml" / "network_security_config.xml"
    if not config.exists():
        return
    text = config.read_text(encoding="utf-8")
    if "base-config" in text:
        return
    text = text.replace(
        "<network-security-config>",
        '<network-security-config>\n    <base-config cleartextTrafficPermitted="true" />',
        1,
    )
    config.write_text(text, encoding="utf-8")


def patch_theme(values: Path) -> None:
    theme = values / "styles.xml"
    if not theme.exists():
        theme = values / "themes.xml"
    if not theme.exists():
        return
    text = theme.read_text(encoding="utf-8")
    if "windowSplashScreenBackground" in text:
        text = re.sub(
            r'<item name="android:windowSplashScreenBackground">.*?</item>',
            f'<item name="android:windowSplashScreenBackground">{SPLASH_BACKGROUND}</item>',
            text,
        )
        text = re.sub(
            r'<item name="android:windowSplashScreenAnimatedIcon">.*?</item>',
            f'<item name="android:windowSplashScreenAnimatedIcon">@mipmap/{FOREGROUND}</item>',
            text,
        )
    else:
        splash = (
            f'        <item name="android:windowSplashScreenBackground">{SPLASH_BACKGROUND}</item>\n'
            f'        <item name="android:windowSplashScreenAnimatedIcon">@mipmap/{FOREGROUND}</item>\n'
        )
        text = text.replace("</style>", splash + "    </style>", 1)
    theme.write_text(text, encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument("--project", type=Path, default=DEFAULT_PROJECT)
    args = parser.parse_args()

    if not args.source.exists():
        return fail(f"icon not found: {args.source}")
    if not args.project.exists():
        return fail(
            f"Android project not found: {args.project}\n"
            "Run `dx build --platform android --target aarch64-linux-android --package kovapay-app` first."
        )

    res = args.project / "res"
    if not res.exists():
        return fail(f"no res folder in {args.project}")

    icon = Image.open(args.source)
    write_density_icons(icon, res)
    write_adaptive(res)
    patch_manifest(args.project)
    patch_theme(res / "values")
    patch_network_config(args.project)

    print(f"Branded launcher icons written to {res}")
    print("Now rebuild the APK: cd target/dx/kovapay/debug/android/app && ./gradlew assembleDebug")
    return 0


def fail(message: str) -> int:
    print(message, file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
