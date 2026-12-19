import test from 'node:test'
import assert from 'node:assert/strict'
import { matchesEndpoint, blank, observe, groupDevices, diagnose, restoreLabels, updateProfile, deviceEvidence, deviceState, findDevices, inventory } from '../src/lan.ts'
import { segments } from '../src/topology.ts'

const a={ip:'192.0.2.1',mac:'02:00:00:00:00:01',adapter:'eth0',state:'reachable'}
const b={...a,ip:'2001:db8::1',state:'stale'}
const c={...a,adapter:'usb'}
const snap=(at,neighbors,extra={})=>({
  point:{at},adapters:[{ips:['192.0.2.7']}],sockets:[],processes:[],errors:[],
  lan:{at,source:'iproute2',neighbors,neighbors_ok:true,limited:false,routes_ok:true,
    routes:[{family:4,adapter:'eth0',gateway:a.ip}],...extra}
})

test('partial reads preserve history without promoting old cache rows or alerting',()=>{
  const first=observe(blank(),snap(100,[a,b]))
  const partial=snap(110,[c],{neighbors_partial:true})
  const session=observe(first,partial)
  const [present,old]=session.devices
  assert.equal(session.log.length,0)
  assert.equal(present.last,110)
  assert.equal(old.first,100)
  assert.equal(old.last,100)
  assert.equal(deviceEvidence(old,partial.lan),'unknown')
  assert.deepEqual(segments(partial.lan,session.devices).flatMap(s=>s.neighbors.map(d=>d.id)),[present.id])

  const full=snap(120,[b,c])
  const recovered=observe(session,full)
  assert.equal(recovered.log.length,0)
  const refreshed=recovered.devices.find(d=>d.id===old.id)
  assert.equal(refreshed.first,100)
  assert.equal(refreshed.last,120)
  assert.equal(deviceEvidence(refreshed,full.lan),'stale')
})

test('inventory exports both IP families and distinguishes old evidence, failed reads and paused sampling',()=>{
  const first=observe(blank(),snap(100,[a,b]))
  const partial=snap(110,[c],{limited:true})
  const session=observe(first,partial)
  const [filtered]=findDevices(session.devices,[],'eth0')
  const profiles=updateProfile([],filtered.id,'Lab router',true)
  assert.deepEqual(inventory(partial.lan,[filtered],profiles,'paused'),{
    schema:'aegis.inventory.v1',source:'iproute2',observed_at:110,coverage:'partial',sampling:'paused',
    devices:[{adapter:'eth0',mac:a.mac,label:'Lab router',trusted:true,first_seen:100,last_seen:100,
      state:'unknown',addresses:[a.ip,b.ip]}]
  })
  const failed=snap(120,[],{neighbors_ok:false,routes_ok:false})
  const result=inventory(failed.lan,observe(session,failed).devices,profiles,'live')
  assert.equal(result.coverage,'unavailable')
  assert(result.devices.every(d=>d.state==='unknown'))
})

test('backward wall clock starts a new device baseline',()=>{
  const first=observe(blank(),snap(100,[a,b]))
  const reset=observe(first,snap(90,[a,c]))
  assert.equal(reset.log.length,0)
  assert(reset.devices.every(d=>d.first===90&&d.last===90))
})

