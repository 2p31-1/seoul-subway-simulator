import type {Platform} from '../../course.ts'
import {HALF,PI,type Batch} from '../geometry.ts'
import {railStreet} from '../rail-ground.ts'
import {gapAt} from '../way.ts'
import {exitBoards,forecourt} from './grand-park.ts'
import {stone} from './incheon2.ts'

// Exit 4 of Geombawi, Commons Q20823461_Geombawi_I208_Exit4: a white folded
// shell. The roof runs level from the street, then turns up at a sharp valley
// and follows the escalator to the level of the ticket hall, with a tapering
// band of green glass along its lower edge. The mapped node fixes the mouth;
// the closed way back to the box above exit 3 and all sizes are estimates.
const walk=.75,white=0xe4e5e2,shade=0xc9cbc6,joint=0x8f938e,glass=0x5f9486,tall=3.4
export const exit4={mouth:-59.4,valley:-51.6,foot:-50.4,top:-41.2,end:-19.6,u:-17.2,half:1.55} as const

export function geombawiExit4(b:Batch,st:Platform,deck:number){
  const dir=b.course.dir,side=dir*b.course.layoutSign(st.d),{mouth,valley,foot,top,end,u:axis,half}=exit4
  const at=(t:number)=>st.d+t*dir
  // The tracks draw apart here. Measure from their centre line.
  const x=(t:number,u:number)=>gapAt(b.course,at(t))/2-side*u
  const p=(t:number,u:number,h:number)=>b.coord(at(t),x(t,u),h)
  const box=(key:string,t:number,u:number,h:number,w:number,k:number,l:number,color:number|ReturnType<typeof stone>)=>b.box(key,at(t),x(t,u),h,w,k,l,color)
  const ground=(t:number,u:number)=>railStreet(b.course,at(t),x(t,u),-7.4)
  // The pavement runs along a low wall above the grass behind it.
  const street=ground(mouth,axis)+walk,floor=street+.46,slope=(deck-floor)/(top-foot)
  const low=(t:number)=>floor+Math.max(0,t-foot)*slope,high=(t:number)=>floor+tall+Math.max(0,t-valley)*slope
  // The level roof takes over where the fold reaches its height.
  const crest=valley+(deck+3.2-floor-tall)/slope

  for(const s of [-1,1]){
    const u=axis+s*half,out=u+s*.012
    const wall=(key:string,color:number|ReturnType<typeof stone>,v:number,...q:[number,number][])=>
      b.quad(key,p(q[0][0],v,q[0][1]),p(q[1][0],v,q[1][1]),p(q[2][0],v,q[2][1]),p(q[3][0],v,q[3][1]),color)
    // Granite plinth, then the panels left above the slanted window.
    wall('granite',stone(0xa9a7a1,3.2),u,[mouth,street-1.3],[foot+.6,ground(foot,axis)-.6],[foot+.6,floor+.05],[mouth,floor+.05])
    const sill=floor+.05,head=floor+2.72,point=valley+.7
    wall('base',white,u,[mouth,head],[valley,head],[valley,floor+tall],[mouth,floor+tall])
    wall('base',white,u,[mouth+.3,head],[point,sill],[valley+.9,sill],[valley+.9,head])
    wall('glass',glass,u,[mouth+.3,sill],[point,sill],[mouth+.3,head],[mouth+.3,head])
    b.rod('paint',p(mouth+.3,u,head),p(point,u,sill),.1,white,.12)
    for(const t of [mouth+2,mouth+3.9])b.rod('paint',p(t,u,sill),p(t,u,head+(sill-head)*(t-mouth-.3)/(point-mouth-.3)),.06,white,.08)
    // The rising arm. Its glass widens from a point at the foot.
    const band=(t:number)=>low(t)+.32,edge=(t:number)=>band(t)+2.35*(t-foot-.4)/(top-foot-.4)
    wall('base',white,u,[valley,floor],[foot+.4,floor],[foot+.4,high(foot+.4)],[valley,floor+tall])
    wall('base',shade,out,[foot,floor-.2],[top,deck-.42],[top,band(top)],[foot,band(foot)])
    wall('glass',glass,u,[foot+.4,band(foot+.4)],[top,band(top)],[top,edge(top)],[foot+.4,band(foot+.4)])
    const over=(t:number)=>Math.min(high(t),deck+3.2)
    wall('base',white,u,[foot+.4,band(foot+.4)],[crest,edge(crest)],[crest,over(crest)],[foot+.4,over(foot+.4)])
    wall('base',white,u,[crest,edge(crest)],[top,edge(top)],[top,deck+3.2],[crest,deck+3.2])
    for(let i=1;i<=10;i++){const t=foot+.4+(top-foot-.4)*i/11;b.rod('paint',p(t,u,band(t)),p(t,u,edge(t)),.03,0xdfe3df,.05)}
    // Panel joints: upright on the level part, along the fold above it.
    for(const t of [mouth+2.6,mouth+5.2,valley])wall('base',joint,out,[t,head],[t+.018,head],[t+.018,floor+tall],[t,floor+tall])
    for(const h of [.95,1.85])wall('base',joint,out,[valley-.4-h*1.6,floor+h],[foot+.4+h*.55,floor+h],[foot+.4+h*.55,floor+h+.016],[valley-.4-h*1.6,floor+h+.016])
    wall('base',joint,out,[valley,high(valley)-1],[crest,high(crest)-1],[crest,high(crest)-.984],[valley,high(valley)-.984])
    // Closed way at the level of the hall: sill, green glazing, white posts.
    const span=end-top,mid=(top+end)/2
    box('base',mid,u,deck+.3,.14,.9,span,white)
    box('glass',mid,u,deck+1.75,.06,2.1,span,0x9dbdb3)
    for(let i=0;i<=8;i++)box('paint',top+span*i/8,u,deck+1.75,.1,2.1,.1,white)
    // Posts of the mouth.
    box('paint',mouth+.16,u,floor+1.35,.3,2.7,.3,white)
  }
  const across=(key:string,color:number|ReturnType<typeof stone>,t:number,h:number,v:number,k:number,w=half)=>
    b.quad(key,p(t,axis-w,h),p(t,axis+w,h),p(v,axis+w,k),p(v,axis-w,k),color)
  // Roof with its fold, ceiling and underside.
  const peak=deck+3.2
  across('base',white,mouth-.1,floor+tall,valley,floor+tall);across('base',white,valley,floor+tall,crest,peak);across('base',white,crest,peak,end,peak)
  across('base',0xd9dad5,mouth,floor+2.74,valley,floor+2.74);across('base',shade,valley,floor+2.74,crest+.6,peak-.3);across('base',shade,crest+.6,peak-.3,end,peak-.3)
  across('cement',0x8d8f88,foot,floor-.2,top,deck-.42)
  box('cement',(top+end)/2,axis,deck-.24,2*half,.44,end-top,0xb1b0a9)
  // Fascia, station board and downlights over the steps.
  box('base',mouth-.06,axis,floor+3.07,2*half+.3,.68,.12,white)
  const [name,post]=exitBoards(b,'검바위','Geombawi','4'),yaw=dir>0?0:PI
  box('rubber',mouth-.16,axis,floor+3.02,2.72,.4,.1,0x34363a)
  b.face(name,at(mouth-.22),x(mouth,axis),floor+3.02,2.64,.33,yaw)
  for(const t of [mouth+1.2,mouth+3])for(const o of [-.7,.7])box('lamp',t,axis+o,floor+2.73,.16,.015,.16,0xf6f7ee)
  // Hall floor and three granite steps down to the pavement.
  across('granite',stone(0xbcbab4,3.4),mouth,floor,foot,floor)
  for(let i=0;i<3;i++)box('granite',mouth-.17-.34*i,axis,floor-.153*(i+1)-.15,2*half+.2+.24*i,.3,.35,stone(0xb0aea8,3.2))
  box('granite',mouth-.6,axis,street-.6,2*half+.7,1.26,1.3,stone(0xa19f99,3))

  // A flight on one side and a standing escalator on the other.
  const n=Math.round((deck-floor)/.17),run=(top-foot)/n,rise=(deck-floor)/n
  const tread=stone(0xc0bdb5,3.4),riser=stone(0x9d9a93,3.4)
  for(let i=0;i<n;i++){
    const t=foot+run*i,v=t+run,y=floor+rise*(i+1),u0=axis-half+.1,u1=axis-.05
    b.quad('granite',p(t,u0,y),p(t,u1,y),p(v,u1,y),p(v,u0,y),tread)
    b.quad('granite',p(t,u0,y-rise),p(t,u1,y-rise),p(t,u1,y),p(t,u0,y),riser)
  }
  const belt=(u0:number,u1:number,h:number,color:number)=>b.quad('rubber',p(foot,u0,floor+h),p(top,u0,deck+h),p(top,u1,deck+h),p(foot,u1,floor+h),color)
  belt(axis+.2,axis+1.35,.08,0x33363a)
  for(const u of [axis+.12,axis+1.42]){
    b.quad('glass',p(foot-.7,u,floor),p(top,u,deck+.05),p(top,u,deck+.98),p(foot-.7,u,floor+.95),0x2f9184)
    b.rod('rubber',p(foot-.7,u,floor+.98),p(top,u,deck+1),.05,0x1d2022,.09)
  }
  for(const o of [-.5,.5])b.rod('steel',p(foot-1.6,axis+o,floor),p(foot-1.6,axis+o,floor+1),.05,0xd9dbd8,.1)

  // Round piers carry the closed way over the pavement.
  for(const t of [-40,-30.5,-21]){
    const g=ground(t,axis)-.8,h=deck-.45-g
    b.pole('column',at(t),x(t,axis),g+h/2,.42,h,0xbab8b0)
    box('column',t,axis,deck-.62,2.3,.36,1,0xb7b5ad)
  }
  forecourt(b,p,(t,u)=>ground(t,u)+walk,mouth-1.2,mouth-5,axis-2.4,axis+2.4)
  const edge=(t:number,u:number,v:number,w:number)=>b.quad('cement',p(t,u,ground(t,u)-.4),p(v,w,ground(v,w)-.4),p(v,w,ground(v,w)+walk+.07),p(t,u,ground(t,u)+walk+.07),0x9b9a94)
  edge(mouth-1.2,axis-2.4,mouth-5,axis-2.4);edge(mouth-5,axis-2.4,mouth-5,axis+2.4)
  const t=mouth-.5,u=axis+2.35,g=ground(t,u)+walk-.1
  box('steel',t,u,g+1.95,.42,3.9,.42,0x8b8e90)
  for(const k of [-1,1]){
    b.face(post,at(t+k*.215),x(t,u),g+1.95,.42,3.9,k*dir>0?PI:0)
    b.face(post,at(t),x(t,u+k*.215),g+1.95,.42,3.9,-k*side*HALF)
  }
}
