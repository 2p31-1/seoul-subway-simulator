import {type Batch,type ProfilePoint} from '../geometry.ts'
import type * as T from 'three'

// The broad bay in front of the stairs at Jangji: a shallow barrel with two
// rows of downlights between the wall and a beam that ends on the pier at the
// foot of the stairs. The rise, the ledges and the length are estimates from
// photographs 926, 7219 and 7223, see docs/seoul-platform-form.md.
const rise=.62,ledge=.2,parts=10
export type Bay={from:number,/** The foot of the stairs. */to:number,lo:number,hi:number,
  /** Side of the platform edge, 1 towards larger x. */s:number,/** Level of the flat ceiling. */h:number,panel:number|T.Color}
export function bayArch({lo,hi,h}:Bay):ProfilePoint[]{
  const out:ProfilePoint[]=[],l=lo+ledge,w=hi-lo-2*ledge
  for(let i=0;i<=parts;i++){const u=i/parts*2-1;out.push([l+w*(u+1)/2,h+.05+rise*(1-u*u),.74+.24*(1-u*u)])}
  return out
}
export function stairBay(b:Batch,o:Bay){
  const {from,to,lo,hi,s,h,panel}=o,arch=bayArch(o)
  b.sweep('base',from,to,[[lo,h,.8],[lo+ledge,h,.8],...arch,[hi-ledge,h,.8],[hi,h,.8]],panel,1,3.2)
  // Both ends are closed above the level of the flat ceiling.
  for(const [d,k] of [[from,1],[to,-1]] as const)for(let i=0;i<parts;i++){
    const [x,y]=arch[i],[u,v]=arch[i+1],p=(q:number,w:number)=>b.coord(d,q,w)
    if(k>0)b.quad('base',p(u,v),p(u,h),p(x,h),p(x,y),panel)
    else b.quad('base',p(x,y),p(x,h),p(u,h),p(u,v),panel)
  }
  // The beam hangs a little below the panels, in line with the pier.
  const x=s>0?hi:lo,e=x+s*.34
  b.sweep('base',from,to,[[Math.min(x,e),h,.6],[Math.min(x,e),h-.1,.62],[Math.max(x,e),h-.1,.62],[Math.max(x,e),h,.6]],panel,1,4.2)
  const mid=(lo+hi)/2,off=(hi-lo)*.2
  for(let d=to-1;d>from+.5;d-=1.7)for(const q of [-1,1]){
    const u=q*off/((hi-lo)/2-ledge),y=h+.05+rise*(1-u*u)
    b.pole('steel',d,mid+q*off,y-.018,.12,.03,0xb9b6ac);b.pole('lamp',d,mid+q*off,y-.034,.09,.02,0xffeccb)
  }
}
