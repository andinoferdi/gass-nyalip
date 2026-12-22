# Gass Nyalip · Sunset Pass

[Open the game](http://localhost:3000/) · [Asset manifest](../public/pass/credits.json) · [Three.js license](../src/game/vendor/THREE-LICENSE.txt)

## Playing

Run `npm run dev` in this workspace if the existing server is no longer running. The game needs WebGL 2. All art and renderer modules load locally. Press W or ↑ to start accelerating. Use A/D or ←/→ to pass, S or ↓ to brake and Space to slide. A quick tap tightens the turn. Holding Space burns off more speed. C switches between the low chase, high chase and front views. Escape pauses, M toggles sound and R restarts. Touch devices have on-screen controls.

The race ends after 2.4 km or a crash. Beat the gold car for first place. Pass slower vehicles for points. A gap under 4.5 seconds keeps a chain going up to ×3. Passing is easiest after an oncoming car clears. Let off the throttle before turning sharply.

## What was built

- `src/app` holds the Next.js client boundary, controls, loading state and results. The canvas mounts dynamically and stops drawing while paused.
- `src/game/race.mjs` advances a deterministic simulation at 120 Hz. The reference in the supplied folder is a longboarding game. This is an original car adaptation. It uses downhill pull, steering inertia, speed-squared turn demand and drag, 9/6.4/3.2 m/s² grip bands, a 15 m/s² slide limit and a 0.24 s tap threshold with a 0.4 s slide. Car dimensions, engine thrust, route, traffic, score and collision response differ. Impacts spin and decelerate the car. There is no free-body rider ragdoll.
- `src/game/landscape.mjs` builds the course in 64 m sections with scanned ground surfaces, worn paint, instanced plants and rocks, layered mountain geometry, poles and wires. The sunset is a photographic panorama with shader-adjusted exposure, hue, haze and sun. The road, rocks and vegetation use original geometry. The shrubs are crossed leaf textures, which are visible from some angles.
- `src/game/models.mjs` loads the car and human head, adjusts wheel alignment, and adds the plate, lights, driver clothing and car details. `scripts/prepare-models.py` uses Blender 5.3 to clean and pack geometry. Its inputs are the two original GLBs listed in the manifest, named CarConcept.glb and head.glb in .next before building. The shipped meshes require no Blender installation. The car has 151,223 triangles, its traffic version 17,775 and the driver scan 3,399. Other cars share the same silhouette. The visible driver is a scan plus modeled clothing and arms, with limited movement.
- `src/game/render.mjs` uses Three.js r180 WebGL2, a sky-derived reflection map, directional shadows, a half-float render target, ACES output and peripheral speed blur. `src/game/game.mjs` owns input, the simulation clock, HUD, adaptive resolution and Web Audio. The sound is synthesized.
- The available client example in the portfolio used a dynamically loaded canvas, capped pixel ratio and suspension while inactive. This game uses those patterns with the local Three.js runtime. No packages were installed.

## Evidence

Node 26.13.0 and Next.js 16.5.3 on Windows. The source tree was a starter over pre-existing deletions. Those deletions were left in place. No commits, external deployments or installs were made.

- `node --test tests/*.test.mjs` covers acceleration and braking, opposite steering, tap versus release, both shoulders, oncoming contact, scoring, finish lock and a full race. Six tests passed. The winning test uses only digital inputs, reconsidered every tenth of a second.
- `node scripts/asset-sources.mjs` cross-checks the manifest against the directory. All 17 asset files account for 11,563,455 bytes, excluding the manifest. The five Poly Haven materials have color and OpenGL normal maps. The original sources, attribution, licenses, changes and locally authored items are in the manifest.
- `npm run lint` and `npm run build` check lint, route generation and types. `scripts/drive-check.mjs` uses Playwright from the existing host runtime. Set PLAYWRIGHT_PATH to the existing Playwright module and PASS_URL to the game URL. With STATIC_PASS=1 and the default URL it serves the compiled route, chunks and assets directly to isolated Chrome. The release test records screenshots and JSON. The replay test supplies keyboard events and advances the frame clock by 100 ms at a time. Replay intervals measure the scripted clock, not frame rate.
- [Live dev checks](live/evidence.json) ran at localhost port 3000. The earlier 127.0.0.1 dev-origin HMR connection was blocked. The configured hostname worked without changing origin rules. The small-screen checks emulate a viewport and touch. They do not establish performance on a physical phone. Audio playback quality and Safari were not tested.

## Captures and measurements

[Initial chase view](first/desktop.jpg) · [Final chase view](typography/desktop.jpg) · [360 px](typography/phone.jpg) · [768 px](typography/tablet.jpg) · [Front view](typography/front.jpg) · [Touch](touch-final/touch-play.jpg) · [Pause](typography/pause.jpg) · [Crash](typography/crash.jpg)

The [typography check](typography/evidence.json) covers the final title and HUD on Windows. The title uses Impact and the HUD uses Bahnschrift with system fallbacks. Earlier replay and touch captures precede that CSS change.

The production replay recorded [the first pass](replay-final/drive-74.jpg), [129 km/h](replay-final/drive-320.jpg), [a combo](replay-final/drive-510.jpg), [the approach](replay-final/drive-894.jpg) and [a win](replay-final/drive-912.jpg). The HUD showed 1:31.1, 12 passes and 3,627 points. The controller supplied 912 samples of steering, gas and brake. This checks completion. It does not measure real-time performance.

The Intel UHD Graphics 0xA78B test used Chrome headless on D3D11, 1440 × 900. Initial to final chase geometry fell from 1,370,720 to 768,776 submitted triangles, including shadow and post passes. Draw calls fell from 216 to 206. [The 120-frame drive](timing/timing.json) averaged 33.85 ms with a 34.6 ms median and 62.8 ms 95th percentile. Adaptive resolution ended at 922 px internal width. The 16.7 ms target was missed. A [smaller shadow map and fewer casters](timing-shadow/timing.json) averaged 38.07 ms and left a hole in the car shadow, so that experiment was reverted.

### Visual review

Subjective estimates from fixed views on a 0–10 scale. Water is absent. These scores measure the screenshots, not agreement with the reference's physics or visual identity.

| Shot | Sky and light | Materials | Geometry and vegetation | Freedom from artifacts | Photo impression |
| --- | --- | --- | --- | --- | --- |
| Low chase | 5 → 7 | 5 → 7 | 4 → 6 | 4 → 7 | 4 → 6 |
| High chase | 4 → 7 | 5 → 6 | 4 → 6 | 4 → 7 | 4 → 6 |
| Front | 3 → 6 | 5 → 6 | 4 → 5 | 2 → 6 | 3 → 5 |

The camera pass replaced a stretched horizon, exposed the cloud layer and reduced the squared-off edges on plant textures. The layered ridges still look synthetic, and vegetation, car variety and the driver are less natural than a photograph. The game scorecard estimates are art direction 2.5, player 2.5, traffic 2, overtaking feedback 2, environment 2.5, materials 2.5, lighting 2.5, motion 2, HUD 2.5 and performance evidence 2.5. The visual goal of an indistinguishable match is not met.
