import type { AppTrafficFrame, AppTrafficRow, Point, Tick } from './model'

export const processKey=(row:AppTrafficRow)=>row.pid+'@'+row.started

export function trafficFrames(series:Tick[], last:AppTrafficFrame, seconds:number) {
  const cutoff=last.at-seconds*1000
  const frames=new Map<number,AppTrafficFrame>()
  for(const entry of series){
    if(entry.traffic&&entry.traffic.at>=cutoff&&entry.traffic.at<=last.at)frames.set(entry.traffic.at,entry.traffic)
  }
  frames.set(last.at,last)
  return [...frames.values()].sort((a,b)=>a.at-b.at)
}

export function trafficTotals(frames:AppTrafficFrame[]) {
  const rows=new Map<string,AppTrafficRow>()
  for(const frame of frames){
    for(const row of frame.rows){
      const key=processKey(row)
      const previous=rows.get(key)
      rows.set(key,{...row,bytes:{rx:row.bytes.rx+(previous?.bytes.rx??0),tx:row.bytes.tx+(previous?.bytes.tx??0)}})
    }
  }
  return [...rows.values()].sort((a,b)=>
    (b.bytes.rx+b.bytes.tx)-(a.bytes.rx+a.bytes.tx)||a.pid-b.pid||a.started-b.started)
}

export function trafficPoints(frames:AppTrafficFrame[], key:string):Point[] {
  return frames.map(frame=>{
    const row=frame.rows.find(row=>processKey(row)===key)
    const seconds=frame.interval_ms/1000
    return {at:frame.at,cpu:null,ram:null,gpu:null,established:null,
      down:row&&seconds>0?row.bytes.rx/seconds:null,
      up:row&&seconds>0?row.bytes.tx/seconds:null}
  })
}
