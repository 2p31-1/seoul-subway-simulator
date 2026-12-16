// Export the Guro flying junction and the Guil approach from the web
// builders (guro-junction.ts, guil.ts, guro-yard.ts). Native scenery
// replays the same world-space roads; it never re-derives the OSM fit.
import {writeFileSync,mkdirSync} from 'node:fs'
import {join} from 'node:path'
import db from '../../../public/data/seoul.json' with {type:'json'}
import {Course} from '../../../src/course.ts'
import {departure} from '../../../src/seoul/network.ts'
import {guroBounds,guroJunctionLayout,guroUpperRoad,guroRightOfWay} from '../../../src/scene/guro-junction.ts'
import {guroPlayer,guroStation} from '../../../src/scene/guro-yard.ts'
import {guilLimits,guilAxis} from '../../../src/scene/guil.ts'

const dirPath=process.argv[2]
mkdirSync(dirPath,{recursive:true})
const round=v=>Math.round(v*1000)/1000
const runs=[]
let mask
for(const key of ['K1','K1S','K1D','K1G']){
  const base=db[key]
  for(const dir of [1,-1]){
    const {plan,tracks}=departure(db,key,dir>0?0:base.stops.length-1,dir)
    const c=new Course(plan.line,dir,tracks)
    const j=guroBounds(c)
    if(!j)continue
    const {roads}=guroJunctionLayout(c,j)
    const run={key,dir,start:round(j.start),player:guroPlayer(c),roads:roads.map(({id,nodes})=>({
      id,
      // Upper flag of the segment ending at each node (index 0 unused).
      upper:nodes.map((n,i)=>i>0&&guroUpperRoad(id,(nodes[i-1].t+n.t)*.5)),
      nodes:nodes.map(({t,p})=>[round(t),round(p.x),round(p.y),round(p.z)])
    }))}
    // Guil: all four roads of guil.ts from the junction exit, through the
    // two-level station (only the Incheon-bound local, index 0, upstairs),
    // to guilLimits' far end at +855 m. There guilAxis has converged on
    // the native export (gapAt, sidingAt, level 0), where k1_gyeongin.rs
    // continues the middle pair.
    const g=guilLimits(c)
    if(g){
      // End on the native 5 m segment grid so the next bay butts on.
      const far=g.st.d+dir*855
      const end=dir>0?Math.ceil(far/5)*5:Math.floor(far/5)*5
      const steps=[]
      for(let d=g.entry;(end-d)*dir>.5;d+=5*dir)steps.push(d)
      steps.push(end)
      const rows=[]
      for(const d of steps){
        const p=c.frame(d),s=c.layoutSign(d)
        rows.push([round(d),...[0,1,2,3].flatMap(i=>{
          const q=guilAxis(c,g,d,i),x=q.x*s
          return [round(p.x-p.dz*x),round(p.y+q.y),round(p.z+p.dx*x)]
        })])
      }
      run.guil={active:g.active,station:round(g.st.d),half:round(g.st.half),rows}
    }
    runs.push(run)
    // The right of way is fixed in world space; sample it once. Offline
    // yard tiles on the junction roads are replaced by the roads above.
    // North of +140 m the station fan keeps its tiles: native scenery
    // does not draw the Gyeongbu through roads there yet.
    if(!mask&&guroStation(c)!==undefined){
      const x0=-10200,z0=6000,cell=4,w=520,h=420
      const bits=new Uint8Array(Math.ceil(w*h/8))
      for(let i=0;i<w;i++)for(let k=0;k<h;k++){
        const x=x0+(i+.5)*cell,z=z0+(k+.5)*cell
        if(-.663*(x+8460.7)+.748*(z-6938.5)>=140&&guroRightOfWay(c,x,z)){
          const b=i*h+k
          bits[b>>3]|=1<<(b&7)
        }
      }
      mask={x0,z0,cell,w,h,bits:Buffer.from(bits).toString('base64')}
    }
  }
}
writeFileSync(join(dirPath,'guro.json'),JSON.stringify({runs,mask}))
