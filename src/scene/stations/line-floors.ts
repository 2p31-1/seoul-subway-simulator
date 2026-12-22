import type {Batch} from '../geometry.ts'

// Stone set into the island floors of lines 3 and 4, read from the photographs
// listed in docs/seoul-line34-platforms.md. `u` runs from the platform edge
// inwards and is mirrored at the other edge. Widths come from the count of
// floor stones beside them, and the pitch along the track is an estimate.
type Piece={u:[number,number],a:number,z:number,color:number}
type Pattern={period:number,pieces:Piece[]}
const black=0x3b3c3f
const strip=(u:[number,number],a:number,z:number,color:number):Piece=>({u,a,z,color})
/** One bay of the fret at Dongguk University, laid as bars of a square spiral. */
const fret=(color:number)=>{
  const w=.2,at=1.75,p:Piece[]=[]
  // [across from, across to, along from, along to]
  for(const [l,r,a,z] of [[0,1.2,0,w],[0,w,w,2.4],[w,1,2.2,2.4],[.8,1,.8,2.2],[.4,.8,.8,1],[.4,.6,1,1.8]])
    p.push(strip([at+l,at+r],a,z,color))
  return p
}
const chequer=(dark:number)=>{
  const p:Piece[]=[]
  // Darker stones in twos and threes, one stone out of step in every row.
  for(let row=0;row<6;row++)for(let k=0;k<2;k++){
    const u=1.6+((row*.8+k*1.6)%3.2)
    if(u<4)p.push(strip([u,Math.min(4,u+.8)],row*.8,row*.8+.8,row%2?dark:dark+0x0a0a0a))
  }
  return p
}
const patterns:Readonly<Record<string,Pattern>>={
  // Hongje: broken black strips beside both rows of columns.
  'K3/324':{period:6.4,pieces:[strip([1.6,1.95],0,2.6,black),strip([1.6,1.95],3.2,5.8,black),strip([1.95,2.35],2.2,2.6,0x8d8c89)]},
  // Dongnimmun: a black meander of single stones between the columns.
  'K3/326':{period:12.4,pieces:[strip([2.2,3.4],2.2,2.6,black),strip([2.2,2.6],2.6,3.8,black),strip([2.6,3.4],3.4,3.8,black),strip([3.8,4.6],3,3.4,black)]},
  'K3/332':{period:2.6,pieces:fret(0x9a8670)},
  'K3/333':{period:4.8,pieces:chequer(0x77766f)},
  // Geumho: dark bars across the walkway.
  'K3/334':{period:1.6,pieces:[strip([1.6,3.4],0,.8,0x8b8a84)]},
  'K4/425':{period:0,pieces:[strip([2.3,2.7],0,0,0x7d7d7c)]},
  'K4/426':{period:0,pieces:[strip([2,2.2],0,0,0x434547)]}
}
export const floorPattern=(route:string,id:string)=>patterns[route+'/'+id]

/** Lay the pattern on an island platform between a and z. */
export function layFloor(b:Batch,p:Pattern,a:number,z:number,left:number,right:number,f:number,origin:number,light:(d:number)=>number){
  const h=f+.004,lay=(l:number,r:number,from:number,to:number,color:number)=>
    b.sweep('paving',from,to,[[l,h,1.16],[r,h,1.16]],color,1.6,1.55,undefined,light,false,undefined,origin)
  const place=({u:[l,r],color}:Piece,from:number,to:number)=>{
    // Leave the middle clear where the platform tapers.
    if(r>(right-left)/2)return
    lay(left+l,left+r,from,to,color)
    lay(right-r,right-l,from,to,color)
  }
  if(!p.period){for(const s of p.pieces)place(s,a,z);return}
  for(let k=Math.floor((a-origin)/p.period);origin+k*p.period<z;k++){
    const base=origin+k*p.period
    // Pieces are cut at the ends of a section, so neighbours never overlap.
    for(const s of p.pieces){
      const from=Math.max(a,base+s.a),to=Math.min(z,base+s.z)
      if(to-from>.05)place(s,from,to)
    }
  }
}
