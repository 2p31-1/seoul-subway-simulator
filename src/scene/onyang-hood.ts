import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {suspension} from './catenary.ts'
import {gapAt} from './way.ts'

// Roof over both tracks between Baebang and Onyangoncheon. Cab footage
// S9hQu2RW5nw, 2:34:00: closed on the left towards Sinchang, open between
// posts on the right, with cross beams one after another overhead. It ends
// some 20 s before the road bridge at .70 of the interval. The ends, the
// height and the pitch are estimates.
const from=.6,to=.665,wall=2.95,roof=7.05,pitch=5
const concrete=0x9b978d,shade=0x77746c
type Hood={a:number,z:number,closed:number}
const hoods=new WeakMap<Course,Hood|null>()
export function onyangHood(c:Course):Hood|undefined{
  if(!/^K1[SD]$/.test(c.line.code))return
  let hood=hoods.get(c)
  if(hood===undefined){
    const p=c.stations.find(s=>s.stop.code==='P174'),q=c.stations.find(s=>s.stop.code==='P176')
    hood=null
    if(p&&q){
      const at=(f:number)=>p.d+(q.d-p.d)*f,a=Math.min(at(from),at(to)),z=Math.max(at(from),at(to))
      hood={a,z,closed:-c.dir*c.layoutSign((a+z)/2)}
    }
    hoods.set(c,hood)
  }
  return hood??undefined
}

/** The wires hang from the roof. No masts stand under it. */
export function onyangSupport(b:Batch,d:number){
  const hood=onyangHood(b.course)
  if(!hood||d<=hood.a||d>=hood.z)return false
  const gap=gapAt(b.course,d),level=6.4
  b.box('steel',d,gap/2,level+.06,Math.abs(gap)+2*(wall-.4),.13,.16,0x6d706d)
  suspension(b,d,0,-1,level)
  suspension(b,d,gap,1,level)
  return true
}

export function drawOnyangHood(b:Batch,a:number,z:number){
  const c=b.course,hood=onyangHood(c)
  if(!hood||z<=hood.a||a>=hood.z)return
  const p=Math.max(a,hood.a),q=Math.min(z,hood.z)
  if(q-p<.01)return
  const mid=(d:number)=>gapAt(c,d)/2,w=Math.abs(gapAt(c,(p+q)/2))/2+wall,s=hood.closed
  // Closed side with its foot, both faces of the slab and the edge beam.
  b.sweep('cement',p,q,[[s*w,-1.1,.6],[s*w,.6,.8],[s*w,roof]],concrete,2.6,4,mid)
  b.sweep('cement',p,q,[[s*(w+.3),roof],[s*(w+.3),.6],[s*(w+.3),-1.6,.7]],concrete,2.6,4,mid)
  b.sweep('cement',p,q,[[s*w,roof],[-s*(w+.3),roof]],shade,2.6,4,mid)
  b.sweep('cement',p,q,[[-s*(w+.3),roof-.5],[-s*(w+.3),roof+.45],[s*(w+.3),roof+.45],[s*(w+.3),roof]],concrete,2.6,4,mid)
  b.sweep('cement',p,q,[[-s*w,roof],[-s*w,roof-.5],[-s*(w+.3),roof-.5]],concrete,2.6,4,mid)
  // Low kerb between the posts of the open side.
  b.sweep('cement',p,q,[[-s*w,-1.1,.6],[-s*w,.25],[-s*(w+.3),.25],[-s*(w+.3),-1.6,.7]],concrete,2.6,4,mid)
  for(let i=Math.ceil((p-hood.a)/pitch);hood.a+i*pitch<q;i++){
    const d=hood.a+i*pitch+.3
    if(d>=hood.z)break
    const x=mid(d)
    b.box('column',d,x-s*(w+.15),(roof-.25)/2,.5,roof-.75,.55,0xffffff)
    b.box('cement',d,x,roof-.2,2*w,.4,.4,concrete)
  }
  for(const d of [hood.a,hood.z])if(d>=a&&d<z||d===z&&z===hood.z)
    b.box('cement',d,mid(d),roof+.15,2*w+.6,.95,.3,concrete)
}
