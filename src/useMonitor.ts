import { invoke } from '@tauri-apps/api/core'
import { useCallback, useEffect, useRef, useState } from 'react'
import { cadence } from './review'
import { archiveCounts } from './archiveModel'
import { blank, observe, mergeChanges, type Change } from './lan'
import { advance, fresh, type Rules } from './alerts'
import { tick, type CoreStatus, type Frame, type Tick, type Maybe } from './model'

export function useMonitor(interval:number,paused:boolean,eco:boolean,rules:Rules,onChanges:(events:Change[])=>void) {
  const policies=useRef({rules,onChanges})
  policies.current={rules,onChanges}
  const [session,setSession]=useState(blank)
  const latest=useRef(session)
  const [snapshot,setSnapshot]=useState<Frame['sample']>()
  const [series,setSeries]=useState<Tick[]>([])
  const [error,setError]=useState('')
  const [core,setCore]=useState<CoreStatus|null>(null)
  const [archiveError,setArchiveError]=useState(false)
  const [archiveRevision,refreshArchive]=useState(0)
  const [days,setDays]=useState<Maybe>(null)
  const [retry,setRetry]=useState(0)
  const retryNow=useCallback(()=>setRetry(n=>n+1),[])
  const generation=useRef(0)
  const configure=async(value:number)=>{
    generation.current++
    await invoke('configure',{days:value})
    setDays(value)
    generation.current++
  }
  useEffect(()=>{
    if(paused)return
    let cancelled=false
    let timer:number
    let first=true
    let reading=false
    let timeline:Tick[]=[]
    let tracking=fresh()
    function schedule(){
      window.clearTimeout(timer)
      timer=window.setTimeout(loop,1000*cadence(interval,false,document.hidden))
    }
    function visibility(){
      if(reading||cancelled)return
      window.clearTimeout(timer)
      if(document.hidden)schedule()
      else void loop()
    }
    document.addEventListener('visibilitychange',visibility)
    async function loop(){
      reading=true
      const revision=generation.current
      try {
        const {sample,retention,archive_enabled,core:background}=await invoke<Frame>('poll',{reset:first,eco})
        if(cancelled)return
        if(!document.hidden||first){
          setCore(previous=>previous?.cadence===background?.cadence&&previous?.eco===background?.eco?
            previous:background??null)
          if(revision===generation.current)setDays(retention)
          setError('')
        }
        // A faster desktop poll can read the same frame repeatedly from the Core.
        if(!first&&timeline.at(-1)?.p.at===sample.point.at)return
        const previous=latest.current
        let observations: readonly Change[]=[]
        const seen=observe(previous,sample,first,changes=>{observations=changes})
        const update=advance(tracking,sample.point,policies.current.rules.limits,first)
        tracking=update.next
        const log=mergeChanges(seen.log,update.events)
        latest.current={...seen,log}
        if(log!==previous.log&&!first){
          const past=new Set(previous.log)
          policies.current.onChanges(log.filter(entry=>!past.has(entry)))
        }
        const next=tick(sample)
        const cached=timeline.at(-1)?.traffic
        if(!first&&cached&&cached.at===next.traffic?.at)next.traffic=cached
        timeline=[...(first?[]:timeline.filter(v=>v.p.at>sample.point.at-900000&&v.p.at<sample.point.at)),next].slice(-460)
        // Keep the session and history current without reconciling hidden charts.
        if(!document.hidden||first){
          setSnapshot(sample)
          setSession(latest.current)
          setSeries(timeline)
        }
        if(archive_enabled&&!first&&(observations.length||update.events.length)){
          try{
            await invoke('record_event_archive',{at:sample.point.at,counts:archiveCounts(observations,update.events)})
            if(!cancelled){setArchiveError(false);refreshArchive(v=>v+1)}
          }catch{
            if(!cancelled)setArchiveError(true)
          }
        }else if(!archive_enabled)setArchiveError(false)
        first=false
      }catch(e){
        if(!cancelled)setError(String(e))
        first=true
      }finally{
        reading=false
        if(!cancelled)schedule()
      }
    }
    void loop()
    return ()=>{cancelled=true;window.clearTimeout(timer);document.removeEventListener('visibilitychange',visibility)}
  },[paused,interval,eco,retry])
  return {snapshot,series,session,error,days,retryNow,configure,archiveError,archiveRevision,core,setCore}
}
