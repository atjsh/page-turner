// Test only local Astro build output. The server listens on a loopback port for this run.
const {chromium} = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');
const {once} = require('node:events');

async function run() {
  const dir = path.resolve(__dirname, '../../website/dist');
  const preview = path.resolve(__dirname, '../../var/cr2032/site');
  fs.mkdirSync(preview, {recursive:true});
  const serve = http.createServer((req,res) => {
    const base = '/page-turner/';
    const url = new URL(req.url, 'http://localhost').pathname;
    const file = path.join(dir, url.slice(base.length) || 'index.html');
    if (!url.startsWith(base) || !file.startsWith(dir + path.sep) || !fs.existsSync(file)) {
      res.writeHead(404).end();
      return;
    }
    const content = {'.html':'text/html; charset=utf-8','.js':'text/javascript','.json':'application/json',
      '.mjs':'text/javascript','.avif':'image/avif','.css':'text/css','.webp':'image/webp','.glb':'model/gltf-binary','.mp4':'video/mp4','.png':'image/png','.jpg':'image/jpeg'};
    res.writeHead(200, {'Content-Type':content[path.extname(file)] || 'application/octet-stream', 'Content-Length':fs.statSync(file).size});
    fs.createReadStream(file).pipe(res);
  });
  serve.listen(0,'127.0.0.1');
  await once(serve,'listening');
  let browser;
  try {
    const url = 'http://127.0.0.1:' + serve.address().port + '/page-turner/';
    browser = await chromium.launch({channel:process.env.BROWSER_CHANNEL || undefined,
      args:['--enable-unsafe-swiftshader','--use-angle=swiftshader']});
    for (const width of [1280,390]) {
      const page = await browser.newPage({viewport:{width,height:width===390 ? 844 : 910},reducedMotion:'reduce'});
      const errors = [];
      page.on('pageerror', e=>errors.push(String(e)));
      page.on('response', r=>{if (r.status()>=400) errors.push(r.url())});
      await page.route('**/*',route=>route.request().url().startsWith(url) ? route.continue() : route.abort());
      await page.goto(url);
      await page.waitForSelector('#launch');
      assert((await page.locator('body').innerText()).includes('44 × 37.5 × 20.8'));
      const controls = page.locator('input[name=view]');
      assert.equal(await controls.count(),10);
      async function verifyImage(selector) {
        const img = page.locator(selector);
        assert.equal(await img.count(),1);
        await img.scrollIntoViewIfNeeded();
        await img.evaluate(async el => {await el.decode(); if (!el.naturalWidth) throw Error('empty image')});
        const box = await img.boundingBox();
        assert(box.x>=-1 && box.x+box.width<=width+1);
      }
      for (let j=0;j<10;j++) {
        await controls.nth(j).check();
        await verifyImage('.gallery figure:visible img');
      }
      await controls.nth(0).check();
      await page.evaluate(()=>scrollTo(0,0));
      await page.screenshot({path:path.join(preview,width+'-gallery.png')});
      await page.click('#launch');
      await page.waitForSelector('#explorer:not([hidden])',{timeout:45000});
      assert.equal(await page.locator('#parts button').count(),91);
      assert.equal((await page.locator('#size').innerText()).trim(),'44 × 37.5 × 20.8 mm');
      await page.selectOption('#material','clear');
      await page.click('#exploded');
      assert.equal(await page.locator('#exploded').getAttribute('aria-pressed'),'true');
      await page.fill('#find','retainer');
      assert.equal(await page.locator('#parts button:visible').count(),2);
      await page.locator('#parts button:visible').first().click();
      await page.click('#isolate');
      assert.match(await page.locator('#selected').innerText(),/Split retainer/);
      await page.click('#assembled');
      await page.click('#back');
      for (let i=0;i<3;i++) {
        await page.locator('input[name=finish]').nth(i).check();
        for (let j=0;j<2;j++) {
          await page.locator('#rear').setChecked(Boolean(j));
          await verifyImage('.photos img:visible');
        }
      }
      await page.locator('video').evaluate(async video=>{
        await new Promise((resolve,reject)=>{
          video.onloadedmetadata=resolve;
          video.onerror=()=>reject(Error('video metadata'));
          video.load();
        });
        if(video.videoWidth!==1280 || video.videoHeight!==720 || Math.abs(video.duration-20)>.02)
          throw Error('video size or timing');
      });
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth <= innerWidth),true);
      assert.deepEqual(errors,[]);
      await page.close();
      console.log(width+' px passed. 10 views, 91-part model, both retainers, 6 portraits and 20 s film.');
    }
  } finally {
    if(browser) await browser.close();
    serve.closeAllConnections();
    serve.close();
  }
}
run().catch(e=>{console.error(e);process.exitCode=1;});