test('dual stack grouped per adapter, gateway must match both IP and adapter',()=>{
  const list=[...groupDevices(snap(1,[a,b,c]).lan).values()]
  assert.equal(list.length,2)
  assert.equal(list[0].gateway,true)
  assert.equal(list[1].gateway,false)
  assert.equal(deviceState(list[0]),'reachable')
  assert.equal(list[0].entries.length,2)
  assert.equal(findDevices(list,[],'2001:db8').length,1)
})
test('first sample establishes a baseline, repeated caches do not create events',()=>{
  let session=observe(blank(),snap(100,[a]))
  assert.equal(session.log.length,0)
  session=observe(session,snap(110,[a,c]))
  session=observe(session,snap(110,[a,c]))
  assert.deepEqual(session.log.map(e=>e.kind),['appeared'])
  session=observe(session,snap(120,[c]))
  const past=session.devices.find(d=>d.adapter==='eth0')
  assert.equal(deviceState(past),'past')
  assert.equal(past.last,110)
  session=observe(session,snap(130,[a,c]))
  assert.equal(session.log[0].kind,'returned')
  assert.equal(session.devices.find(d=>d.adapter==='eth0').first,100)
})
test('failed reads cannot confirm departures and recovery re-baselines',()=>{
  const initial=observe(blank(),snap(1,[a]))
  const missing=observe(initial,snap(2,[],{neighbors_ok:false,routes_ok:false,routes:[]}))
  assert.equal(missing.devices[0].last,1)
  const back=observe(missing,snap(3,[c]))
  assert.equal(back.log.length,0)
  assert.equal(observe(back,snap(4,[a]),true).log.length,0)
})
test('new wildcard listener and changed gateway appear once with evidence',()=>{
  const fresh=snap(3,[a],{routes:[]})
  fresh.sockets=[{local:'0.0.0.0:3210',state:'LISTEN',protocol:'TCP',pid:42},{local:'127.0.0.1:99',state:'LISTEN',protocol:'TCP'}]
  let session=observe(observe(blank(),snap(1,[a])),fresh)
  session=observe(session,fresh)
  assert.deepEqual(session.log.map(v=>v.kind),['listener','gateway'])
  assert.match(session.log[0].detail,/42/)
})
test('profiles are opt-in, updateable, removable and bounded',()=>{
  const [device]=groupDevices(snap(1,[a]).lan).values()
  const labels=updateProfile([],device.id,'  Router  ',true)
  assert.equal(restoreLabels(JSON.stringify(labels))[0].name,'Router')
  assert.deepEqual(updateProfile(labels,device.id,'',false),[])
  assert.throws(()=>restoreLabels('[{}]'))
  assert.throws(()=>restoreLabels(JSON.stringify([labels[0],labels[0]])))
  assert.equal(findDevices([device],labels,'ROUTER').length,1)
})
test('bounded events and expiry',()=>{
  let session=observe(blank(),snap(1,[]))
  for(let n=2;n<250;n++)session=observe(session,snap(n*61000,n%2?[a]:[]))
  assert.equal(session.log.length,100)
  assert.equal(observe(session,snap(14*3600000,[])).devices.length,0)
})
test('diagnosis reports configuration evidence without asserting internet reachability',()=>{
  const sample=snap(1,[a])
  assert.equal(diagnose(sample),'configured')
  assert.equal(diagnose({...sample,adapters:[]}), 'adapter')
  assert.equal(diagnose({...sample,adapters:[{ips:['169.254.23.1','fe80::a']}]}), 'local')
  assert.equal(diagnose(snap(1,[],{routes:[]})),'route')
  assert.equal(diagnose(snap(1,[],{routes_ok:false})),'unknown')
})

test('IP and listener shortcuts compare exact endpoints including scoped IPv6',()=>{
  const row={local:'[fe80::a%2]:8181',remote:'192.0.2.10:443'}
  assert.equal(matchesEndpoint(row,'ip:192.0.2.1'),false)
  assert.equal(matchesEndpoint(row,'ip:192.0.2.10'),true)
  assert.equal(matchesEndpoint(row,'ip:fe80::a'),true)
  assert.equal(matchesEndpoint(row,'local:[fe80::a%2]:81'),false)
  assert.equal(matchesEndpoint(row,'local:[fe80::a%2]:8181'),true)
  assert.equal(matchesEndpoint(row,'ip:fe80:0000:0000:0:0:0:0:000a'),true)
  assert.equal(matchesEndpoint({local:row.local,remote:'[::ffff:c000:20a]:443'},'ip:192.0.2.10'),true)
  assert.equal(matchesEndpoint(row,'ip:::ffff:192.0.2.10'),true)
})
