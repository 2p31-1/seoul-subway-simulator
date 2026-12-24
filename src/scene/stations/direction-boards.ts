import {PI,type Batch} from '../geometry.ts'
import {gapAt} from '../way.ts'
import type {signs} from '../signs.ts'

type Guide=NonNullable<ReturnType<typeof signs>['guide']>
/** Lit boards across the platform, one towards each edge, with their arrows
 *  to the track. `side` points away from the running road at x = 0. `exit`
 *  joins the yellow way-out board to the end away from the track, as at
 *  Mangwolsa (#4460). Towards Incheon, Juan has one long board (#795). */
export function hangGuide(b:Batch,guide:Guide,d:number,x:number,w:number,side:number,y:number,soffit:number,flat:number,exit?:string){
  const c=b.course,right=x+w/2,far=right>gapAt(c,d)-2.6&&x-w/2>0?guide.opposite:guide.far
  // Two boards need 5.8 m between the door headers.
  const wide=Math.min(2,w/2-1.62),both=far&&wide>1.3,off=both&&guide.joined?1.225:wide
  const hang=(prints:string[],q:number,to:number)=>{
    b.box('steel',d,q,y,2.46,.52,.15,0x9a9ea1)
    if(exit){
      const u=q-to*2.28
      b.box('steel',d,u,y,2.1,.52,.15,0x9a9ea1)
      for(const o of [-1,1])b.face(exit,d+o*(.079+flat),u,y,2.07,.49,o>0?PI:0)
    }
    for(const o of [-1,1]){
      // Seen along the course, positive x lies to the right.
      const points=to*c.layoutSign(d)*-o
      b.face(prints[points>0?1:0],d+o*(.079+flat),q,y,2.42,.49,o>0?PI:0)
      if(soffit>y)b.box('steel',d,q+o*.83,(soffit+y)/2,.032,soffit-y,.032,0x74787b)
    }
  }
  hang(guide.near,x-side*(both?off:Math.max(0,Math.min(1.6,off))),-side)
  if(both&&far)hang(far,x+side*off,side)
}
