import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {vergeLand} from '../verge.ts'
import {canvasMap} from '../materials.ts'
import {stationFont} from '../koreanSigns.ts'

// Street stairs of the U Line: a straight covered flight at each end of the
// hall, a grey and amber board across its mouth and an amber pole on the
// pavement (photographs 43833, 44699, 44705, 44715 and 43849). Which end holds
// which exit, and the run of the flight, are estimates.
const amber=0xe39a25,slate=0x55565b,sky=0x2e86c4,rail=0xe4e7e8
/** Exits already drawn from the map as street entrances. */
const mapped=['U110','U113','U117']

function plate(b:Batch,st:Platform,exit:number,pole:boolean){
  const key='U Line '+(pole?'pole ':'exit ')+exit+' '+st.stop.code
  if(typeof document==='undefined')return key
  const name=st.stop.name.replace('경전철',''),w=pole?96:512,h=pole?448:104
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(w,h,(g,w,h)=>{
    g.textAlign='center';g.textBaseline='middle'
    if(pole){
      g.fillStyle='#e39a25';g.fillRect(0,0,w,h)
      g.fillStyle='#3d3c40';g.fillRect(12,14,w-24,262)
      g.fillStyle='#fff'
      const rows=[...name],step=Math.min(46,236/rows.length)
      rows.forEach((s,i)=>{
        g.font=`700 ${Math.min(40,step*.92)}px `+stationFont(false,name)
        g.fillText(s,w/2,34+step*(i+.5),w-30)
      })
      g.fillStyle='#3d3c40'
      g.font='800 72px '+stationFont(false,'1');g.fillText(String(exit),w/2,326)
      g.font='700 20px '+stationFont(false,'출입구');g.fillText('출입구',w/2,376,w-10)
      return
    }
    g.fillStyle='#55565b';g.fillRect(0,0,w*.27,h)
    g.fillStyle='#e39a25';g.fillRect(w*.27,0,w*.73,h)
    g.fillStyle='#fff';g.font='700 78px '+stationFont(false,'1');g.fillText(String(exit),w*.075,h/2+3)
    g.font='600 25px '+stationFont(false,'출입구');g.fillText('출입구',w*.185,h*.4,80)
    g.font='500 15px '+stationFont(false,'Exit');g.fillText('Exit',w*.185,h*.68,80)
    g.fillStyle='#26252a'
    g.font='800 56px '+stationFont(false,name);g.fillText(name,w*.53,h/2+3,w*.42)
    g.font='600 17px '+stationFont(false,st.stop.en);g.fillText(st.stop.en,w*.86,h/2,w*.24)
  }))
  b.ownSign(key)
  return key
}

