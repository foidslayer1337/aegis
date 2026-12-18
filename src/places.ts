import type { Proc, Socket } from './model'
import type { L } from './charts'

export type Peer={remote:string;pid:number|null;process:string|null;connections:number}
export type Index=Record<string,string>
export const isRegion=(s:string)=>/^[A-Z]{2}$/.test(s)

export function regionName(t:L){
  const special:Index={
    private:t('Prywatne i współdzielone','Private and shared'),
    loopback:t('Ten komputer','This computer'),
    special:t('Specjalne','Special use'),unknown:t('Bez przypisania','Unassigned'),
    public:t('Publiczny','Public')
  }
  let names:Intl.DisplayNames|undefined
  try{names=new Intl.DisplayNames([t('pl','en')],{type:'region'})}catch{/* use ISO codes */}
  return (key:string)=>special[key]??(isRegion(key)?names?.of(key)??key:key)
}

export function activePeers(sockets:Socket[],processes:Proc[]) {
  const names=new Map(processes.map(p=>[p.pid,p.name]))
  const grouped=new Map<string,Peer>()
  for(const s of sockets){
    if(s.protocol!=='TCP'||s.state!=='ESTABLISHED'||!s.remote)continue
    const key=s.pid+'|'+s.remote
    const existing=grouped.get(key)
    if(existing)existing.connections++
    else grouped.set(key,{pid:s.pid,remote:s.remote,process:s.pid===null?null:names.get(s.pid)??null,connections:1})
  }
  return [...grouped.values()].sort((a,b)=>b.connections-a.connections||a.remote.localeCompare(b.remote))
}

export function areas(peers:Peer[],index:Index,query:string,region:string,version:string,name:(id:string)=>string) {
  const word=query.trim().toLocaleLowerCase()
  const counts=new Map<string,number>()
  let all=0,matched=0,mapped=0
  const rows=[]
  for(const peer of peers){
    if(version && (peer.remote.startsWith('[') ? '6' : '4')!==version)continue
    const code=Object.hasOwn(index,peer.remote)?index[peer.remote]:'unknown'
    if(word&&![peer.remote,peer.pid??'',peer.process??'',code,name(code)].join(' ').toLocaleLowerCase().includes(word))continue
    counts.set(code,(counts.get(code)??0)+peer.connections)
    all+=peer.connections
    if(isRegion(code))mapped+=peer.connections
    if(region&&region!==code)continue
    matched+=peer.connections
    rows.push({...peer,code})
  }
  return {rows,all,matched,mapped,groups:[...counts].sort((a,b)=>b[1]-a[1]||a[0].localeCompare(b[0]))}
}
