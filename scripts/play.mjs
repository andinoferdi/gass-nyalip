import { chromium } from 'playwright'
import { mkdir,writeFile } from 'node:fs/promises'
import { spawn } from 'node:child_process'
import assert from 'node:assert/strict'
const output='artifacts/play'
await mkdir(output,{recursive:true})
const browser=await chromium.launch({channel:'chrome'})
const url='http://127.0.0.1:3211/?uji'
const shot=(page,name)=>page.screenshot({path:output+'/'+name+'.jpg',quality:92})
const reports=[]
async function open(w,h,isTouch=false){
 const page=await browser.newPage({viewport:{width:w,height:h},hasTouch:isTouch,isMobile:isTouch})
 const log={w,h,errors:[],warnings:[]}
 reports.push(log)
 page.on('pageerror',e=>log.errors.push(e.message))
 page.on('console',e=>{if(e.type()==='error')log.errors.push(e.text().slice(0,260));if(e.type()==='warning')log.warnings.push(e.text().slice(0,120))})
 await page.addInitScript(()=>{
   window.timings=[]
   const sample=t=>{
     const s=window.gassStats
     if(s?.mode==='drive'&&s.status==='running'&&s.tick>10)window.timings.push([t,s.tick,s.v,s.slide,s.calls,s.triangles])
     requestAnimationFrame(sample)
   };requestAnimationFrame(sample)
   const Original=window.AudioContext
   window.AudioContext=class extends Original{
     constructor(...args){
       super(...args)
       const dest=this.createMediaStreamDestination(),ctx=this
       const old=AudioNode.prototype.connect
       AudioNode.prototype.connect=function(node,...rest){
         if(node===ctx.destination)old.call(this,dest)
         return old.call(this,node,...rest)
       }
       const chunks=[],recorder=new MediaRecorder(dest.stream)
       recorder.ondataavailable=e=>chunks.push(e.data)
       window.stopRec=()=>new Promise(resolve=>{
         recorder.onstop=async()=>resolve(Array.from(new Uint8Array(await new Blob(chunks).arrayBuffer())))
         recorder.stop()
       })
       recorder.start()
     }
   }
 })
 await page.goto(url,{waitUntil:'domcontentloaded'})
 await shot(page,'load-'+w)
 await page.waitForSelector('.race',{timeout:60000})
 await page.waitForTimeout(500)
 Object.assign(log,await page.evaluate(()=>{
   const gl=document.querySelector('canvas').getContext('webgl2')
   const debug=gl.getExtension('WEBGL_debug_renderer_info')
   return {bytes:performance.getEntriesByType('resource').concat(performance.getEntriesByType('navigation')).reduce((n,r)=>n+r.transferSize,0),
     gpu:debug?gl.getParameter(debug.UNMASKED_RENDERER_WEBGL):gl.getParameter(gl.RENDERER),menuMs:Math.round(performance.now()),actual:[innerWidth,innerHeight]}
 }))
 console.log('loaded',JSON.stringify(log))
 return {page,log}
}
async function perf(page,log){
 const samples=await page.evaluate(()=>window.timings)
 const deltas=samples.slice(1).map((x,i)=>x[0]-samples[i][0]).sort((a,b)=>a-b)
 const sum=deltas.reduce((a,b)=>a+b,0)
 Object.assign(log,{frames:deltas.length,fps:Math.round(10000*deltas.length/sum)/10,
  medianMs:deltas[Math.floor(deltas.length/2)],p95Ms:deltas[Math.floor(deltas.length*.95)],maxSlide:Math.max(...samples.map(x=>x[3])),
  maxCalls:Math.max(...samples.map(x=>x[4])),maxTri:Math.max(...samples.map(x=>x[5]))})
 console.log('performance',JSON.stringify(log))
 await writeFile(output+'/timings-'+log.w+'.json',JSON.stringify(samples))
}
async function film(page,file){
 const session=await page.context().newCDPSession(page)
 const encoder=spawn('ffmpeg',['-loglevel','error','-y','-f','image2pipe','-c:v','mjpeg','-framerate','30','-i','pipe:0','-an','-pix_fmt','yuv420p','-c:v','libx264','-preset','veryfast','-crf','18','-movflags','+faststart',output+'/'+file+'.mp4'],{windowsHide:true,stdio:['pipe','ignore','inherit']})
 const done=new Promise((resolve,reject)=>{encoder.on('exit',code=>code?reject(Error('ffmpeg '+code)):resolve());encoder.on('error',reject)})
 let n=0,frame,samples=0
 const start=performance.now()
 const flush=()=>{while(frame&&n<(performance.now()-start)*.03){encoder.stdin.write(frame);n++}}
 session.on('Page.screencastFrame',packet=>{
   session.send('Page.screencastFrameAck',{sessionId:packet.sessionId}).catch(()=>{})
   flush();frame=Buffer.from(packet.data,'base64');samples++
 })
 await session.send('Page.startScreencast',{format:'jpeg',quality:88,maxWidth:960,maxHeight:540,everyNthFrame:1})
 return async()=>{
   await session.send('Page.stopScreencast');flush();await session.detach()
   encoder.stdin.end();await done;console.log('clip',file,n,samples)
 }
}
async function phone(){
 const {page,log}=await open(360,780,true)
 const tap=async selector=>page.locator(selector).tap()
 await tap('.tools button:nth-child(2)');await shot(page,'settings-phone')
 await page.locator('select').selectOption('low')
 await tap('input[type=checkbox]');await tap('.panel .primary')
 await tap('.garage button[aria-label="Mobil berikutnya"]')
 await shot(page,'pickup-phone');await tap('.race')
 await page.waitForSelector('.hud')
 const session=await page.context().newCDPSession(page)
 const touch=async(...names)=>{
   const points=await Promise.all(names.map(async(name,i)=>{
     const rect=await page.locator('.pedal.'+name).boundingBox()
     return {x:rect.x+rect.width/2,y:rect.y+rect.height/2,id:i+1}
   }))
   await session.send('Input.dispatchTouchEvent',{type:names.length?'touchStart':'touchEnd',touchPoints:points})
 }
 await touch('gas');await page.waitForTimeout(1600);await touch()
 await touch('brake','right');await page.waitForTimeout(850)
 await shot(page,'touch-drift');await touch()
 await tap('.hudTop button');await shot(page,'pause-phone')
 const t=await page.locator('.panel h2').innerText();assert.match(t,/jeda/i)
 await tap('.panel .primary');await page.waitForTimeout(150)
 await touch('left','gas');await page.waitForSelector('.skip',{timeout:16000})
 await touch();await shot(page,'crash-phone');await tap('.skip')
 await shot(page,'result-phone');await tap('.panel .primary')
 await page.waitForSelector('.hud')
 await perf(page,log)
 assert.ok(log.maxSlide>.3)
 await page.close()
}
async function desktop(){
 const {page,log}=await open(1440,900)
 await shot(page,'menu')
 await page.keyboard.press('ArrowRight');await page.waitForTimeout(280);await shot(page,'pickup')
 await page.keyboard.press('ArrowRight');await page.waitForTimeout(280);await shot(page,'angkot')
 await page.keyboard.press('ArrowRight');await page.keyboard.press('Enter')
 await page.waitForSelector('.hud')
 await page.keyboard.down('ArrowUp');await page.waitForTimeout(3700)
 await page.keyboard.up('ArrowUp');await page.keyboard.down('Space');await page.waitForTimeout(1100)
 await page.keyboard.up('Space');await page.waitForTimeout(500)
 await perf(page,log)
 await page.keyboard.press('p');await page.waitForSelector('.panel')
 await shot(page,'pause')
 await page.locator('.panel .plain').click()
 await page.locator('.tools button').first().click()
 assert.ok(await page.getByLabel('Nyalakan suara').count())
 await page.locator('.tools button').first().click()
 await page.locator('.tools button').last().click()
 await page.locator('select').selectOption('high');await shot(page,'settings')
 await page.keyboard.press('Escape')
 await page.reload()
 await page.waitForSelector('.race',{timeout:60000})
 assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('gass-v1')).quality),'high')
 await page.close()
}
async function movies(){
 const {page,log}=await open(960,540)
 const until=async tick=>page.waitForFunction(n=>window.gassStats.tick>=n||window.gassStats.status==='crash',tick,{timeout:24000})
 let stop=await film(page,'descent')
 await page.keyboard.down('ArrowUp')
 await until(420)
 await page.keyboard.up('ArrowUp');await page.keyboard.down('Space');await until(574)
 await page.keyboard.up('Space');await until(724)
 await page.keyboard.down('ArrowRight');await page.waitForTimeout(230);await page.keyboard.up('ArrowRight')
 await until(950);await page.keyboard.down('Space');await until(1100);await page.keyboard.up('Space')
 await until(1350)
 await stop()
 await page.keyboard.press('r')
 stop=await film(page,'crash')
 await page.keyboard.down('ArrowUp')
 await page.waitForSelector('.skip',{timeout:20000});await page.keyboard.up('ArrowUp')
 log.crash=await page.evaluate(()=>window.gassStats)
 await page.waitForTimeout(570);await shot(page,'crash')
 await page.waitForTimeout(820);await shot(page,'landing')
 await page.waitForSelector('.results',{timeout:12000})
 await stop()
 await writeFile(output+'/sound.webm',Buffer.from(await page.evaluate(()=>window.stopRec())))
 await shot(page,'result')
 await perf(page,log)
 await page.close()
}
try{
 for(const fn of [phone,desktop,movies]){
   if(process.argv.length>2&&!process.argv.includes(fn.name))continue
   await fn()
   await writeFile(output+'/'+fn.name+'.json',JSON.stringify(reports.at(-1),null,2))
 }
 assert.ok(reports.every(log=>!log.errors.length))
}finally{await browser.close()}
