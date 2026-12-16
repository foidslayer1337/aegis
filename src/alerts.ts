import type { Change,Profile } from './lan'
import type { Point } from './model'

export const kinds=['appeared','returned','gateway','listener','cpu','ram','down','up'] as const
export const sensors=['cpu','ram','down','up'] as const
export type Sensor=typeof sensors[number]
export type Kind=typeof kinds[number]
export type Rules={
  enabled:boolean; mutedUntil:number; skipTrusted:boolean; quiet:boolean; from:number; until:number
  kinds:Kind[]; limits:Record<Sensor,number>
}
export const rulesKey='aegis.alerts.v1'
export const steps:Record<Sensor,number[]>={
  cpu:[0,50,70,80,90,95],ram:[0,50,70,80,90,95],
  down:[0,1,2,5,10,20,50,100,250],up:[0,1,2,5,10,20,50,100,250]
}
export const unit=(s:Sensor)=>s==='cpu'||s==='ram'?'%':'MiB/s'
export function normalize(raw:unknown):Rules{
  const c=(raw&&typeof raw==='object'?raw:{}) as Partial<Rules>
  const hour=(n:unknown,d:number)=>typeof n==='number'&&Number.isInteger(n)&&n>=0&&n<=23?n:d
  const limits={cpu:0,ram:0,down:0,up:0}
  for(const key of sensors){
    const value=c.limits?.[key]
    if(typeof value==='number'&&steps[key].includes(value))limits[key]=value
  }
  return {
    enabled:c.enabled===true,skipTrusted:c.skipTrusted!==false,
    mutedUntil:typeof c.mutedUntil==='number'&&Number.isSafeInteger(c.mutedUntil)&&c.mutedUntil>=0&&c.mutedUntil<=8640000000000000?c.mutedUntil:0,
    quiet:c.quiet===true,from:hour(c.from,22),until:hour(c.until,7),
    kinds:Array.isArray(c.kinds)?kinds.filter(k=>c.kinds?.includes(k)):['appeared','gateway','listener','cpu','ram','down','up'],
    limits
  }
}

export function silence(rules:Rules,now:number) {
  if(rules.mutedUntil>now)return 'snooze'
  if(!rules.quiet)return null
  const hour=new Date(now).getHours()
  const {from,until}=rules
  const quiet=from<until?hour>=from&&hour<until:hour>=from||hour<until
  return quiet?'quiet':null
}

export function shouldSend(events:Change[],rules:Rules,profiles:Profile[],now:number,last:number|null){
  if(!rules.enabled||silence(rules,now))return false
  if(last!==null&&now>=last&&now-last<60000)return false
  return events.some(e=>!e.repeats&&rules.kinds.includes(e.kind)&&
    !(rules.skipTrusted&&e.device&&profiles.some(p=>p.id===e.device&&p.trusted)))
}

export type Tracking={at:number;state:Partial<Record<Sensor,{limit:number;count:number;latched:boolean}>>}
export const fresh=():Tracking=>({at:0,state:{}})
export function advance(prev:Tracking,p:Point,limits:Rules['limits'],restart:boolean){
  const next:Tracking={at:p.at,state:{}}
  const events:Change[]=[]
  if(restart)return {next,events}
  for(const kind of sensors){
    const limit=limits[kind]
    const raw=p[kind]
    if(!limit||raw===null||!Number.isFinite(raw))continue
    const v=unit(kind)==='%'?raw:raw/1048576
    const last=p.at>prev.at&&p.at-prev.at<=30000?prev.state[kind]:undefined
    const current=last?.limit===limit?{...last}:{limit,count:0,latched:false}
    if(v<limit*0.9)current.latched=false
    current.count=v>=limit?Math.min(3,current.count+1):0
    if(!current.latched&&current.count===3){
      events.push({kind,at:p.at,subject:kind==='up'?'TX':kind==='down'?'RX':kind.toUpperCase(),
        detail:v.toFixed(1)+' '+unit(kind)+' ≥ '+limit+' '+unit(kind)})
      current.latched=true
    }
    next.state[kind]=current
  }
  return {next,events}
}

export const requiresReview=(kind:Kind)=>kind!=='returned'&&kind!=='appeared'
export function filterEvents(log:Change[],profiles:Profile[],kind:string,review:boolean,query:string){
  const q=query.toLowerCase().trim()
  return log.filter(e=>(kind==='all'||kind===e.kind)&&(!review||requiresReview(e.kind))&&
    [e.subject,e.detail,profiles.find(p=>p.id===e.device)?.name].join(' ').toLowerCase().includes(q))
}
