# Gass Nyalip

Race Supri or up to two friends west along **Jalur Lintas Selatan Tulungono**, East Java.
The 5.2 km course goes from Dlodo past Tebing Sine and Kalibatur to Sine.
On the first solo race, watch for falling rocks near the 4.2 km mark. They fall
from one bank at a time, leaving the opposite lane open. The side can change
when you retry. Supri adapts his target time to your best finish on later races.
It's 17.17 WIB on 23 December after a shower. Traffic keeps left, all three cars are
right-hand drive and wet reflections leave tyre grip unchanged. Tyres kick up a low mist over wet
asphalt, throw drops at the wet verge and send grit flying on the shoulder.
The effect follows each rear wheel, including traffic and the other racers.
A rock landing in water splashes, and a hard scrape on asphalt can throw
a few sparks.

The [road data](engine/src/jls_data.rs) lists the map and elevation sources.

The game engine is written in Rust, compiled to WebAssembly and draws with
WebGPU or WebGL 2. The page around it is a Next.js app. The in-game text is in Indonesian.

## Run it

You need Node.js 20.9 or later and a browser with WebGPU or WebGL 2.

```bash
npm install
npm run build
npm start
```

Open http://localhost:3000. For development, use `npm run dev`.
Both commands include the [multiplayer room server](#multiplayer).

The game tries WebGPU first. If the browser cannot provide an adapter, device
or canvas context, it loads WebGL 2 automatically. Open
http://localhost:3000/?renderer=webgl to test WebGL 2 on a WebGPU device.
In the browser console, `GAME.info.renderer` reports `webgpu` or `webgl2`.

Both paths use the same Rust engine, assets, render passes and quality settings.
`npm run dev` and `npm run build` translate the assembled WGSL shaders to GLSL ES
with Naga (`scripts/shader.mjs`), and the WebGL 2 adapter in `src/engine/webgl`
loads the result. On devices without floating-point
render targets, WebGL uses 8-bit targets with less precision. HDR display
output requires WebGPU.

When the connection to the graphics card is lost, the game builds everything on
the card again and the ride waits where it was. Open `?diagnosa=1` on a device
that draws something wrong: it names the graphics card and what the broken dots
in the picture belong to, with a button to copy the notes.

To compare frame rates, run the in-game speed test with **T** on the same
device at the same window size. Use `?mutu=penuh` and
`?mutu=penuh&renderer=webgl` to select the full preset for both runs.

You don't need Rust for this: the compiled engine is in the repository under
`src/engine/pkg`. That is also why Vercel can build the project as it is, with
the default settings for Next.js.

The game builds the world in workers when the page opens. First load time depends
on the device: the red bar shows how much is done. The finished world, about
250 MB, stays on the visitor's device (in the browser's private file storage), so
the next visit skips that work. A device without room for it builds the world
again each time. `next.config.ts` numbers the engine and the assets by their
content, and a new number replaces what is stored. `npm run dev` stores nothing.
Start a solo race with **Gas**, Enter or any driving key.

The graphics card packs the textures itself while the game loads: BC7 on
computers with WebGPU, ASTC on phones with WebGPU or WebGL 2. That takes a quarter
of the memory, so phones that read ASTC get the full textures. Everything else
gets plain ones, at half the size on phones. `?bc=0` and `?astc=0` turn the
packing off.

During a ride the resolution follows the graphics card: when the picture comes
too late it gets a little smaller, and larger again once there is time to spare.
The keys 1 to 5 fix it, and Q hands it back to the game. `?scale=` in the address
fixes it as well. Things that a hill hides completely are not drawn. `?halang=0`
draws them all, to compare.

## Multiplayer

Choose **Multiplayer → Buat ruang** and share the six-character code with
one or two friends. They open **Multiplayer**, enter the code and choose
**Gabung**. The host can choose **Mulai balapan** when everyone has loaded.
Each driver gets the first free car, in order of arrival.

1. White MPV
2. Red hatchback
3. Blue compact sedan

