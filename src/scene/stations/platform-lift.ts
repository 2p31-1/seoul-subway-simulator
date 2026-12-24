import type {Batch} from '../geometry.ts'
import rows from '../../../native/metal/src/port/data/platform-lift.json' with {type:'json'}

// Glazed lift shafts against the rear wall of a side platform. Sources and
// what is estimated in docs/seoul-platform-form.md.
/** `at` is the distance from the middle of the platform, clear of the stairs,
 * benches and lockers. `width` runs across the platform, `depth` along it. */
export type PlatformLift={at:number,width:number,depth:number,glass:number,frame:number,/** Plain panels take the place of the glass on the platform side. */flank?:number}
type Row={route:string,id:string,at:number,width:number,depth:number,glass:string,frame:string,flank?:string}
const tint=(s:string)=>parseInt(s.slice(1),16)
const lifts=new Map((rows as Row[]).map(r=>[r.route+'/'+r.id,{at:r.at,width:r.width,depth:r.depth,glass:tint(r.glass),frame:tint(r.frame),flank:r.flank===undefined?undefined:tint(r.flank)} as PlatformLift]))
export const platformLift=(route:string,id:string)=>lifts.get(route+'/'+id)

/** `wall` is the face of the wall and s points away from it, to the tracks.
 * The door faces the stairs. */
export function liftShaft(b:Batch,o:PlatformLift,d:number,wall:number,s:number,f:number,height:number){
  const {width:w,depth:l,glass,frame}=o,x=wall+s*(w/2+.06),near=d-l/2,far=d+l/2,head=2.42,top=f+height
  for(const u of [near,far])for(const v of [-1,1])b.box('steel',u,x+v*(w/2-.05),f+height/2,.1,height,.1,frame)
  // The header closes the shaft up to the ceiling.
  b.box('steel',d,x,(f+head+top)/2,w+.03,height-head,l+.13,frame)
  b.box('steel',d,x,f+.07,w+.02,.14,l+.12,frame)
  const out=x+s*(w/2-.01),pane=(q:number,m:number,h:number,u:number,t:number,v:number)=>b.box('glass',q,m,f+h,u,t,v,glass)
  if(o.flank===undefined){
    pane(d,out,1.28,.02,2.28,l-.1)
    b.box('steel',d,out,f+1.05,.05,.07,l-.1,frame)
  }else b.box('paint',d,out,f+1.28,.03,2.28,l-.1,o.flank)
  pane(far,x,1.28,w-.2,2.28,.02)
  b.box('steel',far,x,f+1.05,w-.2,.07,.05,frame)
  // Two leaves, their jambs and lintel, and a call plate next to them.
  const door=1.06,side=(w-.2-door)/2
  for(const v of [-1,1]){
    pane(near,x+v*(door/2+side/2),1.28,side-.04,2.28,.02)
    b.box('steel',near,x+v*(door/2+.03),f+1.2,.07,2.12,.12,frame)
    pane(near+.02,x+v*door/4,1.17,door/2-.03,2.04,.02)
  }
  b.box('steel',near,x,f+2.28,door+.13,.12,.12,frame)
  b.box('rubber',near-.02,x,f+2.52,.5,.12,.1,0x1b1e20)
  b.box('steel',near-.03,x+s*(door/2+side/2+.02),f+1.05,.14,.3,.03,0xc9cccb)
  // Cabin that waits behind the doors: a dark back and a lit ceiling.
  b.box('paint',far-.12,x,f+1.2,w-.36,2.2,.03,0x6d7675)
  b.box('lamp',d,x,f+2.36,w*.5,.03,l*.4,0xe8f0ff)
}
