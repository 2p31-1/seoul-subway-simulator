import {type Batch,random} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {vergeLand} from './verge.ts'

// Wooded slope west of the U Line between the bend at Heungseon and City
// Hall. Frames 1011–1032 s of the front view BxtZRlTuhHQ show the crowns
// from close behind the handrail to well above it. Metres run from
// Heungseon. The width of the wood and the tree heights are estimates.
const from=250,to=560
const rows=[[13,8.5],[19,10.5],[27,12],[36,13.5],[47,14.5]]

export function heungseonWood(b:Batch,a:number,z:number){
  const c=b.course
  if(c.line.code!=='Kj'||!b.kit.has('Seoul foliage'))return
  const st=c.stations.find(s=>s.stop.name==='흥선')
  if(!st)return
  // City Hall lies ahead against the listed order of the line.
  const way=-c.dir,near=Math.min((a-st.d)*way,(z-st.d)*way),far=near+z-a
  if(far<from||near>to)return
  const land=vergeLand.get(c)
  for(let i=Math.ceil(Math.max(near,from)/5.2);i*5.2<Math.min(far,to);i++)for(const [j,[offset,height]] of rows.entries()){
    const rng=random(Math.imul(i*7+j,2654435761))
    const p=c.frame(st.d+way*(i*5.2+rng()*3)),x=way*(offset+rng()*5)
    const u=p.x-p.dz*x,v=p.z+p.dx*x,h=height*(.86+rng()*.3),w=h*(.62+rng()*.16)
    if(land&&!land.plantingClear(u,v,w)||land?.street?.(u,v)||(land?.roofAt?.(u,v)??-Infinity)>-Infinity)continue
    tree(b,u,land?.ground?.(u,v)??p.y-7,v,h,rng,w)
  }
}
