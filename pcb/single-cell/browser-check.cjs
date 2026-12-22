// Verify the local report with networking disabled.
const assert = require('node:assert/strict');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');

async function main() {
  const browser = await chromium.launch({channel: process.env.BROWSER_CHANNEL || undefined});
  try {
    const page = await browser.newPage({viewport: {width: 1152, height: 910}, offline: true});
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(pathToFileURL(process.argv[2] || 'var/single-cell/review.html').href);
    assert.equal(await page.locator('#cards h3').count(), 2);
    if (process.env.PREVIEW) await page.screenshot({path:process.env.PREVIEW});
    const counts = await page.evaluate(() => {
      const control=id=>document.getElementById(id);
      function change(id,value) {
        control(id).value=value;
        control(id).dispatchEvent(new Event('change',{bubbles:true}));
      }
      function choices(id) {
        return [...control(id).options].filter(o=>!o.disabled).map(o=>o.value);
      }
      function check(expr) { if(!expr) throw new Error('Unexpected output for '+[...document.querySelectorAll('select')].map(s=>s.value)); }
      let times=0, costs=0;
      for (const cell of choices('cell')) {
        change('cell',cell);
        for(const option of choices('path')) {
          change('path',option);
          for(const profile of choices('profile')) {
            change('profile',profile);
            for(const scenario of choices('scenario')) {
              change('scenario',scenario);
              const out=control('cards').textContent;
              check(!/NaN|undefined|Infinity/.test(out+control('rows').textContent));
              check(control('rows').children.length===11 && control('cards').children.length===2);
              check(document.querySelector('#rows tr.active td').textContent.includes(control('cell').selectedOptions[0].text.split(' · ')[0]));
              check(control('cards').querySelectorAll('.fill').length===4);
              if(cell==='P2032'&&option==='revC'&&profile==='relaxed') {
                if (scenario==='noSkip') check(out.includes('Enough modeled charge'));
                if (scenario==='retry') check(out.includes('8 connection attempts'));
                if (scenario==='refused') check(out.includes('Below six months'));
              }
              times++;
            }
          }
          for (const layer of choices('layers')) for (const screw of choices('screws')) {
            change('layers',layer);change('screws',screw);
            check(control('cost').children.length===4);
            check(!/NaN|undefined|Infinity/.test(control('cost').textContent));
            costs++;
          }
        }
      }
      check([...document.images].length===3 && [...document.images].every(i=>i.complete&&i.naturalWidth>0));
      return [times,costs];
    });
    assert.deepEqual(counts,[1848,308]);
    for (const width of [375,650,920]) {
      await page.setViewportSize({width,height:812});
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    }
    assert.deepEqual(errors,[]);
    console.log('Passed 1,848 timing selections, 308 cost selections and three responsive widths offline.');
  } finally { await browser.close(); }
}
main().catch(e=>{console.error(e);process.exitCode=1;});
