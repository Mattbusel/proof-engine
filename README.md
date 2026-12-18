# proof-engine | Seamless generative VJ loops in Rust

Render a seamless camera orbit around a Lorenz attractor for concert visuals and LED walls. Export frames without a GPU, window or audio device.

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