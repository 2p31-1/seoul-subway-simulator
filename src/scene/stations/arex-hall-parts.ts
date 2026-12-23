import type * as T from 'three'
import {HALF,type Shade} from '../geometry.ts'
import {railFoot} from '../rail-ground.ts'
import {across,along,turnOf,type Shed} from './arex-parts.ts'

// Station buildings are laid out with t along the airport-bound course and
// q to its right, measured from the platform centre and its near rail.
export type Spot=[t:number,q:number,y:number]
export const spot=(s:Shed,[t,q,y]:Spot):T.Vector3=>s.b.coord(along(s,t),across(s,q),y)
export const ground=(s:Shed,t:number,q:number)=>railFoot(s.b.course,along(s,t),across(s,q),-7.3)+.8

export function panel(s:Shed,key:string,a:Spot,b:Spot,c:Spot,d:Spot,color:Shade,tile=1){
  s.b.quad(key,spot(s,a),spot(s,b),spot(s,c),spot(s,d),color,tile)
}
/** An upright box, w metres across the track and l metres along it. */
export function mass(s:Shed,key:string,t:number,q:number,y:number,w:number,h:number,l:number,color:Shade){
  s.b.box(key,along(s,t),across(s,q),y,w,h,l,color)
}
export function bar(s:Shed,a:Spot,b:Spot,r:number,color:number,key='paint'){
  s.b.rod(key,spot(s,a),spot(s,b),r,color,r<.13?2*r:0)
}
export function pillar(s:Shed,key:string,t:number,q:number,low:number,high:number,r:number,color:number){
  s.b.pole(key,along(s,t),across(s,q),(low+high)/2,r,high-low,color)
}
/** A sheet over a grid of points, for roofs curved in both directions. */
export function sheet(s:Shed,key:string,rows:number,columns:number,at:(i:number,j:number)=>Spot,color:number){
  for(let i=0;i<rows;i++)for(let j=0;j<columns;j++)
    panel(s,key,at(i,j),at(i,j+1),at(i+1,j+1),at(i+1,j),color)
}
/** Glazing parallel to the track with mullions and two transoms. */
export function front(s:Shed,a:number,z:number,q:number,low:number,high:number,pitch:number,glass:number,frame:number){
  const n=Math.max(1,Math.round((z-a)/pitch)),step=(z-a)/n
  panel(s,'glass',[a,q,low],[z,q,low],[z,q,high],[a,q,high],glass)
  for(let i=0;i<=n;i++)mass(s,'paint',a+i*step,q,(low+high)/2,.1,high-low,.07,frame)
  for(const y of [low+.05,low+(high-low)*.62,high-.05])mass(s,'paint',(a+z)/2,q,y,.1,.08,z-a,frame)
}
/** The station name on a wall that faces away from the tracks on side k. */
export function title(s:Shed,t:number,q:number,y:number,w:number,k:number){
  const side=k*turnOf(s)
  s.b.face(s.labels.exterior,along(s,t),across(s,q+k*.04),y,w,w*.2,side*HALF)
}
