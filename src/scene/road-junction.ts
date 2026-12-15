import {corrected,type Roads} from './road-grade.ts'

type Arm={dx:number,dz:number,width:number}
type Nodes=Map<string,Arm[]>
const indexes=new WeakMap<number[][],Nodes>()
function nodes(source:number[][]){
  let map=indexes.get(source)
  if(map)return map
  map=new Map()
  for(const row of corrected(source)){
    const [x,z,u,v,width,bridge,f,b,freeway]=row
    const length=Math.hypot(u-x,v-z)
    if(length<1||bridge||freeway||!f&&!b)continue
    for(const sign of [1,-1]){
      const key=sign===1?x+','+z:u+','+v
      let list=map.get(key)
      if(!list)map.set(key,list=[])
      list.push({dx:sign*(u-x)/length,dz:sign*(v-z)/length,width})
    }
  }
  indexes.set(source,map)
  return map
}

// Project the outside of each angled branch onto the incoming curb.
// Check neighbouring cells before trimming any paint or sidewalk, so
// the intersection is identical whichever tile streams first.
function setback(roads:Roads,x:number,z:number,dx:number,dz:number,w:number){
  let count=0,cut=0
  const key=x+','+z
  const reach=w*.5+(w>=10?2.66:1.74)
  for(let i=Math.floor((x-42)/250);i<=Math.floor((x+42)/250);i++)
    for(let j=Math.floor((z-42)/250);j<=Math.floor((z+42)/250);j++){
      const tile=roads[i+','+j]
      if(!tile)continue
      const arms=nodes(tile).get(key)
      if(!arms)continue
      count+=arms.length
      for(const arm of arms){
        const sin=Math.abs(dx*arm.dz-dz*arm.dx)
        if(sin<.4)continue
        const cos=Math.max(0,dx*arm.dx+dz*arm.dz)
        cut=Math.max(cut,(arm.width*.5+reach*cos)/sin)
      }
    }
  return count>=3?cut:0
}

export function markingRange(roads:Roads,row:number[]){
  const [x,z,u,v,width,bridge,,,freeway]=row
  const length=Math.hypot(u-x,v-z)
  let from=(row[16]??0)*.1,to=length-(row[17]??0)*.1
  if(!bridge&&!freeway&&length>0){
    const dx=(u-x)/length,dz=(v-z)/length
    from=Math.max(from,setback(roads,x,z,dx,dz,width))
    to=Math.min(to,length-setback(roads,u,v,-dx,-dz,width))
  }
  return {from,to}
}
