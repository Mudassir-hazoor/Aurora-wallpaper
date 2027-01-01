# M0 Plan

## Goals

1. Confirm reference behavior and local hardware.
2. Establish a Windows GitHub Actions release pipeline.
3. Deliver and verify the first small `Aurora-M0.exe`.
4. Define a repeatable benchmark for future parity comparison.

## Reference findings

- Lite Wallpaper is a native Rust/Direct3D 11/Media Foundation application.
- It uses a headless runtime, separate UI process, static CRT, and hardware decode.
- The reference's verified local version is 4.0.5 on this laptop.
- The reference documentation reports 4.1.5 as the newer upstream release.
- The reference's published limitations do not include free or weathered HDR parity beyond two SDR displays.

## Disagreements and risks

- A 54-widget claim cannot be imported or copied; widgets must be recreated and licensed independently.
- Win+L live-video injection is a high-risk security boundary and is not an M0 goal.
- Explorer/taskbar shell injection may become unstable after Windows updates; it must be gated and reversible.
- The 400-line source limit conflicts with some Windows modules and will require tight crate boundaries.
- Large fonts and cursor packs must remain optional or out of the release package.

## Approval gate

M0 is complete only when CI builds the executable and you run it on the laptop.

## M0 result

- CI: green on GitHub Actions run 1.
- Artifact: `Aurora-M0-x64`.
- Local smoke executable: PASSED in the Windows desktop session.
- Laptop checklist: awaiting your run of the downloaded executable.
