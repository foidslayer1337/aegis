import type { Lan } from './lan'
export type Maybe = number | null
export type Point = { at: number; cpu: Maybe; ram: Maybe; gpu: Maybe; down: Maybe; up: Maybe; established: Maybe }
export type Proc = { pid: number; name: string; started: number; memory: number; cpu: Maybe }
export type Socket = { protocol: string; local: string; remote: string | null; state: string; pid: Maybe; observed_ms?: number }
export type Adapter = { name: string; ips: string[]; received: number; sent: number; rates: [number,number] | null }
export type AppTrafficBytes = { rx:number; tx:number }
export type AppTrafficRow = { pid:number; started:number; name:string; bytes:AppTrafficBytes; sockets:number }
export type AppTrafficFrame = {
  status:'unsupported'|'unavailable'|'baseline'|'ready'; at:number; interval_ms:number
  examined:number; comparable:number; unassigned:AppTrafficBytes|null; rows:AppTrafficRow[]
  limited:boolean; error:string|null
}
export type Snapshot = {
  lan:Lan; inventory_at:number; point: Point; os:string; model:string; cores:number; memory:number; used:number; uptime:Maybe
  disks:[string,number,number][]; sensors:[string,number][]; processes:Proc[]; adapters:Adapter[]
  sockets:Socket[]; errors:string[]
  app_traffic?:AppTrafficFrame
}
export type CoreStatus = { background:boolean; cadence:number|null; eco:boolean }
export type CoreControlStatus = CoreStatus & { login:'off'|'enabled'|'removing' }
export type Frame = { sample:Snapshot; retention: Maybe; archive_enabled: boolean; core?:CoreStatus|null }
export type Tick = { p:Point; adapters: Record<string,[number,number]|null>; traffic?:AppTrafficFrame }
export const tick = (s:Snapshot):Tick => ({
  p:s.point, adapters:Object.fromEntries(s.adapters.map(a=>[a.name,a.rates])), traffic:s.app_traffic
})
export function selectRate(t:Tick, name:string):Point {
  if (!name) return t.p
  const rates=Object.hasOwn(t.adapters,name)?t.adapters[name]:null
  return {...t.p,down:rates?.[0]??null,up:rates?.[1]??null}
}
export function activity(sockets: Socket[], processes: Proc[]) {
  const names=new Map(processes.map(p=>[p.pid,p.name]))
  const counts=new Map<string,number>()
  for(const s of sockets) {
    if (s.state!=='ESTABLISHED' || s.protocol!=='TCP') continue
    const name=s.pid==null?'—':names.get(s.pid)??('PID '+s.pid)
    counts.set(name,(counts.get(name)??0)+1)
  }
  return [...counts].sort((a,b)=>b[1]-a[1])
}
export const percent=(n:Maybe)=>n==null?'—':n.toFixed(1)+'%'
export function bytes(n:Maybe,rate=false) {
  if(n==null || !Number.isFinite(n) || n<0) return '—'
  const index=Math.max(0,Math.min(4,Math.floor(Math.log(n)/Math.log(1024))))
  const value=n/1024**index
  return value.toFixed(index===0||value>=100?0:value>=10?1:2)+' '+['B','KiB','MiB','GiB','TiB'][index]+(rate?'/s':'')
}
export const speed=(n:Maybe)=>bytes(n,true)
export function uptime(sec:Maybe) {
  if(sec===null) return '—'
  return [Math.floor(sec/86400)+'d',Math.floor(sec/3600)%24+'h',Math.floor(sec/60)%60+'m'].join(' ')
}
export function daySpan(date:string) {
  const start=new Date(date+'T00:00:00')
  const end=new Date(start)
  end.setDate(start.getDate()+1)
  return {from:start.getTime(),until:end.getTime()}
}
export const today=()=>{const d=new Date();return new Date(+d-d.getTimezoneOffset()*60000).toISOString().slice(0,10)}
export function segments(values:Maybe[]) {
  const paths:number[][]=[]
  let open=false
  values.forEach((v,i)=>{
    if(v===null){open=false;return}
    if(!open)paths.push([])
    paths[paths.length-1].push(i)
    open=true
  })
  return paths
}
export function validSettings(s:unknown){
  const cfg=(s&&typeof s==='object'?s:{}) as Record<string,unknown>
  return {
    en:cfg.en===true,
    color:cfg.color==='ice'?'ice':'jade',
    quiet:cfg.quiet===true,
    eco:cfg.eco===true,
    tray:cfg.tray===true,
    closeToTray:cfg.tray===true&&cfg.closeToTray===true,
    interval:cfg.interval===5||cfg.interval===10?cfg.interval:2
  }
}
