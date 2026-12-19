const prefixLengths = new Map([['MA-L', 6], ['MA-M', 7], ['MA-S', 9]])
const lookupLengths = [9, 7, 6]
export const registryBytes = 16 * 1024 * 1024
const maxPrefixes = 100_000
export type MacRegistry = Map<string, string>

function* csvRows(text: string) {
  const field = /("(?:[^"]|"")*"|[^,"\r\n]*)(,|\r\n|\n|\r|$)/y
  let offset = text.startsWith('\ufeff') ? 1 : 0
  let row: string[] = []
  while (offset < text.length) {
    field.lastIndex = offset
    const match = field.exec(text)
    if (!match || match[0].length === 0 || match[1].length > 4096 || row.length >= 4) {
      throw new Error('Invalid MAC registry CSV')
    }
    offset = field.lastIndex
    const value = match[1]
    row.push(value.startsWith('"') ? value.slice(1, -1).replaceAll('""', '"') : value)
    if (match[2] !== ',') {
      if (row.length > 1 || row[0] !== '') yield row
      row = []
    }
  }
  if (row.length) yield [...row, '']
}

export function readMacRegistry(files: string[]): MacRegistry {
  const registry: MacRegistry = new Map()
  for (const text of files) {
    const rows = csvRows(text)
    const header = rows.next().value
    if (!header || header.join(',') !== 'Registry,Assignment,Organization Name,Organization Address') {
      throw new Error('Unexpected MAC registry CSV headers')
    }
    for (const row of rows) {
      const [type, block, organization] = row
      const length = prefixLengths.get(type)
      const name = organization?.trim()
      if (row.length !== 4 || block.length !== length || !/^[0-9a-f]+$/i.test(block) ||
          !name || name.length > 256 || /[\u0000-\u001f\u007f]/.test(name)) {
        throw new Error('Invalid MAC registry assignment')
      }
      const key = block.toUpperCase()
      const previous = registry.get(key)
      if (previous !== undefined && previous !== name) throw new Error('Conflicting MAC registry assignments')
      registry.set(key, name)
      if (registry.size > maxPrefixes) throw new Error('Too many MAC registry assignments')
    }
  }
  if (!registry.size) throw new Error('Empty MAC registry')
  return registry
}

export function macRegistrant(mac: string, registry: MacRegistry) {
  if (!/^([0-9a-f]{2}:){5}[0-9a-f]{2}$/i.test(mac) || (Number.parseInt(mac.slice(0, 2), 16) & 3) !== 0) {
    return null
  }
  const address = mac.replaceAll(':', '').toUpperCase()
  for (const length of lookupLengths) {
    const prefix = address.slice(0, length)
    const name = registry.get(prefix)
    if (name) return { name, prefix, bits: length * 4 }
  }
  return null
}
