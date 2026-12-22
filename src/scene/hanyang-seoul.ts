import * as T from 'three'
import {smoothstep} from '../lines.ts'
import type {Batch} from './geometry.ts'
import type {Platform} from '../course.ts'
import type {Roads} from './road-grade.ts'

// Seoul Line 2, not Hanyang University at Ansan. Wangsimni-ro runs below
// the west windows; the east platform backs into the campus hillside.
// https://www.newshyu.com/news/articleView.html?idxno=17816
// https://commons.wikimedia.org/wiki/Category:Hanyang_University_Station
// Approximate the mapped centreline in city coordinates, independent of
// the departure station and which track the train is on.
export const hillGrid=2
export function onHanyangHill(x:number,z:number){
  return x>=5728&&x<=5920&&z>=896&&z<=1280
}
export function campusOffset(x:number,z:number){
  return x-5791.3-(z-1036)*(z<1036?.092:.127)
}

// The extractor assigned five lanes to EACH carriageway. Moving both
// west clears the station but runs through the opposite block. Estimate
// three lanes per side here, closing the excess gap around the median.
export function hanyangRoads(roads:Roads){
  const result={...roads}
  const shift=(z:number)=>smoothstep(982,1036,z)*(1-smoothstep(1256,1348,z))
  const yaw=(r:number[])=>Math.atan2(r[3]-r[1],r[2]-r[0])
  // Carry the new lane distances to the end of each chain. Salts are
  // reused elsewhere, so restrict the search to the Wangsimni-ro tiles.
  for(const salt of [242,3601]){
    const chain:{key:string,index:number,row:number[]}[]=[]
    for(let i=16;i<=23;i++)for(let j=0;j<=6;j++){
      const key=i+','+j
      roads[key]?.forEach((row,index)=>{
        if(row[9]===salt)chain.push({key,index,row})
      })
    }
    chain.sort((a,b)=>a.row[10]-b.row[10])
    let prev:number[]|undefined,delta=0
    for(const {key,index,row} of chain){
      const [x,z,u,v]=row
      const offset=salt===242?-1.15:5.48
      const dx=x>5700&&x<5850?offset*shift(z):0,du=u>5700&&u<5850?offset*shift(v):0
      if(!prev&&!dx&&!du&&Math.max(z,v)<960)continue
      if(result[key]===roads[key])result[key]=roads[key].slice()
      const moved=result[key][index]=[x-dx,z,u-du,v,...row.slice(4)]
      if((dx||du)&&row[4]===17&&!row[5]&&row[6]===5&&!row[7]){
        const lanes=5-Math.round(shift((z+v)/2)*2)
        moved[4]=lanes*3.25+.62
        moved[6]=lanes
      }
      moved[10]=row[10]+Math.round(delta*10)
      delta+=Math.hypot(u-du-x+dx,v-z)-Math.hypot(u-x,v-z)
      if(prev&&prev[2]===moved[0]&&prev[3]===z&&
        (dx||du||shift(prev[1]))){
        prev[13]=moved[12]=Math.round(100*(yaw(moved)-yaw(prev)))
      }
      prev=moved
    }
  }
  return result
}
export function hillLevel(x:number,z:number,base:number){
  const east=campusOffset(x,z)
  // Keep the road cut west of the retaining wall. North of the platforms
  // the two tracks disappear into the hill together. At the south end the
  // bank falls away from the viaduct towards Jungnangcheon.
  const north=1-smoothstep(1000,1028,z)
  const west=-5-north*(5+Math.max(0,1000-z)*.2)
  const bank=smoothstep(west-(2+6*north),west,east)
  const cover=1-smoothstep(1090,1130,z)
  const shoulder=smoothstep(4,10,east)
  const blend=bank*(1-smoothstep(33,65,east))*smoothstep(900,954,z)*
    (1-smoothstep(1215,1260,z))*Math.max(cover,shoulder)
  const crest=31.2+Math.max(0,1036-z)*.09+Math.max(0,east-9)*.21
  return base+Math.max(0,crest-base)*blend
}

// Refine only the cells under this hillside. Retain the surrounding DEM
// triangles, satellite UVs and the original terrain material/draw call.
export function refineHanyang(geometry:T.PlaneGeometry){
  const pos=geometry.attributes.position,uv=geometry.attributes.uv
  const vertices=Array.from(pos.array),coords=Array.from(uv.array),indices:number[]=[]
  const source=geometry.index!.array
  for(let i=0;i<source.length;i+=6){
    const x=pos.getX(source[i])+6144,z=pos.getZ(source[i])+2048
    if(!onHanyangHill(x+16,z+16))for(let j=0;j<6;j++)indices.push(source[i+j])
  }
  const stride=192/hillGrid+1
  for(let z=896;z<=1280;z+=hillGrid)for(let x=5728;x<=5920;x+=hillGrid){
    const k=vertices.length/3
    vertices.push(x-6144,0,z-2048)
    coords.push(x/4096-1,1-z/4096)
    if(x>5728&&z>896)indices.push(k-stride-1,k-1,k-stride,k-1,k,k-stride)
  }
  geometry.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
  geometry.setAttribute('uv',new T.Float32BufferAttribute(coords,2))
  geometry.deleteAttribute('normal')
  geometry.setIndex(indices)
}

