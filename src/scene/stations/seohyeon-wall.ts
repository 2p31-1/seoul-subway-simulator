import {tint,type Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'

const brown=0xb06a3c,ochre=0xc9a068,maroon=0x6e3a2c
/** Tile size of the wall. A coloured tile is as wide and half as tall. */
const size=.2
/** First tile, end, course above the floor, colour. Tiles count to the right from the middle of the name board. */
type Run=[from:number,to:number,course:number,color:number]
const course=2
// Photograph 33977: the low course ends to the right of the bench and climbs one
// course at a time. The block at its head (28705) is seen only along its left
// side, so its right side repeats the left.
const block=(at:number):Run[]=>[
  [at+1,at+6,10,brown],[at,at+7,9,brown],[at+1.5,at+5.5,9,ochre],[at+1,at+6,8,brown],[at+2,at+5,8,ochre],[at+2,at+5,7,ochre]
]
export const climb:Run[]=[[-40,7,course,brown],[6,8,3,brown],[7,9,4,brown],[8,10,5,brown],[9,11,6,brown],[10,12,7,brown],[17,40,course,brown],...block(11)]
// Photographs 26454 and 28705: a brown run right below the board, cut off at a
// slant on the right, goes down in steps to the left.
export const slope:Run[]=[[-40,-6,course,brown],[-8,-5,3,brown],[-7,-4,4,brown],[-6,-3.4,5,brown],[-4.4,-2.4,6,brown],[-3.4,2.2,7,brown],[.6,2.4,5,maroon],[14,40,course,brown],...block(6)]

/** Stepped tile picture on the wall of Seohyeon, one bay of 16 m round the board at `d`.
 * `s` points from the wall to the tracks, so +s along the track is to the right. */
export function seohyeonBay(b:Batch,d:number,x:number,s:number,f:number,odd:boolean,a:number,z:number){
  const on=(k:number)=>x+s*k
  for(const [from,to,row,color] of odd?slope:climb){
    const p=d+s*from*size,q=d+s*to*size,lo=Math.max(a,Math.min(p,q)),hi=Math.min(z,Math.max(p,q))
    if(hi-lo<.02)continue
    const low=f+row*size,out=color===brown?.018:.022
    b.sweep('wall-square',lo,hi,[[on(out),low],[on(out),low+size]],tint(color,1.5),finishPitch['wall-square'])
    b.sweep('base',lo,hi,[[on(out+.003),low+size/2-.003],[on(out+.003),low+size/2+.003]],0x5a4a40)
  }
  if(!odd)return
  const tip=(q:number,h:number)=>b.coord(d+s*q*size,on(.018),f+h*size)
  const [p,q,r]=[tip(2.2,8),tip(2.2,7),tip(3.1,7)]
  b.quad('paint',p,q,r,p,tint(brown,1.5))
}
