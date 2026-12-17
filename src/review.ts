export type CheckId='standard'|'defender'|'domain'|'private'|'public'|'aslr'|'symlinks'|'hardlinks'|'selinux'|'secureboot'
export type Check={id:CheckId;source:string;value:number|null;expected:number}
export type Audit={at:number;checks:Check[]}
export type Resolver={adapter:string;ip:string}
export type Dns={at:number;source:string;partial:boolean;servers:Resolver[]}

export const outcome=(c:Check)=>c.value===null?'unknown':c.value===c.expected?'met':'review'

export function summarize(checks:Check[]){
  const total=checks.length
  const met=checks.filter(c=>outcome(c)==='met').length
  const unknown=checks.filter(c=>outcome(c)==='unknown').length
  const verified=total-unknown
  return {total,met,verified,unknown,review:verified-met}
}

export function compareAudits(before:Audit, after:Audit) {
  const prior=new Map(before.checks.map(check=>[check.id,check]))
  const changed: {before:Check;after:Check}[]=[]
  const scopeChanged: CheckId[]=[]
  for(const current of after.checks) {
    const old=prior.get(current.id)
    prior.delete(current.id)
    if(!old||old.source!==current.source||old.expected!==current.expected){
      scopeChanged.push(current.id)
    }else if(old.value!==current.value){
      changed.push({before:old,after:current})
    }
  }
  return {changed,scopeChanged:[...scopeChanged,...prior.keys()]}
}

const identity=(s:Resolver)=>JSON.stringify([s.adapter,s.ip])
export function compareDns(before:Dns|null,after:Dns){
  if(!before||before.partial||after.partial)return null
  const last=new Set(before.servers.map(identity))
  const now=new Set(after.servers.map(identity))
  return {
    added:after.servers.filter(s=>!last.has(identity(s))),
    removed:before.servers.filter(s=>!now.has(identity(s)))
  }
}

export function cadence(seconds:number,eco:boolean,hidden:boolean) {
  return hidden?20:eco?Math.max(seconds,5):seconds
}
