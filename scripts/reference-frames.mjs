// Comparison only. Keep the supplied game and its files outside the app.
import {createRequire} from "node:module";
import {mkdirSync, writeFileSync} from "node:fs";
import {resolve, sep} from "node:path";
const {chromium} = createRequire(import.meta.url)(process.env.PLAYWRIGHT_PATH || "playwright");
const dir = resolve(process.argv[2] || "../d");
const destination = "artifacts/canyon-reference";
mkdirSync(destination,{recursive:true});
const browser=await chromium.launch({channel:"chrome",headless:true});
try {
  const page=await browser.newPage({ viewport:{width:1440,height:900} });
  page.on("pageerror",err=>console.error(err.message.slice(0,250)));
  page.on("console",msg=>{ if(msg.type()==="error") console.log(msg.text().slice(0,220)); });
  await page.route("**/*",route=>{
    const url=new URL(route.request().url());
    const file=resolve(dir,"."+url.pathname);
    if(url.origin!=="http://localhost:3180" || !file.startsWith(dir+sep)) return route.abort();
    return route.fulfill({path:file});
  });
  await page.goto("http://localhost:3180/index.html?run=canyon&step=1&w=1440&h=900");
  await page.waitForFunction(()=>window.GAME||window.GPUERR,null,{timeout:105000});
  const failure=await page.evaluate(()=>window.GPUERR);
  if(failure) throw Error(failure.slice(0,260));
  for(const time of [0,5,14,32,51]) {
    const {url,info}=await page.evaluate(t=>window.GAME.shot(t),time);
    console.log(time,info);
    writeFileSync(destination+"/view-"+time+".jpg",Buffer.from(url.split(",")[1],"base64"));
  }
} finally {
  await browser.close();
}
