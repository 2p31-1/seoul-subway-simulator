import {Batch,PI} from '../geometry.ts'
import {flags,gateBoard,letters,pave,pylon,street} from './forecourt.ts'
import {railFoot} from '../rail-ground.ts'
import type {signs} from '../signs.ts'
import type {Apron} from '../openStation.ts'
import {buildingHall,deckSlab} from './bridge-hall.ts'
import {hallHoles} from '../concourse.ts'
import type {Course,Platform} from '../../course.ts'

// Station buildings of the Suin section with separate platform canopies.
// Footprints follow the OpenStreetMap ways named below, fitted around the
// platforms of the game. Sources are in docs/seoul-suin-platforms.md.
// Storeys and panels are estimated from doors, stairs and people, in metres.
type Labels=ReturnType<typeof signs>
type Over={half:number,near:number,far:number,top:number,wall:number,glass:number,trim:number,roof:'curve'|'flat'|'glass',front:number}

const over:Record<string,Over>={
  // 842929990. Three storeys beside the tracks, reached by a bridge.
  K249:{half:7.4,near:2,far:9,top:12.4,wall:0xe0d8c6,glass:0x2f62ad,trim:0xd3b04c,roof:'flat',front:0},
  // 842929999. White hall under a low curved roof with an ochre edge.
  K250:{half:19,near:12.5,far:18,top:12,wall:0xe0e1dd,glass:0x72aaa0,trim:0xc69a55,roof:'curve',front:1},
  // 402809850/1. Pale panels below a green glass storey, with a tower.
  K266:{half:16,near:34,far:30,top:15.2,wall:0xd7d8d6,glass:0x5e9c8b,trim:0xb7706a,roof:'glass',front:-1},
  // 488054810. White panels with one strip of green windows.
  K267:{half:33,near:34,far:3,top:16.4,wall:0xe4e4e6,glass:0x5aa39a,trim:0xb898a4,roof:'flat',front:-1}
}
const below=new Set(['K259','K264'])
// Yamok has its hall in the building beside the tracks, and Yeonsu is too
// short for the shared plan.
const walked=new Set(['K250','K267'])
export const suinHall=(c:Course,st:Platform)=>c.line.code==='Kd'&&(st.stop.code in over||below.has(st.stop.code))
/** Height of the slab which carries the overhead line inside these halls. */
export const suinSlab=(c:Course,st:Platform,d:number)=>
  c.line.code==='Kd'&&Math.abs(d-st.d)<(over[st.stop.code]?.half??-1)+.3?walked.has(st.stop.code)?6.44:6.52:0

