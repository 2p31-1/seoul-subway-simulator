import type {Batch} from './geometry.ts'
import rows from '../seoul/exit-shape.json' with {type:'json'}
import {exitForm,type Site} from './stations/exit-form.ts'

// Canopies of street exits, by the four kits seen in photographs. Exits
// read one by one keep the roof of exit-form.json. See docs/seoul-exit-shape.md.
type Exit={station:string,exit:string,roof:string,wall:string,width:number,length:number,apron:number[]}
export type Shape='portal'|'wedge'|'gate'|'curve'|'slope'|'hood'|'plain'
export type Totem='teal'|'black'|'blue'|'grey'|'amber'
const lists=new Map<string,Set<string>>(Object.entries(rows).map(([k,v])=>[k,new Set(v.flatMap(row=>{
  const [station,...exits]=row.split(' ')
  return exits.map(n=>station+'/'+n)
}))]))
const listed=(k:string,id:string)=>lists.get(k)?.has(id)??false
const totems=['teal','black','blue','grey','amber'] as const
export function exitShape(e:Exit){
  const id=e.station+'/'+e.exit,form=exitForm(e)
  // Slabs over glass walls belong to the kit with two broad front piers, and
  // slabs over low stone walls to the older one on four posts.
  const known=(['portal','wedge','gate','curve','slope','hood'] as const).find(k=>listed(k,id))
  const read=form.cap||form.pier||form.gate||form.visor||form.round||form.slope||form.glaze
  const shape:Shape=e.roof==='open'||e.roof==='wall'||read?'plain':known??(
    e.roof==='slab'?e.wall==='glass'?'portal':'wedge':'plain')
  return {shape,pole:form.pole??totems.find(k=>listed(k,id)),
    stone:e.roof==='open'&&(form.stone||listed('stone',id)),iron:e.roof==='open'&&(form.iron||listed('stone',id))}
}

type Corner=readonly [u:number,h:number,v:number]
/** A beam between two rectangles, the first at its lower or front end. */
function prism(b:Batch,s:Site,mat:string,a:readonly Corner[],z:readonly Corner[],color:number){
  const p=a.map(c=>s.point(...c)),q=z.map(c=>s.point(...c))
  for(let i=0;i<4;i++){
    const j=(i+1)%4
    b.quad(mat,p[i],q[i],q[j],p[j],color,1.2)
  }
  b.quad(mat,p[0],p[1],p[2],p[3],color,1.2);b.quad(mat,q[0],q[3],q[2],q[1],color,1.2)
}
const plate=(u0:number,u1:number,v0:number,v1:number,h:number):Corner[]=>[[u0,h,v0],[u1,h,v0],[u1,h,v1],[u0,h,v1]]

const stone=0xc4c1ba,metal=0xaaa7a1
/** How far a roof may run out over the free pavement in front. */
const nose=(e:Exit,most:number)=>Math.min(most,e.apron[2]+.3)
/** Name or number over the mouth, by the kit. */
export function board(e:Exit,shape:Shape){
  const {width:w,length:l}=e,front=-l/2
  if(shape==='portal')return {h:2.38,v:front+.34,width:.52,height:.62,size:[104,124] as const,back:true}
  if(shape==='wedge')return {h:3.03,v:front-Math.min(.35,nose(e,.35))-.075,width:w-.3,height:.29,size:[512,64] as const,back:false}
  if(shape==='gate'){const width=Math.min(w*.82,3);return {h:2.86,v:front-.215,width,height:Math.max(.3,width/9),size:[512,64] as const,back:true}}
  if(shape==='hood')return {h:2.44,v:front+.5,width:Math.min(w*.72,2.8),height:.28,size:[512,64] as const,back:true}
}
/** Two broad piers carry the front of a thin wedge that runs out over the
 * pavement. Tall panes close both sides. */
