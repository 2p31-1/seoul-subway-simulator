import type {Batch} from './geometry.ts'
import rows from '../../native/metal/src/port/data/exit-shape.json' with {type:'json'}
import {exitForm,tinted,type Site} from './stations/exit-form.ts'
import {singleExit} from './stations/nine-exits.ts'
import {guraeRing} from './stations/gurae-ring.ts'

// Canopies of street exits, by the four kits seen in photographs. Exits
// read one by one keep the roof of exit-form.json. See docs/seoul-exit-shape.md.
type Exit={station:string,exit:string,roof:string,wall:string,width:number,length:number,apron:number[]}
export type Shape='portal'|'wedge'|'gate'|'curve'|'slope'|'hood'|'ramp'|'plain'
export type Totem='teal'|'black'|'blue'|'grey'|'amber'|'sky'|'aqua'|'plum'|'slate'
const lists=new Map<string,Set<string>>(Object.entries(rows).map(([k,v])=>[k,new Set(v.flatMap(row=>{
  const [station,...exits]=row.split(' ')
  return exits.map(n=>station+'/'+n)
}))]))
const listed=(k:string,id:string)=>lists.get(k)?.has(id)??false
const totems=['teal','black','blue','grey','amber','sky','aqua','plum','slate'] as const
/** Exits of Incheon Line 2 under an arch from the ground, pointed or round,
 * and the one of the Seohae Line inside a glass dome. */
