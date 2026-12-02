# SSA Downloader

A Windows desktop app that downloads screenshare and forensics tools, keeps them updated, and launches the common CLI helpers with sensible defaults.

Built with Rust and egui (eframe). Single executable with an administrator manifest, custom drawn UI, a static 4K wallpaper extracted from background.mp4, subtle snow overlay, category sidebar, search, and per-tool update notifications.

Requirements
- Windows 10 or 11
- Rust from https://rustup.rs to build
- ffmpeg on PATH for the build step that extracts the wallpaper frame from background.mp4

Build
cargo build --release

The executable is written to target/release/SSA-Downloader.exe. build.bat does the same and copies it next to the sources. The GitHub Actions workflow in .github/workflows/build.yml does the same build and uploads the exe as an artifact.

Run
SSA-Downloader.exe asks for administrator rights. Use --no-intro to skip the intro animation. Installed versions are remembered in %LOCALAPPDATA%\SSA-Downloader\versions.json.

What it does
- Downloads the newest release or the latest commit for each tool and stores the version so the next run can warn you about updates.
- Groups tools by author: SSA, OrbDiff, spokwn, Vigil, MeowTonynoh, Eric Zimmerman, NirSoft, Sysinternals, scripts, and more.
- Search filters every tool by name, description, or category (Ctrl+F).
- Download all, open the destination folder, or delete downloaded files.
- Eric Zimmerman CLI tools open with -f/-d prefilled from detected artifacts and write CSV output to <root>\Zimmerman\<tool>\results-<timestamp>.
- The SSA category includes NTFS-Artifacts, StreamProof Detector, DLL Parser, Faker Finder, and JVM Fucker.

Project layout
- src/: UI, catalog, downloader, update checks, and launch helpers.
- assets/: icons, fonts, and the bundled PowerShell analyzer.
- build.rs: embeds the icon/manifest and extracts the wallpaper still with ffmpeg.
- background.mp4: source video for the wallpaper still.

Notes
- Network access is required to download tools and check versions.
- Tools are third-party downloads; verify them before running them on a sensitive machine.
