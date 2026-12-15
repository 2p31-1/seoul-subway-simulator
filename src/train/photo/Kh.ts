// Gyeonggang sets 12 and 09. The silver body has full-height blue door
// panels, pressed horizontal beads and a solid blue panel below the mask.
// https://commons.wikimedia.org/wiki/File:Korail_emu371012_outside_(cropped).jpg
// https://commons.wikimedia.org/wiki/File:Korail_Class_371000_train_371x09.jpg
import type {TrainSpec} from '../fleet.ts'
import type {CarSpace} from '../shell.ts'
import {type CoachMesh,alloy,chrome,sideAt,trim,darkGlyph} from '../geometry.ts'
import {placard} from '../printing.ts'
import {rotemFace} from './Kf.ts'

export function face(m:CoachMesh,f:TrainSpec,g:CarSpace,rear:boolean){
  rotemFace(m,f,g,rear,true)
}

export function stripe(m:CoachMesh,f:TrainSpec,x:number,z0:number,z1:number){
  const d=Math.sign(x),b=f.floor,S=sideAt(x+d*.003)
  if(Math.abs(x)<f.width/2-.015)return
  if(Math.abs(z0+f.length/2-.48)<.001)return
  const length=z1-z0,z=(z0+z1)/2
  if(length<.18)return
  for(const y of [-.146,-.079,.066,.145,.266,.366,1.816,2.154,2.224]){
    const t=b+y
    m.sheet(trim,0x8c9195,S,z0,t,z1,t+.011)
    m.sheet(chrome,0xe3e6e9,S,z0,t+.011,z1,t+.026)
    if(m.detailed)m.box(alloy,0xbfc3c6,[x+d*.003,t+.017,z],[.008,.008,length])
  }
  if(length>2.8&&Math.abs(z)>3){
    m.sticker(darkGlyph,placard.operator,sideAt(x+d*.006),z,b+.594,-d*1.253,.289)
  }
}
