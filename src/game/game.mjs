import { createView } from "./render.mjs";
import { advance, createRace, step, finish } from "./race.mjs";

function motor() {
  let context, volume, engine, noise, slide;
  function start() {
    if (!window.AudioContext) return;
    if (context) {
      if(context.state==="suspended") context.resume().catch(()=>{});
      return;
    }
    context=new AudioContext();
    volume=context.createGain();
    volume.gain.value=0;
    volume.connect(context.destination);
    const filter=context.createBiquadFilter();
    filter.frequency.value=280;
    filter.connect(volume);
    engine=[0,1,2].map(i=>{
      const osc=context.createOscillator();
      osc.type=i===0?"sawtooth":"triangle";
      osc.connect(filter);
      osc.start();
      return osc;
    });
    const buffer=context.createBuffer(1,context.sampleRate*2,context.sampleRate);
    const samples=buffer.getChannelData(0);
    for(let i=0;i<samples.length;i++) samples[i]=Math.random()*2-1;
    noise=context.createBufferSource();
    noise.buffer=buffer;
    noise.loop=true;
    const tire=context.createBiquadFilter();
    tire.type="bandpass";
    tire.frequency.value=1250;
    slide=context.createGain();
    noise.connect(tire).connect(slide).connect(volume);
    noise.start();
  }
  function sound(g,on) {
    if(!context) return;
    const now=context.currentTime;
    const set=(p,n)=>p.setTargetAtTime(n,now,.06);
    set(volume.gain,on?.065:0);
    const hz=43+(g.speed%13)*3+g.speed*1.22+g.throttle*12;
    engine.forEach((o,i)=>set(o.frequency,hz*[1,1.012,2][i]));
    set(slide.gain,.25+g.speed*.015+g.slide*3+Math.min(2,g.slip)+(g.status==="crashed"?6*Math.exp(-g.crashTime*9):0));
  }
  return {start, sound, dispose:()=>context?.close()};
}

function clock(time) {
  const tenths=Math.floor(time*10);
  return Math.floor(tenths/600)+":"+String(Math.floor(tenths/10)%60).padStart(2,"0")+"."+tenths%10;
}

