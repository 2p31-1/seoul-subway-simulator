import * as T from 'three'
import {HALF,random,type Batch} from './geometry.ts'
import {canvasMap,type Surfaces} from './materials.ts'
import {stationFont} from './koreanSigns.ts'
import rows from '../seoul/platform-finish.json' with {type:'json'}

// Masonry shared by the underground platforms. Joints are printed at a
// physical pitch, so a survey colour is the colour of the stone itself.
// Sizes are read off platform photographs against the 2.1 m door leaves.
export type Wall='square'|'brick'|'upright'|'panel'|'marble'
export type Posts='all'|'stairs'|'none'
type Row={route:string,ids:string[],wall?:Wall,posts?:Posts,clad?:'tile'|'panel'|'steel',radius?:number,guide?:boolean,doors?:'studs'|'pads'}
export type Finish=Readonly<{wall:Wall,posts:Posts,clad:'tile'|'panel'|'steel',radius:number,round?:boolean,guide:boolean,
  /** Marking at the doors: red studs in the strip, or yellow pads without a strip. */
  doors?:'studs'|'pads',wood:boolean,cabinet:boolean}>

const known=new Map<string,Omit<Row,'route'|'ids'>>()
for(const {route,ids,...row} of rows as Row[])for(const id of ids){
  // Branch and express services share the stations of their line.
  const key=route.slice(0,2)+'/'+id
  known.set(key,{...known.get(key),...row})
}

/** Lines 5 to 8 opened between 1995 and 2001 with one kit of parts. The
 * later extensions to Hanam, Bucheon and Byeollae use large panels. */
export function secondPhase(route:string,id:string){
  const n=Number(id.replace('P',''))
  return /^K5/.test(route)&&(n<=553||id.startsWith('P'))||route==='K6'&&n<=647||
    route==='K7'&&n>=709&&n<=750||route==='K8'&&n>=810&&n<=827
}
/** Undefined for the Tokyo lines, which keep their own finishes. */
export function platformFinish(route:string,id:string,side:number):Finish|undefined{
  if(!route.startsWith('K'))return
  const second=secondPhase(route,id),metro=/^K[1-4]/.test(route)
  return {
    wall:route.startsWith('K2')?'brick':second||metro||route==='Ka'?'square':'panel',
    // Side platforms only widen around columns where the stairs come down.
    posts:side<0?'stairs':'all',
    clad:second||/^K[34]/.test(route)?'tile':'panel',
    radius:second?.53:metro?.48:.44,
    round:second||route==='K3'||undefined,
    guide:!second&&!metro&&!/^K[iln]$/.test(route),doors:second?'studs':/^K[ilmn]$/.test(route)?'pads':undefined,wood:second,cabinet:second||metro,
    ...known.get(route.slice(0,2)+'/'+id)
  }
}

