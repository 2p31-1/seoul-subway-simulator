import type {Network,Dir} from '../lines.ts'

export interface Branch {key:string,index:number,dir:Dir,junction:string,destination:string}

// Ordered paths can share a trunk in either direction. Walk the common stops
// until the first different successor. Never offer a different stopping pattern
// (e.g. Line 9 express) as a physical junction.
export function branchOptions(net:Network,key:string,origin:string,dir:Dir):Branch[]{
  if(!['K1','K2','K5','Kc','Kf','Kj'].includes(key.slice(0,2)))return []
  const stops=net[key].stops
  const start=stops.findIndex(s=>s.name===origin)
  if(start<0)return []
  const result:Branch[]=[]
  const paths=new Set<string>()
  for(const k of Object.keys(net)){
    if(k===key||k.slice(0,2)!==key.slice(0,2))continue
    const target=net[k].stops,index=target.findIndex(s=>s.name===origin)
    if(index<0)continue
    const add=(d:Dir,junction:string)=>{
      const next=target[index+d]??(k==='K2'?target[target.length-2]:undefined)
      if(!next)return
      // North of Guro the Incheon and Sinchang lines can offer the
      // exact same continuation from a short working. Show it once.
      const path=(d===1?target.slice(index):target.slice(0,index+1).reverse()).map(s=>s.name).join('/')
      if(paths.has(path))return
      paths.add(path)
      const destination=k==='K2'?next.name+' 방면 순환':target[d===1?target.length-1:0].name+'행'
      result.push({key:k,index,dir:d,junction,destination})
    }
    if(k==='K2'){add(1,origin);add(-1,origin);continue}
    if(key==='K2'){add(1,origin);continue}
    if(!stops[start+dir]){
      for(const d of [1,-1] as const)if(target[index+d]?.name!==stops[start-dir]?.name)add(d,origin)
      continue
    }
    let a=start,b=index
    while(stops[a+dir]&&stops[a+dir].name===target[b+dir]?.name){a+=dir;b+=dir}
    if(target[b+dir]&&target[b+dir].name!==stops[a-dir]?.name)add(dir,stops[a].name)
  }
  return result
}
