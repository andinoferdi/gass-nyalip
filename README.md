# Gass Nyalip

Race Supri west along **Jalur Lintas Selatan Tulungono**, East Java.
The 5.2 km course goes from Dlodo past Tebing Sine and Kalibatur to Sine.
On the first race, watch for falling rocks near the 4.2 km mark. They fall
from one bank at a time, leaving the opposite lane open. The side can change
when you retry. Supri adapts his target time to your best finish on later races.
It's 17.10 WIB after a shower. Traffic keeps left, both hatchbacks are
right-hand drive and wet reflections leave tyre grip unchanged.

The [road data](engine/src/jls_data.rs) lists the map and elevation sources.
The physics test uses the recorded road's
original curvature and gradients so it can still compare every sampled state.

The game engine is written in Rust, compiled to WebAssembly and draws with
WebGPU. The page around it is a Next.js app. The in-game text is in Indonesian.

## Run it

You need Node.js 20.9 or later and a browser with WebGPU, such as a current
Chrome or Edge.

```bash
npm install
npm run build
npm start
```

Open http://localhost:3000. For development, use `npm run dev`.

You don't need Rust for this: the compiled engine is in the repository under
`src/engine/pkg`. That is also why Vercel can build the project as it is, with
the default settings for Next.js.

The game builds the world in workers when the page opens. First load time depends on the device.

## Controls

| Key                   | What it does                                      |
| --------------------- | ------------------------------------------------- |
| Left, right (or A, D) | steer                                             |
| Up (or W)             | full throttle                                     |
| Space                 | slide: tap to tighten the line, hold to slow down |
| R                     | start over                                        |
| C                     | film a clip                                       |
| Q                     | switch between sharper graphics and smoother play |
| X                     | HDR on or off, on a screen that has it            |
| H                     | hide the texts                                    |
| T                     | speed test                                        |

On a phone, touch the left or right side to steer and the middle to slide. Let
go for full throttle.

## Change the engine

You need [Rust](https://rustup.rs), its WebAssembly target and the
`wasm-bindgen` tool in the version that `engine/Cargo.lock` names:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.127 --locked
```

`npm run dev` and `npm run build` compare the sources in `engine` with the
compiled files and compile again when they differ. While `npm run dev` is
running, use `npm run engine` in a second terminal. Commit `src/engine/pkg`
together with your change. A machine without Rust stops the build when the two
don't match, so an outdated engine is never published.

`npm test` checks the compiled engine and runs the engine's own tests, which
need Rust.

## How it is put together

| Folder               | What is in it                                                                                       |
| -------------------- | --------------------------------------------------------------------------------------------------- |
| `src/app`            | the page, the texts over the picture, the styles                                                    |
| `src/engine`         | `start.ts` loads the compiled engine, `worker.ts` runs it in a worker, `pkg` is the compiled engine |
| `engine/src`         | the game: road, ride, traffic, rival, camera, sound, on-screen numbers, clips and renderer          |
| `engine/src/build`   | the code that makes every shape: car, drivers, cliffs, rocks, plants, poles, signs, land            |
| `engine/src/shader`  | the WGSL shaders                                                                                    |
| `engine/src/tes`     | the tests of the ride and the shapes                                                                |
| `scripts/engine.mjs` | compiles the engine when its sources have changed                                                   |
| `public/drive`       | textures, sky and sounds, with their sources in `credits.json`                                      |
| `tests`              | the tests of what is shipped: compiled engine and assets                                            |

No model files are used. The shapes are computed in Web Workers each time the
page loads. The motor, insects, birdsong, scooter, fishing boat, rolling stones and distant conversation are
synthesized with Web Audio. Other sounds, including the surf and gulls,
use the recordings under `public/drive`.

## Where it comes from

The engine is adapted from the game "Low Sun (Copy)": its WebGPU renderer,
shaders, road, ride physics, camera, on-screen numbers and sound mix. The car,
the drivers and all other shapes were made for this project.

**Two things are not settled yet. Check both before you reuse this code or its
files:**

1. **The licence of the original game.** The copy this was made from contains no
   licence file. Reuse is only allowed if its author permits it.
2. **65 files without a recorded source.** These are the 50 sound recordings,
   the leaf pictures, the sky and the sea waves. They came with the original
   game, which does not say where they are from.

The other 28 files are the ground, rock, road and bark textures. They come from
[Poly Haven](https://polyhaven.com) and are CC0. `public/drive/credits.json`
lists every file with its source.
