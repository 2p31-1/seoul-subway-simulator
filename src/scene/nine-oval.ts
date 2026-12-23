import {Color,type ColorRepresentation} from 'three'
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

/** Where the wells of Songpa Naru lie, as distances from the middle of the station. */
export const coveSpan=[3.4,12.4] as const,coveHalf=1.95
export const coveAt=(t:number)=>Math.abs(t)>coveSpan[0]&&Math.abs(t)<coveSpan[1]

const lip=.16
/** Height of the vault x metres from its crown line. */
export const coveTop=(x:number,roof:number,slab:number)=>{
  const foot=roof+.2,crown=Math.min(slab-.08,roof+.62)
  return foot+(crown-foot)*(1-(x/(coveHalf+lip))**2)
}

/** Songpa Naru (934), photos 494 and 32310: a long well before each pair of
 * flights, with a shallow vault lit from behind its rim. The sizes are
 * estimates. The spans returned keep their ordinary flat ceiling. */
export function coveCeiling(b:Batch,mid:number,centre:number,roof:number,slab:number,a:number,z:number):[number,number][]{
  const n=16
  // The light behind the rim fades smoothly towards the crown.
  const glow=(i:number)=>{const u=Math.min(i,n-1-i)/(n/2-1);return new Color(0xfbf8ee).lerp(new Color(0xb3b0a9),u*u*(3-2*u))}
  const at=(i:number)=>{const x=(-1+2*i/n)*(coveHalf+lip);return [centre+x,coveTop(x,roof,slab)] as const}
  for(const e of [-1,1]){
    const [p,q]=[mid+e*coveSpan[0],mid+e*coveSpan[1]].sort((u,v)=>u-v)
    for(let i=0;i<n;i++){
      const [x,y]=at(i),[r,h]=at(i+1)
      b.quad('strip',b.coord(p-lip,x,y),b.coord(q+lip,x,y),b.coord(q+lip,r,h),b.coord(p-lip,r,h),glow(i))
      for(const d of [p-lip,q+lip])b.quad('strip',b.coord(d,x,roof),b.coord(d,r,roof),b.coord(d,r,h),b.coord(d,x,y),0xfbf8ee)
    }
    // White rim, a little below the ceiling and open above for the light.
    for(const o of [-1,1])b.box('light',(p+q)/2,centre+o*(coveHalf+.03),roof+.03,.06,.1,q-p+.12,0xd9d7d0)
    for(const d of [p-.03,q+.03])b.box('light',d,centre,roof+.03,2*coveHalf,.1,.06,0xd9d7d0)
    for(let i=1;i<4;i++)for(let j=0;j<n;j++){
      const d=p+(q-p)*i/4,[x,y]=at(j),[r,h]=at(j+1)
      b.quad('light',b.coord(d-.008,x,y-.004),b.coord(d+.008,x,y-.004),b.coord(d+.008,r,h-.004),b.coord(d-.008,r,h-.004),0x9b9992)
    }
  }
  const [u,v]=coveSpan
  return [[a,mid-v],[mid-u,mid+u],[mid+v,z]]
}

/** Songpa Naru, photo 494: square piers in pale panels stand on both sides of
 * the flights, carry the glass band with the exit board and run on as walls
 * beside the steps. `mouth` is the foot of the flights and `dir` the way they
 * rise. The sizes are read from the photograph. */
export function stairPiers(b:Batch,mouth:number,dir:number,x:number,span:number,f:number,roof:number,color:ColorRepresentation){
  const h=roof-f,joint=0x65686c
  const wall=(from:number,to:number,q:number,w:number)=>{
    const d=mouth+dir*(from+to)/2,l=to-from
    b.box('paint',d,q,f+h/2,w,h,l,color)
    for(const y of [.55,1.15,1.95,2.75])if(y<h-.1)b.box('base',d,q,f+y,w+.008,.014,l+.008,joint)
    b.box('base',d,q,f+.05,w+.014,.1,l+.014,0x3b3d3f)
  }
  for(const o of [-1,1]){
    const q=x+o*(span/2+.13)
    wall(-1.15,-.35,q+o*.3,.6)
    wall(-.35,2.6,q+o*.24,.48)
    wall(2.6,6.08,q+o*.12,.24)
    for(const t of [.4,1.15,1.9])b.box('base',mouth+dir*t,q+o*.24,f+h/2,.488,h,.012,joint)
    for(const t of [3.4,4.2,5])b.box('base',mouth+dir*t,q+o*.12,f+h/2,.248,h,.012,joint)
  }
  // Glass over the board, in a thin steel frame.
  const d=mouth-dir*.9,low=f+2.36,w=span+.26
  b.box('glass',d,x,(low+roof)/2,w,roof-low,.03,0x59605f)
  b.box('steel',d,x,low-.02,w,.05,.09,0xb4b8ba)
  for(const u of [-.25,0,.25])b.box('steel',d,x+u*w,(low+roof)/2,.03,roof-low,.05,0xb4b8ba)
}