export function portal(b:Batch,e:Exit,s:Site){
  const {width:w,length:l}=e,edge=w/2-.13,front=-l/2,back=l/2,over=front-nose(e,.8)
  for(const side of [-1,1]){
    s.box('base',side*(w/2-.2),1.37,front+.52,.4,2.74,.86,stone)
    s.box('rubber',side*(w/2-.2),1.72,front+.083,.2,.56,.014,0x2b2d30)
    panes(b,s,side*edge,front+.95,back,()=>2.72,0xa9acac)
    s.box('lamp',side*(edge-.45),2.71,(front+back)/2+.4,.07,.03,l*.7,0xf3f4e6)
  }
  // Soffit, upper face and the thin nose between them.
  const h=(v:number)=>2.74+.13*Math.max(0,(front+.95-v)/(front+.95-over))
  const u=w/2+Math.min(.12,...e.apron.slice(0,2))
  for(const [v0,v1] of [[over,front+.95],[front+.95,back+.1]]){
    b.quad('base',s.point(-u,h(v0),v0),s.point(u,h(v0),v0),s.point(u,h(v1),v1),s.point(-u,h(v1),v1),0xcfcdc7,1.2)
    for(const side of [-1,1])
      b.quad('paint',s.point(side*u,h(v0),v0),s.point(side*u,h(v1),v1),s.point(side*u,3.05,v1),s.point(side*u,2.99+.06*(v0>over?1:0),v0),0x5c5b59)
  }
  b.quad('paint',s.point(-u,2.99,over),s.point(u,2.99,over),s.point(u,3.05,back+.1),s.point(-u,3.05,back+.1),0x4d4c4b)
  b.quad('paint',s.point(-u,h(over),over),s.point(u,h(over),over),s.point(u,2.99,over),s.point(-u,2.99,over),0x5c5b59)
  b.quad('paint',s.point(-u,2.74,back+.1),s.point(u,2.74,back+.1),s.point(u,3.05,back+.1),s.point(-u,3.05,back+.1),0x5c5b59)
}
/** Glass between slim posts, from the kerb up to a rising or falling edge. */
function panes(b:Batch,s:Site,u:number,from:number,to:number,top:(v:number)=>number,color:number,glass=0xa9c4c4){
  const n=Math.max(1,Math.round((to-from)/1.5)),step=(to-from)/n
  for(let i=0;i<=n;i++){
    const v=Math.min(to-.05,Math.max(from+.05,from+i*step)),h=top(from+i*step)
    if(h>1.12)s.box('steel',u,(1.03+h)/2,v,.07,h-1.03,.07,color)
    if(i===n)continue
    const v0=from+i*step,v1=v0+step
    b.quad('glass',s.point(u,1.05,v0),s.point(u,1.05,v1),s.point(u,Math.max(1.06,top(v1)),v1),s.point(u,Math.max(1.06,h),v0),glass)
  }
}
/** Stainless roof of the older kit. The deep fascia carries the name, and the
 * soffit draws in towards four square posts. */
export function wedge(b:Batch,e:Exit,s:Site){
  const {width:w,length:l}=e,edge=w/2-.13,front=-l/2,back=l/2
  for(const side of [-1,1])for(const v of l>5?[front+.75,0,back-.5]:[front+.7,back-.4])
    s.box('steel',side*edge,1.9,v,.27,1.74,.27,metal)
  const side=Math.min(.45,...e.apron.slice(0,2)),u=w/2+side,v0=front-nose(e,.35),v1=back+Math.min(.35,e.apron[3]),rim=[2.86,3.2]
  prism(b,s,'steel',plate(-u,u,v0,v1,rim[0]),plate(-u,u,v0,v1,rim[1]),0xb9b6b0)
  prism(b,s,'base',plate(-u+.62,u-.62,v0+.62,v1-.62,2.66),plate(-u+.02,u-.02,v0+.02,v1-.02,rim[0]),0xdad7d0)
  for(const v of [front+1.4,back-1.3])s.box('lamp',0,2.65,v,w*.45,.02,.16,0xf3f4e6)
}
/** Tapering metal frame round the mouth, leaning out over the steps, with a
 * plain glass box behind it. */
