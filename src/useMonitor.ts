import { invoke } from '@tauri-apps/api/core'
import { useEffect, useRef, useState } from 'react'
import { blank, observe } from './lan'
import { tick, type Frame, type Tick, type Maybe } from './model'

export function useMonitor(interval:number,paused:boolean) {
  const [session,setSession]=useState(blank)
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
    async function loop(){
      const revision=generation.current
      try {
        const {sample,retention}=await invoke<Frame>('poll',{reset:first})
        if(cancelled)return
        setSnapshot(sample)
        if(revision===generation.current)setDays(retention)
        setError('')
        const current=tick(sample)
        const restart=first
        setSession(prev=>observe(prev,sample,restart))
        setSeries(prev=>[...(restart?[]:prev.filter(v=>v.p.at>sample.point.at-900000&&v.p.at<sample.point.at)),current].slice(-460))
        first=false
      }catch(e){
        if(!cancelled)setError(String(e))
        first=true
      }
      if(!cancelled)timer=window.setTimeout(loop,1000*(document.hidden?Math.max(interval,10):interval))
    }
    void loop()
    return ()=>{cancelled=true;window.clearTimeout(timer)}
  },[paused,interval,retry])
  return {snapshot,series,session,error,days,retryNow,configure}
}