export function uLineStreet(b:Batch,st:Platform,lo:number,hi:number,a:number,z:number,base:number){
  const c=b.course,land=vergeLand.get(c)
  const ground=(d:number,x:number)=>{
    const p=c.frame(d),q=x*c.layoutSign(d)
    return (land?.ground?.(p.x-p.dz*q,p.z+p.dx*q)??p.y-11)-p.y
  }
  for(const s of [-1,1]){
    const exit=c.dir*s>0?1:2
    if(exit===2&&mapped.includes(st.stop.code))continue
    const top=s>0?z+.34:a-.34,x=s>0?hi-1.35:lo+1.35,wide=2.3
    const at=(t:number)=>top+s*t
    // Two passes settle the foot on ground that slopes along the street.
    let run=8
    for(let i=0;i<2;i++)run=Math.max(3,(base-ground(at(1.8+run),x))/.56)
    const foot=ground(at(1.8+run),x),rise=base-foot
    if(rise<1.6||rise>9)continue
    b.quad('rubber',b.coord(top+s*.01,x-1,base+.05),b.coord(top+s*.01,x+1,base+.05),b.coord(top+s*.01,x+1,base+2.4),b.coord(top+s*.01,x-1,base+2.4),0x263036)
    b.box('cement',at(.9),x,base-.14,wide+.3,.28,1.84,0xaeb0ae)
    const n=Math.round(rise/.172)
    for(let i=0;i<n;i++)b.box('cement',at(1.8+run*(i+.5)/n),x,base-rise*(i+.5)/n-.16,wide,.32,run/n+.02,i%2?0x6f7070:0x7a7b7a)
    const line=(q:number,y:number,color:number,r:number,key='steel')=>{
      b.rod(key,b.coord(at(0),x+q,base+y),b.coord(at(1.8),x+q,base+y),r,color,r<.05?.05:0)
      b.rod(key,b.coord(at(1.8),x+q,base+y),b.coord(at(1.8+run),x+q,foot+y),r,color,r<.05?.05:0)
    }
    const h=2.55
    for(const k of [-1,1]){
      const q=k*(wide/2+.08)
      line(q,-.16,0xb9bcbc,.17,'cement')
      for(const y of [.35,.65,.95])line(q,y,rail,.028)
      line(q,h,rail,.06,'paint')
      for(let i=0;i<=6;i++){
        const t=1.8+run*i/6,y=base-rise*i/6
        b.box('paint',at(t),x+q,y+h/2,.08,h,.08,rail)
      }
      b.box('paint',at(.1),x+q,base+h/2,.08,h,.08,rail)
      // Blue glass beside the lowest steps.
      const e=1.8+run*.72,f=base-rise*.72,m=1.8+run
      const p=[b.coord(at(e),x+q,f+1.1),b.coord(at(m),x+q,foot+1.1),b.coord(at(m),x+q,foot+h),b.coord(at(e),x+q,f+h)] as const
      b.quad('glass',p[0],p[1],p[2],p[3],sky);b.quad('glass',p[3],p[2],p[1],p[0],sky)
    }
    // Translucent roof along the flight, then the framed head at the mouth.
    const roof=(t:number,v:number,y:number,u:number,color:number)=>{
      const p=[b.coord(at(t),x-wide/2-.1,y),b.coord(at(v),x-wide/2-.1,u),b.coord(at(v),x+wide/2+.1,u),b.coord(at(t),x+wide/2+.1,y)] as const
      b.quad('glass',p[0],p[1],p[2],p[3],color);b.quad('glass',p[3],p[2],p[1],p[0],color)
    }
    roof(0,1.8,base+h+.05,base+h+.05,0xb9d3df)
    roof(1.8,1.8+run*.8,base+h+.05,base-rise*.8+h+.05,0xb9d3df)
    const mouth=1.8+run+.9,y=foot+h+.35
    roof(1.8+run*.62,mouth,y,y,sky)
    for(const k of [-1,1])b.box('paint',at((1.8+run*.62+mouth)/2),x+k*(wide/2+.16),y,.12,.16,mouth-1.8-run*.62,0x6b7277)
    for(let i=0;i<4;i++)b.box('paint',at(1.8+run*.62+(mouth-1.8-run*.62)*(i+.5)/4),x,y-.03,wide+.3,.1,.07,0x6b7277)
    b.box('paint',at(mouth),x-0,y+.03,wide+.9,.62,.42,slate)
    for(const k of [-1,1])b.box('paint',at(mouth-.1),x+k*(wide/2+.16),(foot+y)/2,.14,y-foot+.4,.14,0x8f9699)
    b.face(plate(b,st,exit,false),at(mouth+.22),x,y+.03,wide+.86,.59,s>0?Math.PI:0)
    // Pole on the outer side of the mouth.
    const px=x+s*2.15,pd=at(mouth+1.1),g=ground(pd,px)
    b.box('paint',pd,px,g+1.65,.66,3.7,.2,amber)
    for(const k of [-1,1])b.face(plate(b,st,exit,true),pd+k*.105,px,g+1.75,.64,2.98,k>0?Math.PI:0)
  }
}
