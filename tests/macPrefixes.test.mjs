import test from 'node:test'
import assert from 'node:assert/strict'
import { macRegistrant, readMacRegistry } from '../src/macPrefixes.ts'

const header = 'Registry,Assignment,Organization Name,Organization Address'
const file = (...rows) => [header, ...rows].join('\r\n')

test('longest MAC prefix wins and address data is discarded', () => {
  const registry = readMacRegistry([
    file('MA-L,002272,American Micro-Fuel Device Corp.,Ferndale'),
    file('MA-M,002272A,"Medium, Inc.","A city\nA country"'),
    '\ufeff' + file('MA-S,002272A13,"Small ""Works""",')
  ])
  assert.deepEqual(macRegistrant('00:22:72:a1:30:01', registry),
    { prefix:'002272A13', bits:36, name:'Small "Works"' })
  assert.equal(macRegistrant('00:22:72:a2:00:01', registry)?.name, 'Medium, Inc.')
  assert.equal(macRegistrant('00:22:72:b2:00:01', registry)?.bits, 24)
  assert.equal(registry.size, 3)
})

test('rejects invalid CSV without changing prior assignments', () => {
  assert.throws(() => readMacRegistry([file('MA-L,002272,"unfinished,address')]))
  assert.throws(() => readMacRegistry([file('MA-S,002272,Wrong size,address')]))
  assert.throws(() => readMacRegistry([file('MA-L,002272,Missing address column')]))
  assert.throws(() => readMacRegistry([file('MA-L,002272,Conflict,address', 'MA-L,002272,Other,address')]))
  assert.throws(() => readMacRegistry([file('MA-L,002272,Control\u0000 character,address')]))
})

test('never attributes local, randomized, multicast or invalid addresses', () => {
  const registry = readMacRegistry([file('MA-L,022272,Example,Address', 'MA-L,012272,Group,Address')])
  assert.equal(macRegistrant('02:22:72:00:00:01', registry), null)
  assert.equal(macRegistrant('01:22:72:00:00:01', registry), null)
  assert.equal(macRegistrant('01:22:72:00:00', registry), null)
  assert.equal(macRegistrant('00:22:72:00:00:01', registry), null)
})
