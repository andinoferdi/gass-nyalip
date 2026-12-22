import {Drive,DT,limit,neutral,follow,type Control} from './drive.ts'
import {road,FINISH} from './route.ts'
import {Crash,type CrashData} from './crash.ts'

export type Actor={s:number,x:number,v:number,kind:string,passed?:boolean,hitAt?:number,dip?:number}
export type EventName='pass'|'rival'|'rock'|'traffic'|'cone'|'pebble'|'edge'|'land'|'won'|'lost'
export const RULES='senja-1'
export type Replay={version:string,seed:number,losses:number,inputs:number[]}
const lane=2.32
function obstacles(seed:number){
  const result:Actor[]=[]
  let state=seed
  function add(kind:string,s:number,x:number,v=0){
    state=(Math.imul(state,1664525)+1013904223)>>>0
    result.push({s:s+(state/2**32-.5)*7,x,v,kind})
  }
  // Left-hand traffic. Stagger meetings so one lane remains open.
  for(const s of [135,382,658,902])add('traffic',s,-lane,12)
  for(const s of [345,760,1110,1490,1930,2320,2710])add('traffic',s,lane,-14)
  add('pebble',194,-1.7);add('pebble',196,-2.2)
  add('rock',483,3.62)
  for(let i=0;i<5;i++)add('cone',635+i*8,-3.85+i*.37)
  add('traffic',685,-3.05)
  add('rock',1081,-3.5);add('pebble',1090,-2.4)
  for(let i=0;i<3;i++)add('cone',1330+i*8,3.6-i*.55)
  return result
}

