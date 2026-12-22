'use client'

import {useEffect,useRef,useState} from 'react'
import {Race,recommend} from '../src/sim/race.ts'
import {DT,limit} from '../src/sim/drive.ts'
import {turns,FINISH} from '../src/sim/route.ts'
import {MotorAudio} from '../src/three/audio'
import type {CarKind} from '../src/three/cars'
import type {createView} from '../src/three/view'

const icons={
  sound:'M11 4 5 9H2v6h3l6 5z M15 8q4 4 0 8 M18 5q7 7 0 14',
  mute:'M11 4 5 9H2v6h3l6 5z M16 9l6 6m0-6-6 6',
  settings:'M3 6h5m4 0h9M3 12h11m4 0h3M3 18h3m4 0h11 M12 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0M18 12a2 2 0 1 1-4 0 2 2 0 1 1 4 0M10 18a2 2 0 1 1-4 0 2 2 0 1 1 4 0',
  close:'M5 5l14 14M5 19 19 5', left:'M15 5l-7 7 7 7',right:'M9 5l7 7-7 7',pause:'M8 5v14M16 5v14',
  cup:'M6 3h12v6a6 6 0 0 1-12 0ZM6 5H2q0 7 5 7m11-7h4q0 7-5 7M12 15v5m-5 1h10',
  go:'M3 4l7 8-7 8m10-16 7 8-7 8',pin:'M20 10c0 6-8 12-8 12S4 16 4 10a8 8 0 1 1 16 0ZM15 10a3 3 0 1 1-6 0 3 3 0 1 1 6 0Z',
  retry:'M4 4v6h6M4 10a8.5 8.5 0 1 1 1 7',flag:'M4 22V4q4-3 8-1t9 0v11q-5 2-9 0t-8 1',
  wheel:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2.5 10h19M12 22l-2-8-7-2m9 10 2-8 7-2',
  full:'M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6'
}
function Icon({name}:{name:keyof typeof icons}){
  return <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={name==='go'?3.4:2.1} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={icons[name]}/></svg>
}
const cars:CarKind[]=['hatch','pickup','angkot']
const names=['Hatchback','Pikap','Angkot']
const keymap:Record<string,string>={KeyA:'left',ArrowLeft:'left',KeyD:'right',ArrowRight:'right',ArrowUp:'gas',KeyW:'gas',ArrowDown:'brake',KeyS:'brake',Space:'brake',ShiftLeft:'brake'}
const clock=(t:number)=>Math.floor(t/60)+':'+(t%60).toFixed(2).padStart(5,'0')
const format=(n:number)=>n.toLocaleString('id-ID')
const initial={volume:.65,quality:'auto',car:0,assist:false,best:0,score:0,losses:0}
type Mode='loading'|'menu'|'drive'|'pause'|'result'|'error'
type Prefs=typeof initial
function write(el:HTMLElement|null,t:string){if(el&&el.textContent!==t)el.textContent=t}

