import * as T from 'three'
import type {Batch} from './geometry.ts'
import type {SeoulLand} from './seoul-land.ts'
import {pavement} from './seoul-landmarks.ts'
import {onStreet} from './street-finish.ts'

const ramp=new T.BoxGeometry()
// Yanghwa Park pedestrian link, OSM way 1221654836. See docs/seoul-dangsan.md.
// The east rail opens to the river. The screen and half-roof face the trains.
export function dangsanWalk(b:Batch,land:SeoulLand,rail:number){
  const point=(t:number,s:number,y:number)=>new T.Vector3(-6656+.531*t+.847*s,y,3456-.847*t+.531*s)
  const angle=-Math.atan2(.531,.847),slope=.03,turn=angle-Math.atan(slope)
  const axis=(t:number)=>11.77+slope*(t-78.6)
  const box=(t:number,s:number,y:number,w:number,h:number,l:number,tone:number,key='base',yaw=angle)=>{
    const p=point(t,s,y)
    b.block(key,p.x,y,p.z,w,h,l,tone,yaw)
  }
  const hall=rail-4.804,concrete=0xc8c8bf,metal=0xa9b2b6,wood=0x64473a,steel=0x50616c
  // The model's Olympic-daero spans are higher than the concourse.
  // Rise to a level crossing deck before the first carriageway.
  const start=78.56,crest=190,end=268.8,rise=8.3,floor=hall+rise
  const height=(t:number)=>hall+rise*Math.min(1,(t-start)/(crest-start))
  const mid=(start+crest)/2,flat=(crest+end)/2,run=(crest-start)*Math.hypot(1,slope)
  const pitch=new T.Quaternion().setFromEuler(new T.Euler(Math.atan2(rise,run),turn,0,'YXZ'))
  const strip=(s:number,h:number,w:number,r:number,tone:number,key='base')=>{
    const p=point(mid,axis(mid)+s,height(mid)+h)
    const size=new T.Vector3(w,r,Math.hypot(run,rise)+.11)
    b.add(ramp,key,new T.Matrix4().compose(p,pitch,size),tone)
    box(flat,axis(flat)+s,floor+h,w,r,(end-crest)*Math.hypot(1,slope)+.095,tone,key,turn)
  }
  strip(0,-.28,3.27,.44,concrete,'cement')
  strip(0,-.051,3.1,.102,wood)
  strip(0,-.61,2.18,.28,0x899799)
  strip(-1.53,1.35,.12,2.7,0xb4c2c3)
  strip(-1.45,1.34,.036,.044,metal)
  strip(-1.36,1.01,.078,.072,0x8a483d)
  strip(-.56,2.76,2.12,.15,0x8e989b)
  strip(1.52,.086,.155,.172,concrete)
  for(let i=0;i<6;i++)strip(1.52,.27+i*.151,.035,.036,metal,'steel')
  strip(1.52,1.193,.108,.081,wood)
  for(let i=0;i<=96;i++){
    const t=start+(end-start)*i/96,s=axis(t),floor=height(t)
    box(t,s-1.45,floor+1.34,.048,2.68,.042,metal,'base',turn)
    box(t,s+1.52,floor+.593,.094,1.18,.092,metal,'steel',turn)
    if(i%6)continue
    box(t,s+1.52,floor+1.39,.18,2.78,.17,steel,'base',turn)
    box(t,s,floor+2.75,3.06,.17,.16,steel,'base',turn)
    box(t,s-.39,floor+2.65,1.26,.054,.146,0xfff7db,'lamp',turn)
  }
  // Leave both carriageways of Nodeul-ro and Olympic-daero unobstructed.
  for(const t of [99,155,185,229,259]){
    const s=axis(t),p=point(t,s,0)
    if(onStreet(b.kit,p.x,p.z,1))continue
    const base=pavement(land,p.x,p.z)-.42,top=height(t)-.64
    if(top<=base)continue
    box(t,s,(top+base)/2,1.18,top-base,1.32,concrete,'cement',turn)
    box(t,s,top-.19,3.08,.55,1.57,metal,'base',turn)
  }

  // Round lift shaft and exposed switchback stairs at the park landing.
  const p=point(269.95,21.3,0),base=Math.min(floor-4,pavement(land,p.x,p.z)+.11)
  const shaft=(low:number,high:number,r:number,tone:number)=>
    b.rod('cement',point(273,17.6,low),point(273,17.6,high),r,tone)
  shaft(base-1,floor+3.5,1.89,concrete)
  for(const y of [base,floor-.32,floor+3.5])shaft(y,y+.21,2,metal)
  box(273,19.43,(floor+3+base)/2,.16,floor+3-base,1.38,0x467486,'steel')
  for(const y of [base,floor]){
    box(271.16,17.6,y+1.18,1.56,2.36,.21,steel)
    for(const j of [-1,1])box(271.04,17.6+j*.337,y+1.09,.665,2.18,.07,metal,'steel')
  }
  box(269.95,19.52,floor-.175,7.66,.35,2.42,concrete)
  box(269.95,19.52,floor-.029,7.54,.066,2.42,wood)
  for(const s of [15.79,23.24]){
    for(const t of [268.82,271.08])box(t,s,floor+.58,.092,1.16,.092,metal)
    for(const h of [.24,.46,.68,.9,1.12])box(269.95,s,floor+h,.062,.062,2.31,metal)
  }
  for(const s of [18.91,21.08,23.24])box(271.08,s,floor+.58,.092,1.16,.092,metal)
  for(const h of [.24,.46,.68,.9,1.12])box(271.08,21.08,floor+h,4.33,.062,.062,metal)
  box(265.98,21.34,(base+floor)/2,.18,floor-base+.9,6.82,concrete)
  const flights=Math.max(2,2*Math.round((floor-base)/5.2)),drop=(floor-base)/flights
  for(let k=0;k<flights;k++){
    const sign=k%2?1:-1,s=21.34+sign*1.035,t=266-sign*2.8,y=floor-k*drop
    const count=Math.ceil(drop/.17),step=5.6/count
    for(let j=0;j<count;j++){
      const u=t+sign*(j+.5)*step,h=y-drop*(j+1)/count
      box(u,s,h-.132,1.92,.264,step+.002,wood)
      box(u+sign*(step/2-.026),s,h+.006,1.87,.012,.047,0xe8bf58,'paint')
    }
    for(const h of [-.39,.3,.53,.76,1.02]){
      const u=h<0?s:s+sign*.947
      b.rod('base',point(t,u,y+h),point(t+sign*5.6,u,y+h-drop),h<0?.18:.034,h<0?concrete:metal,h<0?1.93:0)
    }
    for(let j=0;j<=4;j++)box(t+sign*1.4*j,s+sign*.947,y+.414-drop*j/4,.08,1.24,.08,metal)
    const a=t+sign*6.75
    box(a,21.34,y-drop-.183,4.12,.366,2.34,concrete)
    if(k+1===flights)continue
    box(a,21.34,y-drop+.01,4.05,.046,2.3,wood)
    for(const j of [-1,0,1])box(a+sign*1.12,21.34+j*2,y-drop+.51,.084,1.02,.084,metal)
    for(const h of [.3,.53,.76,1.02]){
      box(a+sign*1.12,21.34,y-drop+h,4.1,.055,.055,metal)
      for(const j of [-1,1])box(a,21.34+j*2,y-drop+h,.055,.055,2.28,metal)
    }
  }

  // Bus bays on the opposite side of the tracks. Preserve the gap between
  // the two shelters for the crossing. OSM stops 12152641215 and 12152641216.
  for(const [t,s] of [[152.8,-15.3],[167.8,-18.7]]){
    const offset=(u:number,v:number)=>point(t+u+.227*v,s-.227*u+v,0)
    const centre=offset(0,0),level=pavement(land,centre.x,centre.z)+.19
    const part=(u:number,v:number,y:number,w:number,h:number,l:number,tone:number,key='base')=>{
      const a=offset(u,v)
      b.block(key,a.x,level+y,a.z,w,h,l,tone,angle+Math.atan(.227))
    }
    for(let i=-2;i<=2;i++){
      const a=offset(i*2.55,0)
      const depth=Math.max(.34,level-pavement(land,a.x,a.z)+.48)
      part(i*2.55,0,-depth/2,3.45,depth,2.63,concrete)
    }
    part(0,-.98,.015,.285,.03,13.05,0xeab74c,'paint')
    part(0,0,3.23,3.89,.15,13.32,steel)
    part(0,-1.89,3.24,.18,.23,13.35,0xd5d6ce)
    for(const u of [-6.22,-3.11,0,3.11,6.22]){
      for(const v of [-1.51,1.51])part(u,v,1.61,.123,3.22,.123,steel,'steel')
      part(u,0,3.09,3.7,.173,.169,metal)
      part(u,0,2.97,1.81,.063,.098,0xfff4dd,'lamp')
    }
    for(const u of [-4.66,-1.55,1.55,4.66]){
      part(u,1.49,1.58,.067,2.78,3.06,0x879997,'glass')
      part(u,1.16,.51,.48,.098,2.8,wood)
      for(const j of [-1,1])part(u+j*1.07,1.16,.25,.38,.5,.089,metal)
    }
    part(0,-1.48,2.62,.129,.57,2.65,0x263338)
    part(0,-1.56,2.62,.036,.13,1.26,0xe8df8a,'lamp')
  }
}
