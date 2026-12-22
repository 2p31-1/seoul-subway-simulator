import type {Course,Platform} from '../course.ts'
import {clamp,smoothstep} from '../lines.ts'
import type {Apron} from './openStation.ts'
import {gapAt} from './way.ts'

// Daebang and Singil each have three platforms. Platform 1 stands beside the
// express road for Incheon, 2 and 3 share an island between the express road
// for Yongsan and the local one for Incheon, and 4 stands beside the local
// road for Seoul (#24753, #20101, #18741, #5428). A course only builds the pair
// it runs on. The other pair is mapped scenery, and OSM draws it as little as
// 9 m away at the platform ends and 2.7 m from rail to rail. Along the
// platforms it is moved to the spacing the island needs.
type Plan={
  // Local road to express road across the island, and the width of platform 1.
  span:number;first:number
  // The mapped distance, every 50 m from −250 to 250 towards Incheon.
  mapped:number[]
}
const plans:Record<string,Plan>={
  '137':{span:12.2,first:5.5,mapped:[4.2,5.5,7.7,9.9,11.6,12.3,11.2,9.5,8,6.4,5.6]},
  '138':{span:15,first:3.6,mapped:[9.2,9.3,11.4,14.1,15.2,15,14.3,13.2,10.2,7.6,6.6]}
}
const pitch=4.3,half=105
const planOf=(c:Course,st:Platform)=>c.line.code.startsWith('K1')&&!st.absent?plans[st.stop.code]:undefined
const express=(c:Course)=>c.track.han?.road==='express'
// The island is to the left of the local road for Incheon and of the express
// road for Yongsan. The other two courses have it beyond the opposite road.
const beyond=(c:Course)=>express(c)===(c.dir===1)

export function daebangAprons(c:Course,st:Platform):Apron[]|undefined{
  const plan=planOf(c,st)
  if(!plan)return
  const e=st.edge,gap=gapAt(c,st.d),wide=5.8
  const [own,far]=express(c)?[plan.first,wide]:[wide,plan.first]
  const list:Apron[]=[
    {left:-(plan.span+pitch+e+far),right:-(plan.span+pitch+e),fence:-1},
    {left:e-plan.span,right:-e,fence:0},
    {left:gap+e,right:gap+e+own,fence:1}
  ]
  return beyond(c)?list.map(p=>({left:gap-p.right,right:gap-p.left,fence:0-p.fence})).reverse():list
}

const cache=new WeakMap<Course,Platform[]>()
function locate(c:Course,x:number,z:number,reach:number){
  let near=cache.get(c)
  if(!near)cache.set(c,near=c.stations.filter(st=>planOf(c,st)))
  for(const st of near){
    if((x-st.stop.x)**2+(z-st.stop.y)**2>(reach+140)**2)continue
    let d=st.d,p=c.frame(d)
    for(let i=0;i<3;i++){
      d+=(x-p.x)*p.dx+(z-p.z)*p.dz
      p=c.frame(d)
    }
    if(Math.abs(d-st.d)>reach)continue
    return {st,plan:planOf(c,st)!,t:(d-st.d)*c.dir,p,v:(z-p.z)*p.dx-(x-p.x)*p.dz}
  }
}

/** A mapped side track, moved clear of the island along the platforms. */
export function besideIsland(c:Course,row:number[]){
  const s=beyond(c)?1:-1
  const ends=[0,2].map(i=>{
    const [x,z]=[row[i],row[i+1]],at=locate(c,x,z,240)
    if(!at)return [x,z]
    const {plan,t,p,v}=at,u=clamp(t/50+5,0,10),k=Math.min(9,Math.floor(u))
    const near=plan.mapped[k]+(plan.mapped[k+1]-plan.mapped[k])*(u-k)
    // Rail to rail on the map, for the player's pair and for the other one.
    const [mine,other]=express(c)?[2.8,3.7]:[3.6,2.8]
    const q=v*s-(s>0?mine:0)
    if(q<near-1.6||q>near+other+1.9)return [x,z]
    const second=q>near+other/2
    const target=(s>0?gapAt(c,at.st.d):0)+plan.span+(second?pitch:0)
    const move=(target-v*s)*s*(1-smoothstep(half+4,235,Math.abs(t)))
    return [x-move*p.dz,z+move*p.dx]
  })
  return ends[0][0]===row[0]&&ends[0][1]===row[1]&&ends[1][0]===row[2]&&ends[1][1]===row[3]?row:[...ends[0],...ends[1],...row.slice(4)]
}

/** On any of the three platforms, with some room for a mast. */
export function onIsland(c:Course,x:number,z:number,room=.4){
  const at=locate(c,x,z,half+room)
  return !!at&&daebangAprons(c,at.st)!.some(p=>at.v>p.left-room&&at.v<p.right+room)
}
