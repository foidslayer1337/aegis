import { useId, useState } from 'react'
import { ArrowDownLeft, ArrowUpRight, Activity } from 'lucide-react'
import { segments, speed, type Point, type Maybe } from './model'

export type L = (pl:string,en:string)=>string
export const clock=(at:number)=>new Date(at).toLocaleTimeString('pl-PL',{hour12:false})

function path(coords:number[][],bottom:number) {
  const stroke=coords.map(([x,y],i)=>(i?'L':'M')+x+' '+y).join(' ')
  return {stroke,fill:stroke+' L'+coords.at(-1)![0]+' '+bottom+' L'+coords[0][0]+' '+bottom+' Z'}
}

export function Spark({values,cap=100}:{values:Maybe[];cap?:number}) {
  const id=useId().replaceAll(':','')
  return <svg className="spark" viewBox="0 0 180 38" preserveAspectRatio="none" aria-hidden="true">
    <defs><linearGradient id={id} x2="0" y2="1"><stop stopColor="currentColor" stopOpacity=".24"/><stop offset="1" stopColor="currentColor" stopOpacity="0"/></linearGradient></defs>
    {segments(values).map(group=>{
      const pts=group.map(i=>[179-(values.length-1-i)*178/Math.max(14,values.length-1),35-32*values[i]!/Math.max(1,cap)])
      const d=path(pts,38)
      return <g key={group[0]}><path d={d.fill} fill={'url(#'+id+')'}/><path d={d.stroke} fill="none" stroke="currentColor" strokeWidth="1.6" vectorEffect="non-scaling-stroke"/>
        <circle cx={pts.at(-1)![0]} cy={pts.at(-1)![1]} r="2" fill="currentColor"/></g>
    })}
  </svg>
}

type ChartProps={points:Point[]; t:L;range:number;setRange?:(n:number)=>void}
export function Chart({points,t,range,setRange}:ChartProps) {
  const [hover,setHover]=useState<number|null>(null)
  const last=points.at(-1)!
  const start=last.at-range*1000
  const series=points.filter(p=>p.at>=start)
  const peak=Math.max(1,...series.flatMap(p=>[p.down??0,p.up??0]))
  const max=2**Math.ceil(Math.log2(peak))
  const span=Math.min(range*1000,Math.max(16000,last.at-series[0].at))
  const pos=(i:number)=>1-(last.at-series[i].at)/span
  const selected=hover===null?series.length-1:series.reduce((a,_,b)=>Math.abs(pos(a)-hover)<Math.abs(pos(b)-hover)?a:b,0)
  const current=series[selected]
  const id=useId().replaceAll(':','')
  const empty=!series.some(p=>p.down!==null)
  return <section className="card traffic">
    <div className="title"><h2><Activity/>{t('Ruch sieciowy','Network traffic')}</h2>
      {setRange&&<div className="seg">{[60,300,900].map(seconds=><button key={seconds} className={seconds===range?'chosen':''} onClick={()=>setRange(seconds)}>{seconds/60} min</button>)}</div>}
    </div>
    <div className="readings">
      <div><small><ArrowDownLeft/>{t('Pobieranie','Download')}</small><strong>{speed(current.down)}</strong></div>
      <div className="upload"><small><ArrowUpRight/>{t('Wysyłanie','Upload')}</small><strong>{speed(current.up)}</strong></div>
      {hover!==null&&<time>{clock(current.at)}</time>}
    </div>
    <div className="plot" onPointerLeave={()=>setHover(null)} onPointerMove={e=>{
        const rect=e.currentTarget.getBoundingClientRect()
        setHover((e.clientX-rect.x)/rect.width)
      }}>
      {[1,.75,.5,.25,0].map(v=><div key={v} className="gridline" style={{top:(100-v*100)+'%'}}><span>{speed(v*max)}</span></div>)}
      <svg viewBox="0 0 600 165" preserveAspectRatio="none" aria-label={t('Przepustowość','Throughput')}>
        {(['up','down'] as const).map(key=><g key={key} style={{color:key==='down'?'var(--accent)':'var(--blue)'}}>
          <defs><linearGradient id={id+key} x2="0" y2="1"><stop stopColor="currentColor" stopOpacity=".3"/><stop offset="1" stopColor="currentColor" stopOpacity=".015"/></linearGradient></defs>
          {segments(series.map(p=>p[key])).map(group=>{
            const coords=group.map(i=>[pos(i)*600,163-series[i][key]!/max*157])
            const d=path(coords,165)
            return <g key={group[0]}><path d={d.fill} fill={'url(#'+id+key+')'}/><path d={d.stroke} stroke="currentColor" strokeWidth="2" vectorEffect="non-scaling-stroke" fill="none" strokeLinejoin="round"/></g>
          })}
          {current[key]!==null&&<circle cx={pos(selected)*600} cy={163-current[key]!/max*157} r="3.3" fill="currentColor" stroke="var(--surface)" strokeWidth="1.2"/>}
        </g>)}
      </svg>
      {hover!==null&&<i className="guide" style={{left:pos(selected)*100+'%'}}/>}
      {empty&&<span className="waiting">{t('Oczekiwanie na pomiar','Awaiting measurement')}</span>}
      <div className="axis">{[0,.25,.5,.75,1].map(s=><span key={s}>{clock(last.at-span*(1-s))}</span>)}</div>
    </div>
  </section>
}
