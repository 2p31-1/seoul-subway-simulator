import {Vector3} from 'three'
import type {Batch} from '../geometry.ts'

// Line 1 side of Dobongsan. The two islands sit between the four mapped
// tracks and run dead straight, so this uses world axes like the workshops in
// dobong.ts. Layout from two aerial views of 2019–20 (data.si.re.kr
// 06J03513Ac32000 and 06J01004Dc82000), the plan size from OSM. Heights and
// the inner divisions are estimated. s runs south along Line 1, u to the east.
const yaw=.0653,ox=6025,oz=-13634,sin=Math.sin(yaw),cos=Math.cos(yaw)
const wall=0xc8cac9,trim=0xd5c4a9,roof=0xcbc9c3,deck=0x9da09f,blue=0x33689f,pale=0xd9dddc,post=0xaeb2b1
const islands=[-7.6,7.6]

export function dobongsanTransfer(b:Batch,ground:number,door:Vector3,floor:number){
  const rail=ground+.62,at=(s:number,u:number,y:number)=>new Vector3(ox+s*sin+u*cos,rail+y,oz+s*cos-u*sin)
  // Limits are south, east and height; the box is centred between them.
  const part=(key:string,s0:number,s1:number,u0:number,u1:number,y0:number,y1:number,color:number)=>{
    const p=at((s0+s1)/2,(u0+u1)/2,(y0+y1)/2)
    b.block(key,p.x,p.y,p.z,u1-u0,y1-y0,s1-s0,color,yaw)
  }
  /** Sheet or wall between two stations at different heights. */
  const slope=(key:string,s0:number,s1:number,u0:number,u1:number,low:number,high:number,rise:number,color:number)=>{
    const p=(s:number,u:number,y:number)=>at(s,u,y+(s===s1?rise:0))
    if(high>low)for(const u of [u0,u1])b.quad(key,p(s0,u,low),p(s1,u,low),p(s1,u,high),p(s0,u,high),color)
    if(u1>u0)for(const y of high>low?[low,high]:[low])b.quad(key,p(s0,u0,y),p(s1,u0,y),p(s1,u1,y),p(s0,u1,y),color)
  }
  /** Glazed box with a solid parapet, blue ribbon and an overhanging roof. */
  const block=(s0:number,s1:number,u0:number,u1:number,y0:number,y1:number,over:number)=>{
    part('base',s0,s1,u0,u1,y0,y0+1.35,wall)
    part('glass',s0+.12,s1-.12,u0+.12,u1-.12,y0+1.35,y1-1.2,blue)
    part('base',s0,s1,u0,u1,y1-1.2,y1,wall)
    part('base',s0-over,s1+over,u0-over,u1+over,y1,y1+.5,trim)
    part('cement',s0-over+.4,s1+over-.4,u0-over+.4,u1+over-.4,y1+.5,y1+.56,roof)
    const ns=Math.round((s1-s0)/4.6),nu=Math.round((u1-u0)/4.6)
    for(let i=0;i<=ns;i++)for(const u of [u0,u1]){
      const s=s0+(s1-s0)*i/ns
      part('base',s-.14,s+.14,u-.07,u+.07,y0+1.35,y1-1.2,i%3?pale:wall)
    }
    for(let i=1;i<nu;i++)for(const s of [s0,s1]){
      const u=u0+(u1-u0)*i/nu
      part('base',s-.07,s+.07,u-.14,u+.14,y0+1.35,y1-1.2,i%3?pale:wall)
    }
  }
  /** Covered stair. The low end is at s0, or at s1 when the rise is negative. */
  const stair=(s0:number,s1:number,u0:number,u1:number,low:number,rise:number)=>{
    slope('cement',s0,s1,u0,u1,low-.35,low,rise,deck)
    slope('base',s0,s1,u0,u0,low,low+1,rise,wall);slope('base',s0,s1,u1,u1,low,low+1,rise,wall)
    slope('glass',s0,s1,u0+.02,u0+.02,low+1,low+2.7,rise,blue);slope('glass',s0,s1,u1-.02,u1-.02,low+1,low+2.7,rise,blue)
    slope('base',s0,s1,u0-.35,u1+.35,low+2.7,low+3.02,rise,trim)
    slope('cement',s0,s1,u0-.1,u1+.1,low+3.05,low+3.05,rise,roof)
    const n=Math.round((s1-s0)/2.6)
    for(let i=0;i<=n;i++)for(const u of [u0,u1]){
      const s=s0+(s1-s0)*i/n,y=low+rise*i/n
      part('base',s-.07,s+.07,u-.08,u+.08,y+1,y+2.8,pale)
    }
  }

  // Islands with long flat roofs, pale on top and blue along the edges.
  for(const u of islands){
    part('cement',-193,17,u-3.85,u+3.85,-.5,1.1,0x8d8f8c)
    part('paint',-193,17,u-3.88,u+3.88,.98,1.12,0xc7c9c4)
    part('base',-190,-52,u-4.1,u+4.1,5.35,5.6,pale)
    for(const k of [-1,1]){
      part('paint',-190,-52,u+k*4.12-.05,u+k*4.12+.05,5.1,5.66,0x3f7fbd)
      for(let s=-186;s<=-54;s+=11)part('base',s-.13,s+.13,u+k*1.9-.13,u+k*1.9+.13,1.1,5.35,post)
    }
    for(let s=-186;s<=-54;s+=11)part('base',s-.1,s+.1,u-3.9,u+3.9,5.1,5.35,post)
    // Landing at the foot, then up to the hall across the tracks.
    part('base',-52,-43,u-2.85,u+2.85,3.85,4.15,trim)
    for(const k of [-1,1])for(const s of [-51.6,-47.4])part('base',s-.12,s+.12,u+k*2.5-.12,u+k*2.5+.12,1.1,3.85,post)
    stair(-43,-28,u-2.5,u+2.5,1.1,6.9)
  }

  // Concourse on columns, a plant block on top and the lower south wing.
  part('cement',-28,44,-20,28,7.35,8,deck)
  block(-28,14,-20,28,8,13.6,1.1)
  block(-10,14,14,28,14.1,17.1,.5)
  block(14,44,-20,9,8,11.6,.7)
  block(18,40,12,28,8,12.3,.7)
  part('base',14,18,9,28,8,8.95,wall);part('base',18,44,9,12,8,8.95,wall)
  for(const s of [-26,-16,-6,4,14,24,34,42])for(const u of [-18.6,...islands,16.4,26.6]){
    if(Math.abs(u)<8&&s>17||Math.abs(u)>8||s<=17)part('base',s-.42,s+.42,u-.42,u+.42,-.6,7.35,0xb4b6b3)
  }
  // Street stair on the Dobong hill side and the one down beside Line 7.
  part('cement',21,28,-26,-20,7.35,8,deck)
  block(21,28,-26,-20,8,11.4,.35)
  stair(-6,21,-25.6,-21.2,-.4,8.4)
  part('base',-10,-6,-26.4,-20.4,2.5,3,trim)
  for(const s of [-9.6,-6.3])for(const u of [-26,-20.8])part('base',s-.2,s+.2,u-.2,u+.2,-.6,2.5,pale)
  part('cement',4,12,28,34.6,7.35,8,deck)
  block(5,12,28,34.6,8,11.4,.35)
  stair(12,38,29.4,33.6,8,-8.4)
  for(const s of [20,28])for(const u of [29.6,33.4])part('base',s-.2,s+.2,u-.2,u+.2,-.6,7.6-(s-12)*.323,0xb4b6b3)

  // Level passage from the Line 7 door, then a covered ramp to the concourse.
  const dx=door.x-ox,dz=door.z-oz,s=dx*sin+dz*cos,y=floor-rail
  part('cement',s-3.6,s+3.4,16,20.6,y-.4,y,deck)
  for(const u of [16,20.6])part('base',s-3.6,s+3.4,u-.08,u+.08,y,y+1,wall)
  part('glass',s-3.6,s-3.55,16,20.6,y+1,y+2.7,blue)
  part('base',s-3.6,s-3.5,16,20.6,y,y+1,wall)
  part('base',s-3.95,s+3.4,15.65,20.95,y+2.7,y+3.05,trim)
  stair(s+3.4,-28,16,20.6,y,8-y)
  for(let t=s-2;t<-30;t+=9)for(const u of [16.4,20.2])part('base',t-.24,t+.24,u-.24,u+.24,-.6,y-.4,0xb4b6b3)
  return at(s,18,0)
}
