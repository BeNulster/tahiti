# Tahiti

**GTA VI on PC, for every NVIDIA RTX card with 8 GB of video memory or more.**

Tahiti is a free, open-source Xbox Series compatibility layer for Windows that runs **your own copy** of Grand Theft Auto VI. It's a full fork of VODKA 0.6.3, made for every NVIDIA RTX card from 8 GB up, from an 8 GB RTX 3060 Ti or 5060 to a 16 GB RTX 5080 and beyond: steady frame rates, no driver crashes, and long sessions that keep their speed. It's tuned hardest where that's hardest, on 8 GB cards with 16 GB of RAM, so that bigger cards get the same fixes with room to spare.

[Download 1.0.0](https://github.com/BeNulster/tahiti/releases/latest) · [Changelog](CHANGELOG.md) · [Advanced usage](docs/advanced.md)

> **No game files are included.** This repository and its releases contain no game files, game code, assets, saves or caches. You need your own copy of the Xbox Series title. Tahiti is an independent community project, not affiliated with or endorsed by Rockstar Games, Take-Two Interactive, Microsoft or NVIDIA.

## Why Tahiti

- **Long sessions keep their frame rate.** When video memory passes Windows' budget, Tahiti thins distant streamed textures until it's back under. An 8 GB card no longer sinks to half speed after half an hour of play.
- **Async compute that works.** With *Rendering threads 5*, the game's own async compute runs its compute work beside its drawing. It used to crash the driver within a minute; now it holds for hour-long sessions and gives 5–7% more frames in the same scene.
- **No autosave freezes.** Saves are written on a thread of their own.
- **Fewer hitches.** The game's recording threads are sized to the processors Windows actually runs, so the game, the layer and the driver don't fight over too few cores.
- **PC Setup that finds the real problem.** Besides the pagefile, drivers and GPU scheduling, it checks whether Windows runs fewer CPU threads than your processor has, a leftover msconfig setting that can halve frame rates.
- **Focus view fixed.** The focus camera (mouse side button) shows a clean picture instead of scrambled tiles.
- **DLSS and frame generation.** DLSS upscaling and frame generation through Streamline, with multi-frame generation on RTX 50 and an unlocker for RTX 20/30/40.
- **A launcher with a Miami sunset theme**, mouse and keyboard remapping, and one-click import of your VODKA settings and LarpCity saves.

## Performance

Measured on a Ryzen 5 8400F (6 cores, 12 threads), GeForce RTX 5060 8 GB and 32 GB of RAM, with the Series S preset at 1080p. Native frames, without upscaling or frame generation unless stated.

| Scene | Frames per second |
| --- | --- |
| Cutscenes | 60 (capped) |
| City driving (1,500–2,500 draws a frame) | about 50 |
| Heaviest scenes (yacht mission, dense downtown) | 35–40 |
| With DLSS frame generation | 100–140 |

The frame rate follows how many draws the game issues each frame. In the densest scenes, the limit is the card's front end, which takes thousands of separately prepared draws one at a time, not its shading power. Native 60 holds in cutscenes and lighter areas; frame generation gets you above 60 everywhere.

**On bigger cards:** with 12 GB or more, the memory protection never has to step in. Textures stay at full detail however long you play, and frame generation 4x with DLSS Quality or better has room. Native frames in the heaviest scenes rise with the card's own speed (an RTX 4080, 5070 Ti, 5080 or 5090 pushes far more draws a frame than an RTX 5060), not with its memory.

## Requirements

- **An NVIDIA GeForce RTX card with at least 8 GB of video memory.** 8 GB is the minimum: cards with 6 GB or less aren't supported, because the game and the layer need more than they have. AMD and Intel cards aren't supported either (AMD cards often crash in the driver's shader compiler); on AMD, use [LarpCity's AMD build](https://github.com/larpcity/larp/releases).
- Windows 10 or 11, 64-bit, and a CPU with AVX2.
- 16 GB of RAM.
- Your own copy of the Xbox Series title.
- Microsoft Edge WebView2 for the launcher (Windows 10 and 11 normally have it).

## Install

1. Download `tahiti-win64.zip` and `SHA256SUMS.txt` from the [latest release](https://github.com/BeNulster/tahiti/releases/latest). Check the hash with `Get-FileHash -Algorithm SHA256 .\tahiti-win64.zip`.
2. Extract the ZIP to a writable folder outside your game folder.
3. Start `tahiti-launcher.exe`. PC Setup opens once: apply its recommended fixes.
4. Choose your game folder, and install the runtimes the launcher offers under **Runtimes** (Direct3D 12 Agility SDK, DLSS, Streamline, FidelityFX, SDL3). They're downloaded from their publishers and checked against pinned hashes.
5. Press **Play**.

To keep the launcher's settings beside the program, create an empty `tahiti-portable.txt` next to `tahiti-launcher.exe` before the first start.

## Getting the most frames

1. Let PC Setup confirm that **all CPU threads** are running.
2. In the game: frame-rate cap **60**, upscaler **Game Default (TAAU)**, **draw distance 70–80%**, **crowd and traffic density 65–75%**. These are the game's own ways to cut the draws a frame.
3. **Rendering threads 5** (Settings → Advanced) when your card is the limit: the game's async compute overlaps its compute work with drawing. 6–8 give the game's recording more CPU threads instead.
4. On 8 GB cards, use frame generation **2x** and **DLSS Quality** rather than 4x and Ultra Quality: both need video memory.
5. Close browsers, overlays and recorders on 6-thread CPUs.

To see what limits your PC, start the launcher with `LARP_CARD_TIMES=1` set. The log then shows the card's time beside each frame-rate line: close to the frame time means the card is the limit, far below it means the CPU is.

## Coming from VODKA or LarpCity

- **VODKA:** on its first start, Tahiti takes over VODKA's launcher settings. Saves, the shader cache and decoded textures stay where they are, so nothing is copied or compiled again. A `vodka-portable.txt` still marks a portable folder.
- **LarpCity:** PC Setup finds your LarpCity saves and imports them, backing up Tahiti's own saves first.

## Controls

Remap keys in the launcher under **Settings → Controls**, or live in the game with **F10 → Controls**. Bindings are kept in `bindings.ini` in your game folder.

## Troubleshooting

- The log is at `%APPDATA%\app.tahiti.port\logs\launcher.log`.
- Frame rate falling over a long session: lower frame generation and DLSS quality one step (see above). Tahiti also protects itself, but both settings use video memory.
- A GPU failure (`0x887A0005`): update the NVIDIA driver and run PC Setup again.
- Report problems on the [issue tracker](https://github.com/BeNulster/tahiti/issues) with the log attached. Please don't report Tahiti problems to VODKA.

The command line, mods, the ultrawide and post-processing options and frame diagnostics are in [Advanced usage](docs/advanced.md).

## Building from source

You need the Rust toolchain pinned in `rust-toolchain.toml`, and Node.js 24 with pnpm for the launcher.

```powershell
.\scripts\check.ps1                                  # all tests: the layer and the launcher
.\scripts\build-release.ps1 -AllowDirty -SkipInstaller  # dist\tahiti-win64.zip and SHA256SUMS.txt
```

See [Advanced usage](docs/advanced.md#build-from-source) for the details.

## Contributors

- **[@BeNulster](https://github.com/BeNulster)**: maintainer. Direction, testing on real hardware, releases.
- **Claude** (Anthropic's AI model, working through Claude Code): co-developer. Profiling and the 0.7.0–1.0.0 changes, among them the async compute fix, the video memory pressure for long sessions, background autosaves, the CPU threads check and the launcher's Miami theme. Commits it helped write carry a `Co-Authored-By: Claude` line.

## License

Tahiti is licensed under the [GNU General Public License v3.0 or later](LICENSE). It's a modified version of **VODKA 0.6.3** by **skuza** and contributors, changed from 13 December 2026 on; the [changelog](CHANGELOG.md) lists every change since. Every release is published together with its complete corresponding source in this repository, build scripts, shader and launcher sources included. Third-party components keep their own licenses, which ship in the release's `licenses` folder.

### Upstream credits

Tahiti stands on the work of these projects and their contributors:
- **VODKA**, by **skuza** and contributors, is the direct source base of Tahiti: everything below came to Tahiti through it. [VODKA](https://git.gtahub.st/skuza/vodka).
- **VIctory**, by Marvisak and contributors, provides the original Xbox Series compatibility layer. [VIctory](https://github.com/Marvisak/VIctory).
- **XCL**, by ivall and contributors, served as a reference for title behavior. The resulting fixes were written in VIctory's code. [XCL](https://github.com/ivall/xcl).
- **Darner**, by TrustNo1 and contributors, provided mouse and keyboard bindings, 1:1 mouse look, map and menu hooks, and post-processing shader/hook strips (`depth_of_field`, `vignette`, `aim_vignette`, `dark_edges`, originally by way of VIda and ZiZc3's VI-Patch) ported from `v2026.12.04.01`. Darner also provided the benchmark baseline. [Darner](https://git.gtahub.st/TrustNo1/Darner).
- **larp (CNF build)** and its contributors provided the direct source base for this fork. [CNF-larp-GTA-6](https://github.com/roystonfernz21/CNF-larp-GTA-6).
- **Community Enhanced larp** (`gamingwithhomie/larp`) and its contributors provided several ported correctness, stability, performance, and screen-effect toggles (save recovery, indirect-record validation, BC7 dictionary decoding, GPU buffer sync/readback, `Wait32BitValueX` mask, Chapter 1 hang fix, upload deduplication, VRAM/RT/query optimizations, and PR #591 screen-effect wiring). [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp).
- **VI-Ultrawide**, by outcome, provides ultrawide and any-resolution support with a scaled HUD (v0.1.9, built in as `crates/larp-ultrawide`). [outcome/VI-Ultrawide](https://github.com/outcome/VI-Ultrawide).
- **Universal MFG-Unlocker** (`dashdogy/MFG-Unlocker`), downloaded on demand with pinned SHA-256 verification by the launcher and `scripts/get-runtimes.ps1`, unlocks native Streamline DLSS Frame Generation on RTX 20/30/40 GPUs. [dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker).
- **OceanDrive**, by SpaYco and contributors (GPL-3.0), provided async depth-tested geometry / depth-only / shadow / quad-mask PSO compilation, slow PSO stall diagnostics, Series S native TAAU upscaler fallback, and automatic NVIDIA shader-heap profile setup. [OceanDrive](https://oceanport.site/SpaYco/OceanDrive).
- **Upstream `larpcity/larp`** contributors (GPL-3.0-or-later) provided dozens of ported CPU/GPU/DXR/shader/correctness improvements integrated across `v0.3.0`–`v0.4.0` (including `#930`, `#1017`, `#1092`, `#1127`, `#1140`, `#1400`, `#1403`, `#1418`, `#1432`, `#1436`, `#1437`, `#1444`, `#1447`, `#1459`, `#1465`, `#1477`, `#1526`, `#1549`, `#1585`, `#1640`, `#1679`, `#1684`, `#1700`, `#1712`, `#1713`, `#1716`, `#1717`, `#1719`, `#1735`, `#1755`, `#1769`, `#1774`, `#1818`, `#1820`, `#1837`, `#1860`, `#1864`, `#1874`, `#1965`, `#2458`, `#3096`, `#3121`, `#3145`, `#3251`, `#3531`). [larpcity/larp](https://github.com/larpcity/larp).
- **GIMZZY** (`GimzzyLarpSrcV3.0.0`, GPL-3.0-or-later) provided the audio crackling fix suite (MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, x86_64 MXCSR FTZ+DAZ denormal flushing, 60 ms XMA decoded-ahead lead buffer, pooled XMA/Opus buffers, non-blocking refill, 50 ms dry-hold), RAM/VRAM leak & settle-hitch cures (`drivercache` NVIDIA DXCache working-set trimmer, `sweepfree`, `cardwait`, placed-view shape ring & descriptor normalization), GPU overlap/RT improvements (`sendprep`, `placeline`, `cullfirst`, `LARP_RT_FAST_TRACE`), and `larp-shader` passes (`meshexact`, `interphigh`, `f16native`).
- **DropItLikeItsHot** (`RicerBoy/DropItLikeItsHot`, GPL-3.0-or-later), **MiniXS** (`Androtim/MiniXS`, GPL-3.0-or-later), and **Boxon** (`CaullenOmdahl/Boxon`, GPL-3.0-or-later) provided `LARP_FILLED_LEVELS` (`#764`), the `descriptor::remake` / `with_host_or_pending` fixes (`#469`/`#471`), 64-way address-striped `watch.rs` + 4 KiB dirty tracking + 2 MiB `cold_skip` + hybrid `frame.rs` spin-sleep + dynamic MMCSS `"Games"` worker boost (`MiniXS #482`).

Grand Theft Auto, GTA and Grand Theft Auto VI are trademarks of Take-Two Interactive Software. Xbox is a trademark of Microsoft. NVIDIA, GeForce, RTX and DLSS are trademarks of NVIDIA. They're named here only to say what Tahiti works with.