export function suinHalls(b:Batch,st:Platform,labels:Labels,a:number,z:number,f:number,lo:number,hi:number,aprons:readonly Apron[]){
  const code=st.stop.code
  if(code==='K259')return darwol(b,st,labels,a,z,f,lo,hi)
  if(code==='K264')return namdong(b,st,labels,lo,hi)
  const plan=over[code],{half,top,wall,glass,trim}=plan,dir=b.course.dir
  // Footprints are recorded towards Incheon. Swap the sides on the way back.
  const l=lo-(dir>0?plan.near:plan.far),r=hi+(dir>0?plan.far:plan.near)
  const mid=(l+r)/2,span=r-l,d=st.d,floor=7.54
  const hall=walked.has(code)?buildingHall(b,st,aprons,lo,hi,half):undefined
  if(hall)deckSlab(b,st,hall,-half,half,l,r,0x9d9b94)
  else b.box('cement',d,mid,7.04,span,1,2*half,0x9d9b94)
  for(let u=-half+1.6;u<half;u+=4.4){
    // The beams stop at the openings of the stairs.
    let from=l
    for(const [p,q] of [...hall&&d+u>hall.well[0]-.3&&d+u<hall.well[1]+.3?hallHoles(hall):[],[r,r]]){
      if(p-from>.01)b.box('paint',d+u,(from+p)/2,6.43,p-from,.22,.34,0x8d8f8c)
      from=q
    }
  }
  const sill=code==='K267'?10.2:8.65,head=code==='K267'?11.5:10.7
  const side=(x:number,s:number)=>{
    b.box('base',d,x,(floor-1+sill)/2,.3,sill-floor+1,2*half,wall)
    b.box('glass',d,x,(sill+head)/2,.12,head-sill,2*half,glass)
    b.box('base',d,x,(head+top)/2,.3,top-head,2*half,wall)
    b.box('paint',d,x+s*.02,6.72,.34,.42,2*half+.1,trim)
    const n=Math.round(2*half/1.6)
    for(let i=0;i<=n;i++)b.box('steel',d-half+2*half*i/n,x+s*.09,(sill+head)/2,.12,head-sill,.07,0xd5d8d6)
    for(let y=floor+.4;y<top-.2;y+=1.05)if(y<sill||y>head)b.box('steel',d,x+s*.152,y,.006,.02,2*half,0xa9adae)
  }
  const end=(o:number)=>{
    const q=d+o*half
    b.box('base',q,mid,(floor-1+sill)/2,span,sill-floor+1,.3,wall)
    b.box('glass',q,mid,(sill+head)/2,span,head-sill,.12,glass)
    b.box('base',q,mid,(head+top)/2,span,top-head,.3,wall)
    b.box('paint',q+o*.02,mid,6.72,span+.1,.42,.34,trim)
    const n=Math.round(span/1.6)
    for(let i=0;i<=n;i++)b.box('steel',q+o*.09,l+span*i/n,(sill+head)/2,.07,head-sill,.12,0xd5d8d6)
    b.box('steel',q+o*.09,mid,(sill+head)/2,span,.07,.12,0xd5d8d6)
    for(let y=floor+.4;y<top-.2;y+=1.05)if(y<sill||y>head)b.box('steel',q+o*.152,mid,y,span,.02,.006,0xa9adae)
  }
  side(l,-1);side(r,1);end(-1);end(1)
  if(plan.roof==='curve')curve(b,d,l,r,half,top,trim,wall)
  else{
    b.box('base',d,mid,top+.1,span+.5,.24,2*half+.5,0xb9bcba)
    if(plan.roof==='glass'){
      // Set-back glass storey and the tower at one corner.
      b.box('glass',d,mid,top+1.9,span-3,3.4,2*half-3,0x4f9384)
      const n=Math.round((span-3)/1.7)
      for(const o of [-1,1])for(let i=0;i<=n;i++)b.box('steel',d+o*(half-1.44),l+1.5+(span-3)*i/n,top+1.9,.07,3.4,.1,0xaec4bd)
      for(const y of [1,2.2])b.box('steel',d,mid,top+y,span-2.9,.06,2*half-2.9,0xaec4bd)
      b.box('base',d,mid,top+3.68,span-2.6,.2,2*half-2.6,0xc3c6c4)
    }
  }
  // Columns stand behind the platforms, clear of every running track.
  for(const u of [-half+1.2,half-1.2])for(const [p,s] of [[lo,-1],[hi,1]] as [number,number][]){
    const x=p+s*.62,foot=railFoot(b.course,d+u,x,-3,.8,.8)
    b.box('cement',d+u,x,(foot+6.54)/2,.7,6.54-foot,.7,0xc9c8c1)
  }
  if(code==='K249')return yamok(b,st,labels,l,r,hi,lo)
  for(const s of [-1,1]){
    const x=s<0?l:r,inner=s<0?lo-1.6:hi+1.6,width=Math.abs(x-inner)
    if(width<4)continue
    const main=s===plan.front*dir,foot=railFoot(b.course,d,x,-6,2,2*half)
    // Open ground floor with a glazed entrance set behind the columns.
    b.box('base',d,(x+inner)/2-s*1.8,(foot+6.54)/2,Math.max(1,width-4.2),6.54-foot,2*half-2,wall)
    const face=(x+inner)/2-s*1.8+s*Math.max(1,width-4.2)/2
    const door=street(b,d,face+s*2)-.3
    b.box('glass',d,face+s*.05,door+2.2,.1,3.4,Math.min(24,2*half-6),0x4c7470)
    for(let u=-Math.min(11,half-4);u<=half-4&&u<=11;u+=2.2)b.box('steel',d+u,face+s*.12,door+2.2,.08,3.4,.08,0xd4d7d5)
    for(let u=-half+1.5;u<=half-1.4;u+=(2*half-3)/Math.round(half/3.4))b.pole('base',d+u,x-s*.7,(foot+6.54)/2,.4,6.54-foot,0xd6d5d2)
    if(!main)continue
    gateBoard(b,labels.entrance,d,x+s*.2,6.72,7.4,s)
    if(code==='K250'){
      letters(b,labels.exterior,d-dir*s*6,x+s*.2,11.4,1.15,s)
      escalators(b,labels.entrance,d+dir*s*(half-5),x,s)
      pave(b,d-half-3,d+half+3,x,x+s*12,'brick')
    }else if(code==='K266'){
      // The name stands on a mesh frame above the glass storey.
      const y=top+5.1,at=x-s*1.6
      for(let k=0;k<=12;k++)b.box('steel',d-4.2+k*.7,at,y,.05,2.7,.05,0x9ea3a4)
      for(let k=0;k<=8;k++)b.box('steel',d,at,y-1.35+k*.34,.05,.04,8.4,0x9ea3a4)
      letters(b,labels.exterior,d,at+s*.06,y,1.35,s)
      flags(b,d+dir*s*7,x+s*6)
      pave(b,d-half-4,d+half+4,x,x+s*20,'brick')
    }else{
      letters(b,labels.exterior,d+dir*s*half*.42,x+s*.2,13.9,2.1,s)
      // A few pink panels break up the white cladding.
      for(const [u,y,l] of [[-.72,14.6,1.9],[-.3,9.4,2.1],[-.05,8.3,1.7],[.1,14.9,1.8],[.72,9.2,2]] as const)
        b.box('paint',d+dir*s*u*half,x+s*.156,y,.012,1,l,0xcfa3b4)
      flags(b,d-dir*s*4,x+s*7)
      pylon(b,labels.pylon,d+dir*s*(half+3),x+s*15)
      pave(b,d-half-4,d+half+4,x-s*3,x+s*22,'slab')
    }
    if(code==='K267'||code==='K266')tower(b,d-dir*s*(half-3),x+s*(code==='K267'?2.1:-1.9),foot,top,code==='K267')
  }
}

