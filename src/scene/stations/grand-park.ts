import type {Platform} from '../../course.ts'
import {PI,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import {railStreet} from '../rail-ground.ts'
import {stone} from './incheon2.ts'

// Footbridge of Incheon Grand Park Station to exits 2 and 3 on the far
// pavement of the divided road. Commons, ITC-Incheon_Grand_Park_Stn-Exit_2
// and the series 인천대공원역_2번_출입구, _3번_출입구, _육교_위: steel box
// girder, arched green glazing, a flight one way and escalators the other,
// a lift behind the landing. The mapped position of exit 2 fixes the place;
// the level follows from the headroom over the road. Sizes are estimates.
const steel=0xaeb6b5,green=0x5f8f7d,sheet=0xb4c4b8,white=0xe2e6e3,dark=0x34363a
const deck=-2.05,near=8.6,landing=[40.4,45] as const,line=[27.3,30.9] as const

export function grandParkBridge(b:Batch,st:Platform,c:number){
  // The road lies on the same side in the world, whichever way the layout runs.
  const dir=b.course.dir,side=dir*b.course.layoutSign(st.d)
  const at=(t:number)=>st.d+t*dir,x=(u:number)=>c-side*u
  const p=(t:number,u:number,h:number)=>b.coord(at(t),x(u),h)
  const box=(key:string,t:number,u:number,h:number,w:number,k:number,l:number,color:number|ReturnType<typeof stone>)=>b.box(key,at(t),x(u),h,w,k,l,color)
  const sign:Sign=(key,t,u,h,w,k,yaw)=>b.face(key,at(t),x(u),h,w,k,yaw)
  const mid=(line[0]+line[1])/2,centre=(landing[0]+landing[1])/2
  const ground=(t:number,u:number)=>railStreet(b.course,at(t),x(u),-7.4)

  // White link from the end of the ticket hall.
  box('base',26.8,6.7,-.95,3.8,4.1,8.8,white)
  box('glass',mid,8.63,-.75,.05,2.3,2.5,0x8fb7b0)
  // Girder, deck and the pier on the central reservation.
  const span=landing[0]-near
  box('base',mid,near+span/2,deck-.68,span,.9,2.1,steel)
  box('cement',mid,near+span/2,deck-.12,span,.24,3.6,0xb4b4ae)
  box('cement',mid,centre,deck-.2,landing[1]-landing[0],.4,4.6,0xb4b4ae)
  const pier=(t:number,u:number,w:number)=>{
    const foot=ground(t,u)-.8,top=deck-.4
    box('column',t,u,(top+foot)/2,w,top-foot,w,0xc4c6c2)
  }
  pier(mid,22.9,.95)
  for(const t of line)for(const u of [41,44.4])pier(t,u,.55)
  // Arched glazing over the crossing.
  const arch=(i:number)=>{const q=PI*(.12+.76*i/4);return [mid-2*Math.cos(q),deck+2.15+1.05*Math.sin(q)] as const}
  for(let i=0;i<4;i++){
    const [t,h]=arch(i),[v,k]=arch(i+1)
    // The green sheet over the walkway reads as solid from the road.
    b.quad(i%3?'base':'glass',p(t,near,h),p(t,landing[0],h),p(v,landing[0],k),p(v,near,k),i%3?0x58a894:0x4fa08e)
  }
  const bays=7
  for(let i=0;i<=bays;i++){
    const u=near+.1+(span-.2)*i/bays
    for(const t of line)b.rod('paint',p(t,u,deck),p(t,u,deck+2.6),.05,green)
    for(let j=0;j<4;j++){const [t,h]=arch(j),[v,k]=arch(j+1);b.rod('paint',p(t,u,h),p(v,u,k),.04,green)}
  }
  for(const t of line){
    for(const h of [.18,.62,1.12])b.rod('steel',p(t,near,deck+h),p(t,landing[0],deck+h),.028,steel)
    box('glass',t,near+span/2,deck+.6,span,.8,.03,0xa9c8c2)
  }
  // Roof and corner posts of the landing, open towards the bridge.
  box('base',mid,centre,deck+2.95,5,.16,5.2,sheet)
  box('paint',mid,centre,deck+2.82,5.04,.14,5.24,green)
  for(const t of [27,31.2])for(const u of [40.6,44.8])b.rod('paint',p(t,u,deck),p(t,u,deck+2.8),.07,green)
  for(const h of [.62,1.12])b.rod('steel',p(26.9,45,deck+h),p(31.3,45,deck+h),.028,steel)
  // Lift behind the landing.
  const lift=ground(mid,46.2)-.3,head=deck+3.4
  box('base',mid,46.2,(lift+deck)/2,2.3,deck-lift,2.5,0xcfd3d1)
  box('glass',mid,46.2,(deck+head)/2,2.2,head-deck,2.4,0x8fb7b0)
  box('base',mid,46.2,head+.1,2.4,.2,2.6,steel)
  for(const [from,to,exit] of [[26.8,17,'2'],[31.4,42.3,'3']] as const)flight(b,p,box,ground,sign,from,to,exit)
}

type Point=(t:number,u:number,h:number)=>ReturnType<Batch['coord']>
type Box=(key:string,t:number,u:number,h:number,w:number,k:number,l:number,color:number|ReturnType<typeof stone>)=>void
type Sign=(key:string,t:number,u:number,h:number,w:number,k:number,yaw:number)=>void
const inner=41.35,outer=44.45

function flight(b:Batch,p:Point,box:Box,ground:(t:number,u:number)=>number,sign:Sign,from:number,to:number,exit:string){
  const s=Math.sign(to-from),u=(inner+outer)/2,foot=ground(to,u)+.12
  const h=(t:number)=>deck+(foot-deck)*(t-from)/(to-from)
  const plate=(key:string,q:number,low:number,high:number,color:number)=>
    b.quad(key,p(from,q,h(from)+low),p(to,q,foot+low),p(to,q,foot+high),p(from,q,h(from)+high),color)
  if(exit==='2'){
    const n=22
    for(let i=0;i<n;i++){
      const t=from+(to-from)*(i+.5)/n
      box('granite',t,u,h(t)-.1,2.9,.2,Math.abs(to-from)/n+.02,stone(0xb9b7b1,3.4))
    }
  }else for(const k of [-.72,.72]){
    const q=u+k
    b.quad('rubber',p(from,q-.5,h(from)+.02),p(from,q+.5,h(from)+.02),p(to,q+.5,foot+.02),p(to,q-.5,foot+.02),0x35383a)
    for(const e of [-.58,.58]){
      plate('steel',q+e,-.1,.7,0xb9bdbe)
      b.rod('rubber',p(from,q+e,h(from)+.95),p(to,q+e,foot+.95),.05,0x202325)
    }
  }
  b.quad('base',p(from,inner,h(from)-.55),p(to,inner,foot-.12),p(to,outer,foot-.12),p(from,outer,h(from)-.55),0xa7aca9)
  forecourt(b,p,ground,to,to+s*6.5,inner-1.9,outer+.6)
  // The covering keeps parallel to the flight and levels out at the foot.
  const eave=to+s*1.9
  for(const w of [inner-.2,outer+.2]){
    for(const o of [-.06,.06])plate('base',w+o,-.55,.08,steel)
    b.rod('paint',p(from,w,h(from)+2.75),p(to,w,foot+2.75),.05,green)
    b.rod('paint',p(to,w,foot+2.75),p(eave,w,foot+2.75),.05,green)
    for(const y of [.62,1.08])b.rod('steel',p(from,w,h(from)+y),p(to,w,foot+y),.025,steel)
    for(let i=1;i<=3;i++){const t=from+(to-from)*i/3;b.rod('paint',p(t,w,h(t)-.1),p(t,w,h(t)+2.75),.06,green)}
    b.rod('paint',p(eave-s*.1,w,foot),p(eave-s*.1,w,foot+2.75),.07,green)
  }
  const a=inner-.4,z=outer+.4
  for(const lift of [2.86,2.94]){
    b.quad('base',p(from,a,h(from)+lift),p(from,z,h(from)+lift),p(to,z,foot+lift),p(to,a,foot+lift),sheet)
    b.quad('base',p(to,a,foot+lift),p(to,z,foot+lift),p(eave,z,foot+lift),p(eave,a,foot+lift),sheet)
  }
  // Dark fascia with the station name, and the pillar beside the mouth.
  const yaw=s*b.course.dir>0?PI:0,[name,post]=exitBoards(b,'인천대공원','Incheon Grand Park',exit)
  box('rubber',eave,u,foot+2.72,4,.5,.16,dark)
  sign(name,eave+s*.09,u,foot+2.72,3.9,.488,yaw)
  const q=inner-1.1,t=eave+s*2.4,base=ground(t,q)
  box('steel',t,q,base+1.95,.42,3.9,.42,0x8b8e90)
  for(const k of [-1,1])sign(post,t+k*.215,q,base+1.95,.42,3.9,k*b.course.dir>0?PI:0)
}

/** Greenish pavers in front of a flight, laid on the slope of the ground. */
export function forecourt(b:Batch,p:Point,ground:(t:number,u:number)=>number,from:number,to:number,u0:number,u1:number){
  const n=4,q=(i:number,j:number)=>{
    const t=from+(to-from)*i/n,u=u0+(u1-u0)*j/2;return p(t,u,ground(t,u)+.07)
  }
  for(let i=0;i<n;i++)for(let j=0;j<2;j++)b.quad('tile',q(i,j),q(i+1,j),q(i+1,j+1),q(i,j+1),0x93a598,1.2)
}

// Station name over the mouth of an exit and on the pillar beside it, as
// photographed at the elevated stations of Incheon Line 2.
export function exitBoards(b:Batch,ko:string,en:string,exit:string){
  const name=en+' exit '+exit,post=name+' pillar'
  if(!b.kit.has(name))b.kit.sign(name,canvasMap(512,64,(c,w,k)=>{
    c.fillStyle='#34363a';c.fillRect(0,0,w,k)
    c.fillStyle='#f2a900';c.beginPath();c.arc(36,32,20,0,7);c.fill();c.fillRect(w-58,8,48,48)
    c.textBaseline='middle';c.textAlign='left';c.fillStyle='#ffffff'
    c.font='700 34px Seoul,sans-serif';c.fillText(ko,76,34)
    c.font='500 19px Seoul,sans-serif';c.fillText(en,264,34)
    c.textAlign='center';c.fillStyle='#34363a';c.font='700 36px Seoul,sans-serif';c.fillText(exit,w-34,34)
  }))
  if(!b.kit.has(post))b.kit.sign(post,canvasMap(96,768,(c,w,k)=>{
    c.fillStyle='#8b8e90';c.fillRect(0,0,w,k);c.fillStyle='#303236';c.fillRect(0,96,w,430)
    c.fillStyle='#ee8a1e';c.fillRect(0,0,w,96)
    c.textAlign='center';c.textBaseline='middle';c.fillStyle='#ffffff'
    c.fillRect(30,22,36,44);c.fillStyle='#ee8a1e';c.fillRect(36,28,24,16)
    c.fillStyle='#ffca34';c.font='700 58px Seoul,sans-serif';c.fillText(exit,48,142)
    c.fillStyle='#ffffff';c.font='700 50px Seoul,sans-serif'
    ;[...ko].forEach((ch,i)=>c.fillText(ch,48,214+i*56))
  }))
  b.ownSign(name);b.ownSign(post)
  return [name,post] as const
}
