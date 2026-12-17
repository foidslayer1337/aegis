import {test} from 'node:test'
import assert from 'node:assert/strict'
import {archiveCounts,filterArchive} from '../src/eventArchive.ts'

test('archive batches carry only fixed category counters and preserve occurrences',()=>{
  const counts=archiveCounts(
    [{kind:'appeared',subject:'00:00:00:00:00:01',detail:'192.0.2.1',device:'test'},
      {kind:'gateway',subject:'A',detail:'B'}],
    [{kind:'cpu',subject:'CPU',detail:'Test'}, {kind:'cpu',subject:'CPU',detail:'Test'}])
  assert.deepEqual(counts,[1,0,1,0,2,0,0,0])
  assert.equal(archiveCounts().length,8)
})

test('category and review filters leave the stored counts untouched',()=>{
  const input=[{minute:120000,kind:'appeared',count:3},{minute:180000,kind:'listener',count:2}]
  assert.deepEqual(filterArchive(input,'all',true),[input[1]])
  assert.deepEqual(filterArchive(input,'appeared',false),[input[0]])
  assert.deepEqual(filterArchive(input,'appeared',true),[])
  assert.equal(input.length,2)
})