// Arch along the railway, turned down at both ends.
function curve(b:Batch,d:number,l:number,r:number,half:number,top:number,edge:number,wall:number){
  const n=10,u=(i:number)=>(half+.8)*(2*i/n-1),y=(i:number)=>top+.15+1.7*(1-(2*i/n-1)**2)
  for(let i=0;i<n;i++){
    const p=(j:number,x:number,h=0)=>b.coord(d+u(j),x,y(j)+h)
    b.quad('steel',p(i,l-.6),p(i+1,l-.6),p(i+1,r+.6),p(i,r+.6),0xb7bbb9)
    b.quad('steel',p(i,r+.6),p(i+1,r+.6),p(i+1,l-.6),p(i,l-.6),0xb7bbb9)
    for(const x of [l,r]){
      const at=(j:number,h:number)=>b.coord(d+Math.max(-half,Math.min(half,u(j))),x,h)
      b.quad('base',at(i,top-.1),at(i+1,top-.1),at(i+1,y(i+1)),at(i,y(i)),wall)
      b.quad('base',at(i,y(i)),at(i+1,y(i+1)),at(i+1,top-.1),at(i,top-.1),wall)
      const s=x===l?-1:1
      const q=(j:number,h:number)=>b.coord(d+u(j),x+s*.62,y(j)+h)
      b.quad('paint',q(i,-.3),q(i+1,-.3),q(i+1,.35),q(i,.35),edge)
      b.quad('paint',q(i,.35),q(i+1,.35),q(i+1,-.3),q(i,-.3),edge)
    }
  }
  for(const o of [-1,1])b.box('paint',d+o*(half+.8),(l+r)/2,top+.18,r-l+1.2,.65,.1,edge)
}

