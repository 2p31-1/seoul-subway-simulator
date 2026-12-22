import {Vector3} from 'three'
import type {Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import type {signs} from '../signs.ts'
import {vergeLand} from '../verge.ts'
import {crossSection} from '../wayside.ts'

// Station buildings that stand beside the tracks. Centres and sizes follow the
// OpenStreetMap footprints in seoul-buildings.bin, which these models replace.
// Storeys, roofs and colours follow the photographs in
// docs/seoul-station-survey.md. Heights are read off doors. Gangchon has no
// footprint, and stands by estimate where its forecourt is level.
type Labels=ReturnType<typeof signs>
type House={x:number,z:number,draw:(s:Site,labels:Labels)=>void}
const gyeongchun:Record<string,House>={
  P131:{x:35468,z:-13099,draw:daeseongri},
  P134:{x:47123,z:-27553,draw:gapyeong},
  P136:{x:54031,z:-29402,draw:baegyangri},
  P137:{x:57999,z:-26641,draw:gangchon},
  P138:{x:65104,z:-27983,draw:gimyujeong}
}
const jungang:Record<string,House>={
  K128:{x:23553,z:2176,draw:paldang},
  K130:{x:31020,z:2253,draw:yangsu}
}
const rowOf=(line:string)=>line==='Kf'||line==='KfG'?gyeongchun:line==='Kc'?jungang:undefined
export const stationHouse=(line:string,code:string)=>code in (rowOf(line)??{})
// Footprints whose model has its origin elsewhere.
const replaced=['47125 -27549','54029 -29391','31033 2230']
/** Footprints drawn here instead of with the generic town. */
export const houseSite=(line:string,x:number,z:number)=>{
  const rows=rowOf(line)
  return !!rows&&(replaced.includes(x+' '+z)||Object.values(rows).some(h=>h.x===x&&h.z===z))
}

// Local metres: u along the track, v from the footprint's centre away from
// the track, y above the forecourt.
type Site={
  at:(u:number,v:number,y:number)=>Vector3
  box:(key:string,u:number,v:number,y:number,along:number,deep:number,high:number,color:number)=>void
  quad:(color:number,...p:[number,number,number][])=>void
  rod:(p:[number,number,number],q:[number,number,number],r:number,color:number)=>void
  sign:(key:string,u:number,v:number,y:number,w:number,h:number)=>void
}
export function stationHouses(b:Batch,st:Platform,labels:Labels){
  const c=b.course,row=rowOf(c.line.code)?.[st.stop.code]
  if(!row)return
  const {d,q}=crossSection(c,row.x,row.z,st.d),p=c.frame(d),s=Math.sign(q)||1
  const turn=c.layoutSign(d)*s,tx=p.dx*c.dir,tz=p.dz*c.dir,ox=-p.dz*turn,oz=p.dx*turn
  const base=vergeLand.get(c)?.ground?.(row.x,row.z)??p.y-1
  const at=(u:number,v:number,y:number)=>new Vector3(row.x+tx*u+ox*v,base+y,row.z+tz*u+oz*v)
  const yaw=Math.atan2(tx,tz)
  row.draw({
    at,
    box(key,u,v,y,along,deep,high,color){
      const o=at(u,v,y)
      b.block(key,o.x,o.y,o.z,deep,high,along,color,yaw)
    },
    quad(color,...points){
      const [e,f,g,h=g]=points.map(o=>at(...o))
      b.quad('base',e,f,g,h,color,2)
    },
    rod(e,f,r,color){b.rod('base',at(...e),at(...f),r,color,r<.1?1.8*r:0)},
    sign(key,u,v,y,w,h){b.face(key,d+c.dir*u,q+s*v,base-p.y+y,w,h,s*HALF)}
  },labels)
}

// A tiled hip-and-gable roof with lifted corners, its ridge along `axis`.
function tiled(s:Site,cu:number,cv:number,a:number,b:number,eave:number,ridge:number,axis:'u'|'v'){
  const hip=.44,rows=5
  const put=(x:number,y:number,h:number):[number,number,number]=>axis==='u'?[cu+x,cv+y,h]:[cu+y,cv+x,h]
  const rise=(t:number)=>eave+(ridge-eave)*(.6*t+.4*t*t)
  const lift=(k:number,t:number)=>.62*Math.abs(k)**5*(1-t)**2
  const reach=(t:number)=>a-b*Math.min(t,hip)
  const tiles=(columns:number,steps:number[],place:(k:number,t:number)=>[number,number,number])=>{
    for(let i=0;i<columns;i++)for(let j=1;j<steps.length;j++){
      const p=2*i/columns-1,q=2*(i+1)/columns-1,t=steps[j-1],v=steps[j]
      s.quad(i%2?0x3d4045:0x565a60,place(p,t),place(q,t),place(q,v),place(p,v))
    }
  }
  const slope=[...Array(rows+1).keys()].map(j=>j/rows),low=[0,hip/2,hip]
  const long=2*Math.round(2*a/.8/2)+1,short=2*Math.round(2*b/.8/2)+1
  for(const o of [-1,1]){
    tiles(long,slope,(k,t)=>put(k*reach(t),o*b*(1-t),rise(t)+lift(k,t)))
    tiles(short,low,(k,t)=>put(o*reach(t),k*b*(1-t),rise(t)+lift(k,t)))
    // Pediment, with its barge boards.
    const x=o*(reach(hip)-.45),w=b*(1-hip)
    s.quad(0xd9a04a,put(x,-w,rise(hip)-.1),put(x,w,rise(hip)-.1),put(x,0,ridge-.12))
    for(const k of [-1,1]){
      s.rod(put(o*reach(hip),k*w,rise(hip)+.08),put(o*reach(hip),0,ridge+.08),.17,0x4a4d52)
      s.rod(put(o*reach(hip),k*w,rise(hip)+.08),put(o*reach(hip/2),k*b*(1-hip/2),rise(hip/2)+lift(1,hip/2)+.08),.15,0x4a4d52)
      s.rod(put(o*reach(hip/2),k*b*(1-hip/2),rise(hip/2)+lift(1,hip/2)+.08),put(o*a,k*b,eave+.7),.15,0x4a4d52)
      s.rod(put(o*a,k*b,eave+.7),put(o*(a+.02),k*(b+.02),eave+.95),.16,0xdedcd4)
    }
    // Ochre rafters under the eaves.
    const inner=1.45
    const under=(columns:number,place:(k:number,near:boolean)=>[number,number,number])=>{
      for(let i=0;i<columns;i++){
        const p=2*i/columns-1,q=2*(i+1)/columns-1
        s.quad(i%2?0x8f5c1d:0xd8962e,place(p,false),place(q,false),place(q,true),place(p,true))
      }
    }
    under(long,(k,near)=>near?put(k*(a-inner),o*(b-inner),eave-.42):put(k*a,o*b,eave-.06+lift(k,0)))
    under(short,(k,near)=>near?put(o*(a-inner),k*(b-inner),eave-.42):put(o*a,k*b,eave-.06+lift(k,0)))
  }
  s.rod(put(-reach(1),0,ridge+.14),put(reach(1),0,ridge+.14),.24,0x4a4d52)
}
// White walls between ochre posts, over a band of grey brick.
function framed(s:Site,cu:number,cv:number,a:number,b:number,top:number,open:(u:number,v:number)=>boolean){
  s.box('base',cu,cv,-.7,2*a+1.6,2*b+1.6,2.4,0xb5b2aa)
  s.box('base',cu,cv,(top+.5)/2,2*a,2*b,top-.5,0xf0ebdf)
  s.box('base',cu,cv,.95,2*a+.1,2*b+.1,.9,0xaaa79e)
  for(const y of [1.45,top-.35])s.box('paint',cu,cv,y,2*a+.16,2*b+.16,.2,0xd8962e)
  const side=(length:number,place:(k:number)=>[number,number],along:boolean)=>{
    const n=Math.max(1,Math.round(length/3.3))
    for(let i=0;i<=n;i++){
      const [u,v]=place(i/n*2-1)
      s.box('paint',u,v,(top+.5)/2,.34,.34,top-.5,0xdb9a30)
      if(i===n)continue
      const [x,z]=place((2*i+1)/n-1),door=open(x,z)
      const y=door?1.75:2.35,h=door?2.5:1.25,w=door?1.9:1.35
      s.box('paint',x,z,y,along?w:.12,along?.12:w,h,door?0x2f3334:0xb4602a)
      s.box('paint',x,z,y,along?w+.2:.09,along?.09:w+.2,h+.2,0x9a4f22)
      for(const o of [-1,0,1])s.box('paint',x+(along?o*w*.3:0),z+(along?0:o*w*.3),y,along?.05:.16,along?.16:.05,h,0xcf7f35)
    }
  }
  for(const o of [-1,1]){
    side(2*a,k=>[cu+k*a,cv+o*(b+.04)],true)
    side(2*b,k=>[cu+o*(a+.04),cv+k*b],false)
  }
}
/** Gimyujeong: a tiled timber hall with a projecting entrance. */
function gimyujeong(s:Site,labels:Labels){
  framed(s,0,-1,16.2,4.4,4.5,()=>false)
  framed(s,0,5,5.4,3.6,4.7,(_u,v)=>v>5)
  tiled(s,0,-1,18.3,6.5,4.75,9,'u')
  tiled(s,0,4,8,7.3,4.95,9.2,'v')
  for(let i=0;i<3;i++)s.box('base',0,9.6+.4*i,.42-.16*i,12,.42,.16,0xc6c4bd)
  if(labels.exterior)s.sign(labels.exterior,0,8.42,7.05,4.8,.96)
}

/** Daeseong-ri: a white shell over a glass front, up a flight of steps. */
function daeseongri(s:Site,labels:Labels){
  const half=27,rise=11.4,floor=2.6,front=6.6,back=-8,edge=8.7
  const shell=(u:number)=>floor+rise*(1-(u/half)**2)
  s.box('base',0,0,floor/2-.8,62,17,floor+1.6,0xbdbab2)
  const n=26
  for(let i=0;i<n;i++){
    const u=half*(2*i/n-1),w=half*(2*(i+1)/n-1),mid=(u+w)/2
    const y=shell(u),h=shell(w),t=.55
    s.quad(0xe9eae8,[u,back,y],[w,back,h],[w,edge,h],[u,edge,y])
    s.quad(0xd5d7d6,[u,back,y-t],[w,back,h-t],[w,edge,h-t],[u,edge,y-t])
    for(const v of [back,edge])s.quad(0xf4f4f2,[u,v,y-t],[w,v,h-t],[w,v,h],[u,v,y])
    s.rod([u,edge-.4,y+.75],[w,edge-.4,h+.75],.07,0xdfe2e3)
    if(i%2===0)s.rod([u,edge-.4,y],[u,edge-.4,y+.75],.05,0xdfe2e3)
    // Glass between the first and last quarters, white panels outside it.
    const pane=Math.abs(mid)<17.7
    for(const v of [back+.4,front])s.quad(pane?0x93a7a8:0xdededb,[u,v,floor],[w,v,floor],[w,v,h-t],[u,v,y-t])
    if(!pane)continue
    for(const v of [back+.3,front+.1])s.box('steel',u,v,(floor+y-t)/2,.12,.16,y-t-floor,0xe6eaea)
  }
  for(let y=floor+2.3;y<floor+rise-1;y+=2.3){
    const w=half*Math.sqrt(1-(y+.55-floor)/rise)
    for(const v of [back+.3,front+.1])s.box('steel',0,v,y,2*Math.min(w,17.6),.14,.1,0xe6eaea)
  }
  s.box('base',0,front+1.2,floor+3.1,9.5,2.6,.3,0xd7dadb)
  s.box('paint',0,front+2.52,floor+3.1,6.4,.06,.5,0x2357a5)
  s.box('rubber',0,front+.12,floor+1.4,5.4,.1,2.7,0x232b2e)
  for(let i=0;i<13;i++)s.box('base',0,edge+.35+.34*i,(floor-.2*i)/2-.6,19,.36,floor-.2*i+1.2,i%2?0xc9c6bd:0xd6d3ca)
  for(const o of [-1,1])s.box('base',o*9.8,edge+2.4,.9,.5,4.8,3.4,0xe6e5e1)
  // Lift in a yellow frame at the foot of the steps.
  s.box('base',13.5,edge+1.6,3.2,2.3,2.3,7,0x9db7b6)
  for(const x of [-1.2,1.2])for(const v of [-1.2,1.2])s.box('paint',13.5+x,edge+1.6+v,3.4,.16,.16,7.6,0xd8b53a)
  for(const y of [2.6,5,7.1])for(const o of [-1.2,1.2]){
    s.box('paint',13.5+o,edge+1.6,y,.14,2.5,.14,0xd8b53a)
    s.box('paint',13.5,edge+1.6+o,y,2.5,.14,.14,0xd8b53a)
  }
  if(labels.exterior)s.sign(labels.exterior,0,front+.3,floor+8.2,10,2)
}

/** Gapyeong: turquoise blocks under two white wings with orange edges. */
function gapyeong(s:Site,labels:Labels){
  const front=11,teal=0x86b8b4,deep=0x67909d
  const block=(u:number,along:number,v:number,high:number)=>{
    s.box('base',u,(v-14)/2,high/2-.6,along,v+14,high+1.2,teal)
    for(const face of [-14.03,v+.03]){
      for(let y=2.1;y<high-1;y+=3.3)s.box('paint',u,face,y,along-1.6,.1,1.5,deep)
      const n=Math.round(along/1.9)
      for(let i=0;i<=n;i++)s.box('steel',u-along/2+.8+(along-1.6)*i/n,face,high/2,.07,.18,high,0xbfd3d4)
    }
    s.box('base',u,(v-14)/2,high+.12,along+.5,v+14.5,.35,0xe5e8e8)
  }
  for(const o of [-1,1]){
    block(o*24.5,27,front-3,9.6)
    // Curved visor on short columns above each block.
    s.box('base',o*26,front-3,11.7,22,5,.5,0xeef0f0)
    for(const u of [18,24,30,35])s.box('base',o*u,front-3,10.7,.5,.5,1.7,0xeef0f0)
    s.box('base',o*31,front+6,3.4,1.6,1.6,8,0xeceeee)
  }
  block(0,22,front,13)
  s.box('paint',0,front+.06,8.8,21.2,.1,8.2,0xb3c9cc)
  const n=11
  for(let i=0;i<=n;i++)s.box('steel',-10.6+21.2*i/n,front+.12,8.8,.09,.16,8.2,0xdfe8ea)
  for(let y=5.4;y<13;y+=1.25)s.box('steel',0,front+.12,y,21.2,.16,.08,0xdfe8ea)
  for(const o of [-1,1]){
    // Underside climbs from the wall to a thin tip.
    const lo=-7,hi=front+7.5
    const p:[number,number][]=[[o*5.6,11.6],[o*25,17.2],[o*25,17.6],[o*5.6,15.4]]
    for(let i=0;i<4;i++){
      const [u,y]=p[i],[w,h]=p[(i+1)%4]
      s.quad(i===2?0xd9dddd:0xf0f1ef,[u,lo,y],[w,lo,h],[w,hi,h],[u,hi,y])
    }
    for(const v of [lo,hi])s.quad(0xf0f1ef,[p[0][0],v,p[0][1]],[p[1][0],v,p[1][1]],[p[2][0],v,p[2][1]],[p[3][0],v,p[3][1]])
    s.rod([p[3][0],hi,p[3][1]+.1],[p[2][0],hi,p[2][1]+.1],.2,0xe79a2c)
    s.rod([p[2][0],hi,p[2][1]+.1],[p[2][0],lo,p[2][1]+.1],.2,0xe79a2c)
    s.rod([p[3][0],hi,p[3][1]+.1],[p[3][0],hi,p[0][1]],.2,0xe79a2c)
    s.box('base',o*8.6,front+4.4,2,.7,.7,5.2,0xeceeee)
  }
  s.box('paint',0,front+3,5,23,6.4,.95,0xe79a2c)
  s.box('base',0,front+3,4.4,22.6,6,.35,0xf0f1ef)
  s.box('paint',0,front+6.24,4.15,8,.08,.6,0x2357a5)
  s.box('rubber',0,front+.1,1.7,13,.12,3.6,0x24333a)
  if(labels.exterior)s.sign(labels.exterior,0,front+.36,9.6,8.4,1.68)
}

const white=0xecece8,pale=0xdcdfdf,slate=0x8fa3a8,gold=0xc79a3c
// Panel joints on a wall facing away from the tracks.
function joints(s:Site,u:number,v:number,along:number,lo:number,hi:number,pitch:number){
  for(let y=lo+pitch;y<hi-.2;y+=pitch)s.box('base',u,v,y,along,.03,.035,0xa9adad)
}
/** Glazed front with white mullions, as an opaque reflective tint. */
function glazed(s:Site,u:number,v:number,along:number,lo:number,hi:number,pitch:number,tint=slate){
  s.box('paint',u,v,(lo+hi)/2,along,.12,hi-lo,tint)
  const n=Math.max(1,Math.round(along/pitch))
  for(let i=0;i<=n;i++)s.box('steel',u-along/2+along*i/n,v+.08,(lo+hi)/2,.09,.12,hi-lo,0xe3e8e8)
  const rows=Math.max(1,Math.round((hi-lo)/1.6))
  for(let i=0;i<=rows;i++)s.box('steel',u,v+.08,lo+(hi-lo)*i/rows,along,.1,.08,0xe3e8e8)
}

/** Paldang: a glass hall under a deep white visor, between low white wings. */
function paldang(s:Site,labels:Labels){
  const front=9
  for(const [u,along,high] of [[-19.5,17,6.2],[19.5,17,7.4]] as const){
    s.box('base',u,-3,high/2-.6,along,20,high+1.2,white)
    joints(s,u,7.02,along,.4,high,1.2)
    s.box('paint',u,7.03,2.2,along-6,.06,1.3,0x4b5a60)
  }
  s.box('base',0,-3,4.2,22,22,9.6,pale)
  glazed(s,0,front,21.6,.2,9,1.8)
  // The visor is a frame with five openings over the glass.
  s.box('base',0,-1,10.1,27,20,1.2,white)
  s.box('base',0,15.2,10.1,27,1.1,1.2,white)
  for(let i=0;i<6;i++)s.box('base',-12.9+5.16*i,12,10.1,1.1,6.4,1.2,white)
  s.box('base',-4,12.5,4.6,13,8,.9,white)
  s.box('paint',-4,16.54,4.6,12.2,.06,.7,0x2357a5)
  for(const u of [-9.6,1.6])for(const o of [-.5,.5])
    s.rod([u+o,15,0],[u+o*2.6,15,4.2],.28,white)
  s.box('rubber',-4,front+.16,1.7,8.6,.1,3.2,0x27333a)
  if(labels.exterior)s.sign(labels.exterior,5.4,front+.4,7,8,1.6)
}

/** Yangsu: stepped white blocks beside the viaduct, louvred on one side. */
function yangsu(s:Site,labels:Labels){
  const front=3.6
  s.box('base',0,-.4,3.5,58,8,9,white)
  joints(s,0,front+.02,58,.6,8,1.2)
  s.box('base',-3,-.6,10.6,30,7,5.4,white)
  s.box('base',-3,-.6,13.4,31.4,8.2,.35,white)
  s.box('base',7,-1,12,10,6,8,white)
  s.box('base',7,-1,16.1,11.4,7.2,.35,white)
  glazed(s,-22.5,2.6,9,8,11.6,1.8)
  s.box('base',-22.5,-.6,9.6,9,6,3.6,pale)
  s.box('base',-22.5,-.2,11.8,11,8.4,.35,white)
  for(let i=0;i<7;i++)s.box('base',14.4,front+.35,5.4+.55*i,29,.34,.2,i%2?0xd3d7d8:white)
  for(const u of [-17.5,18])s.box('paint',u,front+.04,2,17,.08,1.1,0x54646b)
  s.box('rubber',-1.5,front+.05,1.9,8.4,.1,3.8,0x2a343a)
  s.box('base',-1.5,front+1.4,4.1,10.4,3.2,.4,white)
  for(const u of [-6,3])s.box('base',u,front+2.6,1.7,.4,.4,4.6,white)
  s.box('paint',-1.5,front+3.04,4.15,9.6,.06,.62,0x2357a5)
  for(let i=0;i<4;i++)s.box('base',-1.5,front+.2,5+.5*i,8.6,.3,.16,0xc6cbcc)
  // Blue pylon beside the forecourt.
  s.box('paint',14,front+6,3.6,1.6,.4,8,0x2357a5)
  if(labels.exterior)s.sign(labels.exterior,-5.5,3,11.5,8.6,1.72)
}

/** Gangchon: a glazed drum between two white wings. */
function gangchon(s:Site,labels:Labels){
  const cream=0xd6c08a,cv=1.5
  for(const o of [-1,1]){
    s.box('base',o*21,-1,2,27,8.4,5.2,pale)
    s.box('base',o*21,-.4,6.6,27,10,4.4,white)
    joints(s,o*21,4.62,27,4.4,8.8,1.1)
    for(let i=0;i<4;i++)s.box('paint',o*(12+6*i),4.63,6.8,2.4,.06,1.5,0x6d93a8)
    s.box('paint',o*21,3.24,2.3,25,.06,1.6,0x55666d)
    for(let i=0;i<5;i++)s.box('base',o*(9.5+6*i),4,1.8,.55,.55,5,white)
  }
  const n=20,ring=(r:number,k:number,y:number):[number,number,number]=>
    [r*Math.sin(2*Math.PI*k/n),cv+r*Math.cos(2*Math.PI*k/n),y]
  const wall=(r:number,y:number,w:number,h:number,color:(k:number)=>number)=>{
    for(let k=0;k<n;k++)s.quad(color(k),ring(r,k,y),ring(r,k+1,y),ring(w,k+1,h),ring(w,k,h))
  }
  wall(6.4,-.6,6.4,3.5,k=>k%2?0x26323a:0x32414a)
  wall(8.1,3.4,8.1,4.5,()=>cream)
  wall(8.1,3.4,6.4,3.4,()=>0xb8ad93)
  wall(7.7,4.5,8.3,9.4,k=>k%3?0x62757d:0x6d828a)
  wall(8.3,9.4,8.5,11.4,()=>0x4f9fc4)
  wall(8.75,11.4,8.75,12.3,()=>cream)
  wall(8.75,12.3,0,12.5,()=>0xb9bab4)
  for(let k=0;k<n;k++)s.rod(ring(7.75,k,4.5),ring(8.55,k,11.4),.05,0xdfe4e4)
  for(const [r,y] of [[7.85,6.2],[8.1,7.9],[8.35,9.4]])
    for(let k=0;k<n;k++)s.rod(ring(r,k,y),ring(r,k+1,y),.045,0xdfe4e4)
  for(let k=-4;k<=4;k+=2)s.box('base',7.5*Math.sin(2*Math.PI*k/n),cv+7.5*Math.cos(2*Math.PI*k/n),1.5,.8,.8,4.2,cream)
  // Glass awning on dark steel around the entrance.
  for(let k=-5;k<5;k++)s.quad(0x7fa29b,ring(8.2,k,4.5),ring(8.2,k+1,4.5),ring(11,k+1,4.3),ring(11,k,4.3))
  for(let k=-5;k<=5;k++)s.rod(ring(8.2,k,4.4),ring(11,k,4.2),.08,0x3b4443)
  for(const k of [-4,-1,1,4])s.rod(ring(10.6,k,-.6),ring(10.6,k,4.2),.13,white)
  s.box('paint',0,cv+8.3,3,6,.12,.6,0x2357a5)
  for(const u of [-3.4,0,3.4])s.box('steel',u,cv+6.6,13.2,.08,.08,2,0x7e8486)
  if(labels.exterior)s.sign(labels.exterior,0,cv+6.75,14,9,1.8)
}

/** Baegyang-ri: golden hoops over the viaduct and a white rigging cone,
 * on the side of the Bukhan River. */
function baegyangri(s:Site,labels:Labels){
  const frame=0xe0ddd2,deck=9.8
  // Ground floor arcade, a glazed storey and the long white parapet.
  for(let u=-60;u<=60;u+=7.5)s.box('base',u,-.6,1.2,1.1,3.4,4.4,0xb9b7ae)
  s.box('base',0,-.6,3.7,128,5,.7,0xc7c5bc)
  s.box('paint',0,1.96,3.5,126,.1,.45,gold)
  s.box('paint',0,-.8,5.1,124,4.4,2.2,0x46545a)
  for(let u=-62;u<=62;u+=6.2)s.box('base',u,1.44,5.1,.22,.12,2.2,white)
  s.box('base',0,-.4,(6.2+deck)/2,136,4.8,deck-6.2,white)
  joints(s,0,2.02,136,6.4,deck,1.1)
  for(const o of [-1,1]){
    for(const v of [2,-2.8])s.quad(white,[o*68,v,6.2],[o*78,v,8.6],[o*78,v,deck],[o*68,v,deck])
    s.quad(0xc7c5bc,[o*68,-2.8,6.2],[o*78,-2.8,8.6],[o*78,2,8.6],[o*68,2,6.2])
  }
  s.box('glass',0,1.7,deck+.85,136,.04,1.5,0x8fc0b4)
  for(let u=-66;u<=66;u+=6)s.box('steel',u,1.7,deck+.8,.08,.08,1.6,0xcfd4d2)
  // Trussed arches in the long direction.
  const n=8
  for(const o of [-1,1])for(const from of [13,43]){
    const arc=(k:number,low:number):[number,number,number]=>
      [o*(from+29*k/n),.9,deck+2.4+(5.4-low)*Math.sin(Math.PI*k/n)]
    for(let k=0;k<n;k++){
      s.rod(arc(k,0),arc(k+1,0),.13,frame)
      s.rod(arc(k,1.1),arc(k+1,1.1),.1,frame)
      s.rod(arc(k,k%2?0:1.1),arc(k+1,k%2?1.1:0),.06,frame)
    }
    for(const u of [from,from+29])s.box('base',o*u,.9,deck+1.2,.4,.4,2.6,frame)
    // Mast with stays above each springing.
    if(from===13)continue
    for(const u of [from,from+17]){
      s.rod([o*u,.9,deck+2],[o*u,.9,deck+14],.16,frame)
      for(const w of [-10,10])s.rod([o*u,.9,deck+14],[o*(u+w),.9,deck+5.4],.045,frame)
    }
  }
  // Two hoops spring from the river bank and pass high over both tracks.
  const hoop=(t:number,r=0):[number,number]=>[-14.4+(18.4-r)*Math.cos(t),.4+(22.6-r)*Math.sin(t)]
  const m=18
  for(const o of [-1,1])for(let i=0;i<m;i++){
    const t=Math.PI*i/m,w=Math.PI*(i+1)/m
    const [v,y]=hoop(t),[x,h]=hoop(w),[vv,yy]=hoop(t,.7),[xx,hh]=hoop(w,.7)
    const wide=(y:number)=>9.3+2.6*Math.max(0,1-y/12)**2
    const a=3.1,p=wide(y),q=wide(h),shade=i%2?gold:0xcfa44a
    s.quad(shade,[o*a,v,y],[o*p,v,y],[o*q,x,h],[o*a,x,h])
    s.quad(0xa88234,[o*a,vv,yy],[o*p,vv,yy],[o*q,xx,hh],[o*a,xx,hh])
    s.quad(0xa88234,[o*a,v,y],[o*a,vv,yy],[o*a,xx,hh],[o*a,x,h])
    s.quad(0xa88234,[o*p,v,y],[o*p,vv,yy],[o*q,xx,hh],[o*q,x,h])
    // Glazing with green steel in the inner half of the river leg.
    if(y>13.5||i>m/2||i===0)continue
    s.quad(0x71958c,[o*3.5,v+.08,y],[o*6.3,v+.08,y],[o*6.3,x+.08,h],[o*3.5,x+.08,h])
    for(const u of [3.5,4.9,6.3])s.rod([o*u,v+.12,y],[o*u,x+.12,h],.07,0x3f6a5c)
    s.rod([o*3.5,v+.12,y],[o*6.3,v+.12,y],.06,0x3f6a5c)
  }
  for(let i=5;i<=13;i++){
    const [v,y]=hoop(Math.PI*i/m,.3)
    s.rod([-3.1,v,y],[3.1,v,y],.12,frame)
  }
  // Rigging cone: ridges from the apex with level slats between them.
  const apex:[number,number,number]=[0,-6,deck+22]
  const ends=[-27,-13,0,13,27].map((u):[number,number,number]=>[u,1.2,deck+11-Math.abs(u)*.16])
  for(const e of ends)s.rod(apex,e,.12,frame)
  for(let j=3;j<=8;j++)for(let i=1;i<ends.length;i++){
    const k=j/8,p=(e:[number,number,number]):[number,number,number]=>[apex[0]+(e[0]-apex[0])*k,apex[1]+(e[1]-apex[1])*k,apex[2]+(e[2]-apex[2])*k]
    s.rod(p(ends[i-1]),p(ends[i]),.06,frame)
  }
  for(const [u,,y] of ends)if(u)s.rod([u,1.2,deck],[u,1.2,y],.13,frame)
  if(labels.exterior)s.sign(labels.exterior,0,2.6,13.4,8,1.6)
}
