"use client";

import { useEffect, useRef } from "react";

// The picture and everything on top of it. The engine (src/engine) finds the
// elements by their ids and writes the numbers itself, sixty times a second,
// so nothing here ever renders a second time.
export function Game() {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = canvas.current;
    if (c) void import("../engine/main.js").then((engine) => engine.start(c));
  }, []);

  return (
    <main>
      <canvas
        id="c"
        ref={canvas}
        aria-label="Gass Nyalip, a downhill car race on a coast road at sunset"
      />
      <div id="veil" />
      <div id="speed" className="hud">
        <span id="kmh">0</span>
        <small>km/h</small>
      </div>
      <div id="points" className="hud">
        <span id="x" />
        <span id="pts">0</span>
      </div>
      <div id="sl" className="hud">
        <span id="slm" />
      </div>
      <div id="map" className="hud" />
      <div id="clock" className="hud off">
        <b>0.0</b>
        <span />
      </div>
      {/* The letters stand here unseen from the start, or the first word of a race costs a frame while they are made. */}
      <div id="pop" className="hud" aria-live="polite">
        <b>Hold space, Sharp bend, +0123456789</b>
        <span>to slide through the bend, Close pass, Past Nico</span>
      </div>
      <div id="end" className="hud off">
        <b id="e_who" />
        <span id="e_by" />
        <div id="e_sums">
          <div>
            <b id="e_t" />
            <span id="e_t_" />
          </div>
          <div>
            <b id="e_a" />
            <span id="e_a_" />
          </div>
          <div>
            <b id="e_b" />
            <span id="e_b_" />
          </div>
        </div>
        <p id="e_go">
          <kbd>space</kbd>
          <span className="touch">tap: </span> <span id="e_do" />
        </p>
      </div>
      <div id="tip" className="hud off">
        <h1>Gass Nyalip</h1>
        <p>Beat Nico to the bottom</p>
        <p className="keys">
          <kbd>←</kbd> <kbd>→</kbd> steer &nbsp; hold <kbd>↑</kbd> for full
          throttle &nbsp; <kbd>space</kbd> slide: tap to tighten your line, hold
          to slow down
        </p>
        <p>
          <span className="touch">
            Touch the left or right side to steer, the middle to slide. Let go
            for full throttle.
          </span>
        </p>
        <p className="more">
          <kbd>R</kbd> start over &nbsp; <kbd>C</kbd> film a clip &nbsp;{" "}
          <span id="hx" hidden>
            <kbd>X</kbd> HDR &nbsp;{" "}
          </span>
          <kbd>H</kbd> hide this
        </p>
      </div>
      <div id="card" hidden>
        <span id="cardt" />
        <button id="save">Save</button>
        <button id="shut">Close</button>
      </div>
      <div id="hold" hidden>
        <b>Paused</b>
        <span>any key goes on</span>
      </div>
      <pre id="fps" hidden />
      <div id="msg" role="status">
        Loading
      </div>
    </main>
  );
}