// Glazed lift at Songdo and the panelled tower at Yeonsu.
function tower(b:Batch,d:number,x:number,foot:number,top:number,glazed:boolean){
  const h=top+(glazed?1.2:7),w=glazed?3.4:3.8
  b.box(glazed?'glass':'base',d,x,(foot+h)/2,w,h-foot,w,glazed?0x7fc2bb:0xd9dad8)
  for(const o of [-1,1])for(const k of [-1,1])b.box('steel',d+o*w/2,x+k*w/2,(foot+h)/2,.18,h-foot,.18,0xb9c4c2)
  if(glazed)for(let y=foot+2.5;y<h;y+=2.5)b.box('steel',d,x,y,w+.1,.12,w+.1,0xb9c4c2)
  else b.box('paint',d,x,h-2.2,w+.02,.5,w+.02,0xc77f70)
  b.box('base',d,x,h+.12,w+.4,.24,w+.4,0xcfd2d0)
  for(let i=0;i<4;i++)b.pole('base',d,x,h+.6+i*.85,1.15-i*.2,.7,i%2?0xd4d6d4:glazed?0xc3c6c8:0xb75e4c)
  b.pole('steel',d,x,h+5,.07,3,0x8f9698)
}

// Escalators of exit 1 at Sari under an ochre portal on green legs.
function escalators(b:Batch,board:string|undefined,d:number,x:number,s:number){
  const out=x+s*11,y=street(b,d,out),top=7.54,ochre=0xc98f45,green=0x2f8070
  const rise=top-y,p=(u:number,q:number,h:number)=>b.coord(d+u,q,h),half=3.3
  // Two moving stairs and a fixed one climb to the hall above the tracks.
  const steps=24
  for(let i=0;i<steps;i++){
    const t=(i+.5)/steps,q=out-s*(1.6+t*9.2),h=y+rise*t*.62
    for(const [u,w,c] of [[-2,1.05,0x3b3f41],[-.55,1.05,0x3b3f41],[1.65,2.5,0xb4b2aa]] as const)
      b.box('base',d+u,q,h/2+y/2-.1,9.2/steps+.02,h-y+.2,w,c)
  }
  for(const u of [-2.7,-1.28,.18,.3,2.95]){
    const a=p(u,out-s*1.2,y+.95),c=p(u,out-s*10.8,y+rise*.62+.95)
    b.rod('steel',a,c,.045,u<.2?0x202324:0xb9bdbd)
  }
  for(const o of [-1,1]){
    b.box('glass',d+o*half,x+s*5.6,y+2.7,10.8,5.2,.08,0x7fb5a6)
    for(const q of [.4,4,7.6])b.box('paint',d+o*half,x+s*q,y+2.7,.24,5.4,.24,green)
    b.rod('paint',p(o*half,out-s*.4,y),p(o*(half-.9),out-s*.4,y+4.9),.17,green)
  }
  b.box('glass',d,x+s*5.4,y+5.35,10,.08,2*half,0x8fc4b5)
  b.box('paint',d,out-s*.7,y+5.5,1.9,1.35,2*half+1.7,ochre)
  gateBoard(b,board,d,out+s*.3,y+5.55,5.8,s)
}

