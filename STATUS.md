# Aurora Status

## Current milestone

M0: discovery and baseline

## Current state

- Reference repository reviewed: README, FEATURES, CHANGELOG, and KNOWN_LIMITATIONS.
- Local Lite Wallpaper executable: 4.0.5.
- Local OS: Windows 11, build 26300, x64.
- Local hardware observed: i7-8750H, 16 GB RAM, Intel UHD 630, NVIDIA GTX 1050 Ti.
- Rust toolchain: installed locally.
- M0 executable: local smoke test passed; the Windows dialog opened and showed "It started successfully."
- M0 executable format: built locally with the GNU toolchain; MSVC release build is UNTESTED locally because Visual Studio Build Tools/link.exe are not installed.
- GitHub Actions workflow: passed for run 1.
- GitHub Actions artifact: `Aurora-M0-x64` uploaded successfully.
- Monitor setup: one detected integrated monitor; resolution, refresh rate, and external monitors remain to be confirmed by you.

## Next step

M1: build the complete design system and clickable settings shell.

## M1 state

- Slint settings shell added for all eight navigation surfaces.
- Dark and light mockups added at 1120×720.
- Live playback, monitor application and persistent settings remain M2/M4 work.
- Local workspace validation is blocked by missing GNU DLL tooling; CI validates the MSVC build.
- M1 CI run 3 failed on `build.rs` using `expect`; fixed to propagate the typed build error.
- M1 CI rerun failed because Slint rejects fixed size plus minimum size; the window now uses fixed M1 dimensions.
- M1 CI rerun exposed Slint-generated code to workspace `unwrap` linting; Aurora source lints remain strict and the generated module lint is isolated.
- M1 CI run 5 passed on GitHub Actions.
- M1 artifact: `Aurora-M0-x64` contains `Aurora-M0.exe`, `Aurora.exe`, and `SHA256SUMS.txt`.
- M1 status: ready for your laptop approval.
- M2 implementation started: pure pause/crash logic and a headless host with atomic restore-record foundation.
- M2 CI run 8 passed. The package includes `Aurora.exe`, `Aurora-M0.exe`, `Aurora-Host.exe`, and SHA-256 checksums.
- M2 scope is foundation-only: real desktop attachment and hardware video playback are not yet implemented.
