import {isListed,type Device,type Lan,type Route} from './lan.ts'

type Link={route:Route; device?:Device}
export type Segment={adapter:string;neighbors:Device[];links:Link[]}

export function segments(lan:Lan,devices:Device[]){
  const grouped=new Map<string,Segment>()
  const get=(adapter:string)=>{
    const segment:Segment=grouped.get(adapter)??{adapter,neighbors:[],links:[]}
    grouped.set(adapter,segment)
    return segment
  }
  if(lan.neighbors_ok){
    for(const device of devices){
      if(isListed(device,lan))get(device.adapter).neighbors.push(device)
    }
  }
  if(lan.routes_ok){
    for(const route of lan.routes){
      const segment=get(route.adapter)
      const match=segment.neighbors.filter(n=>n.entries.some(e=>e.ip===route.gateway))
      segment.links.push({route,device:match.length===1?match[0]:undefined})
    }
  }
  return [...grouped.values()].sort((a,b)=>b.links.length-a.links.length||a.adapter.localeCompare(b.adapter))
}