Each room has its own traffic, collisions, countdown and standings. The server
runs the same WebAssembly physics as the browsers. It accepts steering and pedal
inputs and sets the race clock, order and finish times. A crash puts the driver
back on the road after three seconds. Apart from the [limit on Vercel](#running-the-room-server),
there is no race time limit before the first finish. After that, the others get up to 45 seconds. Use **Main lagi** to reopen
the room. **Keluar** leaves the room. If the host leaves, the next driver takes
over. A race with only one remaining driver returns to the lobby.

When you create or join a room, the browser automatically tries to connect
to other drivers over WebRTC. This can expose your public IP address to
other drivers in the room and to Cloudflare's STUN service. The data channel
carries control inputs and ping probes. It does not request camera or
microphone access.

**Ping** shows one round-trip time in the lobby and during the race.
When all opponents have faster direct links, it shows the slowest of those
links. Otherwise it shows the room server round trip, including the Vercel
gateway. The browser probes once per second. WebSocket stays active for
all drivers. If direct packets stop arriving, the browser goes back to
server inputs after 180 ms of simulation time.

The browser uses the median of the last three server samples to predict up to 600 ms
of travel time. It starts the local clock during the final countdown so a
control applied at the start can reach the server on its first tick. The
camera, dashboard and engine sound follow local input. If a server frame
differs, the browser replays pending inputs in batches of up to five ticks
per draw. The room server still decides results.

Physics steps 60 times a second. Between two steps the picture moves on by the
fraction that has passed, so it stays even on 144 Hz screens. When the server
corrects another driver, their car glides to the right place instead of
jumping. The picture keeps moving for about half a second when packets are
late, and pauses after that.

Traffic stays on the road until the last driver still racing has passed it.

### Running the room server

Both `npm run dev` and `npm start` serve the page and WebSockets at `/race`.
For local testing, open the same game URL in two or three tabs. To play on
separate devices, point them all to the same server. Forward WebSocket
upgrades at `/race` if using a reverse proxy.

On Vercel, leave `NEXT_PUBLIC_RACE_URL` unset and deploy the Next.js project.
`vercel.json` enables Fluid compute and routes `/race` to the
[WebSocket gateway](src/app/api/race/route.ts). The gateway uses the room
code as a strict affinity key for [the room function](src/app/api/race/room/route.ts).
Players can reach different gateways and still share one race clock and simulation.
Both functions run in Singapore (`sin1`) for players in Indonesia. For another
audience, change both `regions` entries in `vercel.json` together so the
gateway and room server stay close to each other.

Keep Vercel's system environment variables and OIDC enabled. The gateway
uses the production domain or the preview deployment URL for the authenticated
WebSocket to the room function. Protected previews need a Protection Bypass
for Automation secret. This uses Vercel's experimental function affinity API.
To check a deployment, create a room in one browser, join from another and
start a race. Both players should see the same countdown and standings.

Run `node scripts/test-direct.mjs` with Chromium available as `chromium`
or via the `CHROME` environment variable. This local transport test adds
125 ms each way over WebSocket and 12 ms each way over WebRTC. It drops
the first direct packet for three of twelve control changes and checks
that controls still arrive after closing WebRTC. Use `--fallback` to
test WebSocket recovery alone on systems that block direct UDP.
The timing samples measure input delivery, excluding rendering.

WebSocket connections can expire even when the game is active. The browser
opens a replacement connection and keeps the old one until the replacement
takes over. Away from Vercel it does so after 210, 225 or 240 seconds, depending
on its seat. When a connection drops, the room holds the seat for 60 seconds. A
page that is reloaded within 45 seconds gets its seat back, also during a race.

On Vercel's Hobby plan a function runs for 300 seconds at most. A room instance
also stops answering new connections 300 seconds after it started, while its
open connections live on. This was measured on the live site in December 2026 and
is not in Vercel's documentation. The rooms therefore work around it:

- Every race runs in an instance of its own, under the room code and a suffix, so
  that a lost connection can return during the first 300 seconds.
- The room asks browsers to renew their connection from second 225 on.
- A lobby that gets older than 308 seconds starts over in a new instance.
  The browsers bring the seats along, and players keep the same code.
- A race that comes close to the end of its instance gets the usual 45-second
  countdown, and ends with the standings after 510 seconds at the latest.
- If Vercel loses an instance during a race, everybody returns to the lobby.

The limits are in `vercelLease` in [server/rooms.mjs](server/rooms.mjs). Change
them there if the plan or Vercel's behavior changes.

After an unexpected disconnect the room holds the seat for 15 seconds.
The same tab can reconnect using a private token and catch up from the
room's last 20 seconds of input frames. Leaving explicitly releases the
seat immediately. Refreshing the page loses the token. Rooms live in
memory, so recovery still depends on the room instance surviving.

For a standalone server, run
`npm run rooms -- --port 3100` on one long-lived Node.js host. Set
`NEXT_PUBLIC_RACE_URL=wss://your-room-host.example/race` **before building**
the frontend. Deploy both services from the same revision and restart the
server after recompiling the engine.

## Controls

| Key                   | What it does                                      |
| --------------------- | ------------------------------------------------- |
| Left, right (or A, D) | steer                                             |
| Up (or W)             | throttle                                          |
| Down (or S)           | brake, and reverse once the car stands            |
| Space                 | handbrake                                         |
| M                     | sound on or off                                   |
| V                     | open or close **Canda**, then choose 1–7          |
| H                     | sound the horn                                    |
| C (hold)              | look behind the car until released                |
| P or Esc              | pause                                             |
| R                     | film a clip                                       |
| Q                     | switch between sharper graphics and smoother play |
| X                     | HDR on or off with WebGPU and an HDR screen       |
| K                     | hide the texts                                    |
| T                     | speed test                                        |

Tap the waveform on the right or press **V** during a race to open **Canda**.
Tap a line or press its number (1–7). The list closes on selection, on
Escape or after four seconds of inactivity. The number keys keep their
usual function when the list is closed.

All three cars share Minggir, Ngakak, Gak Respect, Nyocot, Pujian,
Takutnye and Hihuu. Tap the horn or press **H** to honk even while a reaction plays.
In multiplayer, the room broadcasts the preset ID and the sender’s car.
Each driver has separate cooldowns for reactions and the horn. All three
drivers can speak and honk at once, even using the same clip. The bars on
your buttons show your own time left. Coloured names identify the drivers
in multiplayer. In solo play, captions appear when muted. Both sounds use
the game mixer and play in recorded clips.

Hold the mirror button or **C** to see the front of your car and the road
behind it. Release to return to the chase camera. The view is local to each
driver and steering stays the same.

In solo play, press **R** to start a clip from your current position and
press **R** again to stop. Use **Ulang** in the pause menu to restart.
Pause, recording and the speed test are available in solo play only.

A gamepad works too, with the stick, right trigger for the throttle, left trigger for the
brake, A for the handbrake. On a phone the left thumb steers and the right thumb
brakes or pulls the handbrake. The car accelerates by itself.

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
need Rust. `npm run test:gpu` checks the picture on your graphics card in
Chrome, while `npm run start -- -p 3100` serves the build. Before a pull request, also run `npm run lint`, and `cargo fmt` in
`engine` if you changed the engine.

## How it is put together

| Folder                       | What is in it                                                                                           |
| ---------------------------- | ------------------------------------------------------------------------------------------------------- |
| `src/app`                    | the page, the texts over the picture, the styles                                                        |
| `src/engine`                 | `start.ts` loads the compiled engine, `worker.ts` runs it in a worker, `pkg` is the compiled engine     |
| `engine/src`                 | the game: road, ride, traffic, rival, camera, sound, on-screen numbers (`papan.rs`), clips and renderer |
| `engine/src/build`           | the code that makes most shapes: traffic, cliffs, rocks, plants, poles, signs, land                     |
| `engine/src/shader`          | the WGSL shaders                                                                                        |
| `engine/src/tes`             | the tests of the ride and the shapes                                                                    |
| `scripts/engine.mjs`         | compiles the engine when its sources have changed                                                       |
| `scripts/shader.mjs`         | translates the shaders for WebGL 2 when the compiled engine has changed                                 |
| `scripts/uji-gpu.mjs`        | the checks that need a graphics card                                                                    |
| `scripts/mobil`              | the models of the three racing cars, as Blender scripts                                                |
| `scripts/orang`              | the two drivers, as Blender scripts                                                                     |
| `scripts/suara`              | the script that makes the engine and environmental sounds                                              |
| `scripts/merek`              | the script that draws the logo                                                                          |
| `public/drive`               | textures, sky, vehicle and environmental sounds, and the asset list in `credits.json`                   |
| `public/soundboard`          | seven driver reactions for keys 1–7                                                                    |
| `public/muat`, `public/ikon` | the loading pictures, the app icons                                                                     |
| `brand`                      | the logo (`logo`) and pictures for social media (`sosial`)                                              |
| `docs/brand.md`              | colours, voice and rules for the logo, in Indonesian                                                    |
| `tests`                      | the tests of what is shipped: compiled engine and assets                                                |

### The cars

The three cars come from `public/drive/mobil.bin`. The blue sedan is an original
unbadged model based on the first-generation Honda Brio Amaze. Its reference
dimensions are 3,990 × 1,680 × 1,505 mm with a 2,405 mm wheelbase. It shares the
hatchback’s driver rig and front doors, with its own roofline, fixed rear glass,
boot, tail lamps, grille and five-spoke wheels.

After changing a model, rebuild the binary and render the lobby previews
with Blender.

```
blender -b --factory-startup -P scripts/mobil/kemas.py
for car in mpv hatch sedan; do
  blender -b --factory-startup -P scripts/mobil/buat.py -- "$car" "public/muat/$car" grid
done
```

The [coastal traffic models](engine/src/build/kendaraan/pesisir.rs) include a
two-tone, three-row family MPV with a 2.65 m wheelbase and a cab-over pickup
carrying insulated fish boxes near the Sine fish auction. These use the same
meshes in traffic and when parked. Keep their axle positions and collision
dimensions in [armada.rs](engine/src/armada.rs) in sync when changing their shape.

All other shapes are computed in Web Workers, once for every version of the game.

### The drivers

`public/drive/orang.bin` and the four `orang_*.webp` hold both drivers. To make
them again you need the [MPFB](https://extensions.blender.org/add-ons/mpfb/)
add-on (2.0.18 was used) in Blender and the CC0 system assets of
[MakeHuman](https://static.makehumancommunity.org), unpacked somewhere. Make
`mobil.bin` first, because the drivers are seated in the cars:

```
ASET_MAKEHUMAN=<folder of the assets> blender -b -P scripts/orang/kemas.py
```

### The sounds

The seven driver reactions in `public/soundboard/` and the horn in `public/drive/`
come from uploaded MP3s. Nyocot lasts six seconds.
The game downloads and decodes all 65 sounds during loading. It checks the
size of each driver clip before decoding and retries incomplete downloads.
When replacing a clip, update its byte count in `public/drive/credits.json`
and `engine/src/suara/rekaman.rs`, then check its caption and cooldown in
`src/engine/reactions.mjs`. The game uses no speech service or microphone.

`scripts/suara/olah.py` makes the 57 vehicle and environmental sounds. It
needs numpy, ffmpeg and a folder with these CC0 recordings from
[Freesound](https://freesound.org), each
as `<number>.mp3` (the preview files were used):

| Recordings                             | By             | Used for                              |
| -------------------------------------- | -------------- | ------------------------------------- |
| 183654                                 | dezoris        | both engines under load               |
| 522221                                 | Nox_Sound      | an engine idling and let go           |
| 697835                                 | conicity       | a gear that goes in                   |
| 401556, 401557                         | GiocoSound     | a truck, an engine that stops         |
| 516621                                 | chromakei      | motorbikes                            |
| 371450                                 | redafs         | the telolet horn of trucks            |
| 693388                                 | derjuli        | the surf                              |
| 749659                                 | gnfritz        | cicadas                               |
| 335482                                 | AugustSandberg | the drumming of the body              |
| 71738, 71741                           | audible-edge   | tyres that slide                      |
| 737192                                 | Sadiquecat     | somebody else who brakes hard         |
| 637162, 453499                         | kyles          | gravel and stones, a window           |
| 385939                                 | Pól            | metal that is dragged                 |
| 237375                                 | squareal       | a crash                               |
| 592388, 641048                         | magnuswaker    | a crash and glass, a part that breaks |
| 332056                                 | qubodup        | a crash                               |
| 321482                                 | dslrguide      | sheet metal                           |
| 726486                                 | JoMungus       | sheet metal                           |
| 340539                                 | mickyman5000   | heavy thuds                           |

```
python scripts/suara/olah.py <folder of the recordings> public/drive
```

The engine recordings are cut into working cycles, brought to one speed and laid
in rings, so that `engine/src/suara/mesin.rs` can cross-fade them in step: by
engine speed, and by how far the throttle is open. The script computes the rest
from noise and sines: tyre hiss, wind, joints in the road, cones, wings and the
horns of cars and motorbikes. Nothing is synthesised while the game runs.

### The logo

`python scripts/merek/logo.py` writes the SVG files in `brand/logo` and the
shapes the page uses (`src/app/logo-jalur.ts`). It needs only Python. After a
change, copy `brand/logo/ikon-kecil.svg` to `src/app/icon.svg` and render these
again from the SVG files: `brand/logo/png`, `public/ikon`, `brand/sosial`,
`src/app/favicon.ico`, `apple-icon.png` and `opengraph-image.jpg`.

## Where it comes from

The engine is adapted from the game "Low Sun (Copy)": its WebGPU renderer,
shaders, road, camera, on-screen numbers and the way a body falls in a crash.
The driving, the cars and all other shapes were made for this
project.

[LICENSE.md](LICENSE.md) says what you may do with each part. Clips and
screenshots are free to post; the code is not open source.

**Check these licences before reusing the code or files**

1. **The licence of the original game.** The copy this was made from contains no
   licence file, and no public page about the game that was read on 24 December
   2026 states one. Reuse is only allowed if its author permits it.
2. **15 files without a recorded source.** These are the leaf pictures, the sky
   and the sea waves. They came with the original game, which does not say where
   they are from.
3. **Driver reactions and player horn.** The eight uploaded recordings came
   without information about their creators or licences.

The three cars were modelled for this project. The bodies, hair and clothes of the
drivers come from MakeHuman and the environmental recordings from Freesound,
all CC0.
The ground, rock, road and bark textures come from
[Poly Haven](https://polyhaven.com) and are CC0 as well.
`public/drive/credits.json` lists every file with its source.
