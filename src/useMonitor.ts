import { invoke } from '@tauri-apps/api/core'
import { useEffect, useRef, useState } from 'react'
import { cadence } from './review'
import { blank, observe } from './lan'
import { tick, type Frame, type Tick, type Maybe } from './model'

export function useMonitor(interval:number,paused:boolean) {
  const [session,setSession]=useState(blank)
  const latest=useRef(session)
  const [snapshot,setSnapshot]=useState<Frame['sample']>()
  const [series,setSeries]=useState<Tick[]>([])
  const [error,setError]=useState('')
  const [days,setDays]=useState<Maybe>(null)
  const [retry,setRetry]=useState(0)
  const retryNow=()=>setRetry(n=>n+1)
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
        const {sample,retention}=await invoke<Frame>('poll',{reset:first})
        if(cancelled)return
        latest.current=observe(latest.current,sample,first)
        timeline=[...(first?[]:timeline.filter(v=>v.p.at>sample.point.at-900000&&v.p.at<sample.point.at)),tick(sample)].slice(-460)
        // Keep the session and history current without reconciling hidden charts.
        if(!document.hidden||first){
          setSnapshot(sample)
          if(revision===generation.current)setDays(retention)
          setError('')
          setSession(latest.current)
          setSeries(timeline)
        }
        first=false
      }catch(e){
        if(!cancelled)setError(String(e))
        first=true
      }
      reading=false
      if(!cancelled)schedule()
    }
    void loop()
    return ()=>{cancelled=true;window.clearTimeout(timer);document.removeEventListener('visibilitychange',visibility)}
  },[paused,interval,retry])
  return {snapshot,series,session,error,days,retryNow,configure}
}