export async function mount(root) {
  const get=id=>root.querySelector("#"+id);
  const view=await createView(get("world"));
  const audio=motor();
  const abort=new AbortController();
  const keys=new Set();
  const labels=Object.fromEntries(["time","speed","distance","score","combo","feedback","summary","outcome"].map(id=>[id,get(id)]));
  const soundBtn=root.querySelector("[data-action=sound]");
  let race=createRace(), mode="ready", camera=0, muted=false;
  let last=0, debt=0, frame=0, quality=1, frames=0, elapsed=0;
  function change(next) {
    root.dataset.mode=mode=next;
    last=0;
    if(next==="ready") {
      frames=elapsed=0;
      delete root.dataset.frameMs;
      if(quality!==1) view.resize(quality=1);
    }
    if(next!=="racing") {
      keys.clear();
      root.querySelectorAll(".pressed").forEach(b=>b.classList.remove("pressed"));
    }
    if(["paused","finished","crashed"].includes(mode)) {
      labels.outcome.textContent=mode==="paused"?"Paused":mode==="crashed"?race.cause:race.won?"You won":"Second place";
      labels.summary.textContent=[clock(race.time), race.passes+" passed",race.score+" pts"].join("  ·  ");
    }
    audio.sound(race,!muted && mode==="racing");
  }
  function input() {
    const has=(a,b)=>keys.has(a)||keys.has(b);
    return {steer:+has("ArrowRight","KeyD")-has("ArrowLeft","KeyA"),throttle:has("ArrowUp","KeyW"),
      brake:has("ArrowDown","KeyS"),slide:keys.has("Space")};
  }
  function paint() {
    const stats=view.draw(race,camera,input().brake);
    root.dataset.draws=String(stats.calls);
    root.dataset.triangles=String(stats.triangles);
    labels.time.textContent=clock(race.time);
    labels.speed.textContent=String(Math.round(race.speed*3.6));
    labels.distance.textContent=((finish-race.s)/1000).toFixed(2)+" km left";
    labels.score.textContent=race.score.toLocaleString("en-US");
    labels.combo.textContent=race.combo>1?"×"+race.combo:"";
    labels.feedback.textContent=mode==="racing"?race.time-race.lastPass<1.15?"Pass  +"+race.bonus:
      race.slip>1?"Ease off":race.slide>.42?"Slide":"":"";
  }
  function loop(now) {
    if(mode!=="racing" && mode!=="impact") return;
    const interval=last?Math.max(0,(now-last)/1000):0;
    last=now;
    debt+=Math.min(interval,.15);
    const command=input();
    while(debt>=step) {
      advance(race,command);
      debt-=step;
    }
    if(race.status==="crashed" && mode!=="impact") change("impact");
    if(race.crashTime>=1.4) change("crashed");
    if(race.status==="finished") change("finished");
    audio.sound(race,!muted && (mode==="racing"||mode==="impact"));
    elapsed+=interval;
    if(++frames===30) {
      const ms=elapsed*1000/frames;
      root.dataset.frameMs=ms.toFixed(1);
      const next=ms>30?Math.max(.6,quality-.12):ms<18?Math.min(1,quality+.06):quality;
      if(next!==quality) view.resize(quality=next);
      frames=elapsed=0;
    }
    paint();
    frame=requestAnimationFrame(loop);
  }
  function action(name) {
    if(!muted||name==="sound") audio.start();
    if(name==="retry") {
      race=createRace();
      debt=0;
      camera=0;
      change("ready");
      paint();
    }
    if(name==="camera") {
      camera=(camera+1)%3;
      paint();
    }
    if(name==="sound") {
      muted=!muted;
      soundBtn.setAttribute("aria-pressed",String(!muted));
      audio.sound(race,!muted && mode==="racing");
    }
    if(name==="pause" && (mode==="racing"||mode==="ready")) {
      change("paused");
      return;
    }
    if((name==="start"||name==="resume") && (mode==="ready"||mode==="paused")) {
      change("racing");
      cancelAnimationFrame(frame);
      frame=requestAnimationFrame(loop);
    }
  }
  const on=(el,name,fn)=>el.addEventListener(name,fn,{signal:abort.signal});
  on(window,"keydown",e=>{
    if(e.metaKey||e.ctrlKey||e.altKey) return;
    const k=e.code;
    const driving=["ArrowLeft","ArrowRight","ArrowUp","ArrowDown","KeyW","KeyA","KeyS","KeyD","Space"].includes(k);
    if(driving) e.preventDefault();
    if(e.repeat) return;
    if(k==="KeyR") return action("retry");
    if(k==="KeyM") return action("sound");
    if(k==="KeyC") return action("camera");
    if(k==="Escape"||k==="KeyP") return action(mode==="paused"?"resume":"pause");
    if(k==="Enter"||k==="Space") {
      if(e.target instanceof HTMLButtonElement && k==="Enter") return;
      if(mode==="crashed"||mode==="finished") return action("retry");
      if(mode==="paused") return action("resume");
      if(mode==="ready") return action("start");
    }
    if(driving) {
      if(mode==="ready") action("start");
      if(mode==="racing") keys.add(k);
    }
  });
  on(window,"keyup",e=>keys.delete(e.code));
  for(const btn of root.querySelectorAll("[data-action]")) {
    on(btn,"click",()=>{btn.blur();action(btn.dataset.action);});
  }
  for(const btn of root.querySelectorAll("[data-key]")) {
    on(btn,"pointerdown",e=>{
      e.preventDefault();
      btn.setPointerCapture(e.pointerId);
      action("start");
      btn.classList.add("pressed");
      keys.add(btn.dataset.key);
    });
    on(btn,"lostpointercapture",()=>{
      keys.delete(btn.dataset.key);
      btn.classList.remove("pressed");
    });
  }
  on(root,"contextmenu",e=>e.preventDefault());
  on(window,"resize",()=>{view.resize(quality);paint();});
  on(window,"blur",()=>{if(mode==="racing") change("paused");});
  on(document,"visibilitychange",()=>{if(document.hidden && mode==="racing") change("paused");});
  change("ready");
  paint();
  return ()=>{
    abort.abort();
    cancelAnimationFrame(frame);
    audio.dispose();
    view.dispose();
  };
}