const tone=['#eeeeec','#e6e6e4','#ebebe9','#e3e3e1']
/** Materials drawn by finishMaterials(). */
export const finishKeys:readonly string[]=['paving','wall-square','wall-brick','wall-upright','wall-panel','wall-marble','ceiling-panel','post-tile','post-tile-flat','locker','door-studs']
/** Surfaces calls this on the first request. Tokyo never draws them. */
export function finishMaterials(kit:Surfaces){
  // 16 stones on 512 px. Polished granite and terrazzo keep a fine speckle.
  const paving=kit.keep(canvasMap(512,512,(c,w,h)=>{
    c.fillStyle='#8f8d89';c.fillRect(0,0,w,h)
    for(let i=0;i<4;i++)for(let j=0;j<4;j++){
      c.fillStyle=tone[(i*3+j*2+(i*j)%3)%4];c.fillRect(i*128+1,j*128+1,126,126)
    }
    const rng=random(619)
    for(let n=0;n<5200;n++){
      c.fillStyle=['#5552','#fff4','#7a6f6528'][n%3]
      c.fillRect(rng()*w,rng()*h,1.5+rng()*1.5,1.5+rng()*1.5)
    }
  }))
  // U runs up the wall and V along the track.
  const tiles=(name:string,rows:number,columns:number,joint:number,color:string,bond=false)=>{
    const map=kit.keep(canvasMap(256,256,(c,w,h)=>{
      c.fillStyle=color;c.fillRect(0,0,w,h)
      const u=w/rows,v=h/columns
      for(let i=0;i<rows;i++){
        const shift=bond&&i%2?v/2:0
        for(let j=-1;j<columns;j++){
          c.fillStyle=tone[(i*3+(j+columns)%columns*2)%4]
          c.fillRect(i*u+joint/2,j*v+shift+joint/2,u-joint,v-joint)
        }
      }
    }))
    map.wrapS=map.wrapT=T.RepeatWrapping
    kit.set(name,new T.MeshStandardMaterial({map,roughness:.31,metalness:.02}))
    return map
  }
  paving.wrapS=paving.wrapT=T.RepeatWrapping
  kit.set('paving',new T.MeshStandardMaterial({map:paving,roughness:.33}))
  tiles('wall-square',4,4,2.6,'#55534e')
  tiles('wall-brick',4,2,3,'#5c5a55',true)
  tiles('wall-upright',2,4,2.6,'#55534e')
  tiles('wall-panel',2,1,1.6,'#6c6b69')
  tiles('ceiling-panel',2,1,1.4,'#8c8a86')
  // Veined slabs, 0.6 m square. Neighbours are turned so the grain runs
  // up one slab and down the next.
  const marble=kit.keep(canvasMap(512,512,(c,w,h)=>{
    const rng=random(730),size=w/2
    c.fillStyle='#4b4542';c.fillRect(0,0,w,h)
    for(let i=0;i<2;i++)for(let j=0;j<2;j++){
      c.save();c.beginPath();c.rect(i*size+1,j*size+1,size-2,size-2);c.clip()
      c.translate((i+.5)*size,(j+.5)*size);c.rotate((i+j)%2?.95:-.7)
      c.fillStyle='#c9c0b7';c.fillRect(-size,-size,size*2,size*2)
      for(let n=0;n<70;n++){
        const x=(rng()*2-1)*size,bend=(rng()-.5)*46,wide=1.5+rng()**3*24
        c.strokeStyle=['#8d7a6f','#e4ded6','#a4968c','#6d5f59','#d3c9c0'][n%5]+(wide>9?'55':'a0')
        c.lineWidth=wide;c.beginPath();c.moveTo(x,-size)
        c.bezierCurveTo(x+bend,-size*.35,x-bend,size*.35,x+bend*.6,size);c.stroke()
      }
      c.restore()
    }
  }))
  marble.wrapS=marble.wrapT=T.RepeatWrapping
  kit.set('wall-marble',new T.MeshStandardMaterial({map:marble,roughness:.24,metalness:.02}))
  // A unit cylinder carries U around and V up. 0.1 × 0.2 m tiles on a
  // post about 1.06 m across and 2.9 m high.
  const post=tiles('post-tile',4,4,5,'#4d4b47')
  post.repeat.set(8.25,3.5)
  const face=kit.keep(post.clone())
  face.repeat.set(2,3.5)
  kit.set('post-tile-flat',new T.MeshStandardMaterial({map:face,roughness:.31,metalness:.02}))
  // Uncoloured warning studs, tinted where they are laid.
  const studs=kit.keep(canvasMap(256,256,(c,w,h)=>{
    c.fillStyle='#d2d0ce';c.fillRect(0,0,w,h)
    c.strokeStyle='#8f8b89';c.lineWidth=3;c.strokeRect(0,0,w,h)
    for(let i=0;i<6;i++)for(let j=0;j<6;j++){
      c.beginPath();c.arc(w/6*(i+.5),h/6*(j+.5),11,0,Math.PI*2)
      c.shadowColor='#4a3a3a';c.shadowBlur=3;c.shadowOffsetY=4
      c.fillStyle='#f4f2f0';c.fill()
    }
  }))
  studs.wrapS=studs.wrapT=T.RepeatWrapping
  kit.set('door-studs',new T.MeshStandardMaterial({map:studs,bumpMap:studs,bumpScale:.04,roughness:.55}))
  // Label of the rescue equipment locker, without the operator's mark.
  kit.sign('locker',canvasMap(128,416,(c,w,h)=>{
    c.fillStyle='#1c4f9c';c.fillRect(0,0,w,h)
    c.strokeStyle='#f1f4f6';c.lineWidth=9;c.beginPath();c.arc(64,58,43,0,Math.PI*2);c.stroke()
    c.fillStyle='#f1f4f6';c.fillRect(55,34,18,48);c.fillRect(40,49,48,18)
    c.fillRect(38,138,52,262)
    c.fillStyle='#b3292a';c.font='700 34px '+stationFont(false,'구호장비함')
    c.textAlign='center';c.textBaseline='middle'
    for(const [i,t] of [...'구호장비함'].entries())c.fillText(t,64,167+i*51)
  }),.74)
}
/** Physical length of one texture repeat, in metres. */
export const finishPitch={paving:1.6,'wall-square':.8,'wall-brick':.4,'wall-upright':.4,'wall-panel':1.2,'wall-marble':1.2,'ceiling-panel':1.2} as const

