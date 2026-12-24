import {type Batch,random} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {vergeLand} from './verge.ts'

// Trees beside the U Line that rise above its handrail. Metres run from the
// named station towards Balgok, against the listed order of the line. `side`
// is 1 on the right of that journey and -1 on the left. Widths of the woods
// and tree heights are estimates.
type Wood={at:string,from:number,to:number,side:number,step:number,spread:number,rows:[offset:number,height:number][]}
const woods:Wood[]=[
  // The slope between the bend at Heungseon and City Hall, frames 1011-1032 s
  // of the front view BxtZRlTuhHQ, from close behind the handrail to well above it.
  {at:'흥선',from:250,to:560,side:1,step:5.2,spread:5,rows:[[13,8.5],[19,10.5],[27,12],[36,13.5],[47,14.5]]},
  // Tall trees in front of the flats towards Dongo (54858, 55058-55060).
  {at:'새말',from:110,to:600,side:-1,step:5.4,spread:2.4,rows:[[9.5,13.5],[14,16.5]]},
  // A wooded knoll towards Hyoja, higher than the handrail (54831, 55029-55031).
  {at:'곤제',from:300,to:600,side:-1,step:6.4,spread:6,rows:[[17,12],[26,14.5],[37,17],[50,20],[65,22.5]]}
]

export function heungseonWood(b:Batch,a:number,z:number){
  const c=b.course
  if(!c.line.code.startsWith('Kj')||!b.kit.has('Seoul foliage'))return
  const land=vergeLand.get(c),way=-c.dir
  for(const {at,from,to,side,step,spread,rows} of woods){
    const st=c.stations.find(s=>s.stop.name===at)
    if(!st)continue
    const near=Math.min((a-st.d)*way,(z-st.d)*way),far=near+z-a
    if(far<from||near>to)continue
    for(let i=Math.ceil(Math.max(near,from)/step);i*step<Math.min(far,to);i++)for(const [j,[offset,height]] of rows.entries()){
      const rng=random(Math.imul(i*7+j,2654435761))
      const p=c.frame(st.d+way*(i*step+rng()*3)),x=way*side*(offset+rng()*spread)
      const u=p.x-p.dz*x,v=p.z+p.dx*x,h=height*(.86+rng()*.3),w=h*(.62+rng()*.16)
      if(land&&!land.plantingClear(u,v,w)||land?.street?.(u,v)||(land?.roofAt?.(u,v)??-Infinity)>-Infinity)continue
      tree(b,u,land?.ground?.(u,v)??p.y-7,v,h,rng,w)
    }
  }
}
