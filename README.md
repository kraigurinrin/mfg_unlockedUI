# DLSS Unlocked Manager

Desktop GUI manager (Tauri v2 + Rust) with a **Windows 11 Fluent Acrylic Dark Glass** interface for **[DLSS Unlocked (`ShyVortex/dlss-unlocked`)](https://github.com/ShyVortex/dlss-unlocked)** — providing one-click deployment, upgrades, safe backup/restore, **TPGate (ACE / TPShell)** 1-click management, and `OptiScaler.ini` tuning for **Multi-Frame Generation (MFG 2X/3X/4X)**, **DLSS-G**, **XeFG**, and **DLSS-NR (Pre-SR Multipass)**.

## Preview

![DLSS Unlocked Manager — Games Library](docs/preview-library.png)

## Features

- **Windows 11 Fluent Acrylic UI**: Translucent dark glass backdrop (`Effect::Acrylic`), narrow navigation rail, `Cards` / `List` views, sorting (`A-Z`, `Z-A`, `Installed First`), and per-card quick refresh.
- **Automatic Library Discovery & HD Cover Art**: Scans **Steam** (`libraryfolders.vdf` + `appmanifest_*.acf`), **Epic Games Launcher**, **GOG**, and custom game folders. Pulls native HD artwork directly from Steam's local `appcache/librarycache` and launcher assets, plus a custom **Set Cover...** picker.
- **Deep Feature & Anti-Cheat Detection**: Automatically finds the game executable folder (`Win64-Shipping.exe`, `bin/x64`, etc.), detects native `nvngx_dlss.dll` / `nvngx_dlssg.dll` / `sl.interposer.dll` / Unreal Engine / RE Engine (`re_chunk_000.pak`), and flags **EasyAntiCheat**, **BattlEye**, and **AntiCheatExpert (ACE)**.
- **TPGate (ACE / TPShell) 1-Click Setup**: Auto-detects `*Base.dll` / `TPShell.dll`, backs up the original as `*.tpgate.bak`, deploys `tpgate.dll` (bundled or built from [`DynamiByte/TPGate`](https://github.com/DynamiByte/TPGate) via Zig), supports **1-Click ACE Setup** across the entire library, and restores originals cleanly.
- **GPU Architecture Preset Matching**: Detects NVIDIA Turing/Ampere (`dlssg_sm86` / `AmpereMfgUnlock`), Ada Lovelace (`AdaMfgUnlock`), Blackwell, Intel Arc (`XeFG`), and AMD Radeon (`FSR 3.1 FG`).
- **Safe Manifest & Backup Engine**: 100% compatible with upstream `install.sh` (`.dlss-unlocked.manifest` and `*.dlss-unlocked.bak`), preserving existing mods like ReShade and restoring them cleanly on uninstall.
- **OptiScaler.ini Studio & Editor**: Visual toggles for MFG unlockers, frame generation backend, upscalers, overlay menu, searchable full section editor, and raw `.ini` editor with one-click backup restore.
- **Package Manager**: Download standalone `.zip` releases directly from `ShyVortex/dlss-unlocked` on GitHub or import local `.zip` archives / extracted folders.

## Development & Build

```powershell
# Run in development mode
npm run tauri dev

# Run Rust backend unit tests
cd src-tauri
cargo test

# Build release executable / installer (.exe / .msi)
npm run tauri build
```

## License

This project is licensed under the **MIT License** — see [LICENSE](LICENSE) for details.

> Third-party note: [`DynamiByte/TPGate`](https://github.com/DynamiByte/TPGate) is licensed under AGPL-3.0 by its respective authors.
