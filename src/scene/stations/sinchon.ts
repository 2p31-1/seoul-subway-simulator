import type {Platform} from '../../course.ts'
import type {Batch,ProfilePoint} from '../geometry.ts'
import {gapAt} from '../way.ts'

// Sinchon on the Seoul Station branch lies in a cutting roofed over by the
// station building: white tiled walls outside the tracks, a dark void above
// them and a panelled ceiling hung over the island. Photographs are listed in
// docs/seoul-station-survey.md. Heights are read off the screen doors.
type Apron={left:number,right:number}
export const sinchonHall=(route:string,id:string)=>route==='KcS'&&id==='P314'
/** Underside of the hung ceiling. */
export const sinchonCeiling=5.95
const roof=8.7,wall=3.5

export function sinchonStation(b:Batch,st:Platform,aprons:Apron[],a:number,z:number,f:number,access:number){
  const c=b.course,centre=(d:number)=>gapAt(c,d)/2,half=gapAt(c,st.d)/2+wall
  for(const s of [-1,1]){
    const q=s*half
    b.sweep('wall-panel',a,z,[[q,-.6,.8],[q,1.4,1.15],[q,5.1,.95]],0xe4e5e2,1.2,3.2,centre)
    b.sweep('base',a,z,[[q,5.1,.5],[q,roof,.35]],0x4a4d4f,2,3.2,centre)
    // Bright soffit seen where the hall meets the open cutting.
    b.sweep('cement',a,z,[[q-s*.02,roof+.35],[q+s*.35,roof+.35],[q+s*.35,-.6]],0xb2b2ad,2,3.2,centre)
  }
  b.sweep('base',a,z,[[-half,roof,.35],[half,roof,.35]],0x3d4042,2,3.2,centre)
  b.sweep('cement',a,z,[[-half-.35,roof+.35],[half+.35,roof+.35]],0xa9a9a4,2,3.2,centre)
  const n=Math.ceil((z-a)/8),step=(z-a)/n
  for(let i=0;i<=n;i++){
    const d=Math.min(z-.2,Math.max(a+.2,a+i*step))
    b.box('base',d,centre(d),roof-.35,2*half,.7,.4,0x35383a)
  }
  for(const end of [a,z])b.box('cement',end,centre(end),roof-.1,2*half+.7,.95,.3,0xb2b2ad)
  for(const {left,right} of aprons){
    const mid=(left+right)/2,w=(right-left)/2-.35,y=sinchonCeiling
    const shape:ProfilePoint[]=[[mid-w-.35,y+.3,.8],[mid-w,y,1.25],[mid+w,y,1.25],[mid+w+.35,y+.3,.8]]
    // The bay over the stairs stays open to the concourse.
    const spans=[[a,access-6],[access+6,z]]
    for(const [u,v] of spans)b.sweep('base',u,v,shape,0xdedbd2,2,3.2)
    // Panel joints, 0.6 m apart in both directions.
    const rows=Math.round(2*w/.6)
    for(let i=1;i<rows;i++){
      const x=mid-w+2*w*i/rows
      for(const [u,v] of spans)b.sweep('base',u,v,[[x-.012,y-.006],[x+.012,y-.006]],0x8d8b84,1,3.2)
    }
    for(let d=a+.6;d<z;d+=.6)if(Math.abs(d-access)>6)b.sweep('base',d-.012,d+.012,[[mid-w,y-.005],[mid+w,y-.005]],0x8d8b84)
    // Light rails on hangers over both edges.
    for(const s of [-1,1]){
      const x=mid+s*(w-.35),h=f+3.05
      b.sweep('steel',a,z,[[x-.06,h+.03],[x-.06,h+.12],[x+.06,h+.12],[x+.06,h+.03]],0x777b7d)
      for(let i=0;i<=n;i++){
        const d=Math.min(z-.3,a+.3+i*step)
        b.box('steel',d,x,(h+.12+y)/2,.045,y-h-.12,.045,0x8a8d8e)
        if(i<n)for(const k of [.17,.5,.83])b.box('lamp',a+(i+k)*step,x,h,.13,.06,1.5,0xe9eff4)
      }
    }
  }
}
