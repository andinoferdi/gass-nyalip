import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Race} from '../src/sim/race.ts'
import {FINISH} from '../src/sim/route.ts'
function obstacle(kind:string,x=0,v=0){
  const r=new Race();r.player.x=0;r.actors=[{kind,s:1,x,v}]
  return r
}
test('kontak lalu lintas dua arah dan parkir mengakhiri balapan',()=>{
  for(const v of [-15,0,11]){
    const r=obstacle('traffic',1.78,v);r.step();assert.equal(r.status,'crash')
  }
})
test('celah 12 cm aman, dihitung sekali, rangkaian berakhir',()=>{
  const r=obstacle('traffic',1.92);r.step();assert.equal(r.status,'running')
  for(let i=0;i<10;i++)r.step()
  assert.equal(r.chain,1);const pts=r.points;assert.ok(pts>0)
  for(let i=0;i<570;i++)r.step()
  assert.equal(r.points,pts);assert.equal(r.chain,0)
})
test('senggolan lawan mendorong tanpa langsung gagal',()=>{
  const r=new Race();r.rival.s=0;r.rival.x=r.player.x+1
  r.step();assert.ok(r.player.lateral<0);assert.equal(r.status,'running')
})
test('kerikil dan kerucut memperlambat, batu besar menjatuhkan',()=>{
  const r=obstacle('pebble'),q=obstacle('cone'),b=obstacle('rock')
  for(const a of [r,q,b])a.step()
  assert.ok(r.player.v<20 && q.player.v<r.player.v)
  assert.equal(b.status,'crash')
})
test('finis mendahului lawan menang tanpa syarat poin',()=>{
  const r=new Race();r.player.s=FINISH-.05;r.step()
  assert.equal(r.status,'won')
})
