import type {Batch} from '../geometry.ts'
import type {Post} from './own-halls.ts'

// Ticket halls of the old underground part of Line 1 that were refitted.
// Dongdaemun and Jongno 5-ga (photographs 21104, 21110, 23563, 21098) have
// thin metal slats across the ceiling, unbroken tubes along the hall and
// steel over pale granite on walls and columns. Sinseol-dong (23558, 32785)
// has the same ceiling. Heights and pitches are estimates.

/** Slats and tubes, and whether steel covers the heads of the columns. */
const fits:Record<string,{steel:boolean}>={'126':{steel:false},'128':{steel:true},'129':{steel:true}}
/** Charcoal boards with a yellow field for the way out: 26773, 41361 and 32810
 * show them at Jongno 3-ga and City Hall as well. */
const charcoal=new Set(['126','128','129','130','132'])
const line1=(line:string)=>/^K1/.test(line)
export const charcoalBoards=(line:string,id:string)=>line1(line)&&charcoal.has(id)
export const slatHall=(line:string,id:string)=>line1(line)?fits[id]:undefined

type Shape={left:number,right:number,a:number,z:number,gate:number,y:number,top:number}
/** Steel covers the upper part from here up, above the floor. */
const seam=2.08
// Dark gaps shimmer in the distance, so they are only a shade darker.
const pitch=.2,slat=.125
export function slatCeiling(b:Batch,{left,right,a,z,top}:Shape,aisle:number){
  b.sweep('base',a,z,[[left,top+.05],[right,top+.05]],0x7b7f81)
  const n=Math.floor((z-a)/pitch)
  for(let i=0;i<n;i++){
    const d=a+(i+.5)*(z-a)/n
    b.sweep('paint',d-slat/2,d+slat/2,[[left,top],[right,top]],0xb7babb)
  }
  // Tubes on the inner side of the columns and along both walls.
  for(const x of [left+.35,left+aisle+.95,right-aisle-.95,right-.35]){
    b.sweep('steel',a+.1,z-.1,[[x-.13,top],[x-.13,top-.03],[x+.13,top-.03],[x+.13,top]],0xc6c9c8)
    b.sweep('lamp',a+.15,z-.15,[[x-.09,top-.04],[x+.09,top-.04]],0xe8f0ff)
  }
  // Single downlights over the middle.
  for(let d=a+3;d<z-1.5;d+=6)b.box('lamp',d,(left+right)/2,top-.02,.2,.03,.2,0xe8f0ff)
}
export function steelHeads(b:Batch,{left,right,a,z,y,top}:Shape,posts:readonly Post[]){
  const tint=0x8b8f92
  for(const [x,s] of [[left,1],[right,-1]] as const)b.sweep('steel',a,z,[[x+s*.014,y+seam],[x+s*.014,top]],tint)
  // The end walls, above the doors of the exits.
  for(const [d,low] of [[a+.014,seam],[z-.014,2.5]] as const)
    b.quad('steel',b.coord(d,left,y+low),b.coord(d,left,top),b.coord(d,right,top),b.coord(d,right,y+low),tint)
  for(const [d,x,r,h] of posts)b.box('steel',d,x,y+(seam+h)/2,r*1.6+.016,h-seam,r*1.6+.016,tint)
}
