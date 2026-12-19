import type { Kind } from './alerts'
import type { Snapshot, Socket } from './model'

export type Neighbor = {
  ip:string; mac:string; adapter:string
  state:'reachable'|'stale'|'checking'|'static'|'cached'
}
export type Route = {adapter:string; gateway:string|null; family:4|6; metric:number}
export type Lan = {
  at:number; source:string; routes:Route[]; neighbors:Neighbor[]
  limited:boolean; errors:string[]; neighbors_ok:boolean; neighbors_partial?:boolean; routes_ok:boolean
}
export type Profile = {id:string; name:string; trusted:boolean}
export type Device = {
  id:string; adapter:string; mac:string; entries:Neighbor[]
  gateway:boolean; first:number; last:number; present:boolean
}
export type Change = {
  at:number; kind:Kind
  subject:string; detail:string; device?:string; repeats?:number
}
export type Session = {
  devices:Device[]; log:Change[]; cacheTime:number; routeKey:string|null
  listeners:string[]|null; baseline:boolean
}
export const blank=():Session=>({devices:[],log:[],cacheTime:0,routeKey:null,listeners:null,baseline:false})
export const profileKey='aegis.labels.v1'
export const identity=(adapter:string,mac:string)=>JSON.stringify([adapter,mac])
export const labelOf=(device:Device,profiles:Profile[])=>profiles.find(p=>p.id===device.id)
export const displayName=(device:Device,profiles:Profile[])=>labelOf(device,profiles)?.name||device.entries[0].ip
export const neighborCoverage=(lan:Lan)=>!lan.neighbors_ok?'unavailable':
  lan.limited||lan.neighbors_partial?'partial':'complete'
export const isListed=(d:Device,lan:Lan)=>d.present&&lan.neighbors_ok&&
  (neighborCoverage(lan)==='complete'||d.last===lan.at)

export function restoreLabels(raw:string|null):Profile[] {
  if(raw===null)return []
  const labels:unknown=JSON.parse(raw)
  if(!Array.isArray(labels)||labels.length>256)throw Error('Invalid saved device list')
  const seen=new Set<string>()
  return labels.map(p=>{
    if(!p||typeof p.id!=='string'||p.id.length>1024||typeof p.name!=='string'||p.name.length>48||
      typeof p.trusted!=='boolean'||seen.has(p.id))throw Error('Invalid device profile')
    const pair=JSON.parse(p.id)
    if(!Array.isArray(pair)||pair.length!==2||typeof pair[0]!=='string'||typeof pair[1]!=='string'||
      !/^([0-9A-F]{2}:){5}[0-9A-F]{2}$/.test(pair[1]))throw Error('Invalid address')
    seen.add(p.id)
    return {id:p.id,name:p.name,trusted:p.trusted}
  })
}

export function updateProfile(all:Profile[],id:string,name:string,trusted:boolean) {
  const clean=name.trim().slice(0,48)
  const rest=all.filter(p=>p.id!==id)
  if(!clean&&!trusted)return rest
  if(rest.length>=256)throw RangeError('256')
  return [...rest,{id,name:clean,trusted}]
}

function gatewayKey(routes:Route[]){
  return routes.map(r=>'IPv'+r.family+' · '+r.adapter+' · '+(r.gateway??'—')).sort().join(' / ')
}

export function groupDevices(lan:Lan) {
  const current=new Map<string,Device>()
  for(const entry of lan.neighbors){
    const id=identity(entry.adapter,entry.mac)
    let device=current.get(id)
    if(!device){
      device={id,adapter:entry.adapter,mac:entry.mac,entries:[],first:lan.at,last:lan.at,present:true,gateway:false}
      current.set(id,device)
    }
    device.entries.push(entry)
    if(lan.routes.some(r=>r.adapter===entry.adapter&&r.gateway===entry.ip))device.gateway=true
  }
  return current
}

// A cache entry can outlive a physical device. "present" only describes the OS table.
export function mergeChanges(log:Change[],changes:Change[]){
  if(!changes.length)return log
  const out=[...log]
  for(const event of changes){
    const same=out.findIndex(e=>e.kind===event.kind&&e.device===event.device&&
      e.subject===event.subject&&e.detail===event.detail&&event.at>=e.at&&event.at-e.at<60000)
    if(same>=0){
      const [old]=out.splice(same,1)
      out.unshift({...event,repeats:(old.repeats??1)+1})
    }else out.unshift(event)
    if(out.length>100)out.pop()
  }
  return out
}

