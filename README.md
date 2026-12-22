# Gass Nyalip

A downhill car race on a coast road at sunset. Overtake the traffic, slide
through the bends and beat Nico to the bottom. It runs in the browser on WebGPU,
inside a Next.js app.

## Run it

You need Node.js 20.9 or later and a browser with WebGPU, such as a current
Chrome or Edge.

```bash
npm install
npm run build
npm start
```

Open http://localhost:3000. For development, use `npm run dev`.

The game builds its world when the page opens. On the laptop it was made on
(GeForce RTX 3050 Laptop) that takes about 15 seconds.

## Controls

| Key                   | What it does                                      |
| --------------------- | ------------------------------------------------- |
| Left, right (or A, D) | steer                                             |
| Up (or W)             | full throttle                                     |
| Space                 | slide: tap to tighten the line, hold to slow down |
| R                     | start over                                        |
| C                     | film a clip                                       |
| X                     | HDR on or off, on a screen that has it            |
| H                     | hide the texts                                    |
| T                     | speed test                                        |

On a phone, touch the left or right side to steer and the middle to slide. Let
go for full throttle.

## How it is put together

| Folder             | What is in it                                                                            |
| ------------------ | ---------------------------------------------------------------------------------------- |
| `src/app`          | the page, the texts over the picture, the styles                                         |
| `src/engine`       | the game: road, ride, traffic, rival, camera, sound, renderer and shaders                |
| `src/engine/build` | the code that makes every shape: car, drivers, cliffs, rocks, plants, poles, signs, land |
| `public/drive`     | textures, sky and sounds, with their sources in `credits.json`                           |
| `tests`            | `npm test`                                                                               |

No model files are used. The shapes are computed in Web Workers each time the
page loads. The motor sound is computed too; the other sounds are recordings.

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
