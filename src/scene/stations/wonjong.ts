import type {Platform} from '../../course.ts'
import {HALF,PI,tint,type Batch} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import type {signs} from '../signs.ts'
import {stationHall} from '../concourse.ts'
import {access,hallSill,hood,lid,type X} from './incheon2-underground.ts'
import {seat,stone} from './incheon2.ts'

// Commons, 20230701 and 20260703 원종역 승강장. Each island serves one
// direction from both faces. A lower ceiling with a winding edge runs along
// the middle and hides the lamps that wash the raised strips over the doors.
// No posts stand on the platform. Dimensions and the plan of the stairs are
// estimates.
// The bank lies as at the other underground stations of the line, where the
// ticket hall looks for it.
const bank=25,mouth=10.5,half=1.55
/** Width of the opening over the stairs. It lies 5 cm right of the middle. */
export const wonjongWell=2*half-.1

export function wonjongInterior(b:Batch,st:Platform,aprons:Apron[],labels:ReturnType<typeof signs>,
  a:number,z:number,f:number,y:number){
  const dir=b.course.dir,route=b.course.line.code,id=st.stop.code
  const survey=stationSurvey(route,id),detail=platformDetails(route,id,0)
  const at=(t:number)=>st.d+t*dir,end=Math.min(st.d-a,z-st.d)
  const run=(from:number,to:number,draw:(lo:number,hi:number)=>void)=>{
    const p=at(from),q=at(to);draw(Math.min(p,q),Math.max(p,q))
  }
  const span=(from:number,to:number,pitch:number,draw:(t:number,i:number)=>void)=>{
    for(let i=Math.ceil(from/pitch-1e-6);i*pitch<=to+1e-6;i++)draw(i*pitch,i)
  }
  const beside=(t:number,reach=mouth)=>Math.abs(Math.abs(t)-bank)<reach
  const roof=f+3.62,low=f+3.12,upper=y+2.1
  const white=tint(0xe9e8e4,3.1),pale=tint(detail.ceiling??survey.ceiling??0xbebdbb,1.08),dim=tint(detail.ceiling??survey.ceiling??0xbebdbb,.6)
  const concrete=tint(0x8b918b,1.2)

  // The box around all four tracks, with a row of piers in the middle.
  const left=-2.48,right=aprons[0].left+aprons[1].right-left,axis=(left+right)/2
  lid(b,a,z,left,right,y+.16,[at(-bank),at(bank)],aprons.map(p=>[(p.left+p.right)/2-half+.1,(p.left+p.right)/2+half] as const))
  for(const x of [left,right])b.sweep('cement',a,z,[[x,-.36,.3],[x,1.3,.8],[x,2.7,1],[x,y+.16,.6]],0x9b9d98,2.4)
  b.sweep('cement',a,z,[[axis-.14,y+.16],[axis-.14,y-.62],[axis+.14,y-.62],[axis+.14,y+.16]],concrete,2)
  span(-end+1,end-1,4.2,t=>b.box('cement',at(t),axis,(y-1.03)/2,.28,y-.21,.7,tint(0x8b918b,1.3)))

  for(const [index,p] of aprons.entries()){
    const mid=(p.left+p.right)/2,width=p.right-p.left,face:X=u=>mid+u
    // Half width of the lowered ceiling. The two edges wind independently.
    const lip=(t:number,s:number)=>1.95+.42*Math.sin(t*.21+s*1.1)+.16*Math.sin(t*.47-s)
    if(index)for(const d of [a,z])b.box('cement',d,mid,(y+f)/2,width,y-f,.22,0xa4a8a7)
    for(const s of [-1,1]){
      const x:X=u=>mid+s*(width/2-u),deep=width/2
      hood(b,a,z,x,f,roof,y,{},white)
      // Cove between the hood and the raised strip.
      b.sweep('paint',a,z,[[x(.62),roof-.16],[x(.86),roof-.16],[x(.86),roof-.1]],0xdadbd9)
      b.sweep('strip',a,z,[[x(.62),roof-.012],[x(.84),roof-.012]],0xffffff)
      run(-end,end,(lo,hi)=>b.sweep('light',lo,hi,[[x(.62),roof,1.12],[x(1.7),roof,.9],[x(deep-half),roof,1.12]],pale,1,2.1))
      for(let u=1.45;u<deep-half;u+=.95)b.sweep('paint',a,z,[[x(u),roof-.006],[x(u+.012),roof-.006]],0x77797a)
      span(-end+.4,end-.4,1.2,t=>b.box('paint',at(t),x((.9+deep-lip(t,s))/2),roof-.005,deep-lip(t,s)-.9,.008,.012,0x77797a))
      // The lowered field, its upturned edge and the lamp behind it.
      const step=1.5,count=Math.ceil(2*end/step)
      const q=(t:number,u:number,h:number)=>b.coord(at(t),mid+s*u,h)
      for(let i=0;i<count;i++){
        const t=-end+i*2*end/count,n=-end+(i+1)*2*end/count,m=(t+n)/2
        const u=lip(t,s),v=lip(n,s),open=beside(m)?1.42:0
        b.quad('light',q(t,open,low),q(n,open,low),q(n,v,low),q(t,u,low),dim)
        b.quad('paint',q(t,u,low),q(n,v,low),q(n,v,low+.2),q(t,u,low+.2),0xd4d5d4)
        b.quad('strip',q(t,u-.14,roof-.014),q(n,v-.14,roof-.014),q(n,v+.03,roof-.014),q(t,u+.03,roof-.014),0xffffff)
      }
      // Cross tubes and round diffusers over the doors.
      span(-end+2,end-2,5.6,(t,i)=>{
        const u=(.9+deep-lip(t,s))/2
        b.box('steel',at(t),x(u),roof-.012,1.29,.024,.27,0xb8babb)
        b.box('lamp',at(t),x(u),roof-.03,1.24,.014,.17,0xeaf2ff)
        if(i%2)ring(b,at(t+1.5),x(u),roof)
      })
      // Name boards on the lowered ceiling face the doors.
      for(const t of [-39,-7,7,39]){
        const w=2.3,h=.72,c=low-.46,k=mid+s*.62
        for(const o of [-.8,.8])b.box('rubber',at(t)+o,k,(low+c)/2,.032,low-c,.032,0x24262a)
        b.box('rubber',at(t),k,c,.12,h*.68+.07,w+.07,0x1c2550)
        b.face(labels.nameFor(!!index,(s>0)!==!!index),at(t),k+s*.064,c,w,h*.68,s*HALF)
      }
      for(const t of [-41,-10.5,10.5,41]){
        for(const [key,o,w,h,dark] of [[index?labels.farPlatform??labels.platform:labels.platform,0,2.2,.42,0x1c2550],[labels.led,2.6,1.9,.54,0x15171a]] as const){
          const d=at(t)+o*(t<0?1:-1)*dir,q=x(2.05),c=f+2.72
          for(const e of [-.32,.32])b.box('rubber',d,q+e*w,(roof+c)/2,.032,roof-c,.032,0x24262a)
          b.box('rubber',d,q,c,w+.08,h+.07,.15,dark)
          for(const v of [-1,1])b.face(key,d+v*.082,q,c,w,h,v>0?PI:0)
        }
      }
    }
    span(-end+.6,end-.6,1.2,t=>{
      if(!beside(t,mouth+.3))b.box('paint',at(t),mid,low-.004,lip(t,1)+lip(t,-1)-.2,.006,.012,0x6d6f70)
    })
    for(const u of [-.9,0,.9])for(const [from,to] of [[-end,-bank-mouth],[-bank+mouth,bank-mouth],[bank+mouth,end]])
      run(from,to,(lo,hi)=>b.sweep('paint',lo,hi,[[mid+u,low-.005],[mid+u+.012,low-.005]],0x6d6f70))
    span(-end+2,end-2,5.6,(t,i)=>{
      if(beside(t,mouth+1.6))return
      b.box('steel',at(t),mid+.5,low-.012,1.29,.024,.27,0xb8babb)
      b.box('lamp',at(t),mid+.5,low-.03,1.24,.014,.17,0xeaf2ff)
      if(i%2)ring(b,at(t+1.7),mid-.6,low)
    })

    // Stairs and escalators rise through the lowered ceiling.
    const skip=3.4,middle:X=u=>face(u-skip-half)
    for(const k of [-1,1])access(b,middle,skip+2*half,f,low,upper,t=>at(k*(bank+t)),
      (from,to,draw)=>run(k*(bank+from),k*(bank+to),draw),white,dir*k,false,false,
      k*dir>0&&stationHall(st)?hallSill(f):upper)
    for(const k of [-1,1])for(const j of [-1,1]){
      b.box('bumps',at(k*(bank+j*13.4+(j>0?.7:0))),mid,f+.013,2*half-.3,.025,.3)
    }
    span(-end+3,end-3,6.4,t=>{
      if(!beside(t,13.4))b.box('granite',at(t),mid,f+.004,width-3.4,.007,.62,stone(0x5c5b5e,4))
    })
    for(const t of [-41.2,-4.4,4.4,41.2])for(const s of [-1,1])seat(b,at(t),mid+s*.72,f)
    for(const t of [-1.3,1.3]){
      // Glazed map stand between two posts.
      for(const o of [-1.1,1.1])b.box('steel',at(t*6)+o,mid,f+1.2,.09,2.4,.09,0x55596a)
      b.box('paint',at(t*6),mid,f+1.5,.05,1.36,2.12,tint(0xc3cfc4,1.7))
      for(const s of [-1,1])b.face(labels.map,at(t*6),mid+s*.029,f+1.5,2.06,.52,s*HALF)
    }
    for(const t of [-11.6,11.6])for(const s of [-1,1]){
      const q=mid+s*1.3,c=f+2.66
      for(const o of [-.6,.6])b.box('rubber',at(t),q+o,(low+c)/2,.032,low-c,.032,0x24262a)
      b.box('rubber',at(t),q,c,2.16,.51,.15,0xe9c51d)
      for(const v of [-1,1])b.face(labels.exit,at(t)+v*.082,q,c,2.08,.44,v>0?PI:0)
    }
  }
}

function ring(b:Batch,d:number,x:number,h:number){
  for(const [r,o,c] of [[.32,.012,0x8d9091],[.27,.018,0xb9bab9],[.2,.024,0x8b8d8e],[.17,.03,0xc4c5c4]] as const){
    const g=r*.414,p=(u:number,v:number)=>b.coord(d+u,x+v,h-o)
    b.quad('paint',p(-r,-g),p(-g,-r),p(g,-r),p(r,-g),c)
    b.quad('paint',p(-r,-g),p(r,-g),p(r,g),p(-r,g),c)
    b.quad('paint',p(-r,g),p(r,g),p(g,r),p(-g,r),c)
  }
}