// Yamok. A yellow roof edge climbs across the street front. Pale walls and
// blue glass lie below it, with an orange block and the lift shaft behind.
function yamok(b:Batch,st:Platform,labels:Labels,l:number,r:number,hi:number,lo:number){
  const dir=b.course.dir,s=dir,near=s>0?r:l,width=15.4,half=32,top=13.6
  const at=(q:number)=>near+s*q,d=(u:number)=>st.d+dir*u
  const foot=railFoot(b.course,st.d,at(width/2),-3,width,2*half),ground=street(b,st.d,at(width))
  if(Math.abs(hi-lo)<1)return
  const x=at(width),pale=0xd9d7cf,orange=0xd9793f,blue=0x1b4a9c,mullion=0xb9c6d6,yellow=0xd8bd3c
  const path:[number,number][]=[[-28,1],[-22,3.9],[-15,6.9],[-7,9.6],[2,11.8],[11,13.5],[20,14.8],[28,15.6],[33.4,15.8]]
  const level=(list:[number,number][],u:number)=>{
    const i=Math.max(1,list.findIndex(q=>q[0]>=u)),[a,y]=list[i<0?list.length-1:i-1],[c,h]=list[i]
    return y+(h-y)*Math.max(0,Math.min(1,(u-a)/(c-a)))
  }
  const eave=(u:number)=>ground+level(path,Math.min(33.3,Math.max(-28,u)))
  const roof=(u:number)=>Math.max(top-(u>0?u*.14:0),u>-10?eave(u)+.8:0)
  const wave:[number,number][]=[[2,10.6],[9,9.4],[16,7.4],[23,4.6],[28,2.2],[33,.6]]
  const sill=(u:number)=>ground+level(wave,Math.min(32,Math.max(2,u)))
  // Panel between two curves on the plane q, facing the street.
  const panel=(key:string,u:number,v:number,low:(u:number)=>number,high:(u:number)=>number,q:number,color:number)=>{
    const n=Math.ceil((v-u)/3)
    for(let i=0;i<n;i++){
      const a=u+(v-u)*i/n,c=u+(v-u)*(i+1)/n
      b.quad(key,b.coord(d(a),q,low(a)),b.coord(d(c),q,low(c)),b.coord(d(c),q,Math.max(low(c),high(c))),b.coord(d(a),q,Math.max(low(a),high(a))),color,1.6)
    }
  }
  const base=()=>foot
  // Core behind the street face, stepped down under the sloping roof.
  b.box('base',d(-13.5),at(width/2-.3),(foot+top-.2)/2,width-.7,top-.2-foot,31,pale)
  b.box('base',d(16.8),at(width/2-1.3),(foot+9)/2,width-2.7,9-foot,29.6,blue)
  panel('base',-29,2,base,u=>Math.min(eave(u),roof(u)),x,pale)
  panel('base',2,32,base,sill,x,pale)
  panel('base',2,32,sill,eave,x-s*.1,blue)
  panel('glass',2,32,sill,eave,x,0x2f66c0)
  panel('base',-29,-17,eave,()=>top,x,orange)
  panel('base',-17,-6,eave,()=>top-.3,x-s*.1,blue)
  panel('glass',-17,-6,eave,()=>top-.3,x,0x2f66c0)
  panel('base',-1.6,14,eave,roof,x-s*2.4,orange)
  panel('base',2,32,()=>9,roof,at(.1),pale)
  // Joints of the cladding and the staggered window grid.
  for(let y=ground+1.4;y<top;y+=1.4)for(const [u,v] of [[-29,-6.2],[-1.4,31]]){
    // Each course ends where the yellow edge or the glass begins.
    let e=v
    if(u>-2)for(let q=2;q<31;q++)if(sill(q)<y){e=q;break}
    let a=u
    if(u<-2)for(let q=-29;q<v&&eave(q)<y;q++)a=q
    if(u>-2&&eave(u)<y)continue
    if(e-a>1)b.box('steel',d((a+e)/2),x+s*.004,y,.01,.025,e-a,0xb0aea6)
  }
  for(let u=2.4;u<32;u+=1.35){
    const y=sill(u),h=eave(u)
    b.box('steel',d(u),x+s*.03,(y+h)/2,.1,h-y,.07,mullion)
    for(let q=Math.ceil((y-ground)/2.3)*2.3+(Math.round(u/1.35)%3)*.75+ground;q<h-.3;q+=2.3)
      b.box('steel',d(u+.67),x+s*.03,q,.08,.06,1.35,mullion)
  }
  for(let u=-17;u<=-6;u+=1.1){
    const y=eave(u);if(y<top-.6)b.box('steel',d(u),x+s*.03,(y+top-.3)/2,.1,top-.3-y,.07,mullion)
  }
  // Roof, with a flat part over the hall and a slope behind the edge.
  for(let u=-29;u<32;u+=u<-2?27:4){
    const v=Math.min(32,u<-2?-2:u+4)
    b.quad('base',b.coord(d(u),at(0),roof(u)+.1),b.coord(d(v),at(0),roof(v)+.1),b.coord(d(v),x,roof(v)+.1),b.coord(d(u),x,roof(u)+.1),0xb8bab6,1.6)
  }
  for(let i=1;i<path.length;i++){
    const u=path[i-1][0],v=path[i][0],out=x+s*2.2,p=(t:number,q:number,k:number)=>b.coord(d(t),q,eave(t)+k)
    b.quad('paint',p(u,out,0),p(v,out,0),p(v,out,.9),p(u,out,.9),yellow)
    b.quad('paint',p(u,out,.9),p(v,out,.9),p(v,x-s*.4,.9),p(u,x-s*.4,.9),0xcdb23c)
    b.quad('paint',p(u,out-s*.5,.12),p(v,out-s*.5,.12),p(v,x,.12),p(u,x,.12),0xb39a35)
  }
  for(let u=-26;u<33;u+=1.6)b.box('paint',d(u),x+s*1,eave(u)-.1,2,.45,.16,yellow)
  // End wall towards Eocheon or Sari: glass between white posts.
  const end=eave(32)-.1
  b.box('glass',d(32),at(width/2),(ground+end)/2,width,end-ground,.1,0x2f66c0)
  for(let i=0;i<=8;i++)b.box('steel',d(32.06),at(width*i/8),(ground+end)/2,i%8?.08:.5,end-ground,.14,i%8?mullion:0xe4e4df)
  for(let y=ground+2.2;y<end;y+=2.2)b.box('steel',d(32.06),at(width/2),y,width,.07,.12,mullion)
  if(labels.exterior)b.face(labels.exterior,d(32.16),at(width-5),end-2.2,8.6*1.25,1.72*1.25,dir>0?PI:0)
  // Lift shaft crossing the yellow edge.
  b.box('base',d(-3.8),x+s*.5,(foot+top+2)/2,2.6,top+2-foot,3.7,blue)
  b.box('glass',d(-3.8),x+s*.55,(foot+top+2)/2,2.7,top+2-foot,3.9,0x2f66c0)
  for(const o of [-1,1])b.box('base',d(-3.8+o*2),x+s*1.2,(foot+top+2.2)/2,1.5,top+2.2-foot,.3,0xe1e1dc)
  for(let y=ground+2.2;y<top+2;y+=2.2)b.box('steel',d(-3.8),x+s*1.92,y,.07,.09,3.8,0xd7dde2)
  b.box('base',d(-3.8),x+s*.5,top+2.3,3.4,.3,4.7,0xd9dad6)
  // Open white frame at the far end.
  for(const q of [0,width-.4])for(const u of [-33.4,-29.4])b.box('base',d(u),at(q),(foot+top-1)/2,.6,top-1-foot,.6,0xe1e1dc)
  for(const y of [ground+4.8,ground+9.4,top-.9])b.box('base',d(-31.4),at(width/2),y,width,.5,4.6,0xe1e1dc)
  // Covered pavement along the road, with the entrance at the far end.
  b.box('base',st.d,x+s*4.3,ground+3.1,2.6,.14,2*half+4,0x54575a)
  for(let u=-half;u<=half;u+=4.6)b.pole('steel',d(u),x+s*5.2,ground+1.55,.06,3.1,0x54575a)
  b.box('glass',d(26),x+s*.08,ground+1.7,.12,3,8,0x36567e)
  gateBoard(b,labels.entrance,d(26),x+s*.24,ground+3.6,5.6,s)
  letters(b,labels.exterior,d(-23.4),x+s*.12,top-2.2,1.6,s)
  pave(b,st.d-half-4,st.d+half+4,x,x+s*6.4,'slab')
}

