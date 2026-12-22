import type {Platform} from '../../course.ts'
import type {Batch,ProfilePoint} from '../geometry.ts'
import {gapAt,sidingAt} from '../way.ts'

// Sanbon, Sangnoksu and Singil Oncheon have two islands and four roads.
// Trains stop at the inner pair, behind screen doors. The outer edges keep
// the steel railings that stood there before, with openings at the doors.
// Photographs in docs/seoul-line34-platforms.md. Sizes are estimates.
export const middlePair=(route:string,st:Platform)=>st.siding==='inner'&&route==='K4'
/** Suin-Bundang trains call at the outer faces of Hanyang University at
 * Ansan, and both faces are screened at Ansan. */
export const idleOuter=(route:string,st:Platform)=>middlePair(route,st)&&!['449','453'].includes(st.stop.code)

export function idleEdge(b:Batch,doors:readonly number[],edge:number,s:number,f:number,width:number,a:number,z:number){
  const x=edge+s*.92,pipe=0xa9afb2
  b.sweep('bumps',a,z,[[edge+s*.4,f+.014],[edge+s*.7,f+.014]],0xffffff,.304,2)
  b.sweep('paint',a,z,[[edge+s*.27,f+.012],[edge+s*.31,f+.012]],0xb9babc)
  let from=a+.4
  for(const d of [...doors,z+width]){
    const to=Math.min(z-.4,d-width/2-.12)
    if(to-from>1){
      // A bent tube frame with thin uprights.
      const l=to-from,mid=(from+to)/2,n=Math.max(2,Math.round(l/.3))
      for(const h of [1.12,.22])b.box('steel',mid,x,f+h,.05,.05,l-(h>1?.16:.04),pipe)
      for(const o of [-1,1]){
        b.box('steel',mid+o*(l/2-.025),x,f+.52,.05,1.04,.05,pipe)
        b.rod('steel',b.coord(mid+o*(l/2-.025),x,f+1.03),b.coord(mid+o*(l/2-.11),x,f+1.12),.05,pipe)
      }
      for(let i=1;i<n;i++)b.box('steel',from+l*i/n,x,f+.67,.018,.88,.018,pipe)
    }
    from=d+width/2+.12
  }
}

/** Ballast that fills the ground between the pairs of roads, out to the
 * points where the outer roads leave the running lines. The gravel texture
 * is brown, so a blue tint brings it to the grey of the track bed. */
export function idleFill(b:Batch,st:Platform){
  const c=b.course,far=st.half+168,inner=2.3,outer=2.1
  const width=(d:number)=>Math.max(0,-sidingAt(c,d)-inner-outer)/10
  const line=Array.from({length:6},(_,i)=>[2*i,-.43] as ProfilePoint)
  for(const [u,v] of [[st.d-far,st.d-st.half+.2],[st.d+st.half-.2,st.d+far]]){
    b.sweep('stone',u,v,line,0xa2b5d8,1.7,6,d=>sidingAt(c,d)+outer,undefined,false,width)
    b.sweep('stone',u,v,line,0xa2b5d8,1.7,6,d=>gapAt(c,d)+inner,undefined,false,width)
  }
}
