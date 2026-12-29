import { useEffect, useEffectEvent, useImperativeHandle, useRef, useState, useSyncExternalStore, type Ref } from "react";
import { playReaction, type Reaction } from "../engine/room";
import { reactions } from "../engine/reactions.mjs";
import styles from "./soundboard.module.css";

// The engine owns the start sheet and pause screen. A shortcut should never
// fire behind a menu. H hides the controls but keeps other drivers audible.
function watchRace(update: () => void) {
  const watch = new MutationObserver(update);
  for (const el of [document.body, document.getElementById("muat")!, document.getElementById("jeda")!]) {
    watch.observe(el, { attributes: true, attributeFilter: ["class", "hidden"] });
  }
  document.addEventListener("visibilitychange", update);
  return () => {
    watch.disconnect();
    document.removeEventListener("visibilitychange", update);
  };
}

function racing() {
  return !document.hidden && document.getElementById("muat")!.classList.contains("lewat")
    && document.getElementById("jeda")!.hidden && !document.body.matches(".di-ruang, .usai");
}

export type SoundboardHandle = { receive: (message: Reaction) => void };
type Props = {
  ref: Ref<SoundboardHandle>;
  cars: { name: string; color: string }[];
  slot: number;
  enabled: boolean;
  send: (id: string) => void;
};

export function Soundboard(props: Props) {
  const live = useSyncExternalStore(watchRace, racing, () => false);
  return live && props.enabled ? <Controls {...props} /> : null;
}

function Controls({ ref, cars, slot, send }: Props) {
  const [open, setOpen] = useState(false);
  const [caption, setCaption] = useState<{ slot: number; text: string; ms: number } | null>(null);
  const timer = useRef(0);
  const board = useRef<HTMLDivElement>(null);

  function receive(msg: Reaction) {
    const item = reactions.find((r) => r.id === msg.id);
    if (!item || !cars[msg.slot] || !racing()) return;
    playReaction(msg);
    setOpen(false);
    setCaption({ slot: msg.slot, text: item.text, ms: item.ms });
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setCaption(null), item.ms);
  }
  useImperativeHandle(ref, () => ({ receive }));

  function choose(id: string) {
    if (caption) return;
    setOpen(false);
    if (slot < 0) receive({ type: "reaction", slot: 0, id });
    else send(id); // Wait for the room's echo, including on the sender.
  }

  const key = useEffectEvent((e: KeyboardEvent) => {
    if (e.altKey || e.ctrlKey || e.metaKey || !racing() || document.body.classList.contains("polos")) return;
    if (open && e.code === "KeyH") setOpen(false);
    const digit = open && e.code.startsWith("Digit") ? Number(e.code.slice(5)) : 0;
    const choice = reactions[digit - 1];
    if (e.code !== "KeyV" && !(open && e.code === "Escape") && !choice) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.repeat || caption) return;
    if (choice) choose(choice.id);
    else setOpen(!open);
  });

  // Never leave the picker on the road after an accidental tap. Let keyboard
  // users who tab into the choices finish navigating at their own pace.
  useEffect(() => {
    if (!open) return;
    const id = window.setTimeout(() => {
      if (!board.current?.querySelector('[role="group"] :focus-visible')) setOpen(false);
    }, 4000);
    return () => window.clearTimeout(id);
  }, [open]);

  useEffect(() => {
    const close = (e: PointerEvent) => {
      if (!board.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (event: KeyboardEvent) => key(event);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("pointerdown", close);
    return () => {
      window.clearTimeout(timer.current);
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("pointerdown", close);
    };
  }, []);

  return (
    <>
      <div ref={board} className={styles.board} onBlur={(e) => {
        if (e.relatedTarget && !e.currentTarget.contains(e.relatedTarget)) setOpen(false);
      }}>
        <button type="button" className={styles.trigger} aria-label="Canda" title="Canda (V)"
          aria-expanded={open} aria-controls="candaan" aria-keyshortcuts="V"
          style={caption ? { color: cars[caption.slot].color } : undefined}
          disabled={!!caption} onClick={(e) => { if (e.detail) e.currentTarget.blur(); setOpen(!open); }}>
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d={open ? "M5 5l14 14M5 19L19 5" : "M3 10v4m4.5-8v12M12 2v20m4.5-15v10M21 9v6"} />
          </svg>
          <kbd>V</kbd>
          {caption && <i style={{ animationDuration: caption.ms + "ms" }} />}
        </button>
        <div hidden={!open} id="candaan" role="group" aria-label="Pilih candaan" className={styles.choices}>
          {reactions.map((r, i) => (
            <button key={r.id} type="button" title={r.text}
              aria-keyshortcuts={String(i + 1)}
              onClick={() => choose(r.id)}>
              <kbd>{i + 1}</kbd>{r.label}
            </button>
          ))}
        </div>
      </div>
      <div className={styles.caption} role="status" aria-atomic="true">
        {caption && <>
          <span style={{ color: cars[caption.slot].color }}>
            {caption.slot === Math.max(0, slot) ? "Kamu" : cars[caption.slot].name}
          </span>
          {caption.text}
        </>}
      </div>
    </>
  );
}