export function gate(b:Batch,e:Exit,s:Site){
  const {width:w,length:l}=e,front=-l/2,back=l/2,u=w/2,lean=nose(e,.42)
  // The recorded tint is that of the glass. White, grey and yellow frames
  // take it over, green ones do not occur.
  const color=s.tint
  for(const side of [-1,1]){
    const a=side*(u+.1),z=side*(u-.32)
    prism(b,s,'paint',plate(Math.min(a,z),Math.max(a,z),front+.35,front+1.05,.02),
      plate(Math.min(a,z),Math.max(a,z),front+.35-lean,front+1.2-lean,2.62),color)
  }
  prism(b,s,'paint',plate(-u-.1,u+.1,front+.35-lean,front+1.2-lean,2.6),plate(-u-.1,u+.1,front+.27-lean,front+1.2-lean,3.1),color)
  frameRoof(b,e,s,v=>2.92-.62*Math.max(0,(v-front-.7)/(back-front-.7)),front+.7,0xdfe2e1)
  if(exitShape(e).pole!=='grey')return
  // Line 9: round granite stubs at the feet and a train indicator under the
  // first roof beams.
  for(const side of [-1,1])b.rod('base',s.point(side*(u-.14),-.45,front+.12),s.point(side*(u-.14),.5,front+.12),.27,0x8f8d89)
  s.box('rubber',0,2.52,front+1.5,Math.min(1.5,w*.4),.24,.1,0x232527)
  s.box('lamp',-.12,2.55,front+1.443,Math.min(1,w*.27),.07,.008,0x9fc43a)
}
/** Gimpo Goldline: a dark roof whose front and sides flare upwards, on square
 * dark posts with glass and close mullions between them. */
export function hood(b:Batch,e:Exit,s:Site){
  const {width:w,length:l}=e,edge=w/2-.13,front=-l/2,back=l/2,dark=0x3b3e42,fascia=0x46494e
  const out=nose(e,.95),side=Math.min(.38,...e.apron.slice(0,2)),end=back+Math.min(.12,e.apron[3])
  for(const q of [-1,1]){
    s.box('paint',q*(w/2-.17),1.42,front+.3,.32,2.84,.4,dark)
    s.box('base',q*(w/2-.17),.18,front+.28,.4,.36,.5,0xb8b5ae)
    const n=Math.max(2,Math.round((l-.8)/.85))
    for(let i=0;i<=n;i++)s.box('paint',q*edge,1.94,front+.65+(l-.75)*i/n,.07,1.8,.12,dark)
    b.quad('glass',s.point(q*edge,1.05,front+.5),s.point(q*edge,1.05,back-.05),s.point(q*edge,2.84,back-.05),s.point(q*edge,2.84,front+.5),0xa3b8b8)
    s.box('lamp',q*(edge-.55),2.825,(front+back)/2,.1,.02,l*.62,0xf6f5ec)
  }
  // Soffit, flaring faces and the upper side.
  const low=plate(-w/2,w/2,front-.1*out,back,2.84),top=plate(-w/2-side,w/2+side,front-out,end,3.42)
  prism(b,s,'paint',low,top,fascia)
  b.quad('base',s.point(-w/2+.05,2.835,front),s.point(w/2-.05,2.835,front),s.point(w/2-.05,2.835,back-.05),s.point(-w/2+.05,2.835,back-.05),0xa9aaab,1.2)
  for(const q of [-1,1])b.rod('steel',s.point(q*w*.24,2.58,front+.5),s.point(q*w*.24,2.84,front+.5),.018,0x85888b)
}
/** Glazed frame whose edge follows any falling line to the back. */
export function frameRoof(b:Batch,e:Exit,s:Site,height:(v:number)=>number,from=-e.length/2,color=s.tint){
  const {width:w,length:l}=e,edge=w/2-.13,back=l/2,n=6,at=(i:number)=>from+(back-from)*i/n
  for(let i=0;i<=n;i++){
    const v=at(i),h=height(v)
    s.box('steel',0,h-.03,Math.min(back-.05,v+.05),w,.09,.09,color)
    if(i===n)continue
    const z=at(i+1),y=height(z)
    b.quad('glass',s.point(-w/2,h+.03,v),s.point(-w/2,y+.03,z),s.point(w/2,y+.03,z),s.point(w/2,h+.03,v),0x9fc4c2)
    for(const side of [-1,1])b.rod('steel',s.point(side*edge,h,v),s.point(side*edge,y,z),.065,color,.13)
  }
  for(const side of [-1,1])panes(b,s,side*edge,from,back,height,color)
}
/** Falls ever more steeply, down to the wall at the far end. */
export const curved=(e:Exit)=>(v:number)=>1.06+1.86*Math.sqrt(Math.max(0,1-Math.max(0,(v+e.length/2)/e.length)**2.2))
