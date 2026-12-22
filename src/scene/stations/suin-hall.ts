import {Batch,HALF} from '../geometry.ts'
import {railFoot} from '../rail-ground.ts'
import type {signs} from '../signs.ts'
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
  K267:{half:33,near:34,far:3,top:15,wall:0xe4e4e6,glass:0x5aa39a,trim:0xb898a4,roof:'flat',front:-1}
}
const street=new Set(['K259','K264'])
export const suinHall=(c:Course,st:Platform)=>c.line.code==='Kd'&&(st.stop.code in over||street.has(st.stop.code))
/** Height of the slab which carries the overhead line inside these halls. */
export const suinSlab=(c:Course,st:Platform,d:number)=>
  c.line.code==='Kd'&&Math.abs(d-st.d)<(over[st.stop.code]?.half??-1)+.3?6.52:0

export function suinHalls(b:Batch,st:Platform,labels:Labels,a:number,z:number,f:number,lo:number,hi:number){
  const code=st.stop.code
  if(code==='K259')return darwol(b,st,labels,a,z,f,lo,hi)
  if(code==='K264')return namdong(b,st,labels,lo,hi)
  const plan=over[code],{half,top,wall,glass,trim}=plan,dir=b.course.dir
  // Footprints are recorded towards Incheon. Swap the sides on the way back.
  const l=lo-(dir>0?plan.near:plan.far),r=hi+(dir>0?plan.far:plan.near)
  const mid=(l+r)/2,span=r-l,d=st.d,floor=7.54
  b.box('cement',d,mid,7.04,span,1,2*half,0x9d9b94)
  for(let u=-half+1.6;u<half;u+=4.4)b.box('paint',d+u,mid,6.43,span,.22,.34,0x8d8f8c)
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
    b.box('glass',d,face+s*.05,foot+2.2,.1,3.4,Math.min(24,2*half-6),0x4c7470)
    for(let u=-Math.min(11,half-4);u<=half-4&&u<=11;u+=2.2)b.box('steel',d+u,face+s*.12,foot+2.2,.08,3.4,.08,0xd4d7d5)
    for(let u=-half+1.5;u<=half-1.4;u+=(2*half-3)/Math.round(half/3.4))b.pole('base',d+u,x-s*.7,(foot+6.54)/2,.4,6.54-foot,0xd6d5d2)
    if(labels.exterior&&main)b.face(labels.exterior,d+dir*s*half*.3,x+s*.2,(head+top)/2,Math.min(11,half*1.1),Math.min(2.2,half*.22),s*HALF)
    if(!main)continue
    b.box('paint',d,x+s*.2,6.72,.12,.62,7,0x2257a5)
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

// Yamok. Orange panels and tall blue glass face the street, crossed by the
// yellow edge of the escalator roof.
function yamok(b:Batch,st:Platform,labels:Labels,l:number,r:number,hi:number,lo:number){
  const dir=b.course.dir,s=dir,near=s>0?r:l,width=15.4,half=32,top=13.6
  const at=(q:number)=>near+s*q,d=(u:number)=>st.d+dir*u
  const foot=railFoot(b.course,st.d,at(width/2),-3,width,2*half)
  if(Math.abs(hi-lo)<1)return
  b.box('base',st.d,at(width/2),(foot+6)/2,width,6-foot,2*half,0xdcd8cd)
  b.box('base',d(-17),at(width/2),9.8,width,7.6,30,0xdcd8cd)
  b.box('glass',d(8),at(width/2),9.4,width-.3,6.8,20,0x2c5fae)
  b.box('base',d(25),at(width/2-1.5),8.6,width-3,5.2,14,0xd9793f)
  b.box('base',st.d,at(width/2),top+.1,width+.3,.24,2*half,0xb8bab6)
  const x=at(width)
  // Orange cladding stands forward from the pale base.
  b.box('base',d(-16),x+s*.12,8.7,.24,9.6,26,0xd9793f)
  for(let i=0;i<=17;i++)b.box('steel',d(-29+i*26/17),x+s*.245,8.7,.01,9.6,.02,0xb8602d)
  for(let i=0;i<=11;i++)b.box('steel',d(-2+i*20/11),x+s*.02,9.4,.16,6.8,.07,0xbfcbd8)
  for(const y of [7.6,9.6,11.6])b.box('steel',d(8),x+s*.02,y,.16,.07,20,0xbfcbd8)
  b.box('glass',d(-19),x+s*.26,9.6,.06,1.1,11,0x2c5fae)
  // Rising roof edge, straight at first and level over the entrance.
  const path:[number,number][]=[[-27,1.8],[-14,4.6],[-2,7.1],[10,8.9],[20,9.8],[31,9.7]]
  for(let i=1;i<path.length;i++){
    const [u,y]=path[i-1],[v,h]=path[i],out=x+s*1.5
    const p=(t:number,k:number,q=out)=>b.coord(d(t),q,k)
    b.quad('paint',p(u,y),p(v,h),p(v,h+.75),p(u,y+.75),0xd8bd3c)
    b.quad('paint',p(u,y+.75),p(v,h+.75),p(v,h),p(u,y),0xd8bd3c)
    b.quad('base',p(u,y+.75),p(v,h+.75),p(v,h+.75,x),p(u,y+.75,x),0xc9b049)
    b.quad('base',p(u,y+.75,x),p(v,h+.75,x),p(v,h+.75),p(u,y+.75),0xc9b049)
  }
  b.box('glass',d(12.6),x+s*.9,(foot+13.9)/2,1.8,13.9-foot,3.2,0x2f66b4)
  for(const o of [-1,1])b.box('base',d(12.6+o*1.7),x+s*.9,(foot+14.2)/2,1.9,14.2-foot,.24,0xd4d3cc)
  // Street arcade and the entrance at the far end.
  b.box('base',st.d,x+s*2.2,foot+3.3,3.4,.16,2*half,0x54575a)
  for(let u=-half+2;u<half;u+=6)b.pole('steel',d(u),x+s*3.6,foot+1.65,.07,3.3,0x54575a)
  b.box('glass',d(24),x+s*.05,foot+1.9,.12,3.2,9,0x36567e)
  b.box('paint',d(24),x+s*.2,foot+3.9,.14,.7,7,0x2257a5)
  if(labels.exterior)b.face(labels.exterior,d(-18),x+s*.3,11.9,9.6,1.92,s*HALF)
}

// Darwol. A window strip runs between an orange band and a pale fascia over
// the retaining wall. 553259151: the ticket hall stands below, on one side.
function darwol(b:Batch,st:Platform,labels:Labels,a:number,z:number,f:number,lo:number,hi:number){
  const dir=b.course.dir,clay=0xbd6a3c,pale=0xc7b48f,frame=0xe1e2de
  const sill=f+.95,head=f+2.95,top=5.45
  for(const s of [-1,1]){
    const x=s<0?lo:hi,q=x-s*.14
    b.sweep('cement',a,z,[[x,-7],[x,-.9]],0xb7b2a8,2.4)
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
  const foot=railFoot(b.course,st.d,near+s*width/2,-6,width,2*half),h=foot+6.4,d=(u:number)=>st.d+dir*u
  if(foot>-3)return
  const mid=near+s*width/2,x=near+s*width
  b.box('base',st.d,mid,(foot+h)/2,width,h-foot,2*half,clay)
  b.box('base',st.d,mid,h+.08,width+.2,.2,2*half+.2,0x9a9a94)
  for(let i=0;i<=26;i++)b.box('steel',d(-half+i*2),x+s*.004,(foot+h)/2,.01,h-foot,.025,0x8f4f2e)
  for(let y=foot+1.2;y<h;y+=1.2)b.box('steel',st.d,x+s*.004,y,.01,.025,2*half,0x8f4f2e)
  // Bowed glass front behind clay piers, with a white eave.
  for(let i=0;i<8;i++){
    const u=-20+i*4.4,out=2.6*Math.sin(Math.PI*(i+.5)/8)
    b.box('glass',d(u+2.2),x+s*(out+.1),foot+1.9,.2,3.8,4.1,0x7e8f8d)
    for(const k of [-1.3,0,1.3])b.box('steel',d(u+2.2+k),x+s*(out+.22),foot+1.9,.08,3.8,.07,0xcfd3d2)
    b.box('base',d(u),x+s*(out*.5+.3),foot+1.95,out+1,3.9,.7,clay)
    b.box('base',d(u+2.2),x+s*(out*.5+.9),foot+4.05,out+2.6,.34,4.42,0xe2ded2)
  }
  if(labels.exterior)b.face(labels.exterior,d(-2),x+s*.1,foot+5.35,7,1.4,s*HALF)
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
    b.box('paint',d,x+s*1.9,-2.75,.1,.56,12,0x2257a5)
    if(labels.exterior)b.face(labels.exterior,d+s*(half-9),x+s*.38,4.7,12,2.4,s*HALF)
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
