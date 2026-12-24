import {clearOfSwitch} from './stations/maglev-switch.ts'
import type {Batch,ProfilePoint} from './geometry.ts'
import {crossovers,depotTriangle,walkwayRuns} from './stations/everline-yard.ts'
import {gapAt} from './way.ts'
import {railCentre} from './turnout.ts'

// Rubber-tyred U Line and K-AGT. Dimensions approximate the two cab
// recordings. Both guide faces coincide with the horizontal tyre envelope.
export function tyreGuide(b:Batch,a:number,z:number,axis:(d:number)=>number){
  const val=b.course.line.train.code==='Kj'
  const strip=(material:string,profile:ProfilePoint[],color:number)=>
    b.sweep(material,a,z,profile,color,1.8,1.25,axis,undefined,true)
  strip('bed',[[-1.47,-.49],[-1.47,-.283],[1.47,-.283],[1.47,-.49]],0x585756)
  if(!val)strip('cement',[[-.56,-.27],[-.56,-.126],[.56,-.126],[.56,-.27]],0x97948c)
  for(const s of [-1,1]){
    const x=.83*s
    strip(val?'steel':'cement',[[x-.232,-.256,.3],[x-.232,-.019],[x-.218,0],[x+.218,0],[x+.232,-.019],[x+.232,-.256,.3]],val?0xa5a39c:0xc9c5bf)
    strip('grime',[[x-.165,.002,.85],[x-.109,.002,.55],[x+.08,.002,.59],[x+.165,.002,.92]],val?0xafaca0:0x898783)
    const q=1.22*s,r=1.36*s
    strip('steel',[[q,.127],[q,.338],[r,.338],[r,.307],[q+s*.081,.307],[q+s*.081,.156],[r,.156],[r,.127]],0x8a8a89)
    // The Uijeongbu guide beams are painted white (54981).
    if(val)strip('paint',[[Math.min(q,r)-.004,.341],[Math.max(q,r)+.004,.341]],0xe2e3e0)
    strip('chrome',[[q-s*.002,.18],[q-s*.002,.28]],0xb7b6ae)
    strip('rubber',[[q,-.017],[q,.072],[r,.072],[r,-.017]],0x413935)
    strip('steel',[[q-.003*s,.033],[q-.003*s,.066]],0xa3a19e)
    if(val){
      strip('base',[[.42*s,-.21],[.42*s,-.099],[.5*s,-.099],[.5*s,-.21]],0x847f72)
      strip('steel',[[.4*s,-.1],[.4*s,-.068],[.53*s,-.068],[.53*s,-.1]],0xababab)
    }
    for(let d=Math.ceil(a/1.5)*1.5;d<z;d+=1.5){
      const roll=b.frame(d).roll*b.course.layoutSign(d)
      b.box('base',d,axis(d)+r,-.004+r*roll,.103,.596,.128,0x5b5854,0,0,roll)
      b.box('steel',d,axis(d)+x,-.22+x*roll,.832,.108,.159,0x716d63,0,0,roll)
    }
  }
}

export function linearMotor(b:Batch,a:number,z:number,axis:(d:number)=>number){
  b.sweep('base',a,z,[[-.234,-.169],[-.234,-.068],[.234,-.068],[.234,-.169]],0x4c4542,1,1.5,axis,undefined,true)
  b.sweep('steel',a,z,[[-.24,-.072],[-.24,-.036],[.24,-.036],[.24,-.072]],0xd2cfc9,.8,1.5,axis,undefined,true)
  for(let d=Math.ceil(a/3)*3;d<z;d+=3){
    const roll=b.frame(d).roll*b.course.layoutSign(d)
    b.box('rubber',d,axis(d),-.033,.48,.007,.019,0x474039,0,0,roll)
    for(const x of [-.19,.19])b.box('base',d+.09,axis(d)+x,-.031+x*roll,.023,.012,.028,0x726d5d,0,0,roll)
  }
}

