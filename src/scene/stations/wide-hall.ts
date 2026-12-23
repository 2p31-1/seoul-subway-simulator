import * as T from 'three'
import type {Batch} from '../geometry.ts'
import type {Form} from './platform-form.ts'
import {openingAt,transferStairs} from './transfer-stairs.ts'

// A stretch of a side platform where the wall lies much further back, with
// heavy square posts and stairs down to a line that crosses underneath. At
// Cheonho Line 5 crosses 58 m from the middle of the platform, at the end
// towards Amsa. Sizes are estimates, see docs/seoul-platform-form.md.
export type Hall=Readonly<{sign:number,from:number,to:number,
  /** Lateral offsets of the platform edge, the usual wall and the rear wall. */
  edge:number,wall:number,rear:number,
  /** Sense along the course in which the end of the platform lies. */
  toward:number}>
/** The hall behind the wall at x, if this wall has one. */
export function hallAt(form:Form|undefined,d:number,x:number,sign:number,dir:number|undefined):Hall|undefined{
  if(!form?.hall||form.width===undefined||dir===undefined)return
  const [platform,end,near,far,depth]=form.hall
  if((platform===dir?1:-1)!==sign)return
  const toward=dir*end,edge=x+sign*form.width,u=d+toward*near,v=d+toward*far
  return {sign,from:Math.min(u,v),to:Math.max(u,v),edge,wall:x,rear:edge-sign*depth,toward}
}
const post=1.9,row=4,back=10.6,span=2.7
/** Centres of the square posts, a pair of rows with three in each. */
export function hallPosts({from,to,edge,sign}:Hall){
  const mid=(from+to)/2
  return [-9.5,0,9.5].flatMap(o=>[row,back].map(t=>({d:mid+o,x:edge-sign*t,r:post/2})))
}
/** Opening of the stairs, along the rear wall towards the end. */
export function hallOpening(h:Hall){
  const top=(h.from+h.to)/2-h.toward*3.2
  return {...openingAt(top,h.toward,span),x:h.rear+h.sign*(span/2+.35)}
}
/** Paving around the opening, laid by the caller to match the platform. */
export function hallFloor(h:Hall,lay:(a:number,z:number,left:number,right:number)=>void){
  const o=hallOpening(h),strip=(a:number,z:number,u:number,v:number)=>lay(a,z,Math.min(u,v),Math.max(u,v))
  const front=o.x+h.sign*o.half
  strip(h.from,h.to,h.wall,front)
  strip(h.from,o.from,front,h.rear);strip(o.to,h.to,front,h.rear)
  strip(o.from,o.to,o.x-h.sign*o.half,h.rear)
}
export type HallFinish={f:number,y:number,top:number,wall:string,tile:number,color:number,
  /** Height, size and colour of each strip. */bands:readonly (readonly number[])[],postColor:number,base:number,board:string}
export function wideHall(b:Batch,h:Hall,o:HallFinish){
  const {f,top}=o,{rear,wall}=h
  // Short walls close both ends of the hall and carry the band on.
  for(const [d,s] of [[h.from,1],[h.to,-1]]){
    const [u,v]=(rear<wall)===(s<0)?[rear,wall]:[wall,rear]
    const quad=(key:string,at:number,lo:number,hi:number,color:T.ColorRepresentation,k:number,tile=1)=>
      b.quad(key,b.coord(at,u,hi),b.coord(at,u,lo),b.coord(at,v,lo),b.coord(at,v,hi),new T.Color(color).multiplyScalar(k),tile)
    for(const [lo,hi,k] of [[f-.1,1.9,.7],[1.9,top,.95]])quad(o.wall,d,lo,hi,o.color,k,o.tile)
    for(const [height,size,color] of o.bands)if(height<top)
      quad('strip',d+s*.022,height-size/2,height+size/2,color,height>f+.2?.647:.4)
  }
  // Enamelled panels on heavy square posts.
  for(const {d,x,r} of hallPosts(h)){
    const w=r*2,tall=o.y-f
    b.box('base',d,x,f+tall/2,w,tall,w,o.postColor)
    b.box('steel',d,x,f+.07,w+.02,.14,w+.02,o.base)
    for(const k of [.3,.55,.8])b.box('steel',d,x,f+tall*k,w+.006,.012,w+.006,0x77767a)
  }
  const stairs=hallOpening(h)
  transferStairs(b,stairs,stairs.x,f,o.y,o.board,{wall:o.wall,tile:o.tile,color:o.color,glass:0x7fb79c})
}