export function hanyangSeoul(b:Batch,st:Platform,lo:number,hi:number,f:number){
  const dir=b.course.dir,west=dir===1?lo:hi,east=dir===1?hi:lo
  const a=st.d-st.half,z=st.d+st.half,mid=(lo+hi)/2
  const at=(t:number)=>st.d+t*dir
  const cream=0xead7b0,band=0x298564,frame=0x90968f
  // Flat slab over both tracks. The only daylight at the north end
  // comes through the road-side windows, not a gap before the tunnel.
  const slab=(from:number,to:number,l:number,r:number)=>{
    b.sweep('cement',from,to,[[l,6.57],[l,7.42],[r,7.42],[r,6.57],[l,6.57]],0xbdbbb0,3)
  }
  // Leave both stair flights open to the upper concourse, up to the last step.
  const left=(lo-st.edge)/2,right=(hi+2*mid+st.edge)/2
  slab(a,st.d-3,lo-.32,hi+.32)
  slab(st.d-3,st.d+6.45,lo-.32,left-1.18)
  slab(st.d-3,st.d+6.45,left+1.18,right-1.18)
  slab(st.d-3,st.d+6.45,right+1.18,hi+.32)
  slab(st.d+6.45,z,lo-.32,hi+.32)
  // Low coping and drainage seams on the part exposed towards Ttukseom.
  const start=at(9),end=at(st.half)
  for(const x of [lo,hi]){
    b.sweep('cement',Math.min(start,end),Math.max(start,end),
      [[x-.17,7.4],[x-.17,7.76],[x+.17,7.76],[x+.17,7.4]],0xd9d7cd,2)
  }
  for(let t=12;t<st.half;t+=6)b.box('base',at(t),mid,7.428,hi-lo-.38,.031,.074,0x797b74)
  b.box('base',st.d+2,mid,10.54,hi-lo+.47,.52,11.5,0xa59d8b)
  for(const side of [-1,1]){
    b.box('tile',st.d+2+side*5.53,mid,8.84,hi-lo+.2,3.08,.28,cream)
    const x=mid+side*(hi-lo)/2
    b.box('glass',st.d+2,x,8.82,.22,3.05,11,0x94bbbf)
    for(let j=-5;j<=5;j+=2)b.box('steel',st.d+2+j,x,8.82,.33,3.05,.13,frame)
  }
  b.sweep('tile',a,z,[[east,-5],[east,6.58]],cream,2)
  b.sweep('paint',a,z,[[east-dir*.025,f+1.49],[east-dir*.025,f+1.73]],band)
  b.sweep('tile',a,z,[[west,-5],[west,f+1.01]],cream,2)
  b.sweep('glass',a,z,[[west,f+1.01],[west,4.17]],0xbed5d5)
  b.sweep('cement',a,z,[[west,4.17],[west,6.61]],0xcdc8b9,2)
  // Continuous road elevation; the structure below the window sill is
  // set forward of the platform slab, not coplanar with the deck edge.
  const face=west-dir*.23
  // Retaining wall along the bend in Wangsimni-ro. Return it into the
  // hillside north of the station rather than exposing a tunnel facade.
  const neck=at(-st.half),tip=at(-st.half-32)
  const u=Math.min(neck,tip),v=Math.max(neck,tip)
  b.sweep('cement',u,v,[[face,-6],[face,7.48],[mid,7.48]],0xaba99c,2.5)
  for(let t=0;t<32;t+=4){
    b.box('cement',at(-st.half-t),face,1.28,.39,12.4,.39,0x8b897e)
  }
  b.sweep('cement',a,z,[[face,-5],[face,.92],[west,.92]],0x96958e,2.6)
  b.sweep('paint',a,z,[[face,4.46],[face,4.68],[west,4.68]],band)
  b.sweep('paint',a,z,[[face,6.12],[face,6.52],[west,6.52]],0xd7d7cb)
  for(const y of [f+1.01,3.68,4.17])b.sweep('steel',a,z,[[west-.12,y],[west+.12,y],[west+.12,y+.09]],frame)
  for(let t=-st.half;t<=st.half;t+=2.5){
    b.box('steel',at(t),west,3.11,.16,2.27,.095,frame)
    if((t+st.half)%5)continue
    b.box('tile',at(t),mid,3.1,.44,6.96,.55,0xd6d6c8)
    b.box('cement',at(t),mid,6.21,.92,.73,.85,0xaba99f)
    for(const x of [west,east])b.box('cement',at(t),x,2.91,.35,7.4,.41,0xb9b8ae)
  }
  for(const x of [west,east]){
    const s=x===west?dir:-dir
    const inner=mid-s*4.87
    b.box('tile',at(-st.half),(x+inner)/2,3.1,Math.abs(x-inner),6.96,.35,cream)
    b.box('tile',at(st.half),(x+inner)/2,3.1,Math.abs(x-inner),6.96,.35,cream)
    const bay=(x+inner)/2
    b.box('base',at(st.half+.2),bay,2.26,1.42,2.43,.11,0x495457)
    b.box('steel',at(st.half+.27),bay,2.23,1.25,2.3,.071,0x858c87)
    b.box('base',at(st.half+.31),bay,2.81,.85,.68,.042,0x324749)
    for(let i=0;i<5;i++)
      b.box('steel',at(st.half+.26),bay,4.37+i*.15,2.62,.09,.23,0x696e6a)
  }
  const south=at(st.half)
  b.box('cement',south,mid,6.23,hi-lo+.68,.69,.49,0xb3b4ac)
  b.box('paint',south+dir*.27,mid,6.36,hi-lo+.76,.25,.14,band)
  for(const x of [west,east])b.box('steel',south+dir*.24,x,3.11,.4,6.3,.29,frame)
}