// EverLine deck. A pale slab carries the rails on separate concrete seats.
// The cable walkway between the tracks stands above the rails like a low wall
// and has yellow edge lines (RPyeaOIIqRE 66 to 87 s).
// Widths follow the front views at Eojeong and Dunjeon and are estimates.
export function guidewayDeck(b:Batch,a:number,z:number,axis:(d:number)=>number,second:boolean){
  b.sweep('cement',a,z,[[-1.77,-.3,.72],[-1.2,-.29],[0,-.29],[1.2,-.29],[1.77,-.3,.72]],0xcad0d8,2.4,2.5,axis)
  if(second)return
  const mid=(d:number)=>gapAt(b.course,d)/2
  // At Giheung the tracks part around the island. The slab fills the
  // space between them and the walkway follows its centre.
  if(gapAt(b.course,a)>4.3||gapAt(b.course,z)>4.3)
    b.sweep('cement',a,z,[[-1,-.31],[1,-.31]],0xc4cad2,2.4,2.5,mid,undefined,false,d=>Math.max(.1,mid(d)-1.7))
  // The coaches need more room on a bend, where the walkway gets narrower
  // (Jt-wJk5vgaQ shows such a step between Jiseok and Eojeong).
  const c=b.course,pivot=c.lengthOfCar*.348,sweep=((c.lengthOfCar/2)**2-pivot**2)/2
  const bend=(d:number)=>Math.max(...[-4,0,4].map(o=>Math.abs(c.curvature(Math.min(c.length,Math.max(0,d+o))))))
  const half=(d:number)=>Math.min(.36,Math.max(.1,mid(d)-c.line.train.width/2-.045-sweep*bend(d)))
  const wide=(d:number)=>half(d)/.36
  for(const [p,q] of walkwayRuns(b.course,a,z)){
    b.sweep('cement',p,q,[[-.36,-.31,.6],[-.36,.5],[.36,.5],[.36,-.31,.6]],0xc6ccd0,2,2.5,mid,undefined,false,wide)
    for(const d of [p,q])if(d>a&&d<z)b.box('cement',d,mid(d),.095,half(d)*2,.81,.05,0xc6ccd0)
    for(const s of [-1,1])b.sweep('paint',p,q,[[s*.3-.025,.504],[s*.3+.025,.504]],0xcdb95e,1,2.5,mid,undefined,false,wide)
  }
  crossovers(b,a,z,railCentre(b.course.line.train.gauge))
  depotTriangle(b,a,z,railCentre(b.course.line.train.gauge))
}
/** EverLine supply rail under a pale cover. Between stations it runs beside the
 * parapet (Jt-wJk5vgaQ and RPyeaOIIqRE). The 1.5 m offset is an estimate. */
export function powerRail(b:Batch,a:number,z:number,x:number,axis:(d:number)=>number){
  b.sweep('paint',a,z,[[x-.09,.1],[x-.09,.2],[x+.09,.2],[x+.09,.1]],0xd3d5d3,1,2,axis)
  b.sweep('steel',a,z,[[x-.04,.06],[x-.04,.11],[x+.04,.11],[x+.04,.06]],0x847661,1,2,axis)
  for(let d=Math.ceil(a/2.5)*2.5;d<z;d+=2.5)b.box('base',d,axis(d)+x,-.09,.1,.38,.09,0x4c3c36)
}
export function plinth(b:Batch,d:number,x:number,g:number,roll:number,detail:boolean){
  for(const s of [-1,1]){
    const y=s*g*Math.sin(roll)
    b.box('cement',d,x+s*g,y-.225,.44,.13,.36,0xb9b4a8,0,0,roll)
    b.box('steel',d,x+s*g,y-.15,.3,.02,.17,0x54473d,0,0,roll)
    if(detail)for(const k of [-1,1])b.box('base',d,x+s*g+k*.092,y-.122,.05,.044,.075,0x594336,0,.14,roll)
  }
}

// Airport maglev, cab video 8790 to 8860 and photos 43232 to 44085: pale
// levitation rails on two side beams, open cross ties above a dark void, a
// white strip along the middle and a railed walkway between the tracks.
export function maglevGuide(b:Batch,a:number,z:number,axis:(d:number)=>number,walk?:(d:number)=>number){
  const steel=0xb9bfc2
  b.sweep('base',a,z,[[-.74,-.62],[.74,-.62]],0x34373a,2,5,axis)
  for(const s of [-1,1]){
    const x=.88*s
    b.sweep('cement',a,z,[[x-.17,-.67],[x-.17,-.15],[x+.17,-.15],[x+.17,-.67]],0xb4b6b5,2,5,axis)
    b.sweep('steel',a,z,[[x-.2,-.15],[x-.2,0],[x+.2,0],[x+.2,-.15]],steel,1,5,axis)
    b.sweep('base',a,z,[[x-.05,.002],[x+.05,.002]],0x8d9294,1,5,axis)
  }
  b.sweep('base',a,z,[[-.13,-.2],[-.13,-.1],[.13,-.1],[.13,-.2]],0xe3e7e8,1,5,axis)
  for(let d=Math.ceil(a/1.4)*1.4;d<z;d+=1.4)b.box('cement',d,axis(d),-.27,1.46,.14,.2,0x9a9d9d)
  if(!walk)return
  const mid=(d:number)=>(axis(d)+walk(d))/2
  const clear=clearOfSwitch(b.course,a,z)
  for(const [p,q] of clear)b.sweep('steel',p,q,[[-.42,-.24],[-.42,-.12],[.42,-.12],[.42,-.24]],0xa9afb1,.8,5,mid)
  for(const [p,q] of clear)for(let d=Math.ceil(p/4.8)*4.8;d<q;d+=4.8)b.box('steel',d,mid(d),-.117,.8,.008,.05,0x6c7274)
  const n=b.course.nearest((a+z)/2)
  if(Math.abs((a+z)/2-n.d)<34)return
  for(const [p,q] of clear)for(const s of [-1,1]){
    for(const y of [.12,.5,.88])b.sweep('steel',p,q,[[.4*s,y-.025],[.4*s,y+.025],[.36*s,y+.025]],0xb4babd,.8,5,mid)
    for(let d=Math.ceil(p/3)*3;d<q;d+=3)b.box('steel',d,mid(d)+.42*s,.36,.05,1.06,.07,0xaab0b3)
  }
}