export default function Home(){
  const [mode,setMode]=useState<Mode>('loading')
  const [settings,setSettings]=useState(false)
  const [prefs,setPrefs]=useState(initial)
  const [ending,setEnding]=useState(false)
  const canvas=useRef<HTMLCanvasElement>(null)
  const speed=useRef<HTMLSpanElement>(null),score=useRef<HTMLElement>(null),timer=useRef<HTMLElement>(null)
  const mark=useRef<HTMLDivElement>(null),pos=useRef<HTMLElement>(null),progress=useRef<HTMLDivElement>(null)
  const hint=useRef<HTMLDivElement>(null),notice=useRef<HTMLDivElement>(null),rival=useRef<HTMLElement>(null)
  const race=useRef(new Race()),sound=useRef<MotorAudio|null>(null)
  const state=useRef({mode,prefs,settings,keys:new Set<string>(),touch:new Map<number,string>(),ending:false})
  const current=state.current
  function switchMode(next:Mode){
    current.mode=next;setMode(next);current.keys.clear();current.touch.clear()
    current.ending=false;setEnding(false)
    current.settings=false;setSettings(false)
  }
  function save(p:Partial<Prefs>){
    current.prefs={...current.prefs,...p};setPrefs(current.prefs)
    sound.current?.setVolume(current.prefs.volume)
    try{localStorage.setItem('gass-v1',JSON.stringify(current.prefs))}catch{}
  }
  function select(by:number){save({car:(current.prefs.car+by+3)%3});sound.current?.hit('tap')}
  function start(){
    race.current=new Race(37,current.prefs.losses)
    sound.current?.start();sound.current?.setVolume(current.prefs.volume);sound.current?.hit('start')
    switchMode('drive')
  }
  function pause(){
    if(current.mode==='drive'&&!current.ending)switchMode('pause')
    else if(current.mode==='pause'){sound.current?.start();switchMode('drive')}
  }
  function options(open:boolean){current.settings=open;setSettings(open)}
  function finish(){
    const g=race.current
    const p=current.prefs
    save({best:g.status!=='crash'?Math.min(p.best||Infinity,g.seconds):p.best,
      score:Math.max(p.score,g.points),losses:g.status==='won'?0:p.losses+1})
    switchMode('result')
  }
  useEffect(()=>{
    let frame=0,last=0,acc=0,running=true,world:Awaited<ReturnType<typeof createView>>|undefined
    const audio=new MotorAudio();sound.current=audio
    try{
      const p=JSON.parse(localStorage.getItem('gass-v1')||'{}')
      if(p&&typeof p==='object')save({...p,car:cars[p.car]?p.car:0})
    }catch{}
    const keydown=(e:KeyboardEvent)=>{
      if(e.ctrlKey||e.metaKey||e.altKey)return
      if(e.code==='Escape'&&current.settings){options(false);return}
      if(current.settings)return
      const m=current.mode
      if(m==='loading'||m==='error')return
      if(m==='menu'&&!e.repeat&&(e.code==='ArrowLeft'||e.code==='ArrowRight')){
        e.preventDefault();select(e.code==='ArrowLeft'?-1:1);return
      }
      if(!e.repeat&&(e.code==='KeyP'||e.code==='Escape')){pause();return}
      const onButton=e.target instanceof HTMLButtonElement&&e.target.matches(':focus-visible')
      if(onButton&&(e.code==='Space'||e.code==='Enter')&&m!=='drive')return
      if(!e.repeat&&((m==='menu'&&['Space','Enter','KeyW','ArrowUp'].includes(e.code))||
        (m==='result'&&['Space','Enter'].includes(e.code))||(m!=='menu'&&e.code==='KeyR'))){
        e.preventDefault();start();if(m==='menu'&&keymap[e.code]==='gas')current.keys.add(e.code);return
      }
      if(m==='drive'&&keymap[e.code]){e.preventDefault();current.keys.add(e.code)}
    }
    const keyup=(e:KeyboardEvent)=>current.keys.delete(e.code)
    const blur=()=>{current.keys.clear();current.touch.clear();if(current.mode==='drive'&&!current.ending)pause()}
    window.addEventListener('keydown',keydown);window.addEventListener('keyup',keyup);window.addEventListener('blur',blur)
    const testing=new URLSearchParams(location.search).has('uji')
    function render(t:number){
      if(!running||!world)return
      const dt=last?Math.min((t-last)/1000,.1):0
      last=t
      const active=current.mode==='drive',menu=current.mode==='menu'||current.mode==='loading'
      const g=race.current,p=g.player
      const held=(id:string)=>[...current.keys].some(k=>keymap[k]===id)||[...current.touch.values()].includes(id)
      const brake=held('brake'),gas=held('gas')
      if(active){
        acc+=dt
        const steer=Number(held('right'))-Number(held('left'))
        while(acc>=DT){
          const aim=current.prefs.assist&&!steer?recommend(p,g.actors).steer:steer
          g.step({steer:aim,gas,brake})
          if(g.crash&&g.crash.impact>.16&&g.after>.1)audio.hit('land',g.crash.impact)
          if(g.event&&g.eventTick===g.tick&&!g.after){
            const evt=g.event
            audio.hit(g.crash?'crash':evt==='won'?'win':evt==='lost'?'lose':evt==='cone'||evt==='pebble'?'gravel':'pass')
          }
          acc-=DT
        }
        if(g.status!=='running'&&!current.ending){current.ending=true;setEnding(true)}
        if(g.after>(g.crash?3.95:1.05))finish()
      }else acc=0
      const around=g.actors.filter(a=>a.kind==='traffic').sort((a,b)=>Math.abs(a.s-p.s)-Math.abs(b.s-p.s))[0]
      audio.update({speed:p.v,gas,slide:p.slide,warning:p.warning,near:limit(1-Math.abs(around.s-p.s)/27,0,1),
        side:Math.sign(around.x-p.x),crash:!!g.crash,paused:!active})
      if(active||menu||!last||canvas.current?.width===0||world&&current.mode==='pause'&&current.settings){
        const {marker,stats}=world.draw(g,cars[current.prefs.car],menu,t*.001,dt,current.prefs.quality)
        if(testing){
          Object.assign(window,{gassStats:{tick:g.tick,s:p.s,x:p.x,v:p.v,slide:p.slide,gap:g.gap,points:g.points,mode:current.mode,
            status:g.status,triangles:stats.triangles,calls:stats.calls,dt,car:current.prefs.car}})
        }
        if(active){
          write(speed.current,String(Math.round(p.v*3.6)))
          write(timer.current,clock(g.seconds));write(score.current,format(g.points))
          write(pos.current,g.gap<=0?'1':'2')
          if(progress.current)progress.current.style.width=Math.min(100,p.s/FINISH*100)+'%'
          if(rival.current)rival.current.style.left=Math.min(100,g.rival.s/FINISH*100)+'%'
          if(mark.current){
            mark.current.hidden=!marker||g.gap<4||g.gap>125
            if(marker){mark.current.style.left=(marker.x+1)*50+'%';mark.current.style.top=(1-marker.y)*50+'%'}
          }
          const turn=turns.find(([a,b])=>p.s>a-p.v*2.45&&p.s<b-16)
          const pressure=turn&&p.v**2/Math.abs(turn[2])>7.9
          const msg=turn?(turn[2]<0?'‹  Kiri':'Kanan  ›'):''
          write(hint.current,g.crash?'':p.warning>.65?'Rem sekarang':pressure?'Rem  ·  '+msg:msg)
          if(hint.current)hint.current.classList.toggle('warn',!!pressure||p.warning>.65)
          const positive=(g.tick-g.eventTick)<158&&g.reward
          write(notice.current,g.crash?'':positive?(g.event==='rival'?'Salip Bayu':'Salip mepet')+'  +'+g.reward:
            p.slide>.46?'Drift  '+Math.round(p.drift):'')
        }
      }
      frame=requestAnimationFrame(render)
    }
    import('../src/three/view').then(async({createView})=>{
      if(!running)return
      world=await createView(canvas.current!)
      if(!running){world.dispose();return}
      render(performance.now());switchMode('menu')
    }).catch(error=>{if(running){console.error(error);switchMode('error')}})
    return ()=>{running=false;cancelAnimationFrame(frame);world?.dispose();audio.dispose()
      window.removeEventListener('keydown',keydown);window.removeEventListener('keyup',keyup);window.removeEventListener('blur',blur)}
  },[])
  const g=race.current
  const btn=(icon:keyof typeof icons,label:string,action:()=>void)=><button className="icon" aria-label={label} title={label} onClick={action}><Icon name={icon}/></button>
  const panel=(body:React.ReactNode)=><div className="veil"><section className="panel" role="dialog" aria-modal="true">{body}</section></div>
  function pedal(id:string,label:string){
    return <button className={'pedal '+id} aria-label={label}
      onPointerDown={e=>{e.preventDefault();e.currentTarget.setPointerCapture(e.pointerId);current.touch.set(e.pointerId,id);e.currentTarget.classList.add('down')}}
      onLostPointerCapture={e=>{current.touch.delete(e.pointerId);e.currentTarget.classList.remove('down')}}>
      {id==='left'||id==='right'?<Icon name={id}/>:label}</button>
  }
  return <main>
    <canvas ref={canvas} aria-label="Jalur balap 3D"/>
    {mode==='loading'&&<div className="loader"><Logo/><div className="bar"/><span>Menyiapkan jalur…</span></div>}
    {mode==='error'&&panel(<><h2>Jalur gagal dimuat</h2><p>Periksa dukungan grafis browser lalu coba lagi.</p><button className="primary" onClick={()=>location.reload()}>Muat ulang</button></>)}
    {mode==='menu'&&<div className="menu">
      <div className="top">
        <div className="record"><Icon name="cup"/><div>Waktu terbaik<b>{prefs.best?clock(prefs.best):'–:––.––'}</b></div></div>
        <div className="tools">
          {btn(prefs.volume?'sound':'mute',prefs.volume?'Matikan suara':'Nyalakan suara',()=>{sound.current?.start();save({volume:prefs.volume?0:.65})})}
          {btn('settings','Pengaturan',()=>options(true))}
        </div>
      </div>
      <section className="brand">
        <Logo/>
        <div className="route"><Icon name="pin"/>Puncak ke Pesisir <i/> 1,68 km</div>
        <button className="primary race" onClick={start}><span>Mulai balap</span><Icon name="go"/></button>
        <p className="challenge">Kalahkan Bayu sebelum garis finis.</p>
      </section>
      <div className="garage">
        {btn('left','Mobil sebelumnya',()=>select(-1))}
        <div className="model"><strong>{names[prefs.car]}</strong><div className="dots">{cars.map((c,i)=><button aria-label={names[i]} className={prefs.car===i?'chosen':''} key={c} onClick={()=>select(i-prefs.car)}/>)}</div></div>
        {btn('right','Mobil berikutnya',()=>select(1))}
      </div>
      <div className="how"><span><kbd>←</kbd><kbd>→</kbd> Belok</span><span><kbd>↑</kbd> Gas</span><span><kbd>Spasi</kbd> Rem & drift</span></div>
    </div>}
    {mode==='drive'&&<div className="hud">
      {!ending&&<>
        <div className="track"><div ref={progress}/><i ref={rival}/><Icon name="flag"/></div>
        <div className="hudTop"><div><b ref={pos}>2</b> / 2</div><b ref={timer}>0:00.00</b>{btn('pause','Jeda',pause)}</div>
        <div className="target" ref={mark}>Bayu</div>
        <div ref={hint} className="hint"/><div className="notice" ref={notice}/>
        <div className="meter"><span ref={speed}>72</span> km/j</div><div className="score"><b ref={score}>0</b> Poin</div>
        <div className="pedals">{pedal('left','Kiri')}{pedal('right','Kanan')}{pedal('brake','Rem')}{pedal('gas','Gas')}</div>
        {g.seconds<5&&<div className="keys">← →  Belok　 ↑  Gas　 Spasi  Drift</div>}
      </>}
      {ending&&<button className="skip" onClick={finish}>Lihat hasil <Icon name="right"/></button>}
    </div>}
    {mode==='pause'&&!settings&&panel(<><h2>Jeda</h2>
      <button className="primary" onClick={pause}>Lanjut balap <Icon name="go"/></button>
      <button className="secondary" onClick={start}>Ulang dari awal</button>
      <button className="secondary" onClick={()=>options(true)}>Pengaturan</button>
      <button className="plain" onClick={()=>{race.current=new Race();switchMode('menu')}}>Kembali ke menu</button>
    </>)}
    {mode==='result'&&panel(<>
      <div className="eyebrow">{names[prefs.car]} · {Math.min(100,Math.floor(g.player.s/FINISH*100))}% jalur</div>
      <h2>{g.status==='won'?'Kamu menang!':g.status==='lost'?'Bayu menang':g.event==='traffic'?'Tabrakan!':g.event==='rock'?'Kena batu!':'Keluar jalur'}</h2>
      <p>{g.status==='won'?'Kamu lebih dulu sampai di pesisir.':g.status==='lost'?'Coba ambil sisi dalam saat menikung.':g.event==='traffic'?'Sisakan ruang saat menyalip.':'Tahan rem sebelum masuk tikungan.'}</p>
      <div className="results"><div>Waktu<b>{clock(g.seconds)}</b></div><div>Poin<b>{format(g.points)}</b></div><div>Km/j tertinggi<b>{Math.round(g.peak*3.6)}</b></div></div>
      <div className="high">Rekor poin　{format(prefs.score)}</div>
      <button className="primary" onClick={start}>Balap lagi <Icon name="retry"/></button>
      <button className="plain" onClick={()=>{race.current=new Race();switchMode('menu')}}>Pilih mobil</button>
    </>)}
    {settings&&panel(<><div className="dialogTop"><h2>Pengaturan</h2>{btn('close','Tutup pengaturan',()=>options(false))}</div>
      <label>Suara <input type="range" min="0" max="100" value={Math.round(prefs.volume*100)} onChange={e=>{sound.current?.start();save({volume:+e.target.value/100})}}/></label>
      <label>Grafik<select value={prefs.quality} onChange={e=>save({quality:e.target.value})}><option value="auto">Otomatis</option><option value="low">Ringan</option><option value="high">Tinggi</option></select></label>
      <label>Bantuan setir<input type="checkbox" checked={prefs.assist} onChange={()=>save({assist:!prefs.assist})}/></label>
      <p>Bantuan setir menjaga arah saat setir dilepas. Kamu tetap perlu mengerem di tikungan.</p>
      <button className="primary" onClick={()=>options(false)}>Selesai</button></>)}
  </main>
}

function Logo(){return <h1 aria-label="Gass Nyalip"><span>GASS</span><span>NYALIP</span></h1>}