// Darwol. A window strip runs between an orange band and a pale fascia over
// the retaining wall. 553259151: the ticket hall stands below, on one side.
function darwol(b:Batch,st:Platform,labels:Labels,a:number,z:number,f:number,lo:number,hi:number){
  const dir=b.course.dir,clay=0xbd6a3c,pale=0xc7b48f,frame=0xe1e2de
  const sill=f+.95,head=f+2.95,top=5.45
  for(const s of [-1,1]){
    const x=s<0?lo:hi,q=x-s*.14
    b.sweep('cement',a,z,[[x+s*.05,-7],[x+s*.05,-.9]],0xb7b2a8,2.4)
    b.sweep('base',a,z,[[x+s*.1,-.9],[x+s*.1,sill],[q,sill],[q,f]],clay,1.6)
    b.sweep('base',a,z,[[q-s*.01,f],[q-s*.01,sill]],0xdedfda,1.6)
    b.sweep('glass',a,z,[[x,sill],[x,head]],0xa9c4cb)
    b.sweep('base',a,z,[[x+s*.12,head],[x+s*.12,top],[x-s*.5,top]],pale,1.6)
    b.sweep('base',a,z,[[q,4.7],[q,head]],0xdedfda,1.6)
    for(const y of [sill,(sill+head)/2+.35,head-.07])b.sweep('paint',a,z,[[q-s*.02,y],[q-s*.02,y+.07],[x+s*.12,y+.07]],frame)
    const n=Math.round((z-a)/1.5)
    for(let i=0;i<=n;i++)b.box('paint',a+(z-a)*i/n,x,(sill+head)/2,i%4?.16:.34,head-sill,i%4?.08:.2,frame)
    for(let i=0;i<=n;i+=2)b.box('steel',a+(z-a)*i/n,x+s*.104,(sill-.9)/2,.008,sill+.9,.02,0x8f4f2e)
  }
  const s=dir,near=(s>0?hi:lo)+s*.3,half=26,width=27
  const foot=railFoot(b.course,st.d,near+s*width/2,-6,width,2*half),h=foot+7.4,d=(u:number)=>st.d+dir*u
  if(foot>-3)return
  const x=near+s*width,ground=street(b,st.d,x)
  // Straight sides and back with a bowed street front. The clay wall rises
  // above a white eave, and tall windows stand between clay piers below.
  const bow=(u:number)=>width-4.6+4.6*Math.sqrt(Math.max(0,1-(u/(half+7))**2))
  const n=14,cut=(i:number)=>-half+2*half*i/n,at=(u:number,out=0)=>near+s*(bow(u)+out)
  for(let i=0;i<n;i++){
    const u=cut(i),v=cut(i+1),a=(q:number,y:number,out=0)=>b.coord(d(q),at(q,out),y)
    const wide=(k:string,low:number,high:number,out:number,c:number)=>b.quad(k,a(u,low,out),a(v,low,out),a(v,high,out),a(u,high,out),c,1.6)
    const glazed=u>=-half+4&&v<=half-7
    wide('base',ground+4,h,0,clay)
    if(!glazed)wide('base',foot,ground+4,0,clay)
    else{
      wide('base',foot,ground+4,-1.6,0x4a4d4b)
      wide('glass',ground,ground+4,-.5,0x7e8f8d)
      for(let k=0;k<4;k++)b.box('steel',d(u+(v-u)*k/4),at(u+(v-u)*k/4,-.42),ground+2,.1,4,.07,0xcfd3d2)
      for(const y of [1.1,2.4,3.4])b.rod('steel',a(u,ground+y,-.42),a(v,ground+y,-.42),.03,0xcfd3d2)
      b.box('base',d(u),at(u,-.35),ground+2,1.1,4.1,.75,clay)
    }
    for(let y=ground+4.9;y<h;y+=1.1)b.rod('steel',a(u,y,.006),a(v,y,.006),.012,0x8f4f2e)
    b.box('steel',d(u),at(u,.006),(ground+4+h)/2,.014,h-ground-4,.025,0x8f4f2e)
    // White eave, widest at the middle of the front.
    const reach=(q:number)=>.6+2.4*Math.cos(q/half*PI/2)
    const e=(q:number,y:number,k=0)=>b.coord(d(q),at(q,k||reach(q)),y)
    b.quad('base',e(u,ground+4.5),e(v,ground+4.5),a(v,ground+4.5),a(u,ground+4.5),0xe2ded2)
    b.quad('base',e(u,ground+4.1),e(v,ground+4.1),a(v,ground+4.1),a(u,ground+4.1),0xd2cec3)
    b.quad('base',e(u,ground+4.1),e(v,ground+4.1),e(v,ground+4.5),e(u,ground+4.5),0xe8e4d9)
    b.quad('base',b.coord(d(u),near,h),b.coord(d(v),near,h),a(v,h),a(u,h),0x9a9a94,1.6)
    b.quad('paint',a(u,h,.04),a(v,h,.04),a(v,h+.3,.04),a(u,h+.3,.04),0xa85c34)
  }
  for(const o of [-1,1]){
    const q=o*half,w=bow(q)
    b.box('base',d(q),near+s*w/2,(foot+h+.3)/2,w,h+.3-foot,.3,clay)
    for(let y=ground+1.1;y<h;y+=1.1)b.box('steel',d(q+o*.155),near+s*w/2,y,w,.025,.01,0x8f4f2e)
  }
  // Door in the end wall below the station board.
  const e=half+.2,w=bow(half)
  b.box('glass',d(e),near+s*(w-4),ground+1.35,1.9,2.6,.12,0x7e8f8d)
  b.box('paint',d(e+.4),near+s*(w-4),ground+2.85,2.9,.2,1,0xb8623a)
  if(labels.entrance)b.face(labels.entrance,d(e+.02),near+s*(w-4),ground+3.6,4.8,.6,dir>0?PI:0)
  pylon(b,labels.pylon,d(half-3),at(half-3,4.6),7.4)
  pave(b,st.d-half-2,st.d+half+2,near+s*(width-3),near+s*(width+7),'slab')
}

