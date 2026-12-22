import { test } from 'node:test'
import assert from 'node:assert/strict'
import {Race, playback, recommend} from '../src/sim/race.ts'

test('empat aliran masukan dengan tempo berbeda dapat diputar ulang',()=>{
  const snapshots=[.76,.86,.90,.96].map((pace,i)=>{
    const g=new Race(37,i===3?3:0)
    let release=0
    while(g.status==='running' && g.tick<12000){
      const u=recommend(g.player,g.actors,pace)
      if(u.brake&&g.tick>=release+84)release=g.tick+81
      u.steer=Math.round(u.steer)
      u.brake=g.tick<release
      g.step(u)
    }
    const replay=playback(JSON.parse(JSON.stringify(g.replay)))
    assert.equal(replay.points,g.points)
    assert.equal(replay.status,g.status)
    assert.equal(replay.gap,g.gap)
    assert.deepEqual(replay.player,g.player)
    return g.status
  })
  assert.ok(snapshots.includes('won') && snapshots.includes('lost'))
})
test('putar ulang berhenti pada langkah kecelakaan yang sama',()=>{
  const r=new Race()
  for(let i=0;i<1100;i++)r.step({steer:0,gas:true,brake:false})
  const replay=playback(r.replay)
  assert.equal(replay.status,'crash')
  assert.equal(replay.tick,r.tick)
  assert.throws(()=>playback({...r.replay,version:'wrong'}))
})
