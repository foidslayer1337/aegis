import {test} from 'node:test'
import assert from 'node:assert/strict'
import {processKey, trafficFrames, trafficPoints, trafficTotals} from '../src/appTraffic.ts'

const row=(started,rx,tx)=>({pid:42,started,name:'example',bytes:{rx,tx},sockets:1})
const frame=(at,rows,interval_ms=2000)=>({at,rows,interval_ms,status:'ready',examined:1,comparable:1,limited:false,unassigned:null,error:null})
const tick=traffic=>({p:{},adapters:{},traffic})

test('traffic history deduplicates Eco samples and keeps reused PIDs separate',()=>{
  const first=frame(2000,[row(21,8,2)])
  const next=frame(4000,[row(21,2,4),row(22,25,11)])
  const last=frame(6000,[row(22,4,0)])
  const frames=trafficFrames([tick(first),tick(first),tick(next),tick(last)],last,60)
  assert.equal(frames.length,3)
  assert.deepEqual(trafficTotals(frames).map(item=>[processKey(item),item.bytes]),[
    ['42@22',{rx:29,tx:11}],['42@21',{rx:10,tx:6}]
  ])
  assert.deepEqual(trafficPoints(frames,'42@21').map(p=>[p.down,p.up]),[[4,1],[1,2],[null,null]])
  assert.deepEqual(trafficPoints(frames,'42@22').map(p=>[p.down,p.up]),[[null,null],[12.5,5.5],[2,0]])
})

test('range and missing readings do not invent transfer',()=>{
  const frames=trafficFrames([tick(frame(1000,[row(20,1,1)]))],frame(65000,[],0),60)
  assert.equal(frames.length,1)
  assert.deepEqual(trafficTotals(frames),[])
  assert.equal(trafficPoints(frames,'42@20')[0].down,null)
})
