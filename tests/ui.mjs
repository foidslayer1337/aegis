// The only input is a real snapshot of this CI runner. Never publish the raw fixture.
import {chromium} from 'playwright'
import {preview} from 'vite'
import {readFile} from 'node:fs/promises'
import assert from 'node:assert/strict'
const data=JSON.parse(await readFile('measured.json','utf8'))
const tracked=data.sockets.find(socket=>socket.observed_ms>=1000)
assert(tracked)
assert(data.lan.neighbors_ok && data.lan.routes_ok)
const countries=JSON.parse(await readFile('countries.local.json','utf8'))
const ipLookups=JSON.parse(await readFile('ip-lookups.local.json','utf8'))
const context=JSON.parse(await readFile('activity.local.json','utf8'))
assert.equal(context.at,data.point.at)
const checks=JSON.parse(await readFile('checks.local.json','utf8'))
assert.equal(checks.read_checks.checks.length,6)
const historyRows=JSON.parse(await readFile('report.local.json','utf8')).periods
assert.equal(historyRows.length,24)
assert.equal(historyRows.filter(h=>h.count).length,1)
const devices=new Set(data.lan.neighbors.map(n=>JSON.stringify([n.adapter,n.mac]))).size
assert(data.memory>0 && data.processes.length && data.adapters.length)
const server=await preview({preview:{host:'127.0.0.1',port:4191,strictPort:true}})
const browser=await chromium.launch()
try {
  const page=await browser.newPage({viewport:{width:1280,height:840}})
  const errors=[]
  page.on('pageerror',err=>errors.push(String(err)))
  await page.addInitScript(({sample,checks,historyRows,context,countries,ipLookups})=>{
    window.calls=[]
    sample.app_traffic={status:'ready',at:sample.point.at,interval_ms:2000,examined:4,comparable:3,
      unassigned:{rx:128,tx:32},limited:false,error:null,rows:[
        {pid:42,started:1,name:'fixture-downloader',sockets:1,bytes:{rx:8192,tx:2048}},
        {pid:43,started:1,name:'fixture-uploader',sockets:1,bytes:{rx:0,tx:512}}
      ]}
    const savedDevice={mac:'02:00:00:00:12:34',adapter:'test-local-adapter',
      first:sample.lan.at-3_600_000,last:sample.lan.at,observations:3,partial:1}
    let deviceDays=0
    let hasDevice=false
    let core={background:false,cadence:null,eco:false,login:'off'}
    window.simulateCoreExit=()=>{core={...core,background:false,cadence:null}}
    const deviceSettings=()=>({days:deviceDays,buckets:hasDevice?2:0,
      oldest:hasDevice?savedDevice.first:null,capacity:12000})
    window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
      window.calls.push(command)
      if(command==='clear_checks')return
      if(command==='core_status')return core
      if(command==='start_core'||command==='enable_core_login'){
        core={background:true,cadence:Math.max(args.profile.interval,args.profile.eco?5:2),eco:args.profile.eco,
          login:command==='enable_core_login'?'enabled':'off'}
        return core
      }
      if(command==='stop_core'){
        core={background:false,cadence:null,eco:false,login:'off'}
        return core
      }
      if(command==='resume_core_login'){
        if(core.login!=='enabled'||core.background||Object.keys(args??{}).length)throw Error('Incorrect Core recovery request')
        core={...core,background:true,cadence:2}
        return core
      }
      if(command==='export_audit'){
        if(args.at!==checks.read_checks.at)throw Error('Incorrect audit timestamp')
        window.auditFormat=args.format
        return 'audit.local.'+args.format
      }
      if(command==='export_settings'){
        window.backup=args.backup
        return 'settings.json'
      }
      if(command==='export_inventory'){
        window.inventoryExport=args.view
        return 'inventory.json'
      }
      if(command==='read_host_names'){
        window.hostQuery=args.addresses
        return {source:'/etc/hosts',at:sample.lan.at,partial:false,
          entries:Object.fromEntries(args.addresses.map(ip=>[ip,['local.test']]))}
      }
      if(command==='resolve_device_name'){
        if(!sample.lan.neighbors.some(n=>n.adapter===args.adapter&&n.ip===args.address))throw Error('Incorrect lookup target')
        return {address:args.address,observed_at:sample.lan.at,outcome:'named',name:'resolver.test'}
      }
      if(command==='device_history_settings')return deviceSettings()
      if(command==='configure_device_history'){
        deviceDays=args.days
        hasDevice=deviceDays>0&&!args.clear
        window.deviceSettings={...args}
        return deviceSettings()
      }
      if(command==='list_device_history'){
        const q=args.query.toLowerCase()
        return {rows:hasDevice&&[savedDevice.mac,savedDevice.adapter].some(s=>s.includes(q))?[savedDevice]:[],more:false}
      }
      if(command==='read_device_timeline'){
        if(args.adapter!==savedDevice.adapter||args.mac!==savedDevice.mac)throw Error('Incorrect history identity')
        return hasDevice?[{hour:savedDevice.last,first:savedDevice.last,last:savedDevice.last,observations:2,partial:1}]:[]
      }
      if(command==='export_device_history'){
        if(!hasDevice)throw Error('Unexpected empty export')
        window.deviceCsv=true
        return 'device-history.local.csv'
      }
      if(command==='analyst_models')return ['qwen2.5:3b']
      if(command==='analyst_explain'){
        window.analyst=args
        return 'Fixture response. No model used by this UI test.'
      }
      if(command==='locate')return Object.fromEntries(args.remotes.map(r=>[r,countries[r]??'unknown']))
      if(command==='inspect_ip'){
        const answer=ipLookups[args.input]
        if(answer?.Ok)return answer.Ok
        throw answer?.Err??'missing test result'
      }
      if(command==='smoke_ticks')return null
      if(command==='start_eco')return false
      if(command==='notify_local') { if(args.test!==true)throw Error('Unexpected alert'); return }
      if(command==='set_tray') {
        if(window.failTray&&args.enabled){window.trayRejected=true;throw Error('Tray unavailable')}
        window.tray=args.enabled;window.closeToTray=args.closeToTray;return
      }
      if(command==='read_checks'&&window.auditVariant){
        const original=checks.read_checks
        return {at:original.at+1000,checks:original.checks.map((check,index)=>index===0?{...check,value:null}:check)}
      }
      if(command==='read_checks'||command==='read_dns')return checks[command]
      if(command==='poll')return {sample,retention:window.activeHistory?30:0,
        archive_enabled:!!window.archiveEnabled,core:core.background?core:null}
      if(command==='read_event_archive'){
        const minute=Math.floor(sample.point.at/60000)*60000
        const entries=window.archiveEnabled&&window.archiveObserved&&args.from<=minute&&minute<args.until
          ?[{minute,kind:'cpu',count:3},{minute,kind:'appeared',count:2}]:[]
        return {enabled:!!window.archiveEnabled,entries}
      }
      if(command==='set_event_archive'){
        window.archiveEnabled=args.enabled
        if(!args.enabled)window.archiveObserved=false
        return
      }
      if(command==='record_event_archive')return
      if(command==='export_event_archive'){window.eventExport={from:args.from,until:args.until};return 'events.local.csv'}
      if(command==='context_usage')return {enabled:!!window.saved,records:0,bytes:0,oldest:null}
      if(command==='set_context'){window.saved=args.enabled;return {enabled:window.saved,records:0,bytes:0,oldest:null}}
      if(command==='read_context')return args.at===context.at?context:null
      if(command==='history')return sample.point.at>=args.from&&sample.point.at<args.until?[sample.point]:[]
      if(command==='report')return historyRows
      if(command==='compare_reports'){
        if(args.previous.at(-1).end!==args.current[0].start)throw Error('Incorrect comparison calendar boundaries')
        window.comparisonRequests=(window.comparisonRequests??0)+1
        const base=historyRows.find(row=>row.count)
        const empty=historyRows.find(row=>!row.count)
        return {
          current:args.current.map((slot,i)=>({...i===0?{...base,rx:1024,tx:0,observed_ms:60000}:empty,slot})),
          previous:args.previous.map((slot,i)=>({...i===0&&window.priorReading?{...base,rx:512,tx:256,observed_ms:30000}:empty,slot}))
        }
      }
      if(command==='export_comparison'){
        window.comparisonExport=args
        return 'comparison.local.csv'
      }
      if(command==='export_report'){window.format=args.format;return 'report.local.'+args.format}
      if(command==='rendered')return
      throw Error('Unexpected command '+command)
    }}
  },{sample:data,checks,historyRows,context,countries,ipLookups})
  await page.goto('http://127.0.0.1:4191')
  await page.locator('.metrics').waitFor({timeout:8000})
  assert.equal(await page.locator('.metric').count(),4)
  assert.equal(await page.locator('.metric.ram strong').textContent(),data.point.ram.toFixed(1)+'%')
  await page.locator('[data-action="pause"]').click()
  assert.equal(await page.locator('.indicator').textContent(),'Pauza')
  const go=async name=>page.locator('[data-nav="'+name+'"]').click()
  for (const width of [1280,820]) {
    await page.setViewportSize({width,height:800})
    for(const name of ['dashboard','system','network','app-traffic','connections','map','ip','devices','diagnostics','protection','events','history','reports','analyst','settings']) {
      await go(name)
      await page.locator('article .card').first().waitFor({timeout:4000})
      assert(await page.locator('main').evaluate(el=>el.scrollWidth<=el.clientWidth+1),name+' overflow at '+width)
      if(name==='app-traffic'){
        assert.match(await page.locator('[data-process-traffic="42@1"]').textContent(),/4\.00 KiB\/s/)
        await page.getByLabel('Filtruj procesy').fill('fixture-uploader')
        assert.equal(await page.locator('[data-process-traffic]').count(),1)
        assert.match(await page.getByRole('region',{name:'Historia procesu'}).textContent(),/fixture-uploader/)
        await page.getByLabel('Zakres transferu').selectOption('60')
        assert.match(await page.locator('[data-app-traffic] thead').textContent(),/RX · 1 min/)
      }
      if(name==='analyst'){
        assert.equal(await page.locator('[data-run-analyst]').count(),0)
        if(width===1280){
          assert.equal(await page.evaluate(()=>window.calls.includes('analyst_models')),false)
          await page.locator('[data-models]').click()
          await page.locator('[data-preview-analyst]').click()
          const proposed=JSON.parse(await page.locator('.analystPreview pre').textContent())
          assert.equal(proposed.ram_percent,Math.round(data.point.ram))
          await page.locator('[data-run-analyst]').click()
          await page.locator('.analystAnswer').waitFor({timeout:4000})
          assert.deepEqual(await page.evaluate(()=>window.analyst.evidence),proposed)
        }
      }
      if((name==='connections'||name==='map')&&width===1280){
        if(name==='map')await page.locator('.world').waitFor({timeout:4000})
        const link=page.locator('[data-inspect-ip]').first()
        if(await link.count()){
          const endpoint=(await link.getAttribute('aria-label')).slice('Sprawdź IP '.length)
          await link.click()
          await page.getByLabel('Adres IP').waitFor({timeout:4000})
          assert.equal(await page.getByLabel('Adres IP').inputValue(),endpoint)
          await page.locator('.ipResult').waitFor({timeout:4000})
          assert.match(await page.locator('.ipResult h3').textContent(),/IPv[46]/)
          await go(name)
        }
      }
      if(name==='ip'){
        const input=page.getByLabel('Adres IP')
        const requests=await page.evaluate(()=>window.calls.filter(value=>value==='inspect_ip').length)
        await input.fill('1.1.1.1')
        assert.equal(await page.evaluate(()=>window.calls.filter(value=>value==='inspect_ip').length),requests)
        await input.press('Enter')
        await page.getByText('AS13335',{exact:true}).waitFor({timeout:4000})
        assert.match(await page.locator('.ipResult').textContent(),/CLOUDFLARE/)
        const asRange=ipLookups['1.1.1.1'].Ok.autonomous_system
        assert.equal(await page.locator('.asRange dd').textContent(),asRange.range_start+' – '+asRange.range_end)
        await page.getByRole('button',{name:'Pokaż połączenia',exact:true}).click()
        await page.locator('.socketTable input[type="search"]').waitFor({timeout:4000})
        assert.equal(await page.locator('.socketTable input[type="search"]').inputValue(),'ip:1.1.1.1')
        await go('ip')
        await input.fill('2606:4700:4700::1111')
        await input.press('Enter')
        await page.getByText('IPv6',{exact:true}).waitFor({timeout:4000})
        await input.fill('192.168.1.1')
        await input.press('Enter')
        await page.getByText('Prywatne i współdzielone',{exact:true}).waitFor({timeout:4000})
        assert.equal(await page.locator('.ipResult dd').last().textContent(),'—')
        await input.fill('example.test')
        await input.press('Enter')
        await page.getByRole('alert').getByText('Wpisz poprawny adres IPv4 lub IPv6.').waitFor({timeout:4000})
        assert.equal(await page.locator('.ipResult').count(),0)
        assert(await page.locator('main').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
      }
      if(name==='map'){
        await page.locator('.world').waitFor({timeout:4000})
        const tcp=data.sockets.filter(s=>s.protocol==='TCP'&&s.state==='ESTABLISHED'&&s.remote)
        assert.equal(await page.locator('.areas button strong').first().textContent(),String(tcp.length))
        await page.locator('.atlas select').selectOption('6')
        assert.equal(await page.locator('.areas button strong').first().textContent(),String(tcp.filter(s=>s.remote.startsWith('[')).length))
        await page.locator('.atlas input').fill('Nothing at this endpoint')
        assert.equal(await page.locator('.atlasRows tbody tr').count(),0)
        assert(await page.locator('.atlas').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
      }
      if(name==='diagnostics')assert.equal(await page.locator('.routes tbody tr').count(),data.lan.routes.length)
      if(name==='protection'){
        assert.equal(await page.locator('.checkRow').count(),0)
        if(width===1280)assert.equal(await page.evaluate(()=>window.calls.includes('read_checks')),false)
        await page.locator('.checkHero [data-read]').click()
        await page.locator('.checkRow').first().waitFor({timeout:4000})
        if(width===1280){
          await page.locator('[data-export-audit]').click()
          assert.equal(await page.evaluate(()=>window.auditFormat),'pdf')
        }
        assert.equal(await page.locator('.checkRow.met').count(),checks.read_checks.checks.filter(c=>c.value===c.expected).length)
        assert.equal(await page.locator('.checkRow.unknown').count(),checks.read_checks.checks.filter(c=>c.value===null).length)
        assert.equal(await page.locator('.checkRow').count(),6)
        await page.locator('.checkHero [data-clear]').click()
        assert.equal(await page.locator('.checkRow').count(),0)
      }
      if(name==='diagnostics'){
        if(width===1280)assert.equal(await page.evaluate(()=>window.calls.includes('read_dns')),false)
        await page.locator('.dnsCard [data-read]').click()
        await page.locator('.dnsMeta').waitFor({timeout:3000})
        assert.equal(await page.locator('.dnsServer').count(),checks.read_dns.servers.length)
        await page.locator('.dnsCard [data-read]').click()
        if(!checks.read_dns.partial)await page.locator('.dnsMeta').filter({hasText:'+0 / −0'}).waitFor({timeout:3000})
        await page.locator('.dnsCard [data-clear]').click()
        assert.equal(await page.locator('.dnsMeta').count(),0)
      }
      if(name==='events')assert.equal(await page.locator('.eventRow').count(),0)
      if(name==='devices'){
        await page.locator('.expandTree').click()
        const adapters=new Set([...data.lan.routes,...data.lan.neighbors].map(x=>x.adapter))
        assert.equal(await page.locator('.topology option').count(),adapters.size)
        if(adapters.size){
          for(const a of adapters){
            await page.locator('.topology select').selectOption(a)
            const rows=data.lan.neighbors.filter(n=>n.adapter===a)
            assert.equal(await page.locator('.topology [data-member]').count(),Math.min(12,new Set(rows.map(n=>n.mac)).size))
          }
        }
        await page.locator('.expandTree').click()
        assert.equal(await page.locator('.deviceNode').count(),Math.min(8,devices))
        const exportButton=page.locator('[data-export-inventory]')
        assert.equal(await exportButton.isEnabled(),devices>0)
        if(devices && width===1280){
          const query=page.locator('article input[type="search"]')
          await query.fill('no matching test device')
          assert.equal(await exportButton.isEnabled(),false)
          await query.fill('')
          await exportButton.click()
          const exported=await page.evaluate(()=>window.inventoryExport)
          assert.equal(exported.schema,'aegis.inventory.v1')
          assert.equal(exported.observed_at,data.lan.at)
          assert.equal(exported.devices.length,devices)
          assert(exported.devices.every(d=>d.first_seen===d.last_seen&&d.addresses.length>0))
          await page.locator('.deviceNode').last().click()
          assert.equal(await page.evaluate(()=>window.hostQuery),undefined)
          await page.getByRole('button',{name:'Sprawdź plik hosts',exact:true}).click()
          await page.locator('[data-host-names]').filter({hasText:'local.test'}).waitFor()
          assert(await page.evaluate(()=>window.hostQuery.length>0))
          await page.getByRole('button',{name:'Reverse lookup',exact:true}).click()
          assert.equal(await page.evaluate(()=>window.calls.includes('resolve_device_name')),false)
          const resolverButton=page.getByRole('button',{name:'Zapytaj resolver',exact:true})
          if(await resolverButton.count()&&await resolverButton.isEnabled()){
            await resolverButton.click()
            await page.locator('[data-reverse-name]').filter({hasText:'resolver.test'}).waitFor()
          }
          const mac=(await page.locator('.deviceDetails dd.mono').first().textContent()).replaceAll(':','')
          await page.locator('[data-mac-registry]').setInputFiles({
            name:'oui.csv',mimeType:'text/csv',
            buffer:Buffer.from('Registry,Assignment,Organization Name,Organization Address\nMA-L,'+
              mac.slice(0,6)+',Test registrant,\n')
          })
          await page.locator('[data-mac-registrant]').filter({hasText:Number.parseInt(mac.slice(0,2),16)&2?
            'Adres lokalnie nadany':'Test registrant'}).waitFor()
          await page.getByRole('button',{name:'Usuń rejestr',exact:true}).click()
          assert.equal(await page.locator('[data-mac-registrant]').count(),0)
          await page.locator('.deviceDetails input').first().fill('Test name')
          await page.locator('.trust input').check()
          await page.locator('.deviceDetails button[type="submit"]').click()
          await page.locator('.checkDot').waitFor({timeout:3000})
          await page.reload()
          await page.locator('.metrics').waitFor({timeout:5000})
          await page.locator('[data-action="pause"]').click()
          await go('devices')
          await page.locator('article input[type="search"]').fill('Test name')
          assert.equal(await page.locator('.deviceNode').count(),1)
          assert(await page.locator('.trust input').isChecked())
          await page.locator('[data-export-inventory]').click()
          const filtered=await page.evaluate(()=>window.inventoryExport)
          assert.equal(filtered.sampling,'paused')
          assert.equal(filtered.devices.length,1)
          assert.equal(filtered.devices[0].label,'Test name')
          assert.equal(filtered.devices[0].trusted,true)
          await page.getByRole('button',{name:'Zapomnij',exact:true}).click()
          assert.equal(await page.locator('.deviceNode').count(),0)
          assert.equal(await page.evaluate(()=>localStorage.getItem('aegis.labels.v1')),null)
        }
        if(width===1280){
          const archive=page.locator('.deviceHistory')
          assert.equal(await page.evaluate(()=>window.calls.includes('device_history_settings')),false)
          await archive.getByRole('button',{name:'Otwórz archiwum',exact:true}).click()
          const retention=archive.getByRole('combobox',{name:'Retencja archiwum'})
          await retention.selectOption('7')
          await archive.getByRole('button',{name:'Zapisz retencję',exact:true}).click()
          await archive.getByRole('button',{name:'02:00:00:00:12:34',exact:true}).click()
          await archive.locator('[data-device-timeline]').waitFor()
          assert.deepEqual(await page.evaluate(()=>window.deviceSettings),{days:7,clear:false})
          const search=archive.getByRole('searchbox',{name:'Szukaj w archiwum'})
          await search.fill('absent')
          await archive.getByRole('button',{name:'Szukaj',exact:true}).click()
          await archive.getByText('Brak pasujących zapisanych obserwacji.',{exact:true}).waitFor()
          await archive.getByRole('button',{name:'Podsumowanie CSV',exact:true}).click()
          assert(await page.evaluate(()=>window.deviceCsv))
          await archive.getByRole('button',{name:'Wyczyść archiwum',exact:true}).click()
          await archive.getByRole('button',{name:'Potwierdź',exact:true}).click()
          assert(await archive.getByRole('button',{name:'Podsumowanie CSV',exact:true}).isDisabled())
          assert.deepEqual(await page.evaluate(()=>window.deviceSettings),{days:7,clear:true})
          await retention.selectOption('0')
          await archive.getByRole('button',{name:'Zapisz retencję',exact:true}).click()
          await archive.getByRole('button',{name:'Potwierdź',exact:true}).click()
          await archive.getByRole('button',{name:'Zwiń',exact:true}).click()
          assert.deepEqual(await page.evaluate(()=>window.deviceSettings),{days:0,clear:false})
        }
      }
      if(name==='connections') {
        const filter=page.locator('article input[type="search"]')
        await filter.fill('local:'+tracked.local)
        const duration=page.locator('[data-observed-ms="'+tracked.observed_ms+'"]').first()
        await duration.waitFor({timeout:4000})
        assert.match(await duration.textContent(),/\d/)
        assert.equal(await page.locator('.indicator').textContent(),'Pauza')
        await filter.fill('pid:0')
        assert.equal(await page.locator('tbody tr').count(),0)
      }
    }
  }
  assert.equal(await page.locator('[data-notify]').isChecked(),false)
  await page.locator('[data-notify]').check()
  await page.locator('[data-night]').check()
  await page.locator('[data-kind="listener"]').uncheck()
  await page.locator('[data-sensor="cpu"]').selectOption('90')
  await page.locator('[data-snooze]').click()
  await page.locator('[data-notice-test]').click()
  assert.equal(await page.evaluate(()=>window.calls.filter(c=>c==='notify_local').length),1)
  await go('events')
  await page.getByRole('button',{name:'Ustaw alerty'}).click()
  assert.equal(await page.locator('[data-kind="listener"]').isChecked(),false)
  assert.equal(await page.locator('[data-sensor="cpu"]').inputValue(),'90')
  await page.locator('[data-notify]').uncheck()
  await page.locator('[data-eco]').check()
  await page.locator('[data-tray]').check()
  await page.waitForFunction(()=>window.tray===true)
  assert.equal(await page.locator('[data-close-to-tray]').isChecked(),false)
  await page.locator('[data-close-to-tray]').check()
  await page.waitForFunction(()=>window.closeToTray===true)
  await go('dashboard')
  assert.equal(await page.locator('.spark').count(),0)
  assert.match(await page.locator('.subtitle').textContent(),/5 s · ECO/)
  await go('settings')
  await page.locator('[data-tray]').uncheck()
  await page.waitForFunction(()=>window.tray===false&&window.closeToTray===false)
  const closeToTray=page.locator('[data-close-to-tray]')
  assert.equal(await closeToTray.isChecked(),false)
  assert.equal(await closeToTray.isDisabled(),true)
  await page.evaluate(()=>{window.failTray=true})
  await page.locator('[data-tray]').click()
  await page.waitForFunction(()=>window.trayRejected&&!document.querySelector('[data-tray]').checked)
  assert.equal(await closeToTray.isDisabled(),true)
  await page.evaluate(()=>{window.failTray=false})
  await page.locator('[data-eco]').uncheck()
  await page.getByRole('button',{name:'Uruchom w tle',exact:true}).click()
  await page.locator('[data-core-state="background"]').waitFor()
  assert.match(await page.locator('.indicator').textContent(),/Pauza podglądu|W tle/)
  await page.getByRole('button',{name:'Zatrzymaj proces w tle',exact:true}).click()
  await page.locator('[data-core-state="desktop"]').waitFor()
  await page.getByRole('button',{name:'Uruchamiaj po zalogowaniu',exact:true}).click()
  await page.locator('[data-core-login="enabled"]').waitFor()
  assert.equal(await page.locator('[data-core-state="background"]').count(),1)
  await page.evaluate(()=>window.simulateCoreExit())
  await page.getByRole('button',{name:'Odśwież stan',exact:true}).click()
  await page.locator('[data-core-state="waiting"]').waitFor()
  await page.getByRole('button',{name:'Wznów Core',exact:true}).click()
  await page.locator('[data-core-state="background"]').waitFor()
  assert.equal(await page.locator('[data-core-login="enabled"]').count(),1)
  await page.getByRole('button',{name:'Wyłącz autostart i zatrzymaj',exact:true}).click()
  await page.locator('[data-core-login="off"]').waitFor()
  await page.locator('[data-core-state="desktop"]').waitFor()
  await page.locator('.prefs select').first().selectOption('en')
  assert.equal(await page.locator('h1').textContent(),'Settings')
  await page.keyboard.press('Control+k')
  const search=page.locator('dialog[open] input')
  await search.waitFor({state:'visible', timeout:5000})
  assert(await search.evaluate(el=>el===document.activeElement))
  await search.fill('Overview')
  await page.getByRole('option').filter({hasText:'Overview'}).first().waitFor({timeout:5000})
  await search.press('Enter')
  await page.getByRole('heading',{name:'Overview',exact:true}).waitFor({timeout:5000})
  assert.equal(await page.locator('h1').textContent(),'Overview')
  await page.keyboard.press('Control+k')
  await search.waitFor({state:'visible'})
  await search.fill('tcp')
  assert.match(await page.getByRole('option',{selected:true}).textContent(),/Connections/)
  await search.press('ArrowDown')
  assert.match(await page.getByRole('option',{selected:true}).textContent(),/Filter connections/)
  await search.press('ArrowUp')
  await search.press('Enter')
  await page.getByRole('heading',{name:'Connections',exact:true}).waitFor({timeout:5000})
  assert(await page.locator('.socketTable thead th').first().evaluate(h=>getComputedStyle(h).position==='sticky'))
  await page.locator('header .search').click()
  assert(await search.evaluate(el=>document.activeElement===el))
  await search.fill('TCP')
  await search.press('Escape')
  assert.equal(await page.locator('dialog[open]').count(),0)
  assert(await page.locator('header .search').evaluate(el=>document.activeElement===el))
  await page.locator('h1').focus()
  await page.keyboard.press('/')
  assert(await page.locator('.socketTable input[type="search"]').evaluate(el=>document.activeElement===el))
  assert.equal(await page.locator('.socketTable input[type="search"]').inputValue(),'')
  await page.locator('.densityButton').click()
  assert.equal(await page.locator('.densityButton').getAttribute('aria-pressed'),'true')
  assert.equal(await page.evaluate(()=>localStorage.getItem('aegis.compact')),'1')
  assert(await page.locator('#shell').evaluate(el=>el.classList.contains('compact')))
  assert.match(await page.locator('.workspaceStatus').textContent(),/RX.*TX/)
  await page.locator('.densityButton').click()
  await page.keyboard.press('Control+k')
  await search.fill('pid:0')
  await search.press('Enter')
  await page.getByRole('heading',{name:'Connections',exact:true}).waitFor({timeout:5000})
  assert.equal(await page.locator('input[type="search"]:visible').inputValue(),'pid:0')
  await page.keyboard.press('Control+k')
  await search.fill('ip 1.1.1.1')
  await search.press('Enter')
  await page.getByText('AS13335',{exact:true}).waitFor({timeout:5000})
  await page.keyboard.press('Control+k')
  await search.fill('> conn pid:0')
  await search.press('Enter')
  await page.getByRole('heading',{name:'Connections',exact:true}).waitFor({timeout:5000})
  assert.equal(await page.locator('.socketTable input[type="search"]').inputValue(),'pid:0')
  await page.keyboard.press('Control+k')
  await search.fill('DNS')
  await search.press('Enter')
  await page.getByRole('heading',{name:'DNS servers',exact:true}).waitFor({timeout:5000})
  await page.evaluate(()=>window.activeHistory=true)
  await page.locator('[data-action="pause"]').click()
  await page.locator('.indicator').filter({hasText:'Live'}).waitFor({timeout:4000})
  await go('reports')
  await page.locator('.reportTable tbody tr').first().waitFor({timeout:5000})
  assert.equal(await page.locator('.reportBars button').count(),24)
  for(const fmt of ['json','csv','pdf']){
    await page.locator('.reportTools select').selectOption(fmt)
    await page.locator('[data-report-download]').click()
    await page.waitForFunction(format=>window.format===format,fmt,{timeout:3000})
  }
  const compareToggle=page.locator('[data-compare-toggle]')
  await compareToggle.click()
  const comparePanel=page.locator('[data-report-comparison]')
  await comparePanel.getByText('At least one period has no saved samples.',{exact:false}).waitFor({timeout:5000})
  assert.equal(await comparePanel.locator('[data-comparison-metric="rx"] td').last().textContent(),'—')
  await compareToggle.click()
  await page.evaluate(()=>window.priorReading=true)
  await compareToggle.click()
  const comparisonRx=comparePanel.locator('[data-comparison-metric="rx"]')
  await comparisonRx.getByText('512 B',{exact:true}).waitFor({timeout:5000})
  assert.equal(await comparisonRx.locator('td').last().textContent(),'+512 B')
  assert.match(await comparePanel.locator('[data-comparison-metric="tx"] td').last().textContent(),/−256 B/)
  assert.equal(await comparePanel.locator('[data-comparison-metric="rx-hour"] td').last().textContent(),'0 B/h')
  assert(await page.locator('main').evaluate(el=>el.scrollWidth<=el.clientWidth+1))
  await comparePanel.locator('[data-comparison-export]').click()
  await page.waitForFunction(()=>window.comparisonExport?.previous.length>0)
  assert.equal(await page.evaluate(()=>window.comparisonExport.previous.at(-1).end===window.comparisonExport.current[0].start),true)
  await compareToggle.click()
  await page.locator('.focusSlot button').click()
  assert.equal(await page.locator('[data-history-hour]').inputValue(),String(historyRows.find(h=>h.count).slot.start))
  await page.locator('tbody tr').first().waitFor({timeout:4000})
  await page.locator('[data-read-minute]').first().click()
  await page.locator('.minuteView .split').waitFor({timeout:3500})
  await page.locator('[data-past-map]').click()
  await page.locator('.minuteView .world').waitFor({timeout:4000})
  assert.equal(await page.locator('.areas button strong').first().textContent(),String(context.peers.reduce((sum,p)=>sum+p.connections,0)))
  assert.equal(await page.locator('.historic').count(),context.peers.length+context.devices.length)
  await go('settings')
  await page.locator('[data-detail-choice]').click()
  assert.equal(await page.evaluate(()=>window.calls.includes('set_context')),false)
  await page.locator('[data-detail-confirm]').click()
  await page.waitForFunction(()=>window.saved===true)
  await page.locator('[data-detail-choice]').click()
  await page.locator('[data-detail-confirm]').click()
  await page.waitForFunction(()=>window.saved===false)
  await go('settings')
  await page.locator('[data-export-settings]').click()
  const original=await page.evaluate(()=>window.backup)
  assert.equal(original.schema,'aegis.settings.v1')
  const uploaded={...original,settings:{...original.settings,interval:10,eco:true}}
  await page.locator('[data-open-settings]').setInputFiles({
    name:'AEGIS-settings.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(uploaded))
  })
  await page.locator('[data-apply-settings]').waitFor({timeout:4000})
  assert.equal(await page.evaluate(()=>JSON.parse(localStorage.prefs).interval),original.settings.interval)
  await page.locator('[data-apply-settings]').click()
  assert.equal(await page.evaluate(()=>JSON.parse(localStorage.prefs).interval),10)
  await page.evaluate(()=>{window.activeHistory=true;window.archiveEnabled=false})
  await go('events')
  await page.locator('[data-open-archive]').click()
  const archive=page.locator('[data-event-archive]')
  const toggleArchive=archive.locator('[data-archive-toggle]')
  await toggleArchive.waitFor({timeout:5000})
  assert.equal(await page.evaluate(()=>window.calls.includes('set_event_archive')),false)
  await toggleArchive.click()
  assert.equal(await page.evaluate(()=>window.archiveEnabled),false)
  await archive.locator('[data-archive-confirm]').click()
  await page.waitForFunction(()=>window.archiveEnabled===true)
  await page.evaluate(()=>window.archiveObserved=true)
  await archive.locator('input[type=date]').fill(new Date(data.point.at-86400000).toISOString().slice(0,10))
  await archive.locator('input[type=date]').fill(new Date(data.point.at).toISOString().slice(0,10))
  await archive.locator('tbody tr').first().waitFor({timeout:5000})
  assert.equal(await archive.locator('tbody tr').count(),2)
  await archive.getByLabel('Review only').check()
  assert.equal(await archive.locator('tbody tr').count(),1)
  await archive.locator('[data-archive-export]').click()
  await page.waitForFunction(()=>!!window.eventExport)
  await archive.locator('tbody button').first().click()
  await page.locator('[data-history-hour]').waitFor({timeout:5000})
  await page.locator('[data-event-archive] tbody tr').first().waitFor({timeout:5000})
  assert.equal(await page.locator('[data-event-archive] tbody tr').count(),2)
  await page.locator('[data-event-archive] [data-open-archive]').click()
  await toggleArchive.click()
  await archive.locator('[data-archive-confirm]').click()
  await page.waitForFunction(()=>window.archiveEnabled===false)
  await archive.getByText('The archive is off.').waitFor({timeout:5000})
  assert.equal(await archive.locator('tbody tr').count(),0)
  await go('protection')
  const runAudit=page.locator('.checkHero [data-read]')
  await runAudit.click()
  await page.locator('.checkRow').first().waitFor({timeout:5000})
  assert.equal(await page.locator('.auditComparison').count(),0)
  await page.evaluate(()=>window.auditVariant=true)
  await runAudit.click()
  const comparison=page.locator('.auditComparison tbody tr')
  await comparison.first().waitFor({timeout:5000})
  assert.equal(await comparison.count(),1)
  assert.match(await comparison.textContent(),/No reading/)
  assert.deepEqual(errors,[])
  console.log('UI: 15 pages at two widths, application TCP traffic, IP Intelligence, keyboard palette, density, archive, analyst, settings backup, audit, topology, live and historic maps, history, reports, notifications, checks, DNS, tray, Eco and pause passed. Grouped devices:',devices,'routes:',data.lan.routes.length)
} finally {
  await browser.close()
  server.httpServer.close()
}