const hoops=(e:Exit)=>(['egg','vault','dome'] as const).find(k=>listed(k,e.station+'/'+e.exit))
/** Exits that no other station repeats. */
const single=(e:Exit)=>(['tube','shell','court','ring'] as const).find(k=>listed(k,e.station+'/'+e.exit))
export function exitShape(e:Exit){
  const id=e.station+'/'+e.exit,form=exitForm(e)
  // Slabs over glass walls belong to the kit with two broad front piers, and
  // slabs over low stone walls to the older one on four posts.
  const known=(['portal','wedge','gate','curve','slope','hood','ramp'] as const).find(k=>listed(k,id))??(listed('level',id)?'curve':undefined)
  const read=form.cap||form.pier||form.flare||form.visor||form.round||form.slope||form.glaze
  const shape:Shape=hoops(e)||single(e)?'gate':e.roof==='open'||e.roof==='wall'||read?'plain':known??(
    e.roof==='slab'?e.wall==='glass'?'portal':'wedge':'plain')
  const pole=form.pole??totems.find(k=>listed(k,id))
  // The pillars of Incheon name the exit. Its roofs carry no board.
  const bare=(pole==='sky'||pole==='aqua'||pole==='plum'||pole==='slate'||pole==='amber')||single(e)!==undefined
  return {shape,pole,bare,
    stone:form.stone||e.roof==='open'&&listed('stone',id),iron:e.roof==='open'&&(form.iron||listed('stone',id))}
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
  // Hung from the canopy before the doors of the dome.
  if(hoops(e)==='dome')return {h:2.62,v:front-1.9,width:2.4,height:.3,size:[512,64] as const,back:true,blue:true}
  // The Seohae Line hangs a blue one under the lintel (3295, 3290, 19341).
  if(shape==='gate'&&exitShape(e).pole==='blue')return {h:2.42,v:front+.42,width:w*.8,height:.32,size:[512,64] as const,back:true,blue:true}
  // A small one hangs below the copper roof, the other two have their pillar.
  const own=single(e)
  if(own==='shell')return {h:2.6,v:front+1.1,width:2,height:.25,size:[512,64] as const,back:true}
  if(own==='ring')return {h:3.35,v:guraeRing.v-guraeRing.reach+2.1,width:3.1,height:.36,size:[512,64] as const,back:true}
  if(own)return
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
  // White painted at some stations (2545).
  const [rim,top]=listed('pale',e.station+'/'+e.exit)?[0xe9e9e4,0xdfe0dc]:[0x5c5b59,0x4d4c4b]
  // Soffit, upper face and the thin nose between them.
  const h=(v:number)=>2.74+.13*Math.max(0,(front+.95-v)/(front+.95-over))
  const u=w/2+Math.min(.12,...e.apron.slice(0,2))
  for(const [v0,v1] of [[over,front+.95],[front+.95,back+.1]]){
    b.quad('base',s.point(-u,h(v0),v0),s.point(u,h(v0),v0),s.point(u,h(v1),v1),s.point(-u,h(v1),v1),0xcfcdc7,1.2)
    for(const side of [-1,1])
      b.quad('paint',s.point(side*u,h(v0),v0),s.point(side*u,h(v1),v1),s.point(side*u,3.05,v1),s.point(side*u,2.99+.06*(v0>over?1:0),v0),rim)
  }
  b.quad('paint',s.point(-u,2.99,over),s.point(u,2.99,over),s.point(u,3.05,back+.1),s.point(-u,3.05,back+.1),top)
  b.quad('paint',s.point(-u,h(over),over),s.point(u,h(over),over),s.point(u,2.99,over),s.point(-u,2.99,over),rim)
  b.quad('paint',s.point(-u,2.74,back+.1),s.point(u,2.74,back+.1),s.point(u,3.05,back+.1),s.point(-u,3.05,back+.1),rim)
}
/** White frames are painted, the others bare metal (19301). */
const skin=(color:number)=>Math.min(color>>16,color>>8&255,color&255)>0xe0?'paint':'steel'
/** Glass between slim posts, from the kerb up to a rising or falling edge. */
function panes(b:Batch,s:Site,u:number,from:number,to:number,top:(v:number)=>number,color:number,glass=0xa9c4c4){
  const n=Math.max(1,Math.round((to-from)/1.5)),step=(to-from)/n
  for(let i=0;i<=n;i++){
    const v=Math.min(to-.05,Math.max(from+.05,from+i*step)),h=top(from+i*step)
    if(h>1.12)s.box(skin(color),u,(1.03+h)/2,v,.07,h-1.03,.07,color)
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
/** Stainless roof at the end of Incheon Line 1. It rises towards the street
 * over a leaning front and falls to the far end, tall glass below (18708). */
export function ramp(b:Batch,e:Exit,s:Site){
  const {width:w,length:l}=e,edge=w/2-.13,front=-l/2,back=l/2
  const side=Math.min(.3,...e.apron.slice(0,2)),u=w/2+side,v0=front-nose(e,1.5),v1=back+Math.min(.2,e.apron[3])
  // Underside of the roof, and its edge that thins towards the back.
  const soffit=(v:number)=>3.5-1.1*(v-v0)/(v1-v0),deep=(v:number)=>.46-.2*(v-v0)/(v1-v0)
  const line=(o:number,at:(v:number)=>number):Corner[]=>[[-o,at(v0),v0],[o,at(v0),v0],[o,at(v1),v1],[-o,at(v1),v1]]
  prism(b,s,'steel',line(u,soffit),line(u,v=>soffit(v)+deep(v)),0xb4b4b2)
  // The front leans in below the edge and carries three vents.
  const lip=(o:number,v:number,h:number)=>s.point(o,soffit(v)-h,v)
  b.quad('steel',lip(-u,v0,0),lip(u,v0,0),lip(u-.12,v0+.7,.3),lip(-u+.12,v0+.7,.3),0x9b9c9c)
  for(const o of [-.5,0,.5])b.quad('paint',lip(o*w-.22,v0+.16,.085),lip(o*w+.22,v0+.16,.085),lip(o*w+.22,v0+.46,.215),lip(o*w-.22,v0+.46,.215),0xd6d7d5)
  b.quad('base',s.point(-u+.12,soffit(v0+.7)-.3,v0+.7),s.point(u-.12,soffit(v0+.7)-.3,v0+.7),s.point(u-.12,soffit(v1)-.04,v1),s.point(-u+.12,soffit(v1)-.04,v1),0x8f9091,1.2)
  for(const k of [-1,1]){
    panes(b,s,k*edge,front+.5,back,v=>soffit(v)-.12,0x8d9092)
    for(const v of [front+.5,front+1.9])b.rod('steel',s.point(k*(edge-.1),1.02,v+.9),s.point(k*(edge-.1),soffit(v)-.2,v),.09,0x6d7073)
  }
  for(const v of [front+1.4,back-1.6])s.box('lamp',0,soffit(v)-.24,v,w*.3,.02,.14,0xf3f4e6)
}
/** Tapering metal frame round the mouth, leaning out over the steps, with a
 * plain glass box behind it. */
export function gate(b:Batch,e:Exit,s:Site){
  const kind=hoops(e),own=single(e)
  if(own)return singleExit(b,e,s,own)
  if(kind==='dome')return dome(b,e,s)
  if(kind)return hoop(b,e,s,kind)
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
  // On Incheon Line 2 it follows the stairs down to the wall (3287, 19017).
  // Those of the Seohae Line stay level to the end (3290, 19343).
  const pole=exitShape(e).pole,fall=pole==='amber'?1.8:pole==='blue'?0:.62
  frameRoof(b,e,s,v=>2.92-fall*Math.max(0,(v-front-.7)/(back-front-.7))**(fall>1?1.25:1),front+.7,0xdfe2e1)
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
/** White arch that stands on the ground on both sides of the mouth, with a
 * ribbed glass shell sinking behind it (photographs 27228, 19304, 19346; the
 * round one 19303, 27236). */
function hoop(b:Batch,e:Exit,s:Site,kind:'egg'|'vault'){
  const {width:w,length:l}=e,front=-l/2,back=l/2,n=10,m=5,depth=.42
  const crown=kind==='egg'?3.75:3.3,square=kind==='egg'?1:.72
  const high=(v:number)=>1.12+(crown-1.12)*Math.sqrt(Math.max(0,1-Math.max(0,(v-front-depth)/(back-front-depth))**2.2))
  const at=(i:number,v:number,inner=0)=>{
    const t=Math.PI*i/n,half=w/2+.12-inner,top=high(v)-inner
    return s.point(half*Math.sign(Math.cos(t))*Math.abs(Math.cos(t))**square,top*Math.sin(t)**square,v)
  }
  const thick=.3,mouth=front+depth
  for(let i=0;i<n;i++){
    b.quad('paint',at(i,front),at(i+1,front),at(i+1,front,thick),at(i,front,thick),s.tint,1.2)
    b.quad('paint',at(i,front),at(i,mouth),at(i+1,mouth),at(i+1,front),s.tint,1.2)
    b.quad('paint',at(i,front,thick),at(i+1,front,thick),at(i+1,mouth,thick),at(i,mouth,thick),s.tint,1.2)
    for(let k=0;k<m;k++){
      const v0=mouth+(back-mouth)*k/m,v1=mouth+(back-mouth)*(k+1)/m
      b.quad('glass',at(i,v0,.05),at(i,v1,.05),at(i+1,v1,.05),at(i+1,v0,.05),0xa9c4c4)
      // Flat ribs, seen from the street and from the stairs.
      b.quad('steel',at(i,v1-.16),at(i,v1),at(i+1,v1),at(i+1,v1-.16),s.tint)
      b.quad('steel',at(i,v1-.16,.09),at(i+1,v1-.16,.09),at(i+1,v1,.09),at(i,v1,.09),s.tint)
    }
  }
  for(const i of [2,5,8])for(let k=0;k<m;k++)
    b.rod('steel',at(i,mouth+(back-mouth)*k/m,.05),at(i,mouth+(back-mouth)*(k+1)/m,.05),.04,s.tint)
}
/** Glass dome over the escalators at Dalmi, about 15 m wide and 6 m high beside
 * the doors and the sign pillar in photographs 19342 and 29448. White ribs in
 * triangles, and a flat glass canopy on two columns before the doors. */
function dome(b:Batch,e:Exit,s:Site){
  const front=-e.length/2,mid=front+6.9,n=16,white=0xe9edee,blue=0x7fa9c4
  const rings=[[7.8,0],[7.35,2.75],[5.35,4.75],[2.75,5.85]] as const
  const at=(k:number,i:number,out=0)=>{
    const [r,h]=rings[k],t=(i+(k%2?0:.5))*Math.PI*2/n
    return s.point((r+out)*Math.sin(t),h,mid-(r+out)*Math.cos(t))
  }
  const rib=(p:ReturnType<typeof at>,q:ReturnType<typeof at>)=>b.rod('steel',p,q,.045,white)
  // The doors take the three panes in the middle of the lowest row.
  const pane=(p:ReturnType<typeof at>,q:ReturnType<typeof at>,r:ReturnType<typeof at>)=>b.quad(tinted,p,q,q.clone().lerp(r,.5),r,0x6d9fc6)
  for(let k=0;k<3;k++)for(let i=0;i<n;i++){
    // Rows are staggered by half a pane. Odd rows start on the axis.
    const o=k%2?0:1
    const a=at(k,i),c=at(k,i+1),d=at(k+1,i+o),f=at(k+1,i+o-1)
    const left=k===0&&i===n-1,right=k===0&&i===0
    if(!left){pane(a,c,d);rib(a,c);rib(a,d)}
    if(!left&&!right)pane(a,d,f)
    if(!right)rib(a,f)
  }
  const top=s.point(0,6.1,mid)
  for(let i=0;i<n;i++){pane(at(3,i),at(3,i+1),top);rib(at(3,i),at(3,i+1));if(i%2===0)rib(at(3,i),top)}
  // A low kerb down to the slope it stands on.
  for(let i=0;i<n-1;i++){
    const [p,q]=[i,i+1].map(m=>{const t=(m+.5)*Math.PI*2/n;return [7.85*Math.sin(t),mid-7.85*Math.cos(t)] as const})
    const low=([u,v]:readonly [number,number])=>s.point(u,Math.min(0,s.ground(u,v))-.1,v)
    b.quad('base',low(p),low(q),s.point(q[0],.18,q[1]),s.point(p[0],.18,p[1]),0xb9b6b0,1.2)
  }
  const reach=Math.min(3.6,e.apron[2]-.4),v0=front-reach,v1=mid-7
  s.box(tinted,0,2.98,(v0+v1)/2,6.6,.04,v1-v0,0x86b3d3)
  for(const v of [v0,(v0+v1)/2,v1])s.box('paint',0,3.02,v,6.7,.16,.14,white)
  for(const u of [-3.28,-1.1,1.1,3.28])s.box('paint',u,3.02,(v0+v1)/2,.12,.16,v1-v0,white)
  for(const side of [-1,1]){
    const g=s.ground(side*3.1,v0+.25)
    s.box('paint',side*3.1,(g+2.95)/2,v0+.25,.2,2.95-g,.2,white)
    // Glazed side of the entrance, the sliding doors stand open.
    s.box('glass',side*2.05,1.3,mid-7.3,1.5,2.6,.04,blue)
    s.box('paint',side*1.3,1.36,mid-7.3,.12,2.72,.14,white)
  }
  s.box('paint',0,2.72,mid-7.3,5.6,.14,.16,white)
}
/** Glazed frame whose edge follows any falling line to the back. */
export function frameRoof(b:Batch,e:Exit,s:Site,height:(v:number)=>number,from=-e.length/2,color=s.tint){
  const {width:w,length:l}=e,edge=w/2-.13,back=l/2,n=6,at=(i:number)=>from+(back-from)*i/n
  for(let i=0;i<=n;i++){
    const v=at(i),h=height(v)
    s.box(skin(color),0,h-.03,Math.min(back-.05,v+.05),w,.09,.09,color)
    if(i===n)continue
    const z=at(i+1),y=height(z)
    b.quad('glass',s.point(-w/2,h+.03,v),s.point(-w/2,y+.03,z),s.point(w/2,y+.03,z),s.point(w/2,h+.03,v),0x9fc4c2)
    for(const side of [-1,1])b.rod(skin(color),s.point(side*edge,h,v),s.point(side*edge,y,z),.065,color,.13)
  }
  for(const side of [-1,1]){
    panes(b,s,side*edge,from,back,height,color)
    // White bows spring from the wall along both sides (26132, 25241, 18486).
    if(!listed('bow',e.station+'/'+e.exit))continue
    const bow=(i:number)=>s.point(side*(edge+.09),1.02+1.5*Math.sin(Math.PI*i/8),from+.5+(back-from-.6)*i/8)
    for(let i=0;i<8;i++)b.rod('paint',bow(i),bow(i+1),.09,0xeef0ee,.18)
  }
}
/** Falls ever more steeply, down to the wall at the far end. The white hoods of
 * Incheon Line 2 stay level (19301, 27245). */
export const curved=(e:Exit)=>(v:number)=>listed('level',e.station+'/'+e.exit)?2.92:1.06+1.86*Math.sqrt(Math.max(0,1-Math.max(0,(v+e.length/2)/e.length)**2.2))
