import { chromium } from 'playwright'
const chrome=await chromium.launch({channel:'chrome',headless:true})
const page=await chrome.newPage({viewport:{width:1440,height:900}})
let count=0
page.on('pageerror',e=>console.error(e.message.slice(0,450)))
page.on('console',m=>{if(count++<18&&['warning','error'].includes(m.type()))console.log(m.type(),m.text().slice(-650))})
const prefix=process.argv[2]||'inspect'
const shot=async key=>{await page.screenshot({path:'artifacts/'+prefix+'-'+key+'.jpg',type:'jpeg',quality:91})}
try{
 await page.goto('http://127.0.0.1:3210/?uji',{timeout:90000})
 await page.waitForSelector('.menu,.panel',{timeout:50000})
 await page.waitForTimeout(700);await shot('menu')
 console.log(await page.locator('body').innerText(),await page.evaluate(()=>window.gassStats))
 await page.setViewportSize({width:360,height:780});await page.waitForTimeout(500);await shot('phone')
 await page.setViewportSize({width:1152,height:690})
 await page.locator('.race').click();await page.waitForTimeout(2300);await shot('race')
 console.log(await page.evaluate(()=>window.gassStats))
}catch(e){console.log(e.message.slice(0,360));await shot('failure')}
finally{await chrome.close()}
