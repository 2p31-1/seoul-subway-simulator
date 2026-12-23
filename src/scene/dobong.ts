import {platformDetails} from './platform-details.ts'
import type {Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'
import type {signs} from './signs.ts'
import {stationSurvey} from './station-survey.ts'
import {support,supports} from './catenary.ts'
import {jangamExit,jangamHall,jangamHallSpan} from './stations/jangam-hall.ts'
import {jangamStrip} from './station-plaques.ts'
import {tiles} from './stations/tiles.ts'
import {tree} from './seoul-facades.ts'
import {random} from './geometry.ts'

type Labels=ReturnType<typeof signs>
const cream=0xd8d7ce,steel=0x828a8f,glass=0x466066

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
  for(const [l,r] of [[-st.half,jangamHallSpan[0]],[jangamHallSpan[1],st.half]]){
    const u=Math.min(at(l),at(r)),v=Math.max(at(l),at(r))
    // Low white wall under the fence, from the October 2026 visit.
    b.sweep('base',u,v,[[back-s*.07,f-.02],[back-s*.07,f+.46],[back+s*.07,f+.46],[back+s*.07,f-.02]],0xd9dad5)
    for(const y of [.7,1.2])b.sweep('steel',u,v,[[back,f+y],[back,f+y+.05],[back-s*.048,f+y+.05]],steel)
    for(let t=l;t<=r;t+=1.83)b.box('base',at(t),back,f+.61,.063,1.22,.062,steel)
  }
  for(const t of [-st.half,st.half]){
    b.box('cement',at(t),mid,(f-.4)/2,apron.right-apron.left,f+.4,.16,0xb4b2a8)
    for(let j=-2;j<=2;j++)b.pole('steel',at(t),mid+j*.69,f+.61,.043,1.22,steel)
    for(const y of [.24,.7,1.2])b.box('steel',at(t),mid,f+y,3.1,.055,.055,steel)
  }
  // Broad trees shade the fence on both sides of the hall. Their positions and
  // sizes are estimates from the October 2026 photographs.
  if(b.kit.has?.('Seoul foliage')){
    const rng=random(709)
    for(const [l,r] of [[-70,jangamHallSpan[0]-4],[jangamHallSpan[1]+4,70]])
      for(let t=l;t<=r;t+=6.2+rng()*2.6){
        const p=b.coord(at(t),back+s*(3+rng()*.7),ground)
        tree(b,p.x,p.y,p.z,8.2+rng()*2.2,rng,4.4)
      }
  }
  const near=s*1.06,outer=back+s*.48
  // Milky panels on white steel. The purlins and rafters were seen in the
  // October 2026 photographs; their spacing is estimated.
  b.sweep('glass',a,z,[[near,4.93],[outer,4.68]],0xe4ebe8)
  b.sweep('glass',a,z,[[outer,4.65],[near,4.9]],0xd3dad7)
  for(let i=0;i<=5;i++){
    const x=near+(outer-near)*i/5,y=4.82-.25*i/5
    b.sweep('base',a,z,[[x-.035,y-.05],[x-.035,y+.05],[x+.035,y+.05],[x+.035,y-.05]],0xe2e2dc)
  }
  for(let t=1-st.half;t<st.half;t+=2.04)
    b.rod('base',b.coord(at(t),near,4.86),b.coord(at(t),outer,4.61),.03,0xe2e2dc,.05)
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
    const bay=at(jangamExit[1]+bayWidth/2)
    b.box('base',bay,back+s*.09,f+1.66,.18,3.32,bayWidth,0xdcc9c6)
    tiles(b,(u,y)=>b.coord(bay+u*s,back-s*.004,y),-bayWidth/2,bayWidth/2,f,f+3.32)
    for(const k of [-1,1]){
      const d=bay+k*1.44
      b.box('paint',d,back-s*.25,f+.45,.476,.069,2.74,seat)
      b.box('paint',d,back-s*.039,f+.83,.078,.16,2.74,seat)
      for(const end of [-1,1])b.box('steel',d+end*1.07,back-s*.2,f+.218,.268,.436,.055,steel)
    }
    b.box('base',bay,back-s*.004,f+2.16,.012,.338,bayWidth,jangamStrip)
    b.face(labels.nameFor(false),bay,back-s*.022,f+2.05,4.32,2.07,-s*Math.PI/2)
  }
  jangamHall(b,st,back,f,ground,labels)
  supports(a,z,d=>support(b,d,[0],start,end))
}
