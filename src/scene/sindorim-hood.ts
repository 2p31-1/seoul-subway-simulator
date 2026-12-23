import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {gapAt} from './way.ts'

// Between the Sindorim portal and the viaduct to Daerim the line climbs in
// an open cutting. A steel lattice of slats stands on the wall beside the
// Daerim-bound track and curves over that track only. A few pipe arches
// carry on to the other wall. Cab footage gPu-4oOsXZc, 1788 to 1801 s.
// Distances come from the time in the footage and the section from the
// height of the train, so both are estimates.
const wall=2.6,foot=4,spring=6,crown=8.5,edge=.6
export function sindorimHood(c:Course):{a:number,z:number,side:number}|undefined{
  if(c.line.code!=='K2')return
  const from=c.stations.find((s,i)=>s.stop.name==='신도림'&&c.stations[i+c.dir*-1]?.stop.name==='대림')
  if(!from)return
  const to=c.stations[from.index-c.dir],at=(t:number)=>from.d+(to.d-from.d)*t
  const u=at(.172),v=at(.302)
  return {a:Math.min(u,v),z:Math.max(u,v),side:c.dir<0?-1:1}
}

const slat=0x8b9293,rib=0x767d7f
export function drawSindorimHood(b:Batch,a:number,z:number){
  const c=b.course,hood=sindorimHood(c)
  if(!hood||z<=hood.a||a>=hood.z)return
  const from=Math.max(a,hood.a),to=Math.min(z,hood.z),s=hood.side
  const mid=(d:number)=>gapAt(c,d)/2,w=mid((from+to)/2)+wall
  // From the top of the straight part to the free edge over the track.
  const curve=(t:number):[number,number]=>[edge+(w-edge)*Math.cos(t*Math.PI/2),spring+(crown-spring)*Math.sin(t*Math.PI/2)]
  for(let y=foot;y<spring;y+=.42)b.sweep('steel',from,to,[[s*w,y],[s*w,y+.27]],slat,1,6,mid)
  for(let i=0;i<13;i++){
    const p=curve(i/13),q=curve((i+.62)/13)
    b.sweep('steel',from,to,[[s*p[0],p[1]],[s*q[0],q[1]]],slat,1,6,mid)
  }
  for(let i=Math.ceil((from-hood.a)/2.5);hood.a+i*2.5<to;i++){
    const d=hood.a+i*2.5,x=mid(d)
    b.box('steel',d,x+s*(w+.05),(foot+spring)/2,.1,spring-foot,.1,rib)
    for(let j=0;j<4;j++){
      const p=curve(j/4),q=curve((j+1)/4)
      b.rod('steel',b.coord(d,x+s*p[0],p[1]+.05),b.coord(d,x+s*q[0],q[1]+.05),.04,rib,.08)
    }
    if(i%18!==9)continue
    // Pipe arch on to the opposite wall.
    for(let j=0;j<5;j++){
      const at=(k:number)=>{const [u,v]=curve(1-k/5);return b.coord(d,x-s*u+(k?0:2*s*edge),v)}
      b.rod('steel',at(j),at(j+1),.15,0xa3a9aa)
    }
    b.box('steel',d,x-s*w,(foot+spring)/2,.3,spring-foot,.3,0xa3a9aa)
  }
}