type DoorFinish={head:number,frame:number,glass:number}
const pale:DoorFinish={head:0xf1f2f1,frame:0xc6cac8,glass:0x7da7a5}
const dark:DoorFinish={head:0xf1f2f1,frame:0x4b4d50,glass:0x8b9698}
const grey:DoorFinish={head:0x8d9397,frame:0x9fb0ae,glass:0x7da7a5}
/** Full-height screens differ by installer. Lines 3 and 4 have black
 * frames, 5 and 7 pale ones, 6 and 8 a grey head with the names in white. */
export function doorFinish(route:string,id:string):DoorFinish|undefined{
  if(/^K[34]/.test(route))return dark
  if(/^K[57]/.test(route))return pale
  if(/^K[68]/.test(route))return Number(id)<810?pale:grey
  if(/^K2/.test(route))return {...pale,frame:0x8e9295,glass:0x8b9da0}
}

/** Second-phase platforms lay red studs across each doorway. Dark arrows at
 * both ends point to the train and one in the middle points out of it.
 * Information screens hang over the doors, turned along the platform.
 * Lines opened since 2016 lay yellow studs in front of the doors only.
 * Songjeong, Junggok, Taereung and Children's Grand Park photographs in
 * docs/seoul-underground-platforms.md. Sizes are read off the doors. */
export function doorwayMarks(b:Batch,positions:number[],edge:number,s:number,f:number,width:number,y:number,pads=false){
  const near=edge+s*(pads?.45:.488),far=edge+s*(pads?1.05:.792),h=f+.018,half=width/2+(pads?.2:0)
  positions.forEach((d,i)=>{
    b.sweep(pads?'bumps':'door-studs',d-half,d+half,[[near,h],[far,h]],pads?0xffffff:0xb9626b,pads?.3:.304,2)
    // Broad end on one edge of the studs, point towards the other.
    const arrow=(at:number,base:number,tip:number,span:number,color:number)=>{
      const p=(v:number,x:number)=>b.coord(at+v,x,h+.003)
      b.quad('base',p(-span,base),p(-.004,tip),p(.004,tip),p(span,base),color)
    }
    for(const o of [-1,1])arrow(d+o*(half-.14),far,far-s*.21,.13,0x3a383b)
    arrow(d,near,near+s*.21,.13,0x3a383b)
    if(pads||i%4!==1||i+1>=positions.length)return
    const at=(d+positions[i+1])/2,x=edge+s*.66,top=Math.min(f+3.02,y-.4)
    for(const o of [-1,1]){
      // A pair back to back, both leaning over the queue.
      const yaw=s*(HALF+o*.72),tilt=.4,u=at+o*.2
      b.box('rubber',u,x,top,.56,.37,.07,0x24272a,yaw,tilt)
      const n=Math.cos(tilt)*.037
      b.box('paint',u-Math.cos(yaw)*n,x+Math.sin(yaw)*n,top-Math.sin(tilt)*.037,.5,.3,.006,0x16283a,yaw,tilt)
    }
    b.box('steel',at,x,(top+.1+y)/2,.045,y-top-.1,.045,0x34373a)
  })
}
