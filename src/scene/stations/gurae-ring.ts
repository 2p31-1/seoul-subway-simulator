import type {Batch} from '../geometry.ts'
import type {Site} from './exit-form.ts'

/** Gurae 1: the steps lie under a round raised walk. Its outer side swells in
 * pale planks, white ribs curl over the railing, and the middle is open with a
 * glazed lift rising through it. Photos 43590, 6380 to 6382. The map has no
 * exit here, so the ring stands over the estimated one. Local v runs into the
 * exit; the ring lies toward its mouth, clear of the road behind (OSM). */
export const guraeRing={v:-2.8,reach:8.5,open:4.3}
export function ring(b:Batch,s:Site){
  const {v:c,reach,open}=guraeRing,n=36,plank=0xd8d3c6,rib=0xe9e8e3,low=4.15
  const at=(i:number,r:number,h:number)=>{
    const a=i/n*2*Math.PI
    return s.point(r*Math.sin(a),h,c-r*Math.cos(a))
  }
  // Swelling side, from the soffit out to the widest course and in again.
  const side:[r:number,h:number][]=[[reach-.95,low],[reach-.3,low+.35],[reach-.02,low+.85],[reach,low+1.3],[reach-.15,low+1.75]]
  for(let i=0;i<n;i++){
    for(let j=1;j<side.length;j++){
      const [r,h]=side[j-1],[q,k]=side[j]
      b.quad('base',at(i,r,h),at(i+1,r,h),at(i+1,q,k),at(i,q,k),j%2?plank:0xcfc9bb,1.2)
      b.rod('base',at(i,r,h),at(i+1,r,h),.018,0xa88f77)
    }
    b.quad('base',at(i,open,low),at(i,reach-.95,low),at(i+1,reach-.95,low),at(i+1,open,low),0xc2c3c1,1.2)
    b.quad('cement',at(i,open,low+1.35),at(i,reach-.1,low+1.35),at(i+1,reach-.1,low+1.35),at(i+1,open,low+1.35),0xa79f94,1.2)
    b.quad('base',at(i,open,low),at(i+1,open,low),at(i+1,open,low+1.55),at(i,open,low+1.55),0xb9bab7,1.2)
    // Railings round both edges.
    for(const [r,h] of [[reach-.25,2.85],[open+.08,2.55]] as const){
      b.rod('steel',at(i,r,low+h),at(i+1,r,low+h),.035,0xb9aa97)
      for(const k of [0,.25,.5,.75])b.rod('steel',at(i+k,r,low+1.4),at(i+k,r,low+h),.014,0xb9aa97)
    }
    if(i%2)continue
    // Ribs follow the swelling and lean in over the walk.
    const line:[r:number,h:number][]=[[reach-.75,low-.12],[reach+.06,low+.75],[reach+.14,low+1.45],[reach-.05,low+2.4],[reach-.75,low+3.35]]
    for(let j=1;j<line.length;j++)b.rod('paint',at(i,...line[j-1]),at(i,...line[j]),.075,rib)
  }
  // Round columns in pale tiles, none before the mouth.
  for(const a of [38,92,148,212,268,322]){
    const u=(reach-1.75)*Math.sin(a*Math.PI/180),v=c-(reach-1.75)*Math.cos(a*Math.PI/180),foot=s.ground(u,v)-.3
    b.rod('base',s.point(u,foot,v),s.point(u,low,v),.52,0xdcdeda)
    for(let h=.9;h<low;h+=1.1)b.rod('steel',s.point(u,h,v),s.point(u,h+.02,v),.526,0x9ea29f)
    // Spots in the soffit.
    b.rod('lamp',at(a/10+1.4,6,low-.015),at(a/10+1.4,6,low+.01),.11,0xfff6e4)
  }
  // Rough concrete wall with the toilets behind it, on the left of the mouth.
  for(let i=5;i<11;i++){
    const r=reach-1.1,g=Math.min(s.ground(r*Math.sin(i/n*6.283),c-r*Math.cos(i/n*6.283)),0)-.3
    b.quad('cement',at(i,r,g),at(i+1,r,g),at(i+1,r,low),at(i,r,low),0xa5a6a2,2)
    b.quad('cement',at(i,r-.3,g),at(i+1,r-.3,g),at(i+1,r-.3,low),at(i,r-.3,low),0x9d9e9b,2)
  }
  // Glazed lift through the open middle.
  const u=-3,v=c-1.1,top=9.4
  s.box('glass',u,top/2-.2,v,2.1,top+.4,2.1,0x8fa9a3)
  for(const x of [-1.05,1.05])for(const z of [-1.05,1.05])s.box('steel',u+x,top/2-.2,v+z,.13,top+.4,.13,0x4b5553)
  for(let h=1.3;h<=top;h+=1.35)s.box('steel',u,h,v,2.16,.08,2.16,0x4b5553)
  s.box('base',u,top+.05,v,2.4,.16,2.4,0x6f7a78)
  // The name board of exit-shape.ts hangs below the walk on two rods.
  for(const x of [-1,1])s.box('steel',x,3.85,c-reach+2.1,.03,.65,.03,0x53575a)
}
