// Invoke with PLAYWRIGHT_PATH pointing at an existing Playwright module if outside the app.
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { mkdirSync, writeFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { driveInputs } from "../tests/drive-inputs.mjs";
const { chromium }=createRequire(import.meta.url)(process.env.PLAYWRIGHT_PATH || "playwright");
const run=process.argv[2] || "check";
const folder="artifacts/"+run;
mkdirSync(folder,{recursive:true});
const cases={"desktop":[1440,900],"phone":[360,780],"tablet":[768,1024]};
const captures=[];
const errors=[];
const browser=await chromium.launch({channel:"chrome",headless:true,args:["--enable-unsafe-swiftshader","--disable-background-timer-throttling"]});
try {
  const touch=run.startsWith("touch");
  const page=await browser.newPage({viewport:{width:1440,height:900},hasTouch:touch});
  if(process.env.STATIC_PASS) {
    await page.route("http://127.0.0.1:3174/**",async route=>{
      const path=new URL(route.request().url()).pathname;
      let file;
      if(path==="/") file=".next/server/app/index.html";
      else if(path==="/favicon.ico") file="src/app/favicon.ico";
      else if(path.startsWith("/_next/static/")) file=".next/"+path.slice(7);
      else if(path.startsWith("/pass/")) file="public"+path;
      if(!file||file.includes("..")) return route.abort();
      return route.fulfill({path:resolve(file)});
    });
  }
  page.setDefaultTimeout(60000);
  page.on("pageerror",e=>{ console.error(e.message.slice(0,800)); errors.push(e.message); });
  page.on("console",m=>{if(m.type()==="error"||m.type()==="warning")console.log(m.type(),m.text().slice(0,950));if(m.type()==="error")errors.push(m.text())});
  page.on("response",r=>{if(r.status()>=400)errors.push(r.url()+" "+r.status());});
  const image=async(state)=>{
    const path=folder+"/"+state;
    if(state==="drive-912"||state==="pause"||state==="crash") await page.waitForTimeout(350);
    await page.screenshot({path:path+".jpg",quality:93,timeout:90000});
    const stats=await page.evaluate(()=>{
      const gl=document.querySelector("canvas").getContext("webgl2"), ext=gl?.getExtension("WEBGL_debug_renderer_info");
      return { ...document.querySelector("main").dataset,renderer:ext?gl.getParameter(ext.UNMASKED_RENDERER_WEBGL):"unknown",
        hud:["time","speed","score","distance","outcome"].map(k=>document.getElementById(k).textContent),
        width:innerWidth,height:innerHeight,overflow:document.documentElement.scrollWidth>innerWidth };
    });
    console.log(state,JSON.stringify(stats));
    captures.push({state,report:path+".json"});
    writeFileSync(path+".json",JSON.stringify(stats,null,2));
    return stats;
  };
  await page.goto(process.env.PASS_URL||"http://127.0.0.1:3174/",{waitUntil:"domcontentloaded"});
  await page.waitForSelector("main:not([data-mode=loading])",{timeout:100000});
  const initial=await image("desktop");
  assert.equal(initial.mode,"ready");
  if(run.startsWith("timing")){
    await page.keyboard.press("Enter");
    await page.waitForTimeout(900);
    const sample=await page.evaluate(()=>new Promise(resolve=>{
      const samples=[];
      let last=0;
      function tick(now) {
        if(last) samples.push(now-last);
        last=now;
        if(samples.length<120 && document.querySelector("main").dataset.mode==="racing")
          return requestAnimationFrame(tick);
        samples.sort((a,b)=>a-b);
        resolve({width:document.querySelector("canvas").width,frames:samples.length,
          average:samples.reduce((a,b)=>a+b,0)/samples.length,median:samples[Math.floor(samples.length*.5)],
          p95:samples[Math.floor(samples.length*.95)]});
      }
      requestAnimationFrame(tick);
    }));
    console.log("Frame intervals in ms",sample);
    writeFileSync(folder+"/timing.json",JSON.stringify(sample,null,2));
    await image("coast");
  } else if(run.startsWith("replay")){
    // Step only the browser clock. All driving still goes through the keyboard handlers.
    await page.keyboard.press("m");
    const {controls}=driveInputs();
    await page.evaluate(()=>{
      const pending=new Map();
      let id=0,now=1000;
      window.requestAnimationFrame=cb=>{pending.set(++id,cb);return id;};
      window.cancelAnimationFrame=i=>pending.delete(i);
      window.driveTick=(controls)=>{
        for(const cmd of controls) {
          now+=100;
          for(const [code,held] of Object.entries({KeyW:cmd.throttle,KeyA:cmd.steer===-1,KeyD:cmd.steer===1,KeyS:cmd.brake})) {
            window.dispatchEvent(new KeyboardEvent(held?"keydown":"keyup",{code}));
          }
          const callbacks=[...pending.values()];
          pending.clear();
          for(const cb of callbacks) cb(now);
        }
        return document.querySelector("main").dataset.mode;
      };
    });
    await page.keyboard.press("Enter");
    await page.evaluate(()=>window.driveTick([{}]));
    let start=0;
    for(const end of [33,74,147,320,510,712,894,912]) {
      const mode=await page.evaluate(inputs=>window.driveTick(inputs),controls.slice(start,end));
      const shot=await image("drive-"+end);
      assert.equal(mode,end===912?"finished":"racing");
      if(end===912) {
        assert.equal(shot.hud[4],"You won");
        assert.equal(shot.hud[2],"3,627");
      }
      start=end;
    }
  } else if(run==="first"||run.startsWith("visual")) {
    await page.keyboard.press("c");
    await image("wide");
    await page.keyboard.press("c");
    await image("front");
  } else {
    for(const device of ["phone","tablet","desktop"]){
      const [width,height]=cases[device];
      await page.setViewportSize({width,height});
      await page.waitForTimeout(500);
      if(device!=="desktop") await image(device);
      if(device==="phone") {
        if(touch) await page.getByLabel("Accelerate").tap();
        else await page.getByLabel("Accelerate").click();
        await page.waitForSelector('[data-mode=racing]');
        await image("touch-play");
        await page.keyboard.press("r");
      }
    }
    await page.keyboard.press("m");
    assert.equal(await page.getByLabel("Toggle sound").getAttribute("aria-pressed"),"false");
    await page.keyboard.down("w");
    await page.waitForFunction(()=>Number(document.getElementById("speed").textContent)>69);
    const moving=await image("active");
    assert.equal(moving.mode,"racing");
    await page.keyboard.press("Escape");
    await page.keyboard.up("w");
    assert.equal((await image("pause")).mode,"paused");
    await page.getByText("Resume",{exact:true}).click();
    await page.keyboard.down("ArrowRight");
    await page.waitForSelector('[data-mode=crashed]',{timeout:120000});
    await page.keyboard.up("ArrowRight");
    await image("crash");
    await page.keyboard.press("r");
    assert.deepEqual((await image("retry")).hud.slice(0,4),initial.hud.slice(0,4));
    await page.keyboard.press("c");
    await image("wide");
    await page.keyboard.press("c");
    await image("front");
  }
  assert.deepEqual(errors,[]);
} finally {
  writeFileSync(folder+"/evidence.json",JSON.stringify({version:1,runId:run,captures,errors},null,2));
  await browser.close();
}
