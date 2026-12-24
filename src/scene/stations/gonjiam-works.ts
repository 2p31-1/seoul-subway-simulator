import type {Course} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {railFoot} from '../rail-ground.ts'
import {gapAt} from '../way.ts'

// 곤지암역과 첫 굴 사이 왼쪽의 공장들. 지도에는 없고 운전실 영상
// y1SC3C0GhiI 1440–1461초에만 보인다. 자리는 지도에 있는 다리의 앞뒤 끝과
// 굴 입구를 지나는 시각에서, 크기는 화각에서 어림했다. from과 to는 곤지암
// 정차 위치에서 여주 쪽으로, near와 far는 왼쪽 선로에서 바깥으로 잰 거리다.
type Shed={from:number,to:number,near:number,far:number,eave:number,ridge:number,roof:number,wall:number,along?:true}
const sheds:Shed[]=[
  {from:868,to:900,near:18,far:52,eave:2.6,ridge:6.4,roof:0x4f9a7c,wall:0xc8cbb8,along:true},
  {from:962,to:990,near:12.5,far:46,eave:.6,ridge:3.2,roof:0x8db4c8,wall:0xddd8b8},
  {from:1006,to:1034,near:50,far:98,eave:7.6,ridge:9.6,roof:0x8a3b3a,wall:0x5d626c},
  {from:1040,to:1060,near:33,far:46,eave:4.6,ridge:6.6,roof:0xb8bdb8,wall:0xe0e2dc,along:true},
  {from:998,to:1084,near:11,far:30,eave:.5,ridge:3.4,roof:0x9fabb0,wall:0x9fb0b8,along:true}
]
const factory={from:1416,to:1472,near:12.5,far:36,band:6,top:12}

export const worksSite=(c:Course)=>{
  const st=c.line.code==='Kh'?c.stations.find(s=>s.stop.code==='K415'):undefined
  return st&&{st,d:(t:number)=>st.d+c.dir*t,
    x:(d:number,out:number)=>c.dir>0?-out:gapAt(c,d)+out}
}
export function gonjiamWorks(b:Batch,a:number,z:number){
  const c=b.course,site=worksSite(c)
  if(!site)return
  const p=(t:number,out:number,y:number)=>b.coord(site.d(t),site.x(site.d(t),out),y)
  const foot=(t:number,out:number)=>Math.min(-2,railFoot(c,site.d(t),site.x(site.d(t),out),-5,4,4))-.5
  const mine=(from:number,to:number)=>{const d=site.d((from+to)/2);return d>=a&&d<z}
  for(const s of sheds){
    if(!mine(s.from,s.to))continue
    const low=foot((s.from+s.to)/2,s.near),mt=(s.from+s.to)/2,mo=(s.near+s.far)/2
    const wall=(t:number,o:number,u:number,v:number)=>b.quad('base',p(t,o,low),p(u,v,low),p(u,v,s.eave),p(t,o,s.eave),s.wall)
    wall(s.from,s.near,s.to,s.near);wall(s.from,s.far,s.to,s.far)
    wall(s.from,s.near,s.from,s.far);wall(s.to,s.near,s.to,s.far)
    // Ridge along the track or across it, with the gables closed.
    if(s.along){
      for(const o of [s.near,s.far])b.quad('steel',p(s.from-.5,o+(o<mo?-.6:.6),s.eave-.1),p(s.to+.5,o+(o<mo?-.6:.6),s.eave-.1),p(s.to+.5,mo,s.ridge),p(s.from-.5,mo,s.ridge),s.roof)
      for(const t of [s.from,s.to])b.quad('base',p(t,s.near,s.eave),p(t,s.far,s.eave),p(t,mo,s.ridge),p(t,mo,s.ridge),s.wall)
      for(let t=s.from+4;t<s.to-2;t+=7){
        b.box('steel',site.d(t),site.x(site.d(t),s.near-.03),s.eave-1.5,.05,1,1.9,0x39454c)
        b.box('paint',site.d(t),site.x(site.d(t),s.near-.06),s.eave-1.5,.05,1.1,.08,0xe4e6e4)
      }
    }else{
      for(const t of [s.from,s.to])b.quad('steel',p(t+(t<mt?-.6:.6),s.near-.5,s.eave-.1),p(t+(t<mt?-.6:.6),s.far+.5,s.eave-.1),p(mt,s.far+.5,s.ridge),p(mt,s.near-.5,s.ridge),s.roof)
      for(const o of [s.near,s.far])b.quad('base',p(s.from,o,s.eave),p(s.to,o,s.eave),p(mt,o,s.ridge),p(mt,o,s.ridge),s.wall)
      for(const q of [.25,.55,.8]){
        const o=s.near+(s.far-s.near)*q,d=site.d(mt)
        b.pole('steel',d,site.x(d,o),s.ridge+.35,.45,.9,0x5f93b4)
      }
      for(let o=s.near+4;o<s.far-2;o+=6)b.box('steel',site.d(s.from-.04),site.x(site.d(s.from),o),s.eave-2,2,.8,.05,0x39454c)
    }
  }
  if(!mine(factory.from,factory.to))return
  const {from,to,near,far,band,top}=factory,d=site.d((from+to)/2),low=foot((from+to)/2,near)
  const cream=0xefe3bd,orange=0xd98a45,lime=0xb7dca0,blue=0x3f78b4,grey=0x8f989d
  // Plain walls: cream below, orange above, and a white corner at the far end.
  const face=(t:number,o:number,u:number,v:number,y:number,h:number,color:number,lift=0)=>
    b.quad('base',p(t,o-lift,y),p(u,v-lift,y),p(u,v-lift,h),p(t,o-lift,h),color)
  for(const [t,o,u,v] of [[from,near,to,near],[from,near,from,far],[to,near,to,far],[from,far,to,far]]){
    face(t,o,u,v,low,band,cream);face(t,o,u,v,band,top,orange)
  }
  b.quad('base',p(from,near,top),p(to,near,top),p(to,far,top),p(from,far,top),0xb9b4a8)
  face(to-9,near,to,near,band,top-1,0xeeeee6,.04)
  // Lime stair tower on the far side of the front.
  const td=site.d(from+3),tx=site.x(td,far+4)
  b.box('base',td,tx,(low+14.6)/2,8,14.6-low,9,lime)
  // Two framed windows look towards the station.
  for(const o of [near+5,near+12]){
    const e=site.d(from-.08),x=site.x(e,o)
    b.box('paint',e,x,8.6,3.4,3.8,.12,0x2f4a63);b.box('steel',site.d(from-.16),x,8.6,2.5,2.9,.08,0x9fc0d2)
  }
  // Loading bays under a long canopy with blue signs, and fans above them.
  for(let t=from+5;t<to-6;t+=8.5){
    const e=site.d(t),x=(o:number)=>site.x(e,near-o)
    b.box('steel',e,x(.05),1,.08,5.4,4.6,grey)
    b.box('paint',e,x(.1),5,.1,1.1,2.6,blue)
    b.box('steel',site.d(t+3),x(.5),8.4,1,1.4,1.1,0xaebfc9)
  }
  b.box('steel',d,site.x(d,near-1.1),4.1,2.2,.3,to-from-6,0x5c7790)
  b.box('cement',d,site.x(d,near-.9),(low-1.6)/2,1.8,-1.6-low,to-from-6,0xc9c7bf)
  for(const t of [from+2,(from+to)/2,to-10])b.pole('steel',site.d(t),site.x(site.d(t),near-.12),(low+top)/2,.09,top-low,0xe6e6e0)
}
