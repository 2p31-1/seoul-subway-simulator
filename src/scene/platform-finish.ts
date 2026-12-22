import * as T from 'three'
import {random} from './geometry.ts'
import {canvasMap,type Surfaces} from './materials.ts'
import {stationFont} from './koreanSigns.ts'
import rows from '../seoul/platform-finish.json' with {type:'json'}

// Masonry shared by the underground platforms. Joints are printed at a
// physical pitch, so a survey colour is the colour of the stone itself.
// Sizes are read off platform photographs against the 2.1 m door leaves.
export type Wall='square'|'brick'|'upright'|'panel'
export type Posts='all'|'stairs'|'none'
type Row={route:string,ids:string[],wall?:Wall,posts?:Posts,clad?:'tile'|'panel'|'steel',radius?:number,guide?:boolean}
export type Finish=Readonly<{wall:Wall,posts:Posts,clad:'tile'|'panel'|'steel',radius:number,round?:boolean,guide:boolean,wood:boolean,cabinet:boolean,ceiling:number}>

const known=new Map<string,Omit<Row,'route'|'ids'>>()
for(const {route,ids,...row} of rows as Row[])for(const id of ids){
  const key=route+'/'+id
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
    guide:!second&&!metro,wood:second,cabinet:second||metro,
    // Survey colours of lines 3 and 4 were read from lit ceilings. The lamps
    // of the scene shine down, so the panel would show about half of that.
    ceiling:/^K[34]/.test(route)?1.8:1,
    ...known.get(route.replace(/^(K5)M$/,'$1')+'/'+id)
  }
}

const tone=['#eeeeec','#e6e6e4','#ebebe9','#e3e3e1']
/** Materials drawn by finishMaterials(). */
export const finishKeys:readonly string[]=['paving','wall-square','wall-brick','wall-upright','wall-panel','ceiling-panel','post-tile','post-tile-flat','locker']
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
  // A unit cylinder carries U around and V up. 0.1 × 0.2 m tiles on a
  // post about 1.06 m across and 2.9 m high.
  const post=tiles('post-tile',4,4,5,'#4d4b47')
  post.repeat.set(8.25,3.5)
  const face=kit.keep(post.clone())
  face.repeat.set(2,3.5)
  kit.set('post-tile-flat',new T.MeshStandardMaterial({map:face,roughness:.31,metalness:.02}))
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
export const finishPitch={paving:1.6,'wall-square':.8,'wall-brick':.4,'wall-upright':.4,'wall-panel':1.2,'ceiling-panel':1.2} as const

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
