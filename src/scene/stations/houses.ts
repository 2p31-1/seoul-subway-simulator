import {Vector3} from 'three'
import type {Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import type {signs} from '../signs.ts'
import {vergeLand} from '../verge.ts'
import {crossSection} from '../wayside.ts'

// Station buildings that stand beside the tracks of the Gyeongchun Line.
// Centres and sizes are the OpenStreetMap footprints in seoul-buildings.bin,
// which these models replace. Storeys, roofs and colours follow the
// photographs in docs/seoul-station-survey.md. Heights are read off doors.
type Labels=ReturnType<typeof signs>
type House={x:number,z:number,draw:(s:Site,labels:Labels)=>void}
const houses:Record<string,House>={
  P131:{x:35468,z:-13099,draw:daeseongri},
  P134:{x:47123,z:-27553,draw:gapyeong},
  P138:{x:65104,z:-27983,draw:gimyujeong}
}
const gyeongchun=(line:string)=>line==='Kf'||line==='KfG'
export const stationHouse=(line:string,code:string)=>gyeongchun(line)&&code in houses
/** Footprints drawn here instead of with the generic town. */
export const houseSite=(line:string,x:number,z:number)=>
  gyeongchun(line)&&Object.values(houses).some(h=>h.x===x&&h.z===z||h.draw===gapyeong&&x===47125&&z===-27549)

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
  const c=b.course,row=houses[st.stop.code]
  if(!row||!gyeongchun(c.line.code))return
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
    rod(e,f,r,color){b.rod('base',at(...e),at(...f),r,color)},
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
