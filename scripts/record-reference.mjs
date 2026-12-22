import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';

const root = process.cwd();
const output = path.join(root, 'artifacts/reference');
const url = 'http://127.0.0.1:5198/?warm=0&scale=0.8';
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
await mkdir(output, { recursive: true });
const server = spawn('python', ['-B', '-m', 'http.server', '5198', '--bind', '127.0.0.1', '--directory', path.resolve('../d')], { windowsHide: true, stdio: 'ignore' });
let browser;
const events = [];
let current;
function log(event, details = {}) {
  const item = { clip: current?.name, at: current ? Number(((performance.now() - current.start) / 1000).toFixed(3)) : null, event, ...details };
  events.push(item);
  console.log(JSON.stringify(item));
}

async function record(name, session) {
  const child = spawn('ffmpeg', ['-hide_banner', '-loglevel', 'warning', '-y', '-f', 'image2pipe', '-c:v', 'mjpeg', '-framerate', '30', '-i', 'pipe:0', '-vf', 'scale=960:540', '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '20', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', path.join(output, name + '.mp4')], { windowsHide: true, stdio: ['pipe', 'ignore', 'inherit'] });
  const done = new Promise((resolve, reject) => { child.once('error', reject); child.once('exit', code => code === 0 ? resolve() : reject(new Error('ffmpeg exit ' + code))); });
  const start = performance.now();
  let frame, frameCount = 0, samples = 0;
  current = { name, start };
  function emitUntil(now) {
    if (!frame) return;
    const expected = Math.floor((now - start) * 30 / 1000);
    while (frameCount < expected) {
      child.stdin.write(frame);
      frameCount++;
    }
  }
  const onFrame = packet => {
    session.send('Page.screencastFrameAck', { sessionId: packet.sessionId }).catch(() => {});
    emitUntil(performance.now());
    frame = Buffer.from(packet.data, 'base64');
    samples++;
  };
  session.on('Page.screencastFrame', onFrame);
  await session.send('Page.startScreencast', { format: 'jpeg', quality: 88, maxWidth: 960, maxHeight: 540, everyNthFrame: 1 });
  return async () => {
    emitUntil(performance.now());
    await session.send('Page.stopScreencast');
    session.off('Page.screencastFrame', onFrame);
    child.stdin.end();
    await done;
    log('recording completed', { frameCount, samples, duration: frameCount / 30 });
    current = undefined;
  };
}

try {
  await sleep(800);
  browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true, args: ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--disable-gpu-sandbox', '--disable-dev-shm-usage'] });
  const context = await browser.newContext({ viewport: { width: 960, height: 540 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  page.on('pageerror', error => log('pageerror', { message: error.message }));
  page.on('console', message => { if (['error', 'warning'].includes(message.type())) log(message.type(), { message: message.text().slice(0, 400) }); });
  page.on('requestfailed', request => log('request failed', { url: request.url(), error: request.failure()?.errorText }));
  const session = await context.newCDPSession(page);
  await page.goto(url, { waitUntil: 'domcontentloaded' });
  await page.waitForFunction(() => document.querySelector('#msg') && !document.querySelector('#msg').textContent.trim(), { timeout: 90000 });
  await sleep(1000);
  console.log('ready', await page.locator('body').innerText());
  const clock = async () => {
    const value = await page.locator('#clock').innerText({ timeout: 1000 });
    return parseFloat(value);
  };
  const until = async t => {
    const end = performance.now() + 30000;
    while (await clock() < t) {
      if (performance.now() > end) throw new Error('clock timeout at ' + await clock());
      await sleep(30);
    }
  };
  const key = async (action, name) => {
    await page.keyboard[action](name);
    log(action, { key: name, clock: await clock() });
  };
  const state = async label => log(label, { body: (await page.locator('body').innerText()).slice(0, 900), clock: await clock() });
  // First run: a steering input followed by the downhill crash without pausing.
  let stop = await record('crash', session);
  await sleep(400);
  await key('down', 'ArrowUp');
  await until(4.3);
  await key('down', 'ArrowRight');
  await sleep(420);
  await key('up', 'ArrowRight');
  await until(6.6);
  await key('up', 'ArrowUp');
  await state('after steering');
  await sleep(6500);
  await state('final crash');
  await page.screenshot({ path: path.join(output, 'crash-final.png') });
  await stop();

  // Second run: release throttle, change heading and apply brakes twice.
  await page.keyboard.press('r');
  await sleep(400);
  stop = await record('descent-brake-slide', session);
  await sleep(400);
  await key('down', 'ArrowUp');
  await until(3.9);
  await key('up', 'ArrowUp');
  await key('down', 'ArrowRight');
  await sleep(350);
  await key('up', 'ArrowRight');
  await key('down', 'Space');
  await sleep(1480);
  await key('up', 'Space');
  await state('first brake released');
  await until(7.5);
  await key('down', 'Space');
  await sleep(1100);
  await key('up', 'Space');
  await state('second brake released');
  await sleep(3800);
  await state('final descent');
  await page.screenshot({ path: path.join(output, 'descent-final.png') });
  await stop();
} finally {
  await browser?.close();
  server.kill();
  await writeFile(path.join(output, 'events.json'), JSON.stringify(events, null, 2));
}
