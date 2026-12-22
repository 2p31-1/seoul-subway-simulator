import {platformDetails} from './platform-details.ts'
import type {Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'
import type {signs} from './signs.ts'
import {stationSurvey} from './station-survey.ts'
import {support,supports} from './catenary.ts'

type Labels=ReturnType<typeof signs>
const cream=0xd8d7ce,steel=0x828a8f,green=0x576923,glass=0x466066

// Existing station and yard, before the October 2026 move to a temporary
// platform. OSM 382002933, 455955630, 1021365193 and 1021365196.
// Fixed building axes keep the long workshop straight even though the
// running line bends away. Heights and doors from 75HL-jZ6Hvk, 02:44–03:09.
function workshops(b:Batch,ground:number){
  const shed=(x:number,z:number,angle:number,length:number,width:number,h:number,bays:number)=>{
    const dx=-Math.sin(angle),dz=-Math.cos(angle)
    const part=(key:string,t:number,u:number,y:number,l:number,w:number,height:number,color:number)=>
      b.block(key,x+dx*t-dz*u,ground+y,z+dz*t+dx*u,w,height,l,color,angle)
    part('cement',0,0,h/2-1,length,width,h+2,cream)
    const pitch=width/bays
    for(let i=0;i<bays;i++){
      const u=(i+.5)*pitch-width/2
      part('base',0,u,h+.13,length+1.1,pitch,.36,0x929990)
      part('paint',0,u,h+.43,length*.77,pitch*.29,.23,0xc4c8c1)
      for(const k of [-1,1]){
        const t=k*(length/2+.08),w=Math.min(5.5,pitch*.78)
        part('base',t,u,2.91,.21,w,5.82,0x333c3c)
        for(const level of [1.3,3,4.7])part('steel',t+k*.13,u,level,.07,w-.16,.074,steel)
        part('glass',t,u,h-1.32,.29,pitch-.81,1.32,0x688683)
        part('paint',t,u,h-.43,.41,pitch,.42,0x5b8984)
        part('base',t,u-pitch/2,h/2,.44,.28,h,0xe6e6da)
      }
    }
    for(const k of [-1,1]){
      const u=k*(width/2+.1)
      part('paint',0,u,h-.43,length,.34,.44,0x5b8984)
      part('steel',0,u,h-1.94,length,.22,1.87,glass)
      for(let t=1-length/2;t<length/2;t+=4.6)part('base',t,u,h/2,.21,.34,h,cream)
    }
  }
  // OSM's existing service tracks are rendered by the adjacent-rail layer.
  // The main maintenance shop has a narrow extension at its northwest end.
  shed(6447.7,-14823.6,2.783,181,109,10.6,12)
  shed(6510.4,-14966.8,2.783,130,18.6,8.1,3)
  shed(6563,-14892,2.804,29,18,7.46,3)
  shed(6583,-15055,2.789,59,26,7.95,4)
}

export function jangamStation(b:Batch,st:Platform,apron:Apron,labels:Labels,f:number){
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const c=b.course,s=c.dir,a=st.d-st.half,z=st.d+st.half
  const at=(t:number)=>st.d+t*s
  const back=s>0?apron.right:apron.left,mid=(apron.left+apron.right)/2
  const ground=c.surfaceLevel(st.d)-c.frame(st.d).y
  workshops(b,c.surfaceLevel(st.d))
  // The single side platform faces the depot across the one running road.
  // Leave the back of the platform open at the entrance passage.
  const end=s>0?back+.27:2.55,start=s>0?-2.55:back-.27
  b.sweep('cement',a,z,[[start,ground-.17],[start,-.42],[end,-.42],[end,ground-.17]],0x94958e,2)
  const bayWidth=survey.tile===undefined?0:7.64
  for(const [l,r] of [[-st.half,-26.8],[-20.4+bayWidth,st.half]]){
    const u=Math.min(at(l),at(r)),v=Math.max(at(l),at(r))
    for(const y of [.24,.7,1.2])b.sweep('steel',u,v,[[back,f+y],[back,f+y+.05],[back-s*.048,f+y+.05]],steel)
    for(let t=l;t<=r;t+=1.83)b.box('base',at(t),back,f+.61,.063,1.22,.062,steel)
  }
  for(const t of [-st.half,st.half]){
    b.box('cement',at(t),mid,(f-.4)/2,apron.right-apron.left,f+.4,.16,0xb4b2a8)
    for(let j=-2;j<=2;j++)b.pole('steel',at(t),mid+j*.69,f+.61,.043,1.22,steel)
    for(const y of [.24,.7,1.2])b.box('steel',at(t),mid,f+y,3.1,.055,.055,steel)
  }
  const near=s*1.06,outer=back+s*.48
  b.sweep('base',a,z,[[near,4.78],[near,4.93],[outer,4.68],[outer,4.53]],0xbdc2be)
  b.sweep('base',a,z,[[outer,4.53],[near,4.78]],survey.ceiling??0xbdc2be)
  for(const x of [near,outer])b.sweep('paint',a,z,[[x,4.55],[x,4.91],[x+.06,4.91]],steel)
  for(let j=-10;j<=10;j++){
    const d=at(j*8.17),x=back+s*(j===-2&&bayWidth>0 ? .09 : -.21)
    if(j!==-3){
      b.box('base',d,x,(4.6+f)/2,.164,4.6-f,.17,cream)
      b.rod('steel',b.coord(d,x,3.61),b.coord(d,mid,4.51),.085,survey.beam??steel,.09)
    }
    b.box('base',d,mid,4.53,4.15,.174,.138,survey.beam??steel)
    for(const k of [-1,1])b.box('lamp',d+k*1.95,mid,4.42,.13,.062,3.68,0xe3f3ff)
    if(j%4===0){
      for(const k of [-1,1])b.box('steel',d,mid+k*.83,4.26,.045,.44,.045,steel)
      b.box('rubber',d,mid,3.78,2.41,.57,.14,0x1b2226)
      b.face(labels.platform,d-.075,mid,3.78,2.32,.51,0)
      b.face(labels.platform,d+.075,mid,3.78,2.32,.51,Math.PI)
    }
  }
  // Pink tiled wall and burnt-orange wall seats beside the exit.
  // The photograph shows one seating bay. Its chainage is estimated.
  if(survey.tile!==undefined){
    // Board and alight on the same physical platform at this terminus.
    const seat=platformDetails(c.line.code,st.stop.code,1).bench??0xb4552a
    const bay=at(-20.4+bayWidth/2)
    b.box('tile',bay,back+s*.09,f+1.66,.18,3.32,bayWidth,survey.tile)
    for(const k of [-1,1]){
      const d=bay+k*1.44
      b.box('paint',d,back-s*.25,f+.45,.476,.069,2.74,seat)
      b.box('paint',d,back-s*.039,f+.83,.078,.16,2.74,seat)
      for(const end of [-1,1])b.box('steel',d+end*1.07,back-s*.2,f+.218,.268,.436,.055,steel)
    }
    b.face(labels.nameFor(false),bay,back-s*.006,f+1.84,4.42,.83,-s*Math.PI/2)
  }
  const hall=at(-23.6),x=s*36.5
  b.box('cement',hall,x,(ground+5.28)/2,14.8,5.28-ground,27.8,cream)
  b.box('base',hall,x,5.48,15.87,.41,28.91,0x818886)
  b.box('paint',hall,x,4.84,15.24,.48,28.2,green)
  for(const k of [-1,1]){
    const edge=x+k*7.43
    b.box('steel',hall,edge,2.39,.11,3.49,26.8,glass)
    for(let j=-8;j<=8;j++)b.box('base',hall+j*1.6,edge,2.38,.16,3.52,.091,cream)
    b.face(labels.exterior,hall,edge+k*.25,4.83,5.36,.59,k*Math.PI/2)
  }
  const reach=Math.abs(x-back)-7.4,walk=back+s*reach/2
  b.box('cement',hall,walk,(f+ground)/2,reach,f-ground,6.35,0xb3b2a6)
  b.box('base',hall,walk,4.53,reach,.18,6.46,0x949e9d)
  for(const k of [-1,1]){
    b.box('glass',hall+k*3.11,walk,2.81,reach,3.28,.093,0x84a5a4)
    b.box('paint',hall+k*3.22,walk,4.46,reach,.29,.12,green)
    b.box('base',hall+k*3.11,walk,2.19,reach,.12,.16,cream)
    for(let j=0;j<=11;j++)b.box('steel',hall+k*3.11,back+s*j*reach/11,2.81,.067,3.35,.13,steel)
  }
  supports(a,z,d=>support(b,d,[0],start,end))
}

// OSM 201236014, 1011394714/5. A single steel shed follows both
// curved platforms. The transfer passage leads west to Line 1.
export function dobongsanStation(b:Batch,st:Platform,lo:number,hi:number,labels:Labels){
  const c=b.course,a=st.d-st.half,z=st.d+st.half,mid=(lo+hi)/2
  const span=hi-lo+1.6,parts=16
  const xs=(i:number)=>mid+span*(i/parts-.5)
  const ys=(i:number)=>6.54+1.94*(1-(i/parts*2-1)**2)
  for(let i=0;i<parts;i++){
    const x=xs(i),q=xs(i+1),y=ys(i),h=ys(i+1)
    b.sweep(i===7||i===8?'glass':'base',a,z,[[x,y],[q,h]],0xbac5be)
    b.sweep('steel',a,z,[[x,y],[x,y-.143],[x+.075,y-.143]],steel)
    // Fold the fascia around both portals, between the end truss chords.
    const angle=Math.atan2(h-y,q-x),length=Math.hypot(q-x,h-y)
    for(const d of [a-.1,z+.1]){
      b.box('paint',d,(x+q)/2,(y+h)/2-.22,length+.02,.37,.13,green,0,0,angle)
      b.box('base',d,(x+q)/2,(y+h)/2-.03,length+.01,.085,.16,cream,0,0,angle)
    }
    for(let j=0;j<=20;j++){
      const d=a+j*(z-a)/20
      for(const v of [0,-.44])b.rod('base',b.coord(d,x,y+v),b.coord(d,q,h+v),.065,steel,.083)
      b.rod('steel',b.coord(d,x,y),b.coord(d,q,h-.44),.033,steel)
    }
  }
  for(const k of [-1,1]){
    const x=k>0?hi:lo
    b.sweep('base',a,z,[[x,.13],[x,2.19]],0xb3b2a8)
    b.sweep('glass',a,z,[[x,2.19],[x,6.54]],0x80a29e)
    b.sweep('base',a,z,[[x-k*.1,2.12],[x-k*.1,2.24],[x+k*.1,2.24]],cream)
    b.sweep('paint',a,z,[[x-k*.11,4.25],[x-k*.11,4.58]],green)
    b.sweep('steel',a,z,[[x,6.15],[x,6.85],[x+k*.85,6.56]],steel)
    for(let j=0;j<=40;j++){
      const d=a+j*(z-a)/40
      b.box('base',d,x,3.11,.26,7.03,j%2?.097:.39,cream)
      if(!(j%2))b.rod('steel',b.coord(d,x,4.75),b.coord(d,x-k*1.66,6.46),.132,steel,.18)
    }
    b.face(labels.exterior,st.d,x+k*.18,4.43,6.23,.78,k*Math.PI/2)
  }
  const passage=st.d+c.dir*17,west=c.dir>0?lo:hi
  const ground=c.surfaceLevel(passage)-c.frame(passage).y
  b.box('cement',passage,west-c.dir*5.8,(ground-.64)/2,12.2,-.64-ground,6.74,0xb5b6ac)
  b.box('paint',passage,west-c.dir*5.8,-.54,12.45,.22,7.2,0x758983)
  for(const k of [-1,1])b.box('steel',passage+k*3.39,west-c.dir*5.8,-2.19,11.64,1.77,.18,glass)
  for(const side of [-1,1])for(let i=0;i<10;i++){
    const d=a+8.5+17*i
    b.pole('cement',d,mid+side*span*.29,(ground-1.3)/2,.51,-1.3-ground,0xacaba0)
  }
}
