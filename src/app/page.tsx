"use client";

import { useEffect, useRef } from "react";

const icons = {
  pause: <path d="M8 5v14M16 5v14" strokeWidth="3.5" />,
  camera: <><path d="M3 8h4l2-3h6l2 3h4v12H3z" /><circle cx="12" cy="13" r="3.4" /></>,
  sound: <><path d="M3 9h4l5-4v14l-5-4H3z" /><path className="waves" d="M16 8q4 4 0 8m3-11q7 7 0 14" /><path className="muted" d="m16 9 6 6m0-6-6 6" /></>,
  retry: <path d="M4 11a8 8 0 1 1 2 7M4 4v7h7" />,
  left: <path d="m15 5-7 7 7 7" />,
  right: <path d="m9 5 7 7-7 7" />,
  gas: <path d="M12 21V4m-7 7 7-7 7 7" />,
};

function Icon({name}: {name: keyof typeof icons}) {
  return <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>{icons[name]}</svg>;
}

export default function Home() {
  const root = useRef<HTMLElement>(null);
  useEffect(() => {
    let closed = false;
    let cleanup: (() => void) | undefined;
    const el = root.current!;
    import("../game/game.mjs").then(async ({ mount }) => {
      if (closed) return;
      cleanup = await mount(el);
      if (closed) cleanup();
    }).catch(error => {
      if (closed) return;
      console.error(error);
      el.dataset.mode = "error";
      el.querySelector("#load")!.textContent = "Couldn’t load the pass. Enable WebGL 2 and reload.";
    });
    return () => { closed = true; cleanup?.(); };
  }, []);

  return (
    <main ref={root} data-mode="loading" id="game">
      <canvas id="world" aria-label="Gass Nyalip mountain road race" />
      <div className="vignette" />
      <div className="brand"><i />Gass <em>Nyalip</em></div>
      <div id="load" role="status">Loading Sunset Pass…</div>
      <div className="hud clock"><b id="time">0:00.0</b><span id="distance">2.40 km left</span></div>
      <div className="hud speed"><b id="speed">61</b> km/h</div>
      <div className="hud points"><b id="combo" /><strong id="score">0</strong><small>pts</small></div>
      <div id="feedback" aria-live="polite" />
      <nav>
        <button data-action="camera" aria-label="Change camera" title="Camera (C)"><Icon name="camera" /></button>
        <button data-action="sound" aria-label="Toggle sound" aria-pressed="true" title="Sound (M)"><Icon name="sound" /></button>
        <button data-action="pause" aria-label="Pause" title="Pause (Esc)"><Icon name="pause" /></button>
      </nav>
      <div className="intro">
        <button data-action="start">Beat the gold coupe to the bottom</button>
        <p className="keys"><kbd>↑</kbd> Accelerate <kbd>←</kbd><kbd>→</kbd> Steer <kbd>↓</kbd> Brake <kbd>Space</kbd> Slide</p>
      </div>
      <div className="pad">
        <div>
          <button data-key="ArrowLeft" aria-label="Steer left"><Icon name="left" /></button>
          <button data-key="ArrowRight" aria-label="Steer right"><Icon name="right" /></button>
        </div>
        <div>
          <button data-key="Space">Slide</button>
          <button data-key="ArrowDown">Brake</button>
          <button data-key="ArrowUp" aria-label="Accelerate"><Icon name="gas" /></button>
        </div>
      </div>
      <section className="result" aria-live="polite">
        <div className="panel">
          <small>Sunset Pass</small>
          <h1 id="outcome">Paused</h1>
          <p id="summary" />
          <button data-action="resume" id="resume">Resume</button>
          <button data-action="retry"><Icon name="retry" /> Restart <kbd>R</kbd></button>
          <p className="keys">WASD or arrows to drive · Space to slide · C for camera · M for sound</p>
          <a href="/pass/credits.json" target="_blank" rel="noreferrer">Asset credits</a>
        </div>
      </section>
    </main>
  );
}