import { useEffect, useEffectEvent, useImperativeHandle, useRef, useState, useSyncExternalStore, type Ref } from "react";
import { lookBack, playReaction, type Reaction } from "../engine/room";
import { horn, reactions } from "../engine/reactions.mjs";
import styles from "./soundboard.module.css";

// The engine owns the start sheet and pause screen. A shortcut should never
// fire behind a menu. K hides the controls but keeps other drivers audible.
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

function RearView() {
  const button = useRef<HTMLButtonElement>(null);
  const held = useRef(new Set<string | number>());
  const [active, setActive] = useState(false);

  // A second finger or key can still be holding the view when the first lifts.
  function hold(input: string | number, down: boolean) {
    if (down) held.current.add(input);
    else if (!held.current.delete(input)) return;
    const rear = held.current.size > 0;
    lookBack(rear);
    setActive(rear);
  }

  useEffect(() => {
    const inputs = held.current;
    const reset = () => {
      if (!inputs.size) return;
      inputs.clear();
      lookBack(false);
      setActive(false);
    };
    const down = (e: KeyboardEvent) => {
      if (e.altKey || e.ctrlKey || e.metaKey || !racing()) return;
      if (e.code === "KeyK") reset();
      if (document.body.classList.contains("polos")) return;
      if (e.code !== "KeyC" && !(e.target === button.current && ["Space", "Enter"].includes(e.code))) return;
      e.preventDefault();
      e.stopPropagation();
      if (!e.repeat) hold(e.code, true);
    };
    const up = (e: KeyboardEvent) => hold(e.code, false);
    window.addEventListener("keydown", down, true);
    window.addEventListener("keyup", up, true);
    window.addEventListener("blur", reset);
    return () => {
      window.removeEventListener("keydown", down, true);
      window.removeEventListener("keyup", up, true);
      window.removeEventListener("blur", reset);
      if (inputs.size) lookBack(false);
      inputs.clear();
    };
  }, []);

  return (
    <button ref={button} type="button" className={styles.trigger} aria-label="Lihat ke belakang"
      aria-keyshortcuts="C" aria-pressed={active} title="Tahan untuk melihat ke belakang (C)"
      onPointerDown={(e) => {
        if (e.button !== 0) return;
        e.preventDefault();
        e.currentTarget.setPointerCapture(e.pointerId);
        hold(e.pointerId, true);
      }}
      onPointerUp={(e) => hold(e.pointerId, false)}
      onPointerCancel={(e) => hold(e.pointerId, false)}
      onLostPointerCapture={(e) => hold(e.pointerId, false)}
      onContextMenu={(e) => e.preventDefault()}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 2v4M5 6h14q2 0 2.5 2l1 7q.3 2-2 2.5Q12 16 3.5 17.5q-2.3-.5-2-2.5l1-7Q3 6 5 6Z" />
        <path d="m8 13 2-2h4l2 2M12 18v4m-3-3 3 3 3-3" />
      </svg>
      <kbd>C</kbd>
    </button>
  );
}

function Controls({ ref, cars, slot, send }: Props) {
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState<{ slot: number; clip: typeof horn; until: number }[]>([]);
  const mine = Math.max(0, slot);
  const local = active.filter((sound) => sound.slot === mine);
  const caption = local.find(({ clip }) => clip !== horn)?.clip;
  const honking = local.some(({ clip }) => clip === horn);
  const board = useRef<HTMLDivElement>(null);

  function receive(msg: Reaction) {
    if (!cars[msg.slot] || !racing()) return;
    const clip = msg.id === horn.id ? horn : reactions.find((item) => item.id === msg.id);
    if (!clip) return;
    playReaction(msg);
    if (msg.slot === mine && clip !== horn) setOpen(false);
    const until = performance.now() + clip.ms;
    const isHorn = clip === horn;
    setActive((sounds) => [
      ...sounds.filter((s) => s.slot !== msg.slot || (s.clip === horn) !== isHorn),
      { slot: msg.slot, clip, until },
    ]);
  }
  useImperativeHandle(ref, () => ({ receive }));

  // Expire only the clips that finished, including after a background tab wakes up.
  useEffect(() => {
    if (!active.length) return;
    const next = Math.min(...active.map((sound) => sound.until));
    const timer = window.setTimeout(() => {
      const now = performance.now();
      setActive((sounds) => sounds.filter((sound) => sound.until > now));
    }, Math.ceil(next - performance.now()));
    return () => window.clearTimeout(timer);
  }, [active]);

  function choose(id: string) {
    if (id === horn.id ? honking : !!caption) return;
    if (id !== horn.id) setOpen(false);
    if (slot < 0) receive({ type: "reaction", slot: 0, id });
    else send(id); // Wait for the room's echo, including on the sender.
  }

  const key = useEffectEvent((e: KeyboardEvent) => {
    if (e.altKey || e.ctrlKey || e.metaKey || !racing() || document.body.classList.contains("polos")) return;
    if (e.code === "KeyH") {
      e.preventDefault();
      if (!e.repeat) choose(horn.id);
      return;
    }
    if (open && e.code === "KeyK") setOpen(false);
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
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("pointerdown", close);
    };
  }, []);

  return (
    <>
      <div ref={board} className={styles.board} onBlur={(e) => {
        if (e.relatedTarget && !e.currentTarget.contains(e.relatedTarget)) setOpen(false);
      }}>
        <RearView />
        <button type="button" className={styles.trigger} aria-label={horn.label} title="Klakson (H)"
          aria-keyshortcuts="H" disabled={honking}
          style={honking ? { color: cars[mine].color } : undefined}
          onClick={() => choose(horn.id)}>
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M2 10h5l7-5v14l-7-5H2zM5 14l2 6h3l-2-5M17 9q3 3 0 6m3-9q5 6 0 12" />
          </svg>
          <kbd>H</kbd>
          {honking && <i style={{ animationDuration: horn.ms + "ms" }} />}
        </button>
        <button type="button" className={styles.trigger} aria-label="Canda" title="Canda (V)"
          aria-expanded={open} aria-controls="candaan" aria-keyshortcuts="V"
          style={caption ? { color: cars[mine].color } : undefined}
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
      <div className={styles.caption} data-solo={slot < 0} role="status" aria-atomic="true">
        {cars.map((car, i) => {
          const sounds = active.filter((sound) => sound.slot === i);
          if (!sounds.length) return null;
          return (
            <div key={i}>
              <span style={{ color: car.color }}>{i === mine ? "Kamu" : car.name}</span>{" "}
              {sounds.map(({ clip }) => clip.text).join(" ")}
            </div>
          );
        })}
      </div>
    </>
  );
}