export function observe(previous:Session,s:Snapshot,restart=false,onObserved?:(changes:readonly Change[])=>void):Session {
  const lan=s.lan
  const next={...previous}
  const changes:Change[]=[]
  if(lan.at!==previous.cacheTime) {
    next.cacheTime=lan.at
    const chronological=lan.at>previous.cacheTime
    const remembered=chronological?previous.devices:[]
    const complete=neighborCoverage(lan)==='complete'
    if(lan.neighbors_ok){
      const current=groupDevices(lan)
      const older=new Map(remembered.map(d=>[d.id,d]))
      for(const d of current.values()){
        const before=older.get(d.id)
        if(before)d.first=before.first
        if(complete&&!restart&&chronological&&previous.baseline&&!before?.present){
          changes.push({kind:before?'returned':'appeared',at:lan.at,device:d.id,
            subject:d.mac,detail:d.adapter+' · '+d.entries.map(e=>e.ip).join(', ')})
        }
      }
      const olderRows=remembered.filter(d=>!current.has(d.id)&&lan.at-d.last<=8*3600000)
        .sort((a,b)=>b.last-a.last)
      next.devices=[...current.values()]
      let totalEntries=lan.neighbors.length
      for(const d of olderRows){
        if(next.devices.length>=1280||totalEntries+d.entries.length>4096)break
        next.devices.push(complete?{...d,present:false,gateway:false}:d)
        totalEntries+=d.entries.length
      }
      next.baseline=complete
    } else {
      next.baseline=false
      next.devices=remembered
    }
    const key=lan.routes_ok?gatewayKey(lan.routes):null
    if(!restart&&chronological&&previous.routeKey!==null&&key!==null&&key!==previous.routeKey){
      changes.push({kind:'gateway',at:lan.at,subject:previous.routeKey||'—',detail:key||'—'})
    }
    next.routeKey=key
  }
  if(restart)next.baseline=neighborCoverage(lan)==='complete'
  const ok=!s.errors.some(e=>/^tcp/i.test(e))
  const listeners=ok?s.sockets.filter(row=>row.state==='LISTEN'&&row.protocol==='TCP'&&
    (row.local.startsWith('0.0.0.0:')||row.local.startsWith('[::]:'))):[]
  const keys=listeners.map(row=>String(row.pid)+'@'+row.local)
  if(!restart&&ok&&previous.listeners){
    const seen=new Set(previous.listeners)
    for(const [index,row] of listeners.entries()){
      const key=keys[index]
      if(seen.has(key))continue
      seen.add(key)
      const proc=s.processes.find(p=>p.pid===row.pid)
      changes.push({kind:'listener',at:s.point.at,subject:proc?.name||'TCP',
        detail:row.local+' · PID '+(row.pid??'—')})
    }
  }
  next.listeners=ok?keys:null
  onObserved?.(changes)
  next.log=mergeChanges(previous.log,changes)
  return next
}

export function findDevices(list:Device[],profiles:Profile[],query:string) {
  const q=query.toLowerCase().trim()
  return list.filter(d=>[d.adapter,d.mac,labelOf(d,profiles)?.name,...d.entries.map(e=>e.ip)].join(' ').toLowerCase().includes(q))
}
export function deviceState(d:Device){
  if(!d.present)return 'past'
  return d.entries.some(e=>e.state==='reachable')?'reachable':d.entries.some(e=>e.state==='checking')?'checking':
    d.entries.some(e=>e.state==='stale')?'stale':d.entries.every(e=>e.state==='static')?'static':'cached'
}
export function deviceEvidence(d:Device,lan:Lan){
  if(!lan.neighbors_ok||(neighborCoverage(lan)==='partial'&&d.last!==lan.at))return 'unknown'
  return deviceState(d)
}

export function inventory(lan:Lan,devices:Device[],profiles:Profile[],sampling:'live'|'paused'|'unavailable'){
  return {
    schema:'aegis.inventory.v1',
    source:lan.source,
    observed_at:lan.at,
    coverage:neighborCoverage(lan),
    sampling,
    devices:devices.map(d=>{
      const profile=labelOf(d,profiles)
      return {
        adapter:d.adapter,mac:d.mac,label:profile?.name||null,trusted:profile?.trusted??false,
        first_seen:d.first,last_seen:d.last,state:deviceEvidence(d,lan),
        addresses:[...new Set(d.entries.map(entry=>entry.ip))]
      }
    })
  }
}
export function diagnose(s:Snapshot) {
  const ips=s.adapters.flatMap(a=>a.ips)
  if(s.errors.some(e=>e.startsWith('Network:')))return 'unknown'
  if(!s.adapters.length)return 'adapter'
  if(!ips.length)return 'address'
  if(ips.every(ip=>ip.startsWith('169.254.')||/^fe[89ab][0-9a-f]:/i.test(ip)))return 'local'
  if(!s.lan.routes_ok)return 'unknown'
  if(!s.lan.routes.length)return 'route'
  return 'configured'
}

function canonicalHost(host:string) {
  if(!host.includes(':')||!/^[a-f0-9:.]+$/.test(host))return host
  try {
    const expanded=new URL('http://['+host+']/').hostname.slice(1,-1)
    const mapped=/^::ffff:([a-f0-9]{1,4}):([a-f0-9]{1,4})$/.exec(expanded)
    if(!mapped)return expanded
    return mapped.slice(1).flatMap(word=>{
      const value=Number.parseInt(word,16)
      return [value>>8,value&255]
    }).join('.')
  } catch {
    return host
  }
}

export function matchesEndpoint(row:Pick<Socket,'local'|'remote'>,query:string){
  const q=query.toLowerCase()
  if(q.startsWith('local:'))return row.local.toLowerCase()===q.slice(6)
  const address=canonicalHost(q.slice(3))
  return [row.local,row.remote].some(endpoint=>{
    if(!endpoint||!address)return false
    const host=endpoint.slice(0,endpoint.lastIndexOf(':')).replace(/^\[|\]$/g,'').split('%')[0].toLowerCase()
    return host===address||canonicalHost(host)===address
  })
}
