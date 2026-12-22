export const DT=1/120
export type Control={steer:number;gas:boolean;brake:boolean}
export type Surface={grade:number;curve:number}
export const neutral:Control={steer:0,gas:false,brake:false}
export class Drive {
  s=0; x=0; v=20; lateral=0; slide=0; warning=0; out=false; drift=0
  gas=1; direction=0; acceleration=0; roll=0; pitch=0; kick=0
  private ticks=0; private latch=0; private rollRate=0
  advance(input:Control,road:Surface,upcoming=road.curve){
    if(this.out)return
    const wheel=limit(input.steer,-1,1)
    const braking=input.brake && this.v>7
    if(braking){
      if(!this.ticks)this.direction=Math.sign(Math.abs(wheel)>.35?wheel:Math.abs(upcoming)>.004?upcoming:wheel||1)
      this.ticks++
      this.latch=this.ticks
    }else{
      if(this.ticks>0 && this.ticks<29)this.latch=48
      this.ticks=0
    }
    const engaged=braking || this.latch>0 && this.latch<=48 && this.age<this.latch && this.v>7
    this.age=engaged?this.age+1:0
    if(!engaged)this.latch=0
    const held=this.age*DT
    // Initial turn-in precedes rear tyre breakaway. A tap completes a short stroke.
    const recovery=this.slide>.5?3.75:8.5
    this.slide=engaged?Math.max(this.slide,smooth((held-.17)/.48)):Math.max(0,this.slide-DT*recovery)
    this.gas=follow(this.gas,Number(input.gas&&!engaged),input.gas?4.5:3.4)
    const turn=road.curve*this.v**2
    const d=this.slide
    const grip=blend(9-this.gas*(2.6+3.2*smooth((Math.abs(turn)-5)/4)),15,d)
    const assist=blend(.82-.12*this.gas,.95,d)
    const response=blend(9.4-3.2*this.gas,9.5,d)
    const load=turn*assist+wheel*response-this.lateral*(1.5+.7*d)
    const edge=Math.sign(this.x)
    const rescue=Math.max(7.5*d,wheel*edge<-.2?3.75*(1-this.gas):0)
    const flick=8*this.direction*smooth(held/.09)*smooth((.4-held)/.16)
    const inward=this.lateral*edge>-.4?edge*rescue*smooth((Math.abs(this.x)-1.5)/1.8):0
    const force=limit(load,-grip,grip)+flick-inward
    this.lateral+=(force-turn)*DT
    this.x+=DT*this.lateral
    this.out=Math.abs(this.x)>3.95
    const pressure=Math.max(Math.abs(upcoming),Math.abs(road.curve))*this.v**2
    this.warning=Math.max(smooth((Math.abs(this.x)-3.4)/.5),smooth((pressure/grip-.76)/.46)*(1-d))
    const drag=this.v**2*(.0068-.004*this.gas)
    this.acceleration=28.45*road.grade-drag-d*(1.2+.3*this.v)-(Math.abs(force)>5?.5:0)
    this.v=Math.max(3,this.v+DT*this.acceleration)
    const travel=DT*this.v
    this.s+=travel/Math.hypot(1,this.lateral/this.v)/Math.max(.6,1-this.x*road.curve)
    if(d>.5)this.drift+=travel*15*limit((this.v-13.4)/14.8,0,1.2)*smooth((Math.abs(turn)-3)/5)
    this.rollRate+=(force*.94-130*this.roll-16*this.rollRate)*DT
    this.roll+=this.rollRate*DT
    this.pitch=follow(this.pitch,this.acceleration*.004,8)
    this.kick*=.935
  }
  private age=0
}
export const limit=(v:number,low:number,high:number)=>Math.max(low,Math.min(high,v))
export const blend=(a:number,b:number,f:number)=>a+(b-a)*f
export function smooth(v:number){const f=limit(v,0,1);return f*f*(3-2*f)}
export const follow=(v:number,target:number,rate:number)=>blend(target,v,Math.exp(-rate*DT))
