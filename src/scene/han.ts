import {clamp,mix,smoothstep} from '../lines.ts'
import type {Course,HanCrossing} from '../course.ts'

// Local cross section of the six mapped bridge ways, east to west.
// OSM ways 298992058,311747034,311747058,37928390,315423454,299211069.
// B departs from A on the north bank. A single fixed parallel offset
// cannot represent these spans or the train on either Gyeongin express.
const spread=[[0,14.8],[.134,16.3],[.311,34.5],[.429,44.7],[.673,54],[1,57.8]]
export function hanPosition(h:HanCrossing,d:number){
  return (d-h.north)/(h.south-h.north)
}
export function onHan(c:Course,d:number){
  if(!c.track.han)return false
  const t=hanPosition(c.track.han,d)
  return t>=0&&t<=1
}
// Station section in metres from the midpoint between local tracks.
// OSM rails 380135998, 380135997, 380136000, 380135999, 45121376,
// 299211068 and sidings 380136024 and 298992063.
const noryangjin=[-28,-18,-2.6,2.6,14.8,18.6]
export function hanLayout(c:Course,d:number){
  const h=c.track.han
  if(!h)return
  const y=(d-h.yongsan)*c.dir,n=(d-h.noryangjin)*c.dir
  if(y< -650||n>460)return
  const t=clamp(hanPosition(h,d),0,1)
  let i=1
  while(spread[i][0]<t)i++
  const [a,x]=spread[i-1],[b,z]=spread[i]
  const express=mix(x,z,(t-a)/(b-a))
  const pair=h.road==='main'?4:h.road==='local'?2:0
  const pos=[-express,-10.3-18.1*t,0,4.4-.36*t,17.3+14.9*t,21.2+16*t]
  const isNorth=t===0
  const yard=isNorth?y:n
  // The unmapped ladder among the platform faces is illustrative.
  const blend=smoothstep(116,isNorth?Math.abs(h.north-h.yongsan)-35:Math.abs(h.south-h.noryangjin)-30,isNorth?yard:-yard)
  const fade=1-smoothstep(146,isNorth?624:441,Math.max(0,isNorth?-yard:yard))
  const gauge=noryangjin[pair+1]-noryangjin[pair]
  const approach=isNorth?11.94-8.08*smoothstep(105,216,Math.abs(yard)):mix(3.86,gauge,fade)
  const gap=mix(approach,pos[pair+1]-pos[pair],blend)
  const centre=c.dir*gap/2
  const shift=(pos[pair]+pos[pair+1])/2
  const positions=pos.map((u,j)=>{
    if(j===pair||j===pair+1)return gap*((j-pair)===(c.dir===1?0:1)?0:1)
    const side=j<pair?-1:1,step=j<pair?pair-j:j-pair-1
    const far=isNorth?[10,22,26,38][step-1]:Math.abs(noryangjin[j]-noryangjin[pair]-gauge/2)
    const station=side*mix(gap/2,far,fade)
    return (centre+mix(station,u-shift,blend))*c.dir
  })
  return {positions,pair,gap,y}
}

// Positions of the extra Yongsan platform faces, shared by the yard
// formation, clearance envelope and overhead portals. Each additional
// siding tapers onto a running line outside the platform area.
export function hanSiding(c:Course,d:number){
  const h=hanLayout(c,d)
  if(!h)return []
  const {pair,positions:p,y,gap}=h
  const out:number[]=[]
  const spacing=[10,22,26,38,42,54,58,70]
  for(const s of [-1,1]){
    const last=s<0?pair:4-pair
    const anchor=s<0?p[0]:p[5]
    for(let i=last;i<(s<0?4:8);i++){
      const cut=1-smoothstep(125+13*(i-last),370+28*(i-last),Math.abs(y))
      out.push(mix(anchor,gap*.5+s*c.dir*spacing[i],cut))
    }
  }
  const cut=1-smoothstep(135,326,Math.abs(c.track.han!.noryangjin-d))
  out.push(p[1]+c.dir*4.6*cut,p[5]+c.dir*3.8*cut)
  return out
}
