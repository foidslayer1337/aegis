export function commandText(value: string) {
  return value.toLocaleLowerCase().normalize('NFD').replace(/\p{Diacritic}/gu, '').replaceAll('ł', 'l').trim()
}

export function matchCommands<T extends {label: string; hints?: string}>(items: readonly T[], query: string): T[] {
  const needle = commandText(query)
  if (!needle) return Array.from(items)
  const terms = needle.split(/\s+/)
  return items.map((item, index) => {
    const label = commandText(item.label)
    const hints = commandText(item.hints ?? '')
    const matches = terms.every(term => label.includes(term) || hints.includes(term))
    const score = label === needle ? 0 : label.startsWith(needle) ? 1 :
      label.includes(needle) ? 2 : hints.split(/\s+/).includes(needle) ? 3 : 4
    return {item, index, matches, score}
  }).filter(item => item.matches).sort((a,b) => a.score-b.score || a.index-b.index).map(row => row.item)
}

export function moveSelection(index: number, step: number, size: number) {
  return size ? (index + step + size) % size : 0
}

export function appCommand(query: string) {
  const typed = query.trim()
  const input = typed.startsWith('>') ? typed.slice(1).trimStart() : typed
  const match = /^(ip|conn)\s+([^\r\n]+)$/i.exec(input)
  if (!match) return null
  const argument = match[2].trim()
  return argument ? { name: match[1].toLowerCase(), argument } : null
}