// Namdong Induspark. Frosted glass carries the name above both entrances,
// held by five triangular lattice masts.
function namdong(b:Batch,st:Platform,labels:Labels,lo:number,hi:number){
  const half=27,wall=0xdcd8cd,d=st.d
  for(const s of [-1,1]){
    const p=s<0?lo:hi,x=p+s*.9,foot=railFoot(b.course,d,x,-6,2,2*half)
    if(foot>-3)continue
    b.box('base',d,x-s*.35,(-3+.2)/2,.7,3.2,2*half,wall)
    for(let y=-2.4;y<.2;y+=.8)b.box('steel',d,x+s*.004,y,.01,.025,2*half,0xb1ada3)
    b.box('glass',d,x+s*.25,3.5,.08,6.4,2*half-1,0xb9d5cc)
    b.box('glass',d,x+s*.24,1.2,.1,1.8,2*half-1,0x8fb9ac)
    for(let y=.4;y<6.8;y+=.8)b.box('steel',d,x+s*.33,y,.06,.05,2*half-1,0xdfe5e2)
    for(let i=0;i<=26;i++)b.box('steel',d-half+.5+i*(2*half-1)/26,x+s*.33,3.5,.06,6.4,.05,0xdfe5e2)
    for(let i=0;i<5;i++)mast(b,d-half+3+i*(2*half-6)/4,x+s*.42,s)
    // Recessed doors under a yellow canopy.
    b.box('glass',d,x-s*2.6,(foot-3)/2,.12,-3-foot,30,0x4d6865)
    for(let i=0;i<=12;i++)b.box('steel',d-15+i*2.5,x-s*2.5,(foot-3)/2,.1,-3-foot,.08,0xcfd3d1)
    for(let i=0;i<=6;i++)b.box('base',d-24+i*8,x-s*.6,(foot-3)/2,1.3,-3-foot,1.4,wall)
    b.box('paint',d,x+s*.9,-2.75,1.9,.5,31,0xd9ab3b)
    gateBoard(b,labels.entrance,d-b.course.dir*s*5,x+s*1.92,-2.72,7.2,s)
    letters(b,labels.exterior,d-b.course.dir*s*(half-9),x+s*.42,4.6,1.7,s)
    pave(b,d-half,d+half,x-s*2.4,x+s*18,'brick')
  }
}

function mast(b:Batch,d:number,x:number,s:number){
  const y=-.4,h=6.2,tip=b.coord(d,x+s*.5,9.4),white=0xeceeec
  const foot:[number,number][]=[[-.55,.05],[.55,.05],[0,1.05]]
  const p=(i:number,k:number)=>b.coord(d+foot[i%3][0],x+s*foot[i%3][1],y+k)
  for(let i=0;i<3;i++){
    b.rod('paint',p(i,0),p(i,h),.055,white)
    b.rod('paint',p(i,h),tip,.045,white)
    for(let k=0;k<4;k++){
      const u=h*k/4,v=h*(k+1)/4
      b.rod('paint',p(i,v),p(i+1,v),.03,white)
      b.rod('paint',p(k%2?i:i+1,u),p(k%2?i+1:i,v),.03,white)
    }
  }
}
