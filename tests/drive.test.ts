import test from 'node:test'
import assert from 'node:assert/strict'
import {Drive,DT,neutral} from '../src/sim/drive.ts'

const close=(x:number,y:number,delta:number)=>assert.ok(Math.abs(x-y)<=delta, x+' expected '+y+' ±'+delta)
const flat=(s:number)=>({grade:0.148+0.00015*s+0.00009*Math.max(0,s-22)**1.8,curve:0})
const bend=(s:number)=>({grade:.181+.01*Math.max(0,1-s/4)-.00004*s*s,curve:-1/36+.0067*Math.max(0,1-s/5)})
function run(mode:string,road=flat,seconds=1.5,velocity=20){
  const a=new Drive();a.v=velocity
  let t=0,peak=0
  for(let i=0;i<Math.round(seconds*120)&&!a.out;i++){
    a.advance({gas:mode==='gas',brake:mode==='brake'||i<Number(mode)*120,steer:mode==='pulse'&&i<30?1:mode==='left'?-1:0},road(a.s))
    peak=Math.max(peak,a.slide);t+=DT
  }
  return {a,t,peak}
}
test('laju turunan sesudah 1,5 detik dari 72 km/jam',()=>{
  for(const [mode,v] of [['gas',87.75],['free',80.23],['0.1',79.07],['brake',57.29]] as const){
    const {a}=run(mode);close(a.v*3.6,v,.6);assert.equal(a.drift,0)
  }
  close(run('gas',s=>({grade:.195+.00125*s,curve:0}),1).a.v*3.6,88.36,.35)
})
test('kemudi kanan 250 ms masih membawa momentum',()=>{
  const {a}=run('pulse');close(a.x,1.06,.035);close(a.lateral,.23,.025)
})
test('ketukan 230 ms lebih dalam dari lepas sesudah 250 ms',()=>{
  close(run('0.23').peak,.48,.05);close(run('0.25').peak,.08,.05);assert.equal(run('0.1',flat,.1,6).peak,0)
})
test('urutan keluar dan kemampuan pulih di tikungan radius 36 m',()=>{
  for(const [mode,t] of [['gas',.85],['free',1.05],['left',1.07],['0.1',1.45]] as const){
    const r=run(mode,bend,1.6,22);assert.ok(r.a.out);close(r.t,t,.045)
  }
  const {a}=run('brake',bend,1.5,22)
  assert.ok(!a.out && a.drift>100);close(a.x,.57,.1);close(a.v*3.6,60.83,.7)
})
test('peringatan mendahului ambang jatuh di kedua tepi',()=>{
  for(const side of [-1,1]){
    const a=new Drive();a.x=side*3.94;a.advance(neutral,flat(0));assert.ok(!a.out && a.warning>0)
    a.x=side*3.96;a.advance(neutral,flat(0));assert.ok(a.out)
  }
})
