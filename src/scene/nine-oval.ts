import type {ColorRepresentation} from 'three'
import type {Batch} from './geometry.ts'

// Seokchon Gobun (932), photo 18803: an oval well in the ceiling around the
// middle column, with a panelled drum and a plain shallow crown. The size is
// an estimate from the photograph.
const long=6,wide=2.9,steps=18
/** Half width of the oval t metres from its centre, zero outside it. */
export function ovalAt(t:number,inset=0){
  const l=long-inset,w=wide-inset
  return Math.abs(t)<l?w*Math.sqrt(1-(t/l)**2):0
}

/** Draws the ceiling around and inside the oval. The spans returned keep
 * their ordinary flat ceiling. */
export function ovalCeiling(b:Batch,mid:number,left:number,right:number,roof:number,slab:number,
  color:ColorRepresentation,a:number,z:number):[number,number][]{
  const c=(left+right)/2,top=slab-.06
  const at=(i:number,k=1)=>{const e=Math.PI*(1-i/steps);return [mid+k*long*Math.cos(e),k*wide*Math.sin(e)] as const}
  const p=(d:number,x:number,y:number)=>b.coord(d,x,y)
  for(let i=0;i<steps;i++){
    const [d,w]=at(i),[e,v]=at(i+1),[g,q]=at(i,.86),[h,r]=at(i+1,.86)
    for(const s of [-1,1]){
      const edge=s<0?left:right
      b.quad('light',p(d,edge,roof),p(e,edge,roof),p(e,c+s*v,roof),p(d,c+s*w,roof),color)
      // Drum in alternating panels, then the crown.
      b.quad('light',p(d,c+s*w,roof),p(e,c+s*v,roof),p(e,c+s*v,top-.12),p(d,c+s*w,top-.12),i%2?0xb4b5b5:0xaaabac)
      b.quad('light',p(d,c+s*w,top-.12),p(e,c+s*v,top-.12),p(h,c+s*r,top),p(g,c+s*q,top),0x9a9b9b)
      b.quad('light',p(g,c+s*q,top),p(h,c+s*r,top),p(h,c,top),p(g,c,top),0x8d8e8e)
    }
  }
  return [[a,mid-long],[mid+long,z]]
}
