import type {Course} from '../course.ts'
import type {Batch,ProfilePoint} from './geometry.ts'
import {gapAt} from './way.ts'

// South of Hapjeong the line climbs out of its tunnel under a noise hood
// that ends over the first span of the river bridge. Cab footage
// gPu-4oOsXZc, 1392 to 1413 s: grooved wall sheets on close steel ribs, a slit of daylight along
// the roof and over each wall, and a clear arched roof at the river end.
// The length comes from the time in the footage and the section from the
// height of the train, so both are estimates.
const river=1246,clear=1322,mouth=1756
const wall=2.6,spring=6.1,bend=2.1
export function hapjeongHood(c:Course):{a:number,z:number,glass:number}|undefined{
  if(c.line.code!=='K2')return
  const st=c.stations.find(s=>s.stop.name==='당산')
  if(!st)return
  const at=(m:number)=>st.d+c.dir*m
  return {a:Math.min(at(river),at(mouth)),z:Math.max(at(river),at(mouth)),glass:at(clear)}
}

const sheet=0x6f6c66,steel=0x4d4f4e
export function drawHapjeongHood(b:Batch,a:number,z:number){
  const c=b.course,hood=hapjeongHood(c)
  if(!hood||z<=hood.a||a>=hood.z)return
  const from=Math.max(a,hood.a),to=Math.min(z,hood.z),half=gapAt(c,(from+to)/2)/2
  const mid=(d:number)=>gapAt(c,d)/2,w=half+wall
  // The bend and the roof on one side, outwards in, for a wall at -w or w.
  const arch=(s:number,inset=0):[number,number][]=>[0,1,2,3,4].map(i=>{
    const t=i*Math.PI/8
    return [s*(w-inset-bend*(1-Math.cos(t))),spring-inset+bend*Math.sin(t)]
  })
  const crown=spring+bend
  const run=(p:number,q:number,open:boolean)=>{
    if(q-p<.01)return
    for(const s of [-1,1]){
      b.sweep('cement',p,q,[[s*w,-.35,.55],[s*w,1.2,.8],[s*w,5.3]],sheet,2.6,4,mid)
      b.sweep('glass',p,q,[[s*w,5.3],[s*w,5.72]],0xdfe9ea,2,4,mid)
      const roof:ProfilePoint[]=[[s*w,5.72],...arch(s),[s*.5,crown]]
      b.sweep(open?'glass':'cement',p,q,roof,open?0xc9d9dc:sheet,2.6,4,mid)
      for(let y=.9;y<5.3;y+=.88)b.sweep('steel',p,q,[[s*(w-.02),y],[s*(w-.02),y+.05]],steel,1,4,mid)
    }
    b.sweep('glass',p,q,[[-.5,crown],[.5,crown]],0xe6eeee,2,4,mid)
  }
  const g=hood.glass,open=c.dir>0
  // The clear end lies on the Dangsan side of `glass`.
  const seam=Math.max(from,Math.min(to,g))
  run(from,seam,open)
  run(seam,to,!open)
  for(let i=Math.ceil((from-hood.a)/2.6);hood.a+i*2.6<to;i++){
    const d=hood.a+i*2.6,x=mid(d)
    for(const s of [-1,1]){
      b.box('steel',d,x+s*(w-.06),spring/2,.12,spring,.09,steel)
      const p=arch(s,.05)
      for(let j=0;j<p.length;j+=2){
        const q=p[j+2]??[s*.02,crown-.05]
        b.rod('steel',b.coord(d,x+p[j][0],p[j][1]),b.coord(d,x+q[0],q[1]),.045,steel,.09)
      }
    }
  }
}
