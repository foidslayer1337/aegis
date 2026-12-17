import test from 'node:test'
import assert from 'node:assert/strict'
import {periods,summarizeRows,labelSlot,precedingPeriods,localDate,bytesPerObservedHour,reportDifference} from '../src/periods.ts'
test('local days are contiguous, bounded and DST aware',()=>{
  const old=process.env.TZ
  try{
    process.env.TZ='Europe/Warsaw'
    const autumn=periods('2026-10-25',1)
    const spring=periods('2026-03-29',1)
    if(new Date('2026-10-25T02:00:00').getTimezoneOffset()!==new Date('2026-10-25T04:00:00').getTimezoneOffset()){
      assert.equal(autumn.length,25)
      assert.equal(spring.length,23)
      assert.notEqual(labelSlot(autumn[2],true,true),labelSlot(autumn[3],true,true))
    }
    for(const n of [7,30]){
      const slots=periods('2026-11-01',n)
      assert.equal(slots.length,n)
      assert(slots.every((v,i)=>!i||v.start===slots[i-1].end))
      assert.equal(new Date(slots.at(-1).end).getDate(),2)
    }
  }finally{if(old===undefined)delete process.env.TZ;else process.env.TZ=old}
  assert.deepEqual(periods('2026-02-31',7),[])
  assert.deepEqual(periods('2026-01-01',99),[])
})
test('weighted averages do not turn missing readings into zero or add unobserved data',()=>{
  const empty={rx:null,tx:null,observed_ms:0,count:0,cpu:null,cpu_count:0,ram:null,ram_count:0,gpu:null,gpu_count:0,tcp_peak:null}
  const a={...empty,rx:0,tx:32,observed_ms:1000,count:2,cpu:75,cpu_count:2,tcp_peak:8}
  const b={...empty,rx:10,tx:5,observed_ms:4000,count:1,cpu:0,cpu_count:1,tcp_peak:0}
  assert.equal(summarizeRows([empty]).rx,null)
  assert.equal(summarizeRows([a]).rx,0)
  assert.deepEqual(summarizeRows([empty,a,b]),{rx:10,tx:37,cpu:50,ram:null,gpu:null,tcp:8,duration:5000,samples:3})
})

test('preceding windows are contiguous calendar periods through DST and year boundaries',()=>{
  const old=process.env.TZ
  try{
    process.env.TZ='Europe/Warsaw'
    for(const [date,expected] of [['2026-03-29','2026-03-28'],['2026-10-25','2026-10-24'],['2027-01-01','2026-12-31']]){
      const current=periods(date,1)
      const prior=precedingPeriods(current,1)
      assert.equal(localDate(prior[0].start),expected)
      assert.equal(prior.at(-1).end,current[0].start)
    }
    for(const n of [7,30]){
      const current=periods('2026-11-01',n)
      const prior=precedingPeriods(current,n)
      assert.equal(prior.length,n)
      assert.equal(prior.at(-1).end,current[0].start)
      assert(prior.every((s,i)=>!i||prior[i-1].end===s.start))
    }
    assert.deepEqual(precedingPeriods(periods('1970-02-01',30),30),[])
    assert.deepEqual(precedingPeriods([],1),[])
  }finally{if(old===undefined)delete process.env.TZ;else process.env.TZ=old}
})

test('comparison preserves measured zero and withholds deltas when evidence is missing',()=>{
  assert.equal(bytesPerObservedHour(1024,60_000),61440)
  assert.equal(bytesPerObservedHour(512,30_000),61440)
  assert.equal(bytesPerObservedHour(0,30_000),0)
  assert.equal(bytesPerObservedHour(0,0),null)
  assert.equal(bytesPerObservedHour(null,30_000),null)
  assert.equal(reportDifference(null,0),null)
  assert.equal(reportDifference(0,null),null)
  assert.equal(reportDifference(0,50),-50)
  assert.equal(reportDifference(25,0),25)
})
