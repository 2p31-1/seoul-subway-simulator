import {HALF,type Batch} from '../geometry.ts'
import {eight} from './plastic-seats.ts'
import type {platformShop} from './platform-furniture.ts'

// Single objects read from platform photographs of Lines 3 and 4. Links are in
// docs/seoul-line34-platforms.md. Sizes and places along the platform are estimates.

/** Rescue lockers beside the window seats of Changdong and Oksu. */
export const wallLockers:Readonly<Record<string,number>>={'K4/412':0x1d55a5,'K3/335':0x1f7a4c}
/** `s` points from the platform to the wall behind the locker. */
export function wallLocker(b:Batch,d:number,x:number,s:number,f:number,color:number){
  const w=.56,l=.92,h=1.95,front=x-s*w/2
  b.box('paint',d,x,f+h/2+.04,w,h,l,color)
  b.box('rubber',d,x,f+.03,w-.05,.06,l-.05,0x25282b)
  b.box('glass',d,front-s*.006,f+1.12,.012,1.45,l-.2,0x9fb3ad)
  b.box('paint',d,front-s*.008,f+h-.12,.014,.16,l-.12,0xe6e9e6)
  b.box('steel',d+l/2-.09,front-s*.02,f+1.05,.03,.2,.04,0xb9bcbd)
}

/** Dongjak: glazed lift shaft between steel posts, its doors towards the
 * middle of the platform. */
export const platformLifts:ReadonlySet<string>=new Set(['K4/431'])
export function platformLift(b:Batch,d:number,x:number,f:number,top:number,face:number){
  const w=2.1,l=2.2,door=2.12,steel=0xb4b6b5
  for(const p of [-1,1])for(const q of [-1,1])b.box('steel',d+p*l/2,x+q*w/2,(f+top)/2,.16,top-f,.16,steel)
  for(const h of [f+.1,f+door+.36,top-.1]){
    for(const q of [-1,1])b.box('steel',d,x+q*w/2,h,.1,.16,l,steel)
    for(const p of [-1,1])b.box('steel',d+p*l/2,x,h,w,.16,.1,steel)
  }
  const mid=(f+top)/2
  for(const q of [-1,1])b.box('glass',d,x+q*w/2,mid,.03,top-f-.3,l-.16,0x9fbdbd)
  b.box('glass',d-face*l/2,x,mid,w-.16,top-f-.3,.03,0x9fbdbd)
  b.box('glass',d+face*l/2,x,(f+door+top)/2+.2,w-.16,top-f-door-.6,.03,0x9fbdbd)
  const e=d+face*l/2
  for(const q of [-1,1]){
    b.box('glass',e,x+q*.78,f+door/2+.12,.42,door,.03,0x9fbdbd)
    b.box('steel',e,x+q*.27,f+door/2+.08,.52,door,.06,0xc2c4c3)
    b.box('glass',e+face*.034,x+q*.24,f+1.3,.16,1.1,.012,0x4f6468)
  }
  b.box('steel',e+face*.02,x,f+door+.2,w,.2,.1,0xcfd1d0)
  b.box('steel',e+face*.06,x+.62,f+1.1,.09,.3,.02,0x6b7072)
  // The car waits at the platform.
  b.box('paint',d-face*.06,x,f+1.2,w-.36,2.3,.05,0xcfcdc6)
  b.box('lamp',d,x,f+2.36,1.2,.03,1.2,0xf1f4ff)
  b.face('shadow',d,x,f+.03,w+.7,l+.7,0,0xffffff,-HALF)
}

type Shop=Parameters<typeof platformShop>[4]
/** Indeogwon: shop against the wall, pale below and glazed above, with a dark head. */
export const wallShops:Readonly<Record<string,Shop>>={'K4/440':{fascia:0x565a60,frame:0xc9cdcd,panel:0xa9c9c8,open:true}}

/** Anguk: white eight-sided seat on a narrower foot round some of the columns. */
export const footSeats:ReadonlySet<string>=new Set(['K3/328'])
export function footSeat(b:Batch,d:number,x:number,f:number){
  b.place(eight,'base',d,x,f+.17,1,.34,1,0xdededb)
  b.place(eight,'base',d,x,f+.4,1.36,.12,1.36,0xf0f0ee)
  b.face('shadow',d,x,f+.03,3.3,3.3,0,0xffffff,-HALF)
}

/** Painted stripes round the square posts of the open platforms, as the middle
 * above the floor, the height and the colour. */
export const postStripes:Readonly<Record<string,readonly (readonly [number,number,number])[]>>={
  'K4/445':[[1.32,.1,0xd98f2b],[1.44,.14,0xb63a2c],[1.56,.1,0xe0b93a]],
  'K4/447':[[1.85,.2,0xcf8650]],
  'K4/454':[[.6,.2,0xd9902f],[.81,.22,0xa52f2c],[1.02,.2,0xd9902f]],
  'K4/452':[[.95,.3,0xb5382f],[1.25,.3,0xd9b23a]]
}
/** Hangnyeoul: red slatted benches back to back, one between the columns. */
export const twinBenches:Readonly<Record<string,number>>={'K3/346':0xa8322a}
export function twinBench(b:Batch,d:number,x:number,f:number,color:number){
  const long=1.9
  for(const q of [-1,1]){
    for(const o of [.09,.21,.33,.45])b.box('paint',d,x+q*o,f+.42,.1,.05,long,color)
    b.box('paint',d,x+q*.055,f+.76,.045,.16,long-.12,color)
    b.box('paint',d+q*.66,x,f+.58,.06,.42,.09,color)
    b.box('steel',d+q*.7,x,f+.37,.94,.06,.07,0x2b2c2e)
    for(const o of [-.36,.36])b.box('steel',d+q*.7,x+o,f+.18,.09,.36,.07,0x2b2c2e)
  }
  b.face('shadow',d,x,f+.03,1.9,long+.7,0,0xffffff,-HALF)
}

/** Dongdaemun: towards Oido a block fills the middle of the island, and only
 * the ways along the doors are left. Offsets run from the middle of the
 * station towards Oido, `half` is half the width. */
export const centreBlocks:Readonly<Record<string,{from:number,to:number,half:number}>>={'K4/421':{from:66,to:101,half:1.2}}
/** White panels over a dark foot, with a sky blue band at eye level. */
export function centreBlock(b:Batch,a:number,z:number,x:number,half:number,f:number,top:number){
  const white=0xeceeec,sky=0x4a9fd2,joint=0x3c4044,foot=f+.12,low=f+1.75,high=f+2.05
  for(const s of [-1,1]){
    const face=x+s*half,out=face+s*.006
    b.sweep('base',a,z,[[face,f,.5],[face,foot]],0x2a2829,1.6)
    b.sweep('paint',a,z,[[face,foot,.95],[face,low,1.03]],white,1,6.4)
    b.sweep('paint',a,z,[[face,low],[face,high]],sky,1,6.4)
    b.sweep('paint',a,z,[[face,high,1.03],[face,top,.9]],white,1,6.4)
    for(const y of [low,high])b.sweep('base',a,z,[[out,y-.007],[out,y+.007]],joint,1,6.4)
    for(let d=a+1.8;d<z-.3;d+=1.8)b.sweep('base',d-.007,d+.007,[[out,foot],[out,top]],joint)
  }
  for(const d of [a+.04,z-.04]){
    const part=(from:number,to:number,color:number)=>b.box('paint',d,x,(from+to)/2,half*2-.004,to-from,.08,color)
    part(f,foot,0x2a2829);part(foot,low,white);part(low,high,sky);part(high,top,white)
  }
}
