// The only input is a real snapshot of this CI runner. Never publish the raw fixture.
import {chromium} from 'playwright'
import {preview} from 'vite'
import {readFile} from 'node:fs/promises'
import assert from 'node:assert/strict'
const data=JSON.parse(await readFile('measured.json','utf8'))
assert(data.memory>0 && data.processes.length && data.adapters.length)
const server=await preview({preview:{host:'127.0.0.1',port:4191,strictPort:true}})
const browser=await chromium.launch()
try {
  const page=await browser.newPage({viewport:{width:1280,height:840}})
  const errors=[]
  page.on('pageerror',err=>errors.push(String(err)))
  await page.addInitScript(sample=>{
    window.__TAURI_INTERNALS__={invoke:async(command)=>{
      if(command==='poll')return {sample,retention:0}
      if(command==='rendered')return
      throw Error('Unexpected command '+command)
    }}
  },data)
  await page.goto('http://127.0.0.1:4191')
  await page.locator('.metrics').waitFor({timeout:8000})
  assert.equal(await page.locator('.metric').count(),4)
  assert.equal(await page.locator('.metric.ram strong').textContent(),data.point.ram.toFixed(1)+'%')
  await page.locator('[data-action="pause"]').click()
  assert.equal(await page.locator('.indicator').textContent(),'Pauza')
  const go=async name=>page.locator('[data-nav="'+name+'"]').click()
  for (const width of [1280,820]) {
    await page.setViewportSize({width,height:800})
    for(const name of ['dashboard','system','network','connections','history','settings']) {
      await go(name)
      await page.locator('article .card').first().waitFor({timeout:4000})
      assert(await page.locator('main').evaluate(el=>el.scrollWidth<=el.clientWidth+1),name+' overflow at '+width)
      if(name==='connections') {
        await page.locator('article input[type="search"]').fill('pid:0')
        assert.equal(await page.locator('tbody tr').count(),0)
      }
    }
  }
  await page.locator('.prefs select').first().selectOption('en')
  assert.equal(await page.locator('h1').textContent(),'Settings')
  await page.keyboard.press('Control+k')
  const search=page.locator('dialog[open] input')
  await search.waitFor({state:'visible', timeout:5000})
  assert(await search.evaluate(el=>el===document.activeElement))
  await search.fill('Overview')
  await page.locator('.palette>button').filter({hasText:'Overview'}).first().waitFor({timeout:5000})
  await search.press('Enter')
  await page.getByRole('heading',{name:'Overview',exact:true}).waitFor({timeout:5000})
  assert.equal(await page.locator('h1').textContent(),'Overview')
  await page.keyboard.press('Control+k')
  await search.fill('pid:0')
  await search.press('Enter')
  await page.getByRole('heading',{name:'Connections',exact:true}).waitFor({timeout:5000})
  assert.equal(await page.locator('input[type="search"]:visible').inputValue(),'pid:0')
  assert.deepEqual(errors,[])
  console.log('UI: real runner snapshot, navigation, pause, search, translation and two widths passed')
} finally {
  await browser.close()
  server.httpServer.close()
}
