<div align="center">
  <img src="assets/logo.png" width="112" alt="Rusttrap logo" />
  <h1>Rusttrap</h1>
  <p>A lightweight, independent Windows launcher for Roblox.</p>
  <p>
    <img src="https://img.shields.io/badge/Platform-Windows-0078D4?logo=windows" alt="Windows" />
    <img src="https://img.shields.io/badge/Language-Rust-CE422B?logo=rust" alt="Rust" />
  </p>
  <p><a href="https://github.com/zeezoo901/Rust-Trap/releases">Releases</a> · <a href="https://github.com/zeezoo901/Rust-Trap/issues">Report an issue</a></p>
</div>

## 🇸🇦 Rust-Trap (بالعربية)

**Rust-Trap** مشغّل خفيف ومستقل لـ Roblox على نظام **Windows** مبني بلغة **Rust**، ويأتي بواجهة حديثة مع دعم للألعاب الأخيرة، والانضمام المباشر، واختيار السيرفرات العامة، وإدارة FastFlags، والمودات، والثيمات القابلة للتخصيص.

**الهدف الأساسي:** تخفيف جودة اللعبة وضبط الإعدادات لرفع الأداء وتقليل الثقل على الأجهزة.

### أبرز المميزات
- تخفيف جودة اللعبة لتحسين الفريمات ورفع الأداء.
- واجهة رسومية حديثة وسريعة لنظام Windows.
- عرض الألعاب الأخيرة والانضمام المباشر.
- اختيار السيرفرات العامة.
- إدارة إعدادات **FastFlags**.
- دعم المودات والثيمات القابلة للتخصيص.

### الترخيص والحقوق
المشروع يخضع لترخيص احتكاري مخصص (**All Rights Reserved**) في ملف [LICENSE](./LICENSE) باسم **zeezoo901** لسنة **2027**. يُسمح بالاطلاع على الكود وتشغيل الإصدارات الرسمية غير المعدّلة للاستخدام الشخصي غير التجاري فقط، ويُمنع النسخ أو التعديل أو إعادة النشر أو البيع أو الهندسة العكسية بدون إذن كتابي مسبق.

### إخلاء مسؤولية
المشروع يُقدَّم «كما هو» (AS IS) دون أي ضمانات صريحة أو ضمنية، وغير تابع رسمياً لـ Roblox.

---

<!-- ضع هنا باقي محتوى README الإنجليزي كما هو من الأسفل -->

## About

Rusttrap is a desktop launcher built in Rust for managing a local Roblox installation. It brings launch controls, recent games, graphics profiles, visual mods and keyboard macros into one themed interface.

The project is independent and is not affiliated with Roblox. It uses its own implementation and does not require Froststrap.

## Features

- **Compact launcher** — Start with a small, centered window. Launch Roblox, open the full workspace through Settings, or visit the GitHub repository.
- **Game library** — Browse up to ten recent place IDs recovered from local Roblox Player logs, with public thumbnails and names when available. Save, rename and pin places.
- **Graphics presets** — Choose Potato, Low, Normal, High or Ultra, then fine-tune individual graphics controls and FastFlags.
- **Frame-rate controls** — Set the local Roblox frame-rate preference. The experimental Unlimited option requests a high cap and may be ignored or reset by Roblox.
- **Sky Studio** — Preview four original sky packs or select a custom six-face folder. Sky protection automatically disables conflicting Rusttrap graphics overrides.
- **Mods and restoration** — Apply supported local content files and restore backed-up originals.
- **Macro builder** — Assemble and reorder keyboard steps, adjust delay and repeats, and stop playback with F8.
- **Themes and game sessions** — Choose a theme, adjust snowfall, and optionally select open applications to close gracefully when launching Roblox.
- **Quick navigation** — Search workspace pages with Ctrl+K and access the launcher through its tray icon.

## Getting started

1. Install Roblox Player on Windows.
2. Download the Rusttrap package from [Releases](https://github.com/zeezoo901/Rust-Trap/releases) when a release is available.
3. Extract the ZIP if you downloaded one, then run `rust-trap.exe`.
4. Use **Launch Roblox** in the compact window, or choose **Settings** to open the full workspace.

If Roblox is installed in a nonstandard location, set the Player executable path in **Settings**.

## Using graphics and sky options

Select a preset in **Performance** and use **Apply graphics to Player** to write the profile. Individual FastFlags can override matching controls. Roblox may ignore flags outside its [published allowlist](https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569).

In **Mods → Sky Studio**, selecting a sky enables sky protection. Full local skybox replacement requires matching sky images in the installed client. Some experiences define their own sky, so a local pack may not appear in every game. You can export the six images for use in Roblox Studio.

Changes to installed files are backed up locally. Use the restore controls in the workspace to recover originals. Files modified by another program after Rusttrap applied changes are left untouched.

## Build from source

Install a Rust toolchain and Windows build tools, then run

```powershell
cargo build --release --locked
```

The executable is generated at `target/release/rust-trap.exe`. GNU builds also require MinGW `windres` on PATH to embed the application icon.

## Local data

Preferences, cached covers, exported sky packs and file backups are stored under `%LOCALAPPDATA%\RustTrapIndependentLab`.

## Notes

- Roblox must already be installed. Saved game pages open through Roblox’s official website.
- Actual frame rates and visual effects depend on the device, Roblox client and experience.
- Check each experience’s rules before using macros.

