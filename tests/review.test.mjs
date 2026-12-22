import test from 'node:test'
import assert from 'node:assert/strict'
import { summarize, outcome, compareDns, compareAudits, cadence } from '../src/review.ts'
import { mergeChanges } from '../src/lan.ts'
import { validSettings } from '../src/model.ts'

test('missing checks are not failures and cannot earn credit',()=>{
  const results=[{expected:1,value:null},{expected:2,value:1},{expected:1,value:1}]
  assert.deepEqual(summarize(results),{total:3,verified:2,unknown:1,met:1,review:1})
  assert.equal(outcome(results[0]),'unknown')
  assert.equal(outcome(results[1]),'review')
  assert.equal(summarize([]).verified,0)
})

test('resolver comparison is per source, order independent and excludes partial reads',()=>{
  const a={adapter:'eth',ip:'2001:db8::1'}
  const b={adapter:'wifi',ip:'192.0.2.3'}
  const c={...b,adapter:'usb'}
  const old={servers:[a,b],partial:false}
  assert.deepEqual(compareDns(old,{servers:[b,a]}),{added:[],removed:[]})
  assert.deepEqual(compareDns(old,{servers:[a,c]}),{added:[c],removed:[b]})
  assert.equal(compareDns(null,old),null)
  assert.equal(compareDns(old,{servers:[],partial:true}),null)
  assert.equal(compareDns({...old,partial:true},old),null)
})

test('repeat count groups identical evidence in a sliding minute only',()=>{
  const first={at:1,kind:'listener',subject:'test',detail:'PID 10'}
  const grouped=mergeChanges([first],[{...first,at:60000}])
  assert.equal(grouped.length,1)
  assert.equal(grouped[0].repeats,2)
  assert.equal(grouped[0].at,60000)
  assert.equal(first.repeats,undefined)
  assert.equal(mergeChanges(grouped,[{...first,at:120000}]).length,2)
  assert.equal(mergeChanges(grouped,[{...first,at:60001,detail:'PID 11'}]).length,2)
  assert.equal(mergeChanges(grouped,[{...first,at:60001,kind:'gateway'}]).length,2)
})

test('eco never speeds up a slower user setting and old profiles do not enable tray',()=>{
  assert.equal(cadence(2,false,false),2)
  assert.equal(cadence(2,true,false),5)
  assert.equal(cadence(10,true,false),10)
  assert.equal(cadence(2,false,true),20)
  assert.equal(validSettings({en:true,interval:10}).tray,false)
  assert.equal(validSettings({eco:'false'}).eco,false)
  assert.equal(validSettings({tray:true}).tray,true)
  assert.equal(validSettings({tray:true}).closeToTray,false)
  assert.equal(validSettings({tray:true,closeToTray:true}).closeToTray,true)
  assert.equal(validSettings({tray:false,closeToTray:true}).closeToTray,false)
})

test('audit comparison distinguishes changed values from changed sources or criteria',()=>{
  const base={id:'aslr',source:'kernel',value:1,expected:2}
  const missing={id:'secureboot',source:'firmware',value:null,expected:1}
  const before={at:1,checks:[base,missing]}
  assert.deepEqual(compareAudits(before,{at:2,checks:[missing,base]}),{changed:[],scopeChanged:[]})
  const restored={...missing,value:1}
  const changedCriterion={...base,expected:1}
  assert.deepEqual(compareAudits(before,{at:2,checks:[changedCriterion,restored]}),{
    changed:[{before:missing,after:restored}],scopeChanged:['aslr']
  })
  assert.deepEqual(compareAudits(before,{at:2,checks:[{...base,source:'alternate'}]}).scopeChanged,['aslr','secureboot'])
})
