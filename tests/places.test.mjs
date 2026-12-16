import {test} from 'node:test'
import assert from 'node:assert/strict'
import {activePeers,areas} from '../src/places.ts'
import {land,anchors} from '../src/coast.ts'

const row={pid:4,remote:'192.0.2.1:443',protocol:'TCP',state:'ESTABLISHED'}
const peers=activePeers([row,row,{...row,protocol:'UDP'},{...row,state:'LISTEN'},
  {...row,pid:null,remote:'[::1]:80'},{...row,pid:5}], [{pid:4,name:'Photo Editor'}])
const index={'192.0.2.1:443':'PL','[::1]:80':'loopback'}
const name=code=>code==='PL'?'Polska':'Local'
test('TCP groups retain distinct owners and only established sockets',()=>{
  assert.equal(peers.length,3)
  assert.equal(peers[0].connections,2)
  assert.equal(peers.filter(p=>p.process===null).length,2)
  const {all,mapped,matched,rows,groups}=areas(peers,index,'','PL','',name)
  assert.deepEqual([all,mapped,matched,rows.length],[4,3,3,2])
  assert.deepEqual(groups,[['PL',3],['loopback',1]])
})
test('country, process, IP family and missing data filters',()=>{
  assert.equal(areas(peers,index,'polsk','','4',name).matched,3)
  assert.equal(areas(peers,index,'editor','','',name).all,2)
  assert.equal(areas(peers,index,'','','6',name).matched,1)
  assert.equal(areas(peers,{},'','unknown','',name).matched,4)
  assert.equal(areas(peers,{},'','PL','',name).matched,0)
})
test('projected land and label coordinates fit the atlas',()=>{
  assert.match(land,/^[M0-9., Z-]+$/)
  assert.ok(Object.keys(anchors).length>165)
  for(const [x,y] of Object.values(anchors))assert.ok(x>=0&&x<=900&&y>=0&&y<=450)
  assert.ok(anchors.PL[0]>480&&anchors.PL[0]<520&&anchors.PL[1]<105)
})
