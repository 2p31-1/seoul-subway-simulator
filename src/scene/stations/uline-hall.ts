import type {Course,Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {belowConcourse,underpassDrop} from '../platform-access.ts'
import {keepHall,type Hall} from '../concourse.ts'
import {wellCentre,type Apron} from '../openStation.ts'
import {inOval,type Oval} from './hall-crown.ts'
import {uLineHall} from './uline.ts'

// The small ticket hall below the platforms of the U Line: doors at the foot
// of both stairs, a short paid area, one row of gates and a white ceiling with
// a flush ring of light over the open floor (photographs 31117, 31130, 44756,
// 43868, 33230 and 33248). It keeps within the storey drawn in uline.ts. Which
// end the gates face and all lengths are estimates.
const from=7.14,paid=3.7,wide=2.3
/** Left between the hall and the end of the storey, for the exits. */
const tail=1.75

export function planULineHall(c:Course,st:Platform,aprons:readonly Apron[],f:number):Hall|undefined{
  if(!uLineHall(c.line.code,st.stop.code)||!belowConcourse(st)||!aprons.length)return
  const left=Math.min(...aprons.map(p=>p.left))+.3,right=Math.max(...aprons.map(p=>p.right))-.3
  const a=st.d+from,gate=a+paid,z=st.d+st.half-tail,off=Math.min(4.1,(right-left)*.24),mid=(left+right)/2
  if(z<gate+5||right-left<9.5)return
  return keepHall(st,{y:f-underpassDrop,a,gate,z,left,right,
    flights:aprons.map(p=>({d:st.d-7,x:wellCentre(c,st,p.left,p.right),width:wide,low:0,count:0})),
    well:[a,a],doors:true,under:true,mouths:[mid-off,mid+off]})
}

/** Brown stone bands both ways between the grey slabs, with a small black
 * stone where they meet (53879, 36426, 36436, 36454 and 36459). */
export function uLineFloor(b:Batch,{y,a,z,left,right}:Hall,brown:number){
  const w=.13,h=y+.004,cols=Math.round((right-left-1.6)/2.6),rows=Math.round((z-a-1.4)/2.6)
  const xs=Array.from({length:cols+1},(_,i)=>left+.8+(right-left-1.6)*i/cols)
  const ds=Array.from({length:rows+1},(_,i)=>a+.7+(z-a-1.4)*i/rows)
  for(const x of xs)b.sweep('paving-gloss',a,z,[[x-w,h],[x+w,h]],brown,2.4)
  for(const d of ds)b.sweep('paving-gloss',d-w,d+w,[[left,h+.001],[right,h+.001]],brown,2.4)
  for(const d of ds)for(const x of xs)b.sweep('paving-gloss',d-w,d+w,[[x-w,h+.003],[x+w,h+.003]],0x2b2a2a,2.4)
}
/** Ceiling ring over the way from the stairs to the gates. */
export const uLineOval=({a,gate,left,right}:Hall):Oval=>({d:(a+gate)/2,x:(left+right)/2,rd:paid/2-.25,rx:Math.min((right-left)/2-3,3.4)})
export const inULineOval=(o:Oval,d:number,x:number)=>inOval(o,d,x,.5)
/** A cream collar that stands down from the panels, brighter inside. */
export function uLineRing(b:Batch,o:Oval,top:number){
  const n=32,cream=0xe9dfc6,at=(i:number,k:number,h:number)=>{
    const t=Math.PI*2*i/n
    return b.coord(o.d-Math.cos(t)*(o.rd-k),o.x+Math.sin(t)*(o.rx-k),top-h)
  }
  const ring=(key:string,k:number,h:number,q:number,u:number,color:number)=>{
    for(let i=0;i<n;i++)b.quad(key,at(i,k,h),at(i+1,k,h),at(i+1,q,u),at(i,q,u),color)
  }
  ring('base',0,0,0,.2,cream);ring('base',0,.2,.3,.2,cream);ring('base',.3,.2,.42,.01,0xf6efdc)
  ring('lamp',.42,.012,.5,.012,0xfff4dc)
}
/** Staff room behind the paid area, between the two doors: a long window with
 * three screens above it, and the brown board with the maps beside it. */
export function uLineOffice(b:Batch,{a,y,flights}:Hall){
  const [l,r]=flights.map(f=>f.x).sort((p,q)=>p-q)
  if(r-l<8)return
  const mid=(l+r)/2,box=(key:string,x:number,h:number,w:number,tall:number,deep:number,color:number)=>
    b.box(key,a+deep/2,x,y+h,w,tall,deep,color)
  const x=mid-1.1,w=4.4
  box('paint',x,1.46,w+.12,1.12,.05,0xd9dcdc)
  for(const k of [-1,0,1])box('rubber',x+k*w/3,1.46,w/3-.07,1,.06,0x262d31)
  for(const k of [-1,0,1]){
    box('rubber',x+k*1.42,2.36,1.38,.6,.12,0x111417)
    box('paint',x+k*1.42,2.52,1.32,.22,.124,k?0x1f5fae:0x3a4650)
    if(k)for(const h of [2.33,2.18])box('light',x+k*1.42,h,.9,.045,.124,h>2.3?0xf2f4f4:0xe6dc4a)
  }
  // Dark door of the staff room, then the board.
  box('steel',x+w/2+.62,1.08,1,2.16,.05,0xb9bdbe);box('rubber',x+w/2+.62,1.05,.88,2.04,.06,0x23282c)
  const q=x+w/2+2.45
  if(q+1.05<r-1.25){
    box('base',q,1.5,2.1,1.5,.05,0x4d443d);box('paint',q,2.14,2,.14,.056,0xe08a22)
    for(const k of [-1,0,1])box('paint',q+k*.64,1.36,.58,1,.058,0xe9ebe8)
  }
}
