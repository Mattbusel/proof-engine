# proof-engine | Seamless generative VJ loops in Rust

Render a seamless camera orbit around a Lorenz attractor for concert visuals and LED walls. Export frames without a GPU, window or audio device.

**Run `vj-loop` without Rust** · [Linux x64](https://github.com/Mattbusel/proof-engine/releases/download/vj-loop-v0.4.1/vj-loop-linux-x64) · [Windows x64, unsigned](https://github.com/Mattbusel/proof-engine/releases/download/vj-loop-v0.4.1/vj-loop-windows-x64.exe) · [SHA-256](https://github.com/Mattbusel/proof-engine/releases/download/vj-loop-v0.4.1/SHA256SUMS) · [Download the 1080p loop](https://github.com/Mattbusel/proof-engine/releases/download/vj-loop-v0.4.1/lorenz-1080p.mp4)

[Claude Code and Codex plugin](plugins/lorenz-vj-loop/) · [GitHub Actions workflow](#github-actions) · [Homebrew and Scoop](#prebuilt-cli)

**Try it locally** with stable Rust and Cargo from [the repository](https://github.com/Mattbusel/proof-engine). Run these commands from the repository root.

```sh
cargo run --release --no-default-features --example vj_loop -- orbit 960 120
ffmpeg -framerate 30 -i orbit/%04d.ppm -c:v libx264 -pix_fmt yuv420p orbit.mp4
```

**Sample result** — 120 frames at 960 by 540 produce a four-second orbit at 30 fps.

Choose a new directory, a width divisible by 32 from 160 to 3840 and 2 to 900 frames. Allow 199 MB for this example. The camera rotates over a fixed trace and omits the duplicate endpoint. FFmpeg encodes the preview. Transcode for your playback system.

Resolume sells ready-made clips. Render your own lengths and resolutions here, then mix the results in your live set.

[Request a custom loop pack](mailto:mattbusel@gmail.com?subject=Proof%20Engine%20custom%20loop%20pack)

[Watch the four-second render](https://github.com/Mattbusel/proof-engine/raw/main/docs/lorenz-loop.mp4)

## Play the Lorenz loop in OBS

Download the [1080p MP4 with sound](https://github.com/Mattbusel/math-sonify/releases/download/lorenz-session-v1.5.0/lorenz-session.mp4) or [WAV stem](https://github.com/Mattbusel/math-sonify/releases/download/lorenz-session-v1.5.0/lorenz.wav). The four-second clip contains one 120-frame orbit, with a short fade at each audio boundary. [Verify the files](https://github.com/Mattbusel/math-sonify/releases/tag/lorenz-session-v1.5.0).

1. Add a **Media Source** in OBS, select the MP4 as a local file and enable **Loop**.
2. For a live mix, mute the Media Source and play the WAV from your DAW. Leave the source unmuted to use the embedded audio alone.
3. To change the timing, fork [math-sonify](https://github.com/Mattbusel/math-sonify), open **Actions → Lorenz audiovisual session → Run workflow** and choose 4, 6 or 8 seconds. Download the resulting `lorenz-session` artifact.

[Proof Engine](https://github.com/marketplace/actions/lorenz-vj-loop-renderer) renders the camera orbit. [Math Sonify](https://github.com/Mattbusel/math-sonify) generates the audio from its own Lorenz simulation. The workflow matches their durations and checks frame count, resolution and audio level before export.

[Request a custom loop for a venue](mailto:mattbusel@gmail.com?subject=Lorenz%20venue%20loop)

## GitHub Actions

Generate a 16:9 H.264 video at 30 fps. A full orbit takes four seconds at 120 frames. Install FFmpeg with libx264 first. Width must be a multiple of 32 from 160 to 1920. Use 2 to 240 frames. Allow 1.5 GB free at the largest setting.

Save [the workflow](https://github.com/Mattbusel/proof-engine/blob/main/examples/vj-loop.yml) as `.github/workflows/vj-loop.yml` on your default branch. Select **Actions → Lorenz VJ Loop Renderer → Run workflow**. The action verifies the Linux x64 executable against a pinned SHA-256 before running it. Remove the upload step for sensitive reports. You can read the file in the same job with `${{ steps.check.outputs.report }}`.

```yaml
name: Lorenz VJ Loop Renderer
on: [workflow_dispatch]
permissions:
  contents: read
jobs:
  vj-loop:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803
        with:
          persist-credentials: false
      - run: |
          sudo apt-get update -qq
          sudo apt-get install -y --no-install-recommends ffmpeg
      - uses: Mattbusel/proof-engine@8b435a05e4482eb6a281a2c40a514b47c593fecf
        id: check
        with:
          width: '960'
          frames: '120'
      - name: Save MP4
        if: always() && steps.check.outputs.report != ''
        uses: actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02
        with:
          name: vj-loop
          path: ${{ steps.check.outputs.report }}
          retention-days: 3
```

## Prebuilt CLI

Render a 16:9 orbit into a new directory of numbered PPM frames. Start with the included 1080p four-second MP4 or generate a custom length. No GPU required.

Linux x86-64 with Homebrew and glibc 2.35 or later

```sh
brew install mattbusel/tap/vj-loop
vj-loop orbit 960 120
ffmpeg -framerate 30 -i orbit/%04d.ppm -c:v libx264 -pix_fmt yuv420p orbit.mp4
```

Windows x64 with Scoop

```powershell
scoop bucket add mattbusel https://github.com/Mattbusel/scoop-bucket
scoop install mattbusel/vj-loop
```

Choose an output folder that does not exist yet. For a direct download, verify [the checksum](https://github.com/Mattbusel/proof-engine/releases/download/vj-loop-v0.4.1/SHA256SUMS) before running the binary. On Linux, run `chmod +x vj-loop-linux-x64` and use `./vj-loop-linux-x64` in place of `vj-loop`.

[Request custom visuals for a venue](mailto:mattbusel@gmail.com?subject=Proof%20Engine%20venue%20loop)

## Library and installation

English | [简体中文](README.zh-CN.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

[![crates.io](https://img.shields.io/crates/v/proof-engine.svg)](https://crates.io/crates/proof-engine) [![CI](https://github.com/Mattbusel/proof-engine/actions/workflows/ci.yml/badge.svg)](https://github.com/Mattbusel/proof-engine/actions/workflows/ci.yml)

**Most engines fake physics. *This one is made of it.*** Proof Engine moves every point by an equation, Lorenz and six other strange attractors, and draws it with HDR glow in real time: 40,000 points in 1.21 ms per frame on one CPU core. It ships 21 demos, records any of them to a GIF, and already runs a game on Steam.

| **1.21 ms** | **21** | **Steam** | **33** |
|---|---|---|---|
| [per frame for 40,000 Lorenz points on one core](https://github.com/Mattbusel/proof-engine) | [demos, from galaxies to attractors](https://github.com/Mattbusel/proof-engine/blob/main/docs/DEMOS.md) | [it runs O'BLOCK, free on Steam](https://store.steampowered.com/app/5357680/) | [GitHub stars](https://github.com/Mattbusel/proof-engine/stargazers) |

```sh
cargo add proof-engine
```

No Rust? [Download the Windows demo](https://gitlab.com/mattbusel/proof-engine/-/releases/permalink/latest/downloads/proof-lorenz.exe) · [Play O'BLOCK on Steam](https://store.steampowered.com/app/5357680/)

**Already done.**

- **It runs a game on Steam.** [O'BLOCK](https://store.steampowered.com/app/5357680/) runs on Proof Engine, free to play.
- **40,000 chaotic points in a millisecond.** 1.21 ms per frame for the Lorenz demo on a single core.
- **21 demos.** Lorenz and six other attractors, a 3,000-glyph spiral galaxy with a hot core, and more.
- **Every demo is shareable.** A built-in recorder turns any scene into a GIF.

**Where this goes.**

- **Math you can play.** Games whose rules are differential equations, not scripted animations.
- **Live visual proofs.** Built so a classroom can watch chaos emerge from three lines of mathematics.
- **A generative art instrument.** Equations as brushes, at frame rate.

Project site: https://mattbusel.github.io/proof-engine/

## Quick look

<img src="assets/gifs/galaxy.gif" width="100%" alt="The galaxy demo: about 3,000 glyphs on four spiral arms with a hot core.">

## Install

```bash
cargo add proof-engine
```

No Rust? [Download for Windows (.exe)](https://gitlab.com/mattbusel/proof-engine/-/releases/permalink/latest/downloads/proof-lorenz.exe).

## Use

```bash
cargo run --release --example lorenz
```

[Site](https://proof-engine-rs.vercel.app/) · [docs.rs](https://docs.rs/proof-engine) · [Demos](docs/DEMOS.md) · [Install notes](docs/INSTALL.md)

License: MIT, see [LICENSE](LICENSE).

More: [docs/DETAILS.md](docs/DETAILS.md)