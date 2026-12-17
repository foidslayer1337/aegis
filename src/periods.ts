export type Slot={start:number;end:number;offset:number}
export type Bucket={
  slot:Slot;count:number;observed_ms:number;rx:number|null;tx:number|null
  cpu:number|null;cpu_peak:number|null;cpu_count:number;ram:number|null;ram_peak:number|null;ram_count:number
  gpu:number|null;gpu_peak:number|null;gpu_count:number;tcp_peak:number|null;down_peak:number|null;up_peak:number|null
}

export function periods(date:string,days:number):Slot[]{
  if(![1,7,30].includes(days)||!/^\d{4}-\d{2}-\d{2}$/.test(date))return []
  const start=new Date(date+'T00:00:00')
  if(!Number.isFinite(+start)||start.getDate()!==Number(date.slice(8))||+start<0)return []
  const until=new Date(start)
  until.setDate(start.getDate()+1)
  start.setDate(start.getDate()-days+1)
  if(+start<0)return []
  const slots:Slot[]=[]
  while(+start<+until){
    const from=+start,offset=-start.getTimezoneOffset()
    if(days===1)start.setTime(Math.min(+until,+start+3600000))
    else start.setDate(start.getDate()+1)
    slots.push({start:from,end:+start,offset})
  }
  return slots
}

export function summarizeRows(rows:Bucket[]){
  const measured=rows.filter(b=>b.observed_ms>0)
  const total=(key:'rx'|'tx')=>{
    const numbers=measured.flatMap(b=>b[key]===null?[]:[b[key]])
    return numbers.length?numbers.reduce((a,b)=>a+b,0):null
  }
  const mean=(key:'cpu'|'ram'|'gpu')=>{
    let n=0,sum=0
    for(const row of rows){
      const samples=row[(key+'_count') as 'cpu_count'|'ram_count'|'gpu_count']
      if(row[key]!==null&&samples>0){n+=samples;sum+=samples*row[key]}
    }
    return n?sum/n:null
  }
  const tcp=rows.flatMap(b=>b.tcp_peak===null?[]:[b.tcp_peak])
  return {
    rx:total('rx'),tx:total('tx'),cpu:mean('cpu'),ram:mean('ram'),gpu:mean('gpu'),
    duration:measured.reduce((n,b)=>n+b.observed_ms,0),
    samples:rows.reduce((n,b)=>n+b.count,0),tcp:tcp.length?Math.max(...tcp):null,
  }
}

export function labelSlot(slot:Slot,hourly:boolean,long=false){
  const d=new Date(slot.start)
  if(!hourly)return String(d.getDate()).padStart(2,'0')+'.'+String(d.getMonth()+1).padStart(2,'0')
  const padding=(n:number)=>String(n).padStart(2,'0')
  const offset=Math.abs(slot.offset)
  return padding(d.getHours())+':'+padding(d.getMinutes())+(long?' UTC'+(slot.offset<0?'−':'+')+padding(Math.floor(offset/60))+':'+padding(offset%60):'')
}

export function localDate(ts:number){
  const date=new Date(ts)
  return new Date(ts-date.getTimezoneOffset()*60_000).toISOString().slice(0,10)
}

export function precedingPeriods(slots:Slot[],span:number){
  if(!slots.length)return []
  const end=new Date(slots[0].start)
  end.setDate(end.getDate()-1)
  if(+end<0)return []
  return periods(localDate(+end),span)
}

export function reportDifference(current:number|null,previous:number|null){
  return current===null||previous===null?null:current-previous
}

export function bytesPerObservedHour(total:number|null,observedMs:number){
  return total===null||observedMs<=0?null:total*3_600_000/observedMs
}
