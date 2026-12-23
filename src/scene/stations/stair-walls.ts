import * as T from 'three'
import type {Batch,ProfilePoint} from '../geometry.ts'

// On Lines 7 and 8 the wall finish of the station also closes the room below
// the stairs: along the flight, as at Seokchon, and at the back, where a door
// leads inside, as at Taereung. Sources in docs/seoul-platform-form.md.
export type StairWalls={d:number,/** Lateral limits of the stairs and escalators. */lo:number,hi:number,
  /** Sides open to a platform, and the side with the door. */
  sides:readonly number[],door:number,count:number,f:number,y:number,
  wall:string,tile:number,color:number,origin:number}
const rise=.157,run=.292
/** End of the opening in the ceiling, measured from the foot of the stairs. */
export const stairRoom=9.36
// The light on the wall itself, from the skirting to the ceiling.
const light:readonly (readonly [height:number,k:number])[]=[[-.36,.19],[.86,.52],[1.36,.83],[2.7,1.19],[5,.6]]
const lum=(h:number)=>{
  const i=Math.max(1,light.findIndex(([y],i)=>i>0&&h<=y)),[p,k]=light[i-1],[q,l]=light[i]
  return k+(l-k)*Math.min(1,(h-p)/(q-p))
}
export function stairWalls(b:Batch,o:StairWalls){
  const {d,lo,hi,sides,door,count,f,y,wall,tile,color,origin}=o,end=d+Math.max(stairRoom,(count-.5)*run)
  const profile=(x:number,top:number)=>[...light.filter(([h])=>h<top-.01).map(([h,k])=>[x,h,k] as ProfilePoint),[x,top,lum(top)] as ProfilePoint]
  for(const s of sides){
    const x=(s<0?lo:hi)+s*.012
    // Each piece ends level with the tread beside it.
    for(let j=1;j<count;j++)b.sweep(wall,d+(j-.5)*run,d+(j+.5)*run,profile(x,f+(j+1)*rise),color,tile,3.2,undefined,undefined,false,undefined,origin)
    b.sweep(wall,d+(count-.5)*run,end,profile(x,y),color,tile,3.2,undefined,undefined,false,undefined,origin)
    b.sweep('base',d+run,end,[[x+s*.008,f],[x+s*.008,f+.12]],0x2a2829)
  }
  // The back wall, from side to side.
  for(const [u,v] of light.map(([h],i)=>[h,Math.min(y,light[i+1]?.[0]??h)]))if(v>f&&v>u){
    const q=(x:number,h:number)=>b.coord(end,x,h)
    b.quad(wall,q(hi,v),q(hi,u),q(lo,u),q(lo,v),new T.Color(color).multiplyScalar(lum((u+v)/2)),tile)
  }
  b.box('base',end+.006,(lo+hi)/2,f+.06,hi-lo,.12,.012,0x2a2829)
  // A steel door with its frame and handle.
  const x=door<0?lo+.85:door>0?hi-.85:(lo+hi)/2
  b.box('steel',end+.02,x,f+1.06,1.02,2.12,.04,0x8f9592)
  b.box('paint',end+.034,x,f+1.04,.9,2.04,.03,0xa9b1aa)
  b.box('steel',end+.07,x+(door<0?.34:-.34),f+1,.12,.03,.05,0x55595a)
}
