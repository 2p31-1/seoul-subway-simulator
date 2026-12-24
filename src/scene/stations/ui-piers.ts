import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'
import type {Dress} from '../concourse.ts'

// Solbat Park on the Ui line: square piers clad in the panels of the wall
// step forward from it, with a strip of brick-red stone round each foot. The
// spacing of about five metres, the size and the exact places are estimates
// from two photographs.
const wide=.76,deep=.7,strip=.3
/** Offsets from the middle, clear of the benches and the boards of the wall.
 * `taken` holds the stretches of fare gates, stairs and the fire cabinet. */
const places=[-16.9,-11.9,-7.2,-2.2,2.2,7.2,11.9,16.9]
export function uiPiers(b:Batch,st:Platform,dress:Dress,taken:readonly (readonly [number,number])[],wall:number,s:number,f:number,y:number){
  if(b.course.line.code!=='Kl'||st.stop.code!=='S111')return
  const key='wall-'+dress.finish.wall,pitch=finishPitch[key as keyof typeof finishPitch],front=wall+s*deep,top=y+.043
  for(const v of places){
    const d=st.d+v,p=d-wide/2,q=d+wide/2
    if(Math.abs(v)+wide>st.half||taken.some(([m,n])=>q>m&&p<n))continue
    const side=(d0:number,x0:number,d1:number,x1:number)=>
      b.quad(key,b.coord(d0,x0,f),b.coord(d0,x0,top),b.coord(d1,x1,top),b.coord(d1,x1,f),dress.wall,pitch)
    side(p,front,q,front);side(p,wall,p,front);side(q,front,q,wall)
    const mid=wall+s*deep/2
    // Dark joints between the panels and a skirting like that of the wall.
    for(let h=.9;f+h<top-.2;h+=.9)b.box('base',d,mid,f+h,deep+.008,.012,wide+.008,0x7d8082)
    b.box('base',d,mid,f+.03,deep+.012,.06,wide+.012,0x5c5e61)
    const [l,r]=[wall,front+s*strip].sort((m,n)=>m-n)
    b.sweep('paving',p-strip,q+strip,[[l,f+.006],[r,f+.006]],0x9a5a48,finishPitch.paving)
  }
}
