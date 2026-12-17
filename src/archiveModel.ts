import { requiresReview } from './alerts.ts'
import type { Change } from './lan'
import type { Kind } from './alerts'

// Keep the slot order in sync with event_archive::KINDS.
const slot: Record<Kind,number>={appeared:0,returned:1,gateway:2,listener:3,cpu:4,ram:5,down:6,up:7}
export function archiveCounts(...batches: ReadonlyArray<readonly Pick<Change,'kind'>[]>) {
  const counts=[0,0,0,0,0,0,0,0]
  for(const batch of batches)for(const e of batch)counts[slot[e.kind]]++
  return counts
}

export type ArchivedEvent={minute:number;kind:Kind;count:number}
export type ArchiveResult={enabled:boolean;entries:ArchivedEvent[]}
export function filterArchive(rows:ArchivedEvent[],kind:string,review:boolean) {
  return rows.filter(e=>(kind==='all'||e.kind===kind)&&
    (!review||requiresReview(e.kind)))
}
