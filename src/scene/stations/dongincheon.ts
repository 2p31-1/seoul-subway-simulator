import {HALF,type Batch} from '../geometry.ts'
import type {Platform} from '../../course.ts'
import {gapAt} from '../way.ts'

// Dongincheon is reached from below, but a glazed truss bridge (#24547, #28210)
// crosses both islands and a former department store with the station's name
// stands on the south square (#18848). Plans follow two OSM footprints, the
// first of them mapped one level up. Heights are estimates, read off against
// the doors, the canopies and the cars in the photographs.
// `u` runs away from Seoul, `x` from the middle of the four tracks to the right of a train to Incheon.
export const dongincheonBridge={from:-5.9,to:.3,left:-25.1,right:13.4,soffit:6.9,top:11.1}
/** Middle of the lift tower. It ends on the canopy: its foot was not seen. */
export const dongincheonLift={u:1.9,x:-6.75}
const steel=0x3f78ad,pane=0x7fb7ae,shade=0x5b6f78,low=-2.4

export function drawDongincheon(b:Batch,st:Platform,name?:string){
  const c=b.course,k=c.dir
  const d=(u:number)=>st.d+k*u,at=(u:number,x:number)=>gapAt(c,d(u))/2+k*x
  const p=(u:number,x:number,y:number)=>b.coord(d(u),at(u,x),y)
  const box=(key:string,u:number,x:number,y:number,l:number,w:number,h:number,color:number)=>b.box(key,d(u),at(u,x),y,w,h,l,color)
  const rod=(q:[number,number,number],r:[number,number,number],size:number)=>b.rod('paint',p(...q),p(...r),size,steel,size*1.6)
  const {from,to,left,right,soffit,top}=dongincheonBridge
  const wide=right-left,mid=(left+right)/2,deep=to-from,half=(from+to)/2
  // Deck, roof and the panes between the trusses.
  box('cement',half,mid,soffit+.2,deep-.2,wide,.4,0x8d9391)
  box('base',half,mid,top+.1,deep+.5,wide+.5,.2,shade)
  const n=7,bay=wide/n
  for(const u of [from,to]){
    box('glass',u,mid,(soffit+top)/2+.2,.04,wide,top-soffit-.5,pane)
    for(const y of [soffit+.2,top-.15])box('paint',u,mid,y,.3,wide,.36,steel)
    for(let i=0;i<n;i++){
      const l=left+i*bay
      rod([u,l,soffit+.3],[u,l+bay/2,top-.2],.12);rod([u,l+bay/2,top-.2],[u,l+bay,soffit+.3],.12)
    }
    for(const x of [left,right])box('paint',u,x,(soffit+top)/2,.3,.3,top-soffit,steel)
  }
  for(const x of [left,right])box('glass',half,x,(soffit+top)/2+.2,deep-.3,.04,top-soffit-.5,pane)
  // Legs stand on both islands, seen above the canopies.
  for(const x of [-6.75,6.75])for(const u of [from+.5,to-.5])box('paint',u,x,(4.9+soffit)/2,.36,.36,soffit-4.9,steel)
  // Lift tower: glass in a blue grid.
  const {u,x}=dongincheonLift,head=top+.9,w=2.7
  box('glass',u,x,(4.9+head)/2,w-.1,w-.1,head-4.9,pane)
  for(const s of [-1,1])for(const t of [-1,1])box('paint',u+s*w/2,x+t*w/2,(4.9+head)/2,.16,.16,head-4.9,steel)
  for(let y=4.9;y<=head+.01;y+=(head-4.9)/5)box('paint',u,x,y,w+.12,w+.12,.09,steel)
  // Glazed lobby at the south end, one level up on round columns.
  for(const [u0,u1,x0,x1] of [[.5,38.1,-25.1,-16.4],[10.4,38.1,-34.5,-25.1]] as const){
    const m=(u0+u1)/2,q=(x0+x1)/2
    box('cement',m,q,soffit+.2,u1-u0,x1-x0,.4,0x8d9391)
    box('base',m,q,top+.1,u1-u0+.4,x1-x0+.4,.2,shade)
    for(let i=0;i<=3;i++)b.pole('cement',d(u0+1+(u1-u0-2)*i/3),at(u0+1+(u1-u0-2)*i/3,q),(low+soffit)/2,.4,soffit-low,0xbab7b0)
  }
  const wall=(q:readonly [number,number],r:readonly [number,number])=>{
    const length=Math.hypot(r[0]-q[0],r[1]-q[1]),m=Math.max(1,Math.round(length/2.4)),y0=soffit+.4
    b.quad('glass',p(...q,y0),p(...r,y0),p(...r,top),p(...q,top),pane)
    for(let i=0;i<=m;i++)box('paint',q[0]+(r[0]-q[0])*i/m,q[1]+(r[1]-q[1])*i/m,(y0+top)/2,.1,.1,top-y0,steel)
    for(const y of [y0+1.1,top-.9])rod([...q,y],[...r,y],.04)
  }
  const plan=[[.5,-16.4],[38.1,-16.4],[38.1,-34.5],[10.4,-34.5],[10.4,-25.1],[.5,-25.1]] as const
  for(let i=1;i<plan.length;i++)wall(plan[i-1],plan[i])

  // The store: a tall rear block, the lower front with an orange corner, and
  // the glazed entrance under a lens-shaped roof.
  const cream=0xe0c48c,orange=0xcf9250,grey=0xb9bab6
  const block=(u0:number,u1:number,x0:number,x1:number,y0:number,y1:number,color:number)=>
    box('front-panel',(u0+u1)/2,(x0+x1)/2,(y0+y1)/2,u1-u0,x1-x0,y1-y0,color)
  block(64.4,146,-44.4,-14.2,low+4.2,low+25.5,cream);block(64.8,145.6,-44,-14.6,low,low+4.2,0x8f9190)
  block(74.4,107,-61.8,-44.4,low+4.2,low+22.4,cream);block(75,107,-61,-44.4,low,low+4.2,0x7c8083)
  block(107,124.2,-62.6,-44.4,low+3.6,low+22.8,orange);block(107.4,123.8,-62.1,-44.4,low,low+3.6,0xa9743f)
  // Projecting ledge over the ground floor, and the screened plant room.
  box('base',99.3,-62.2,low+4.1,50,1.3,.35,orange)
  block(125,141,-40,-28,low+25.5,low+31,grey)
  box('steel',133,-40.06,low+28.4,11.6,.06,3.9,0x3b4044)
  for(let i=0;i<=6;i++)box('base',127.2+i*11.6/6,-40.14,low+28.4,.12,.1,3.9,0xc9cbc8)
  block(124.6,145.4,-56,-44.4,low,low+12.2,0xc9c4b8)
  box('steel',135,-56.06,low+8.1,16.4,.06,6.6,0x6f9d98)
  for(let i=0;i<=8;i++)box('base',126.8+i*16.4/8,-56.12,low+8.1,.09,.08,6.6,0xc9d2cf)
  for(let j=0;j<=3;j++)box('base',135,-56.12,low+4.8+j*2.2,16.4,.08,.09,0xc9d2cf)
  box('steel',135,-56.06,low+1.9,12,.06,3.2,0x2f3b40)
  // Both edges of the roof curve, the upper more than the lower.
  const m=12,span=23.6,at0=135
  const edge=(i:number,h:number)=>low+12.2+h*(1-(i/m*2-1)**2)
  for(let i=0;i<m;i++){
    const a=at0-span/2+span*i/m,z=a+span/m,hi=(j:number)=>edge(j,4),lo=(j:number)=>edge(j,-.5)
    for(const q of [-57.6,-44.2])b.quad('base',p(a,q,lo(i)),p(z,q,lo(i+1)),p(z,q,hi(i+1)),p(a,q,hi(i)),shade)
    b.quad('base',p(a,-57.6,hi(i)),p(z,-57.6,hi(i+1)),p(z,-44.2,hi(i+1)),p(a,-44.2,hi(i)),0x7d868a)
    b.quad('base',p(a,-57.6,lo(i)),p(z,-57.6,lo(i+1)),p(z,-44.2,lo(i+1)),p(a,-44.2,lo(i)),0x6b7378)
  }
  if(!name)return
  for(const [u,x,y,w] of [[135,-57.7,low+12.6,4.8],[91,-45.5,low+26.6,4]] as const){
    box('paint',u,x,y,w+.2,.3,w*.375+.2,0xc9cdcd)
    b.face(name,d(u),at(u,x-.18),y,w,w*.375,-k*HALF)
  }
}
