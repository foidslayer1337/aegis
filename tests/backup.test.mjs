import {test} from 'node:test'
import assert from 'node:assert/strict'
import {pack,unpack,maxBackup} from '../src/backup.ts'
import {normalize} from '../src/alerts.ts'
import {validSettings} from '../src/model.ts'

test('backup round trip omits identifiers, retention and transient silence',()=>{
  const cfg = {...validSettings({en:true,quiet:true,interval:10,tray:true,closeToTray:true}),days:30,mac:'secret'}
  const alerts = normalize({enabled:true,mutedUntil:8000000,limits:{cpu:80}})
  const data = unpack(JSON.stringify(pack(cfg,alerts)))
  assert.equal(data.settings.en,true)
  assert.equal(data.settings.interval,10)
  assert.equal(data.settings.closeToTray,true)
  assert.equal(data.alerts.enabled,true)
  assert.equal(data.alerts.mutedUntil,0)
  assert.equal(data.alerts.limits.cpu,80)
  assert.equal(Object.hasOwn(data.settings,'days'),false)
  assert(!JSON.stringify(data).includes('secret'))
})
test('rejects unknown schemas and invalid JSON, constrains settings',()=>{
  for(const payload of ['[]','null','{','{"schema":"unknown"}',' '.repeat(maxBackup+1)])assert.throws(()=>unpack(payload))
  const got = unpack('{"schema":"aegis.settings.v1","settings":{"en":1,"interval":999},"alerts":{"from":25,"limits":{"cpu":123}}}')
  assert.equal(got.settings.en,false)
  assert.equal(got.settings.interval,2)
  assert.equal(got.settings.closeToTray,false)
  assert.equal(got.alerts.limits.cpu,0)
  assert.equal(got.alerts.from,22)
})
