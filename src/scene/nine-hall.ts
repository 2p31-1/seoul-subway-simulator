import type {ColorRepresentation} from 'three'
import type {Batch} from './geometry.ts'

export type Hall={half:number;left:number;right:number;top:number}

/** Two stations open into a taller hall between their stairs. Dangsan (913)
 * is open over the island, with a deep lit beam at each column: photos 20177
 * and 29065. Saetgang (916) rises from the platform wall itself, tiled to the
 * top, with a beam along the columns: photos 41271 and 26128. Extent and height
 * are estimated. */
export function nineHall(code:number,left:number,right:number,s:number,roof:number):Hall|undefined{
  if(code===913)return {half:11.3,left:left+1.6,right:right-1.6,top:roof+2.05}
  if(code===916)return {half:11.3,left:s>0?left+1.95:left+.02,right:s>0?right-.02:right-1.95,top:roof+4.1}
}

/** The shaft above the ordinary ceiling line, its crown and its cross beams. */
export function drawHall(b:Batch,hall:Hall,mid:number,roof:number,ceiling:ColorRepresentation,tile:ColorRepresentation,lit:boolean,row?:number){
  const {half,left,right,top}=hall,a=mid-half,z=mid+half,centre=(left+right)/2,width=right-left
  b.sweep('light',a,z,[[left,top,.74],[centre,top,.98],[right,top,.74]],ceiling,1,.75)
  for(const [x,s] of [[left,1],[right,-1]]){
    b.sweep('light',a,z,[[x,roof,.94],[x,(roof+top)/2,.84],[x,top,.68]],tile,1,.75)
    for(let h=roof+.62;h<top-.1;h+=.62)b.sweep('paint',a,z,[[x+s*.012,h],[x+s*.012,h+.014]],0x77777a)
    for(let d=a+1.1;d<z;d+=lit?2.4:1.2)b.box('paint',d,x+s*.008,(roof+top)/2,.01,top-roof,.012,0x77777a)
  }
  const p=(d:number,x:number,y:number)=>b.coord(d,x,y)
  for(const d of [a,z]){
    b.quad('light',p(d,left,roof),p(d,right,roof),p(d,right,top),p(d,left,top),0xb5b1ab)
    b.box('paint',d,centre,roof+.62,width,.014,.02,0x77777a)
  }
  for(let x=left+1.2;x<right-.3;x+=1.2)b.sweep('paint',a,z,[[x,top-.01],[x+.016,top-.01]],0x7f8082)
  for(const o of [-6,0,6]){
    const d=mid+o,depth=lit?.92:1.05
    const y=roof+(lit?depth/2-.03:2.15)
    b.box('paint',d,centre,y,width,depth,1.1,tile)
    b.box('paint',d,centre,y-depth/2-.006,width-.02,.012,1.12,0xa3a19c)
    for(const e of [-1,1]){
      b.box('paint',d+e*.553,centre,y-.12,width-.02,.013,.008,0x77777a)
      // Dangsan has a lamp trough running the length of each beam face.
      if(lit)b.box('strip',d+e*.558,centre,y+.16,width-.04,.17,.016,0xfefdf1)
    }
  }
  if(row!==undefined){
    // Beam over the column line, a lit slot beside the doors and a window
    // high in each end wall.
    const y=roof+2.15,door=row<centre?1:-1,edge=door>0?right:left
    b.sweep('paint',a,z,[[row-.5,y+.5],[row-.5,y-.5]],tile)
    b.sweep('paint',a,z,[[row+.5,y-.5],[row+.5,y+.5]],tile)
    b.sweep('light',a,z,[[row-.5,y-.5],[row+.5,y-.5]],0xa3a19c)
    b.sweep('light',a,z,[[row-.5,y+.5],[row+.5,y+.5]],0x8f8d89)
    b.sweep('strip',a,z,[[edge-door*.03,y+.62],[edge-door*.03,y+.74]],0xf5fffd)
    for(const [d,s] of [[a,1],[z,-1]])b.box('strip',d+s*.03,centre+door*.5,top-.62,1.9,.62,.02,0xe3eee6)
  }
  for(const x of [left+width*.25,right-width*.25])for(const o of [-9,-3,3,9])
    b.box('lamp',mid+o,x,top-.02,.2,.03,.2,0xf4fcff)
}
