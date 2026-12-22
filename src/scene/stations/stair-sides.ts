import type {Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'
import {stationKey} from './ansan-line.ts'

// Tiled or stone cladding on the walls beside the platform stairs of lines 3
// and 4, with the square pier at the foot of each wall. Finish and colour are
// read from the photographs listed in docs/seoul-line34-platforms.md. The
// size of the piers is an estimate from the door height.
type Skin='wall-square'|'wall-upright'|'wall-panel'
type Side=Readonly<{skin:Skin,color:number,base:number,
  /** Upright strip along both edges of the pier. */
  strip?:number}>
const sides:Readonly<Record<string,Side>>={
  'K3/320':{skin:'wall-square',color:0x9c5530,base:0x2c2624},
  'K3/323':{skin:'wall-upright',color:0xe0d5b4,base:0x3a3230,strip:0xcf8a52},
  'K3/324':{skin:'wall-upright',color:0xd9cfb6,base:0x231f20},
  'K3/327':{skin:'wall-panel',color:0x77756d,base:0x3b3a38},
  'K3/328':{skin:'wall-upright',color:0xb08468,base:0x4a4542},
  'K4/416':{skin:'wall-square',color:0xe2cba6,base:0x55473a}
}
const pier=.38

/** `d` is the front of the first step and `x` the middle of the flight. */
export function stairSides(b:Batch,route:string,id:string,d:number,x:number,f:number,y:number,top:number,wide:boolean){
  const side=sides[stationKey(route,id)]
  if(!side)return
  // The same flight as Station.stairs: 0.157 m risers and 0.292 m treads.
  const steps=Math.ceil((y-f)/.157),width=wide?2.14:1.64,{skin,color}=side,tile=finishPitch[skin]
  const z=d+steps*.2985,a=d-steps*.0065
  for(const o of [-1,1]){
    const cheek=x+o*(width/2+.057)
    // Outside, in front of the plain tiles of Station.stairs.
    for(const u of [cheek-o*.058,cheek+o*.071])b.sweep(skin,a,z,[[u,f],[u,y]],color,tile)
    const inner=cheek-o*.07,outer=inner+o*pier,front=d-.2-pier/2,back=front+pier
    for(const u of [inner,outer])b.sweep(skin,front,back,[[u,f],[u,top]],color,tile)
    for(const v of [front,back])b.quad(skin,b.coord(v,inner,f),b.coord(v,inner,top),b.coord(v,outer,top),b.coord(v,outer,f),color,tile)
    b.box('base',d-.2,(inner+outer)/2,f+.06,pier+.02,.12,pier+.02,side.base)
    if(side.strip!==undefined)for(const u of [inner+o*.05,outer-o*.05])
      b.box('paint',front-.004,u,(f+.12+top)/2,.07,top-f-.12,.012,side.strip)
  }
}