export function collision(racer:Drive,car:Actor){
  return Math.abs(car.s-racer.s)<3.9 && Math.abs(car.x-racer.x)<1.8
}
export function recommend(a:Drive,actors:Actor[],pace=1):Control{
  const p=road(a.s)
  let k=p.curve
  for(const time of [.25,.5,.8,1.15]){
    const next=road(a.s+a.v*time).curve
    if(Math.abs(next)>Math.abs(k))k=next
  }
  const targetV=pace*Math.min(31,Math.sqrt(7.1/Math.max(.0001,Math.abs(k))))
  const brake=a.v>targetV+1.1 && a.slide<.95
  let target=0
  let danger=2.25
  for(const c of actors){
    const t=(c.s-a.s)/Math.max(1,a.v-c.v)
    if(t>-.42&&t<danger && !c.passed && (c.kind==='traffic'||c.kind==='rock')){
      danger=t
      target=c.x>0?-.65:.68
    }
  }
  const steer=limit(((target-a.x)*5.5-a.lateral*2.9+.26*p.curve*a.v*a.v)/7.6,-1,1)
  return {steer,gas:a.v<targetV-.45,brake}
}
export class Race {
  player=new Drive()
  rival=new Drive()
  status:'running'|'won'|'lost'|'crash'='running'
  tick=0; chain=0; bonus=0; peak=0; after=0
  actors:Actor[]
  event:EventName|null=null
  eventTick=-1000; reward=0; lastPass=-1000
  crash?:Crash
  hit?:Actor
  replay:Replay
  private overtaken=false
  private steer=0
  private rivalFinish=0
  private rivalBrake=0
  private rivalCooldown=0
  losses:number
  constructor(seed=37,losses=0){
    this.losses=losses
    this.player.x=-1.8;this.rival.x=-1.5;this.rival.s=24
    this.actors=obstacles(seed)
    this.replay={version:RULES,seed,losses,inputs:[]}
  }
  get points(){return Math.round(this.player.drift)+this.bonus}
  get seconds(){return this.tick*DT}
  get gap(){return this.rival.s-this.player.s}
  private signal(name:EventName,points=0){
    this.event=name;this.eventTick=this.tick;this.reward=points
    this.bonus+=points
  }
  private wreck(kind:CrashData['kind'],hit?:Actor){
    const p=this.player
    this.status='crash';this.hit=hit
    this.crash=new Crash({kind,speed:p.v,grade:road(p.s).grade,lateral:p.lateral,
      side:Math.sign(hit?hit.x-p.x:p.x)||1,otherSpeed:hit?.v??0,seed:this.replay.seed+this.tick})
    this.signal(kind)
  }
  private paceOpponent(){
    const r=this.rival
    if(this.rivalFinish)return
    const decision=recommend(r,this.actors,.89-Math.min(5,this.losses)*.018)
    // The rival brakes early to avoid blocking the apex and takes a wide line.
    if(decision.brake&&this.rivalCooldown<=0){this.rivalBrake=82;this.rivalCooldown=162}
    this.rivalCooldown--
    decision.brake=this.rivalBrake-- > 0
    const p=road(r.s)
    decision.steer=limit(decision.steer-p.curve*24,-1,1)
    if(r.v>23.4-Math.min(this.losses,5)*.45)decision.gas=false
    r.advance(decision,p,road(r.s+r.v*.5).curve)
    // Keep the computer driver in the race, also when squeezed toward a verge.
    if(Math.abs(r.x)>3.45){r.x=Math.sign(r.x)*3.45;r.lateral=0;r.out=false}
    if(r.s>=FINISH)this.rivalFinish=this.tick
  }
  step(input:Control=neutral){
    const p=this.player
    if(this.status!=='running'){
      this.after+=DT
      if(this.crash&&this.after<5){
        this.crash.step(DT)
        for(const c of this.actors){
          c.v=follow(c.v,0,c===this.hit?4:2);c.s+=DT*c.v;c.dip=Math.min(.12,Math.abs(c.v)*.01)
        }
      }
      return
    }
    this.tick++
    const ix=Math.round(limit(input.steer,-1,1)*100)
    this.replay.inputs.push((ix+100)*4+Number(input.gas)+2*Number(input.brake))
    this.steer=follow(this.steer,ix/100,ix?9:14)
    const p0=road(p.s),ahead=road(p.s+p.v*.6)
    const assisted=p.s<115
    const wheel=assisted?limit(this.steer*.55+(.24*p0.curve*p.v**2-p.lateral-1.8*(p.x+1.65))/8,-1,1):this.steer
    p.advance({...input,steer:wheel},p0,ahead.curve)
    this.peak=Math.max(this.peak,p.v)
    if(p.out){this.wreck('edge');return}
    this.paceOpponent()
    if(this.tick-this.lastPass>540)this.chain=0
    const gap=this.gap, dx=this.rival.x-p.x
    if(Math.abs(gap)<3.85&&Math.abs(dx)<1.8){
      const force=(Math.sign(dx)||1)*(1.8-Math.abs(dx))*DT
      p.lateral-=force*23;this.rival.lateral+=force*41;p.kick=.45
    }
    if(gap< -2&&!this.overtaken){
      this.overtaken=true;this.signal('rival',300)
    }
    for(const c of this.actors){
      c.s+=DT*c.v
      if(c.s>FINISH+25 || c.passed)continue
      const side=Math.abs(c.x-p.x),distance=c.s-p.s
      if(c.kind==='traffic'){
        if(collision(p,c)){this.wreck('traffic',c);return}
        if(distance<=0){
          c.passed=true
          if(side<3.12){
            this.chain=Math.min(3,this.chain+1);this.lastPass=this.tick
            this.signal('pass',Math.round((3.27-side)*40*limit(p.v/27,.2,1.3))*10*this.chain)
          }
        }
      }else if(Math.abs(distance)<1.92&&side<1.05){
        if(c.kind==='rock'){this.wreck('rock',c);return}
        c.hitAt=this.tick;c.passed=true;p.kick=.75
        if(c.kind==='cone'){p.v=Math.max(3,p.v-2.2);this.signal('cone')}
        else{p.v*=.98;this.signal('pebble')}
      }
    }
    if(p.s>=FINISH){
      this.status=this.rivalFinish&&this.rivalFinish<this.tick?'lost':'won'
      this.signal(this.status)
    }
  }
}
export function playback(record:Replay){
  if(record.version!==RULES)throw Error('Versi aturan berbeda')
  const game=new Race(record.seed,record.losses)
  for(const n of record.inputs)game.step({steer:(Math.floor(n/4)-100)/100,gas:!!(n&1),brake:!!(n&2)})
  return game
}
