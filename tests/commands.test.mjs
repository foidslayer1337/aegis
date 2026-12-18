import {test} from 'node:test'
import assert from 'node:assert/strict'
import {appCommand, matchCommands, moveSelection} from '../src/commands.ts'

const items=[
  {label:'TCP Atlas',hints:'map region'},
  {label:'Połączenia',hints:'TCP sockets pid address'},
  {label:'Ruch sieciowy',hints:'RX TX throughput'},
  {label:'Zdarzenia',hints:'events alerts journal'}
]

test('palette ranks exact and prefix results, resolves aliases and tolerates Polish accents',()=>{
  assert.equal(matchCommands(items,'tcp')[0].label,'TCP Atlas')
  assert.deepEqual(matchCommands(items,'  polaczenia ').map(i=>i.label),['Połączenia'])
  assert.deepEqual(matchCommands(items,'pid sockets').map(i=>i.label),['Połączenia'])
  assert.deepEqual(matchCommands(items,'rx').map(i=>i.label),['Ruch sieciowy'])
  assert.deepEqual(matchCommands(items,'unrelated'),[])
})
test('keyboard selection wraps and handles zero results',()=>{
  assert.equal(moveSelection(0,-1,4),3)
  assert.equal(moveSelection(3,1,4),0)
  assert.equal(moveSelection(0,1,0),0)
})

test('terminal shortcuts accept known app commands with arguments',()=>{
  assert.deepEqual(appCommand('ip [2606:4700::1111]:443'),{name:'ip',argument:'[2606:4700::1111]:443'})
  assert.deepEqual(appCommand(' > CONN pid:42 '),{name:'conn',argument:'pid:42'})
  for(const input of ['ip','conn  ','tcp','ip\n1.1.1.1\nconn pid:42','echo hello']){
    assert.equal(appCommand(input),null)
  }
})
