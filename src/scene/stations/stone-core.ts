import * as T from 'three'
import {PI,random,type Batch,type ProfilePoint} from '../geometry.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import type {signs} from '../signs.ts'

// Chungmuro, Line 3. The island has no columns. A block of grey granite
// runs down the middle and a ribbed lining curves out of its top into the
// ceiling over each aisle. Passages cut through the block. Seen in the
// photographs of 2013, 2018 and 2025 listed in docs/seoul-line34-platforms.md.
// Heights were judged against the screen doors, and the places of the
// passages and the width of the block are estimates.
export const coreKey='rib-lining',slabKey='core-stone'
export const coreKeys:readonly string[]=[coreKey,slabKey]
/** Surfaces calls this on the first request for one of the two surfaces. */
export function coreMaterial(kit:Surfaces,key:string){
  if(key===slabKey)return slabMaterial(kit)
  // Four ribs of 8 cm to one repeat, lying across the platform.
  const map=kit.keep(canvasMap(8,128,(c,w)=>{
    for(let y=0;y<128;y++){
      const t=(y%32)/32,v=Math.round(t<.12?142:t<.2?188:t<.86?236-14*t:206)
      c.fillStyle=`rgb(${v},${v},${v})`;c.fillRect(0,y,w,1)
    }
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping
  kit.set(coreKey,new T.MeshStandardMaterial({map,roughness:.62}))
}
/** Sawn granite slabs, 1.2 m long and 0.6 m high, four to one repeat. */
function slabMaterial(kit:Surfaces){
  const map=kit.keep(canvasMap(512,512,(c,w,h)=>{
    const rng=random(331)
    for(let i=0;i<2;i++)for(let j=0;j<4;j++){
      const v=Math.round(196+rng()*22)
      c.fillStyle=`rgb(${v},${v+1},${v+2})`;c.fillRect(j*128,i*256,128,256)
    }
    for(let n=0;n<26000;n++){
      const v=rng()
      c.fillStyle=v<.45?'#5a5c6044':v<.8?'#ffffff48':'#2e303433';c.fillRect(rng()*w,rng()*h,1.2,1.2)
    }
    // The profile runs along the canvas, the platform down it.
    c.fillStyle='#4c4e51'
    for(let j=0;j<4;j++)c.fillRect(j*128,0,2,h)
    for(let i=0;i<2;i++)c.fillRect(0,i*256,w,2)
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping
  kit.set(slabKey,new T.MeshStandardMaterial({map,roughness:.6}))
}
const cores=new Set(['K3/331'])
export const stoneCoreAt=(route:string,id:string)=>cores.has(route+'/'+id)

const half=1.3,sill=2.42,reach=1.9,stone=0xc6c5c1,dark=0xa3a29f
/** Height of the ceiling beside the doors, above the platform. */
export const coreCeiling=3.5
type Core={a:number,z:number,d:number,f:number,y:number,edge:number,gap:number,ceiling:number,stairs:number,labels:ReturnType<typeof signs>}

/** Stretches of the block along the platform and the passages between them. */
export function coreSpans(a:number,z:number,d:number,stairs:number){
  const mouth=stairs+.9
  return [[a,d-56],[d-48,mouth-4.4],[mouth,d+44],[d+52,z]].filter(([u,v])=>v-u>1) as [number,number][]
}

export function stoneCore(b:Batch,r:Core){
  const {a,z,f,y,d,labels}=r,mid=r.gap/2,top=f+coreCeiling,out=mid-r.edge-.05
  const spans=coreSpans(a,z,d,r.stairs)
  // Ribs and joints count from the stop; far down the line they would waver.
  const near=[undefined,undefined,false,undefined,d] as const
  const curve=(o:number):ProfilePoint[]=>Array.from({length:9},(_,i)=>{
    const t=PI/2*i/8
    return [mid+o*(half+reach*(1-Math.cos(t))),f+sill+.1+(coreCeiling-sill-.1)*Math.sin(t),.7+.3*Math.sin(t)]
  })
  const flat=(u:number,v:number,from:number,to:number)=>
    b.sweep(coreKey,u,v,[[from,top],[to,top]],r.ceiling,.32,4.2,...near)
  for(const o of [-1,1]){
    flat(a,z,mid+o*(half+reach),mid+o*out)
    b.sweep('base',a,z,[[mid+o*out,top],[mid+o*out,y+.2]],r.ceiling,1,4.2)
    // One line of tubes follows the doors. Short strips cross the aisle.
    const x=mid+o*(out-.42)
    b.sweep('steel',a,z,[[x-.15,top-.1],[x-.15,top-.01],[x+.15,top-.01],[x+.15,top-.1]],0xb4b6b6)
    b.sweep('lamp',a,z,[[x-.11,top-.09],[x+.11,top-.09]],0xe8f0ff)
    for(let q=d-Math.floor((d-a-1)/3.2)*3.2;q<z-1;q+=3.2){
      b.box('steel',q,mid+o*(half+reach+.42),top-.02,1.4,.05,.2,0xb9bab8)
      b.box('lamp',q,mid+o*(half+reach+.42),top-.036,1.32,.03,.13,0xe8f0ff)
    }
  }
  spans.forEach(([u,v],n)=>{
    const well=u>r.stairs&&u<r.stairs+2
    for(const o of [-1,1]){
      const x=mid+o*half
      b.sweep(slabKey,u,v,[[x,f,.8],[x,f+1.2],[x,f+sill]],stone,2.4,3.2,...near)
      b.sweep('base',u,v,[[x+o*.13,f],[x+o*.13,f+.2],[x+o*.1,f+.24],[x,f+.24]],0xb3aea6)
      // Tubes behind a white lip wash the foot of the lining.
      b.sweep('steel',u,v,[[x,f+sill],[x+o*.07,f+sill],[x+o*.07,f+sill+.05]],0xc9cbcb)
      b.sweep('strip',u,v,[[x+o*.066,f+sill+.05],[x,f+sill+.1]],0xeef3ff)
      b.sweep(coreKey,u,v,curve(o),r.ceiling,.32,4.2,...near)
    }
    for(const [end,out] of [[u,-1],[v,1]] as const){
      if(end===a||end===z)continue
      const open=well&&out<0
      // The stairs climb between two cheeks where the block opens to them.
      for(const o of open?[-1,1]:[0]){
        const w=open?.12:2*half,x=mid+o*(half-.06)
        b.quad(slabKey,b.coord(end,x-w/2,f),b.coord(end,x-w/2,f+sill),b.coord(end,x+w/2,f+sill),b.coord(end,x+w/2,f),stone,2.4)
        b.box('base',end+out*.05,x,f+.12,w+(open?0:.2),.24,.12,0xb3aea6)
      }
      for(const o of [-1,1]){
        const line=curve(o),root=mid+(open?o*(half-.12):0)
        for(let i=0;i<line.length;i++){
          const p=i?line[i-1]:[root,f+sill],q=line[i]
          b.quad('base',b.coord(end,p[0],p[1]),b.coord(end,q[0],q[1]),b.coord(end,q[0],top),b.coord(end,p[0],top),r.ceiling)
        }
      }
    }
    // Boards, lit charts and stone seats repeat along each stretch.
    const count=Math.max(1,Math.floor((v-u)/14)),pitch=(v-u)/count
    for(let i=0;i<count;i++)for(const o of [-1,1]){
      const at=u+(i+.5)*pitch,x=mid+o*half,facing=o*PI/2
      const plaque=labels.plaque,w=plaque?.width??1.66,h=plaque?.height??.92
      b.box('steel',at,x+o*.02,f+1.78,.04,h+.04,w+.04,0x8d9091)
      b.face(labels.nameFor(o<0),at,x+o*.044,f+1.78,w,h,facing)
      if(pitch<9)continue
      b.box('paint',at-4.3,x+o*.05,f+1.6,.1,.86,3.34,0x3c4043)
      b.face(labels.map,at-4.3,x+o*.104,f+1.6,3.2,.8,facing)
      b.box('base',at+3.6,x+o*.22,f+.235,.44,.47,2.8,dark)
      b.box('steel',at+5.6,x+o*.03,f+1.4,.06,.62,.46,0xa4a9a6)
      if((i+n)%2===0)b.box('paint',at+6.2,x+o*.05,f+.98,.1,.4,.3,0xa52a22)
    }
  })
  // The ceiling runs level over the passages.
  let from=a
  for(const [u,v] of [...spans,[z,z] as [number,number]]){
    if(u-from>.1){
      flat(from,u,mid-half-reach,mid+half+reach)
      for(const x of [mid-1.1,mid+1.1])b.box('lamp',(from+u)/2,x,top-.03,.2,.03,1.24,0xe8f0ff)
    }
    from=v
  }
}
