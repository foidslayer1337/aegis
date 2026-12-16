import test from 'node:test'
import assert from 'node:assert/strict'
import {normalize,advance,fresh,shouldSend,silence,filterEvents} from '../src/alerts.ts'

const rule=normalize({enabled:true,limits:{cpu:90,up:2}})
const entry={kind:'appeared',at:10,subject:'d',device:'alpha',detail:'eth'}
test('thresholds require three consecutive samples, use hysteresis, and rearm',()=>{
  let state=fresh()
  let at=50
  const next=(cpu,restart=false)=>{
    at+=2000
    const result=advance(state,{at,cpu,up:null},rule.limits,restart)
    state=result.next
    return result.events
  }
  assert.equal(next(96,true).length,0)
  assert.equal(next(95).length,0)
  assert.equal(next(92).length,0)
  assert.equal(next(90)[0].kind,'cpu')
  for(const n of [100,88,92,94,94,80,96,96])assert.equal(next(n).length,0)
  assert.equal(next(99).length,1)
  next(null);next(95);next(94)
  at+=31000
  assert.equal(next(94).length,0)
  next(98);next(null)
  assert.equal(next(99).length,0)
})
test('bandwidth uses MiB/s and threshold changes reset the streak',()=>{
  let s=fresh()
  for(let i=1;i<=5;i++){
    const v=advance(s,{at:i,up:3145728,cpu:null},{...rule.limits,up:i<=2?1:2},false)
    s=v.next
    assert.equal(v.events.length,i===5?1:0)
    if(i===5)assert.equal(v.events[0].detail,'3.0 MiB/s ≥ 2 MiB/s')
  }
})
test('local quiet hours cross midnight, end is exclusive and matching hours mute all day',()=>{
  const hour=h=>new Date(2026,0,1,h).getTime()
  const r={...rule,quiet:true}
  assert.equal(silence(r,hour(22)),'quiet')
  assert.equal(silence(r,hour(6)),'quiet')
  assert.equal(silence(r,hour(7)),null)
  assert.equal(silence({...r,from:9,until:15},hour(13)),'quiet')
  assert.equal(silence({...r,from:7},hour(18)),'quiet')
  assert.equal(silence({...r,mutedUntil:hour(13)},hour(12)),'snooze')
})
test('desktop notifications are opt-in, rate limited and respect labels and categories',()=>{
  assert.equal(shouldSend([entry],normalize(null),[],11,null),false)
  assert.equal(shouldSend([entry],rule,[],11,null),true)
  assert.equal(shouldSend([entry],rule,[],60100,101),false)
  assert.equal(shouldSend([entry],rule,[],60100,100),true)
  assert.equal(shouldSend([entry],rule,[{id:'alpha',trusted:true}],11,null),false)
  assert.equal(shouldSend([entry],{...rule,kinds:[]},[],11,null),false)
  assert.equal(shouldSend([{...entry,repeats:2}],rule,[],11,null),false)
  assert.equal(shouldSend([entry],{...rule,mutedUntil:101},[],11,null),false)
})
test('strict preferences and local event search',()=>{
  assert.equal(normalize({enabled:'true',limits:{cpu:234}}).enabled,false)
  assert.equal(normalize({limits:{cpu:234}}).limits.cpu,0)
  assert.equal(filterEvents([entry],[{id:'alpha',name:'Router'}],'all',false,'ROUTER').length,1)
  assert.equal(filterEvents([entry],[],'all',true,'').length,0)
})
