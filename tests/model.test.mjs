import test from 'node:test'
import assert from 'node:assert/strict'
import { bytes, speed, activity, segments, selectRate, validSettings, daySpan } from '../src/model.ts'

test('zero is different from unavailable',()=>{
  assert.equal(bytes(0),'0 B')
  assert.equal(speed(null),'—')
  assert.equal(speed(1536),'1.50 KiB/s')
  assert.equal(bytes(-1),'—')
})
test('listeners and datagrams do not count as established TCP',()=>{
  const sockets=['ESTABLISHED','ESTABLISHED','LISTEN','BOUND'].map(state=>({protocol:'TCP',pid:10,state}))
  assert.deepEqual(activity(sockets,[{pid:10,name:'web'}]),[['web',2]])
})
test('break the graph on missing counters',()=>{
  assert.deepEqual(segments([null,1,2,null,null,0,3]),[[1,2],[5,6]])
})
test('selected adapter cannot inherit combined totals or object keys',()=>{
  const t={p:{at:1,up:99,down:50},adapters:{wifi:[5,9]}}
  assert.equal(selectRate(t,'wifi').up,9)
  assert.equal(selectRate(t,'eth').down,null)
  assert.equal(selectRate(t,'constructor').down,null)
  assert.equal(selectRate(t,'').down,50)
})
test('reject invalid preferences',()=>{
  assert.deepEqual(validSettings({interval:-1,en:'false',color:'pink'}),{interval:2,en:false,quiet:false,color:'jade',eco:false,tray:false,closeToTray:false})
})
test('local dates respect a clock change',()=>{
  const {from,until}=daySpan('2026-10-25')
  assert.equal(new Date(from).getHours(),0)
  assert.equal(new Date(until).getDate(),26)
  if(process.env.TZ==='Europe/Warsaw')assert.equal(until-from,25*3600000)
})
