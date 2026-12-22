// Playwright test clock: every displayed frame advances by ten physics steps.
// The player input is a series of ordinary keydown and keyup events.
import {chromium} from 'playwright'
import {Race,recommend} from '../src/sim/race.ts'
import {mkdir,writeFile} from 'node:fs/promises'
import assert from 'node:assert/strict'
const root='artifacts/drive'
await mkdir(root,{recursive:true})
const browser=await chromium.launch({channel:'chrome'})
function plan(pace){
  const r=new Race()
  const tape=[]
  let lock=0
  while(r.status==='running'&&r.tick<15000){
    const c=recommend(r.player,r.actors,pace)
    if(c.brake&&r.tick>lock+84)lock=r.tick+80
    c.brake=r.tick<lock;c.steer=Math.round(c.steer)
    tape.push([c.steer,c.brake,c.gas])
    for(let i=0;i<10;i++)r.step(c)
  }
  return {tape,expected:{tick:r.tick,status:r.status,points:r.points}}
}
async function test(width,height,pace,index){
  const page=await browser.newPage({viewport:{width,height},hasTouch:width<1000})
  const errors=[]
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text().slice(0,300))})
  page.on('pageerror',m=>errors.push(m.message))
  const {tape,expected}=plan(pace)
  const shot=async name=>page.screenshot({path:root+'/'+width+'-'+name+'.jpg',quality:91})
  await page.addInitScript(keys=>{
    const native=window.requestAnimationFrame
    let fake=0,last=-1,step=-1
    const buttons=new Set()
    document.addEventListener('click',e=>{
      if(e.target.closest('.race'))step=0
    },true)
    window.requestAnimationFrame=callback=>native.call(window,t=>{
      if(t!==last){
        last=t
        fake+=1000/12+.0001
        if(step>=0){
          const [x,brake,gas]=keys[step++]||[0,false,false]
          for(const [code,down] of Object.entries({ArrowLeft:x<0,ArrowRight:x>0,Space:brake,ArrowUp:gas})){
            if(buttons.has(code)===down)continue
            if(down)buttons.add(code);else buttons.delete(code)
            window.dispatchEvent(new KeyboardEvent(down?'keydown':'keyup',{code,bubbles:true,cancelable:true}))
          }
        }
      }
      callback(fake)
    })
  },tape)
  await page.goto('http://127.0.0.1:3211/?uji')
  await page.waitForSelector('.race',{timeout:60000})
  for(let i=0;i<index;i++)await page.locator('.garage .icon').last().click()
  await shot('menu')
  await page.locator('.race').click()
  for(const s of [80,315,610,910,1260,1510,1655]){
    await page.waitForFunction(s=>window.gassStats?.s>=s||window.gassStats?.status==='crash',s,{timeout:80000})
    const info=await page.evaluate(()=>window.gassStats)
    console.log(width,s,info.tick,info.status,info.points)
    await shot(String(s))
    if(info.status==='crash')break
  }
  await page.waitForSelector('.results',{timeout:50000})
  const info=await page.evaluate(()=>window.gassStats)
  const report={info,expected,errors,text:await page.locator('.panel').innerText()}
  await shot('result')
  await writeFile(root+'/'+width+'.json',JSON.stringify(report,null,2))
  console.log(width,JSON.stringify(report))
  await page.locator('.panel .primary').click()
  await page.waitForSelector('.hud')
  await page.close()
  assert.equal(info.status,expected.status)
  assert.equal(info.points,expected.points)
  assert.equal(info.tick,expected.tick)
  assert.equal(errors.length,0)
}
try{
 for(const row of [[1440,900,.9,0],[360,780,.79,2],[768,1024,.86,1]]){
   if(process.argv.length>2&&!process.argv.slice(2).includes(String(row[0])))continue
   await test(...row)
 }
}finally{await browser.close()}
