// Optional offline UI regression. The Python suite checks the input files.
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { resolve } = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

async function waveforms(page) {
  // All fields in this table are numbers or simple identifiers.
  const csv = readFileSync(resolve(__dirname, 'supply/burst.csv'), 'utf8');
  const [header, ...rows] = csv.trim().split(/\r?\n/).map(line => line.split(','));
  const seen = new Set();
  for (const row of rows) {
    const r = Object.fromEntries(header.map((name, i) => [name, row[i]]));
    await page.selectOption('#branch', r.option);
    await page.selectOption('#source', r.OC_V);
    await page.selectOption('#bulk', r.each_uF);
    const low = Number(r.overall_V);
    const status = Number(r.cuts) ? 'Hardware cutoff' :
      low <= 2.3 ? 'Warning crossed' : 'Above warning in this trial';
    assert.equal(await page.textContent('#status'), status);
    assert.ok((await page.textContent('#floor')).includes('Minimum ' + low.toFixed(3) + ' V'));
    const path = await page.getAttribute('#chart path', 'd');
    assert.ok(path && path.length > 200);
    assert.doesNotMatch(path, /NaN|undefined|Infinity/);
    seen.add([r.option, r.OC_V, r.each_uF].join('/'));
  }
  assert.equal(seen.size, 24);
}

async function comparison(page) {
  const options = id => page.locator(id + ' option').evaluateAll(items => items.map(i => i.value));
  const rows = page.locator('#rows tr');
  assert.match(await rows.nth(2).innerText(), /0\.40/);
  let count = 0;
  for (const shell of await options('#pack')) {
    await page.selectOption('#pack', shell);
    if (shell === 'stacked') assert.match(await rows.nth(2).innerText(), /-0\.20/);
    const resistances = await options('#ohm');
    assert.equal(resistances.length, shell === 'tall' ? 1 : 2);
    for (const resistance of resistances) {
      await page.selectOption('#ohm', resistance);
      for (const layers of ['2', '4']) {
        await page.selectOption('#layers', layers);
        for (const quantity of ['3', '10', '50']) {
          await page.selectOption('#qty', quantity);
          const lines = await rows.allTextContents();
          assert.equal(lines.length, 5);
          for (const line of lines) {
            assert.doesNotMatch(line, /NaN|undefined|Infinity/);
            assert.match(line, /\$\d+\.\d{2}$/);
          }
          count++;
        }
      }
    }
  }
  assert.equal(count, 66);
}

async function main() {
  const file = process.argv[2] || 'var/architecture/comparison.html';
  const browser = await chromium.launch({ channel: process.env.BROWSER_CHANNEL || undefined });
  try {
    const page = await browser.newPage({ viewport: { width: 1260, height: 940 }, offline: true });
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(pathToFileURL(resolve(file)).href);
    await waveforms(page);
    await comparison(page);
    await page.setViewportSize({ width: 375, height: 812 });
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    assert.equal(await page.locator('img').count(), 8);
    assert.ok(await page.evaluate(() => [...document.images].every(i => i.complete && i.naturalWidth)));
    assert.deepEqual(errors, []);
    console.log('Passed 24 waveforms, 66 filter combinations, eight diagrams and mobile width offline.');
  } finally {
    await browser.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
