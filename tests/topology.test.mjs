import { test } from 'node:test'
import assert from 'node:assert/strict'
import { segments } from '../src/topology.ts'

const lan={neighbors_ok:true,routes_ok:true,routes:[{adapter:'wifi',gateway:'10.0.0.1'},{adapter:'vpn',gateway:null}]}
const d={present:true,adapter:'wifi',entries:[{ip:'10.0.0.1'}]}
test('gateway joins are unique, adapter-specific and current',()=>{
  let result=segments(lan,[{...d,adapter:'eth'},d,{...d,present:false}])
  assert.equal(result.length,3)
  assert.equal(result.find(s=>s.adapter==='wifi').links[0].device,d)
  assert.equal(result.find(s=>s.adapter==='vpn').links[0].device,undefined)
  assert.equal(segments(lan,[d,d]).find(s=>s.adapter==='wifi').links[0].device,undefined)
})
test('unavailable reads and old neighbors cannot invent a link',()=>{
  assert.equal(segments({...lan,neighbors_ok:false},[d]).every(s=>!s.neighbors.length),true)
  assert.deepEqual(segments({...lan,routes_ok:false},[{...d,present:false}]),[])
})
