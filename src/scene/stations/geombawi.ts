import type {Platform} from '../../course.ts'
import {HALF,PI,type Batch} from '../geometry.ts'
import {railStreet} from '../rail-ground.ts'
import {geombawiExit4} from './geombawi-exit4.ts'
import {exitBoards,forecourt} from './grand-park.ts'
import {stone} from './incheon2.ts'

// Side passages of Geombawi Station, from Naver blog views of its four
// exits. Exits 1 and 2 are open granite stairs meeting at a landing on the
// hillside; exit 3 climbs to a white box across the road. The stairs start
// behind the mapped positions of exits 2 and 3. The closed way to exit 4
// leaves the same box. All sizes beyond those positions are estimates.
const steel=0xb3b1aa,white=0xe4e5e2,concrete=0xb1b0a9,dark=0x3b4240
const deck=-2.05,near=9.3,line=[-19.6,-15] as const
export const geombawiStairs=[
  {exit:'2',u:19.2,from:-15,to:-4.7},{exit:'1',u:19.2,from:-19.6,to:-29.9},{exit:'3',u:-17.2,from:-15,to:-4.7}
] as const

export function geombawiPassages(b:Batch,st:Platform,c:number){
  geombawiExit4(b,st,deck)
  const dir=b.course.dir,side=dir*b.course.layoutSign(st.d)
  const at=(t:number)=>st.d+t*dir,x=(u:number)=>c-side*u
  const p=(t:number,u:number,h:number)=>b.coord(at(t),x(u),h)
  const box=(key:string,t:number,u:number,h:number,w:number,k:number,l:number,color:number|ReturnType<typeof stone>)=>b.box(key,at(t),x(u),h,w,k,l,color)
  const ground=(t:number,u:number)=>railStreet(b.course,at(t),x(u),-7.4)
  const mid=(line[0]+line[1])/2,long=line[1]-line[0],half=1.55
  // Balusters between two rails, level or beside a flight.
  const fence=(t0:number,u0:number,h0:number,t1:number,u1:number,h1:number)=>{
    const n=Math.max(2,Math.round(Math.hypot(t1-t0,u1-u0)/.24))
    for(const h of [.16,1.08])b.rod('steel',p(t0,u0,h0+h),p(t1,u1,h1+h),h>1?.032:.022,steel)
    for(let i=0;i<=n;i++){
      // Thin strips; every eighth one is a post.
      const w=(i%8?.014:.035)/Math.hypot(t1-t0,u1-u0)
      const q=(e:number,h:number)=>{const k=i/n+e*w;return p(t0+(t1-t0)*k,u0+(u1-u0)*k,h0+(h1-h0)*k+h)}
      b.quad('steel',q(-1,0),q(1,0),q(1,1.08),q(-1,1.08),steel)
    }
  }
  for(const s of [1,-1]){
    const u=s>0?19.2:-17.2,far=Math.abs(u)+half,span=far-near,centre=s*(near+span/2)
    box('cement',mid,centre,deck-.15,span,.3,long,concrete)
    for(const t of [line[0]+.7,line[1]-.7])box('base',t,centre,deck-.6,span,.6,.5,0xc3c1b8)
    for(const t of [line[0]+.7,line[1]-.7]){
      const foot=ground(t,u)-.8,top=deck-.3
      box('column',t,s*(far-.6),(top+foot)/2,.6,top-foot,.6,0xc4c2ba)
    }
    // Glazed door in the side of the station building.
    box('glass',mid,s*(near+.03),deck+1.35,.06,2.7,3.4,0x8ea9aa)
    for(const k of [-1.7,-.57,.57,1.7])box('paint',mid+k,s*(near+.07),deck+1.35,.1,2.7,.07,white)
    box('base',mid,s*(near+1),deck+2.98,2.2,.24,long,white)
    const inner=s*(far-2*half)
    if(s>0){
      fence(line[0],s*(near+.1),deck,line[0],inner,deck);fence(line[1],s*(near+.1),deck,line[1],inner,deck)
      fence(line[0],s*far,deck,line[1],s*far,deck)
      continue
    }
    // White box over the way to exit 3, with green glass along its flanks.
    box('base',mid,centre,deck+3.02,span+.2,.36,long+.2,white)
    box('paint',mid,centre,deck+2.82,span-.1,.04,long-.1,0x8d9088)
    for(const [t,from,to] of [[line[0],near,far-2*half],[line[1],near,far-2*half]] as const){
      const m=s*(from+to)/2,w=to-from
      box('glass',t,m,deck+1.75,w,2.1,.06,0x9dbdb3);box('base',t,m,deck+.35,w,.7,.14,white)
      for(let i=0;i<=3;i++)box('base',t,s*(from+w*i/3),deck+1.42,.12,2.84,.16,white)
    }
    box('glass',mid,s*far,deck+1.75,.06,2.1,long,0x9dbdb3);box('base',mid,s*far,deck+.35,.14,.7,long,white)
    for(const t of line)for(const e of [far,far-2*half])box('base',t,s*e,deck+1.42,.22,2.84,.22,white)
    const [name]=exitBoards(b,'검바위','Geombawi','3')
    box('rubber',line[1]+.14,u,deck+3.02,2.72,.38,.08,0x34363a)
    b.face(name,at(line[1]+.19),x(u),deck+3.02,2.64,.33,dir>0?PI:0)
  }
  for(const {exit,u,from,to} of geombawiStairs){
    const s=Math.sign(to-from),foot=ground(to,u)+.12,n=Math.round((deck-foot)/.17),run=Math.abs(to-from)/n
    const h=(t:number)=>deck+(foot-deck)*(t-from)/(to-from)
    const tread=stone(0xc0bdb5,3.4),riser=stone(0x9d9a93,3.4),flip=-1.25*s
    for(let i=0;i<n;i++){
      const t=from+s*run*i,v=t+s*run,y=deck-(deck-foot)*(i+1)/n,up=y+(deck-foot)/n
      b.quad('granite',p(t,u-flip,y),p(t,u+flip,y),p(v,u+flip,y),p(v,u-flip,y),tread)
      b.quad('granite',p(t,u-flip,y),p(t,u-flip,up),p(t,u+flip,up),p(t,u+flip,y),riser)
    }
    b.quad('cement',p(from,u-1.25,h(from)-.5),p(to,u-1.25,foot-.24),p(to,u+1.25,foot-.24),p(from,u+1.25,h(from)-.5),0x77766f)
    for(const o of [-1.33,1.33]){
      // Pale stringers carry the balustrade on both flanks.
      for(const k of [-.09,.09])b.quad('base',p(from,u+o+k,deck-.55),p(to,u+o+k,foot-.3),p(to,u+o+k,foot+.24),p(from,u+o+k,deck+.12),0xc9c7bd)
      b.quad('base',p(from,u+o-.09,deck+.12),p(to,u+o-.09,foot+.24),p(to,u+o+.09,foot+.24),p(from,u+o+.09,deck+.12),0xc9c7bd)
      fence(from,u+o,deck+.1,to,u+o,foot+.2)
    }
    const lamp=to-s*.2,q=u+(u>0?1.72:-1.72),base=ground(lamp,q)-.1
    b.rod('paint',p(lamp,q,base),p(lamp,q,base+4.6),.06,dark);b.rod('paint',p(lamp,q,base),p(lamp,q,base+.7),.12,dark)
    b.rod('paint',p(lamp,q,base+4.5),p(lamp-s*.75,q,base+4.75),.035,dark)
    for(const [y,w] of [[4.32,.24],[4.46,.34],[4.6,.24]] as const)box('base',lamp-s*.75,q,base+y,w,.14,w,0xe9ece8)
    forecourt(b,p,ground,to,to+s*4.5,u-2.6,u+2.6)
    // The numbered pillar at the foot of the flight.
    const [,post]=exitBoards(b,'검바위','Geombawi',exit),t=to+s*1.4,e=u-2.1,g=ground(t,e)
    box('steel',t,e,g+1.95,.42,3.9,.42,0x8b8e90)
    for(const k of [-1,1]){
      b.face(post,at(t+k*.215),x(e),g+1.95,.42,3.9,k*dir>0?PI:0)
      b.face(post,at(t),x(e+k*.215),g+1.95,.42,3.9,-k*side*HALF)
    }
  }
}
