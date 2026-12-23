import type {Batch} from '../geometry.ts'
import {floorPitch} from './platform-form.ts'
import {stationKey} from './ansan-line.ts'

// Stone set into the platform floors of lines 3 and 4, read from the photographs
// listed in docs/seoul-line34-platforms.md. `u` runs from the platform edge
// inwards and is mirrored at the other edge. Widths come from the count of
// floor stones beside them, and the pitch along the track is an estimate.
type Piece={u:[number,number],a:number,z:number,color:number}
/** `tiles` covers the walkway with small octagon tiles in one colour. `inset`
 * leaves plain slabs along the edges, `reach` limits the tiles along the track.
 * `joint` is a metal cover over the gap between two slabs: distance from the
 * middle of the station and width. */
type Pattern={period:number,pieces:Piece[],/** Rings of paler stone, one beside the other along the platform. */rings?:{u:number,r:number,w:number,color:number},tiles?:number,inset?:number,reach?:[number,number],joint?:[number,number]}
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
const loose=(dark:number)=>[[1.6,0],[2.8,.8],[2,1.6],[3.6,2],[1.6,3.2],[3.2,3.6],[2.4,4.4]].map(([u,d],i)=>strip([u,u+.4],d,d+.4,i%2?dark:dark+0x080808))
const patterns:Readonly<Record<string,Pattern>>={
  // Hongje: broken black strips beside both rows of columns.
  'K3/324':{period:6.4,pieces:[strip([1.6,1.95],0,2.6,black),strip([1.6,1.95],3.2,5.8,black),strip([1.95,2.35],2.2,2.6,0x8d8c89)]},
  // Dongnimmun: a black meander of single stones between the columns.
  'K3/326':{period:12.4,pieces:[strip([2.2,3.4],2.2,2.6,black),strip([2.2,2.6],2.6,3.8,black),strip([2.6,3.4],3.4,3.8,black),strip([3.8,4.6],3,3.4,black)]},
  // Daehwa and Suyu: single darker stones scattered along the walkway.
  'K3/309':{period:4.8,pieces:loose(0x8f8a7f)},
  'K4/414':{period:4.8,pieces:loose(0x8b8b87)},
  // Maebong: pale lines along the platform with small black insets.
  'K3/343':{period:1.6,pieces:[strip([1.95,2.03],0,1.6,0xc9c9c4),strip([3.55,3.63],0,1.6,0xc9c9c4),strip([1.6,1.76],0,.16,0x37393b),strip([2.8,2.96],.8,.96,0x37393b),strip([4,4.16],0,.16,0x37393b)]},
  'K3/332':{period:2.6,pieces:fret(0x9a8670)},
  'K3/333':{period:4.8,pieces:chequer(0x77766f)},
  // Geumho: dark bars across the walkway.
  'K3/334':{period:1.6,pieces:[strip([1.6,3.4],0,.8,0x8b8a84)]},
  'K3/323':{period:4.8,pieces:chequer(0x9b9b99)},
  // Jongno 3-ga: a dark strip outside each row of columns.
  'K3/329':{period:0,pieces:[strip([1.4,1.75],0,0,0x6a6a6c)]},
  'K3/330':{period:4.8,pieces:chequer(0x8f8e8b)},
  // Suseo: brown bars across the walkway.
  'K3/349':{period:9.4,pieces:[strip([1.1,5],0,.3,0x9a6f58)]},
  'K4/417':{period:4.8,pieces:chequer(0xb8aea9)},
  // Hansung University: a grey grid.
  'K4/419':{period:6.4,pieces:[strip([1.2,1.6],0,6.4,0x84858a),strip([1.6,4.4],0,.4,0x84858a)]},
  'K4/421':{period:0,pieces:[strip([1.65,2.1],0,0,0xbdb4a9)]},
  'K4/420':{period:4.8,pieces:loose(0x74726e)},
  'K4/433':{period:0,pieces:[strip([4.05,4.45],0,0,0xd8cfc6)]},
  // Side platforms. Pieces past the wall are cut.
  'K3/318':{period:4.8,pieces:chequer(0x968b86)},
  // Ilsan line: pink granite among the grey stones.
  'K3/310':{period:4.8,pieces:chequer(0xb49a8f)},
  'K3/311':{period:4.8,pieces:chequer(0xb0978c)},
  'K3/312':{period:4.8,pieces:chequer(0xb39e94)},
  'K3/313':{period:4.8,pieces:chequer(0xb2947f)},
  'K4/411':{period:4.8,pieces:chequer(0xa28672)},
  'K4/410':{period:4.8,pieces:chequer(0x8a7365)},
  // Bulgwang: bars of darker stone in two staggered rows.
  'K3/322':{period:2.4,pieces:[strip([1.2,3],0,1.2,0x8f8e8a),strip([3,5.7],1.2,2.4,0x8f8e8a)]},
  // Express Bus Terminal: loose dark stones along the walkway.
  'K3/339':{period:3.2,pieces:[strip([1.6,2],0,.4,0x5d5d61),strip([2.4,2.8],.8,1.2,0x5d5d61),strip([2,2.4],1.6,2,0x5d5d61),strip([3.2,3.6],2.4,2.8,0x5d5d61)]},
  'K3/335':{period:4.8,pieces:chequer(0x86857f)},
  // Yangjae: stepped patches between the edge and the walkway.
  'K3/342':{period:4.8,pieces:[strip([1.2,1.8],0,1.6,0x8f867b),strip([1.8,2.4],.8,2.4,0x8f867b),strip([2.4,3],1.6,3.2,0x8f867b)]},
  // Daecheong: orange tiles along the wall, half a metre in front of it.
  'K3/347':{period:0,pieces:[strip([4.75,5.25],0,0,0xb86a3c)]},
  'K3/341':{period:4.8,pieces:loose(0x8c8e8c)},
  // Seoul Nat'l Univ. of Education: pale bars across dark speckled granite.
  'K3/340':{period:3.2,pieces:[strip([1.6,4.4],0,.6,0xc3c0b9),strip([1.6,2.2],.6,3.2,0xb2afa9)]},
  // Jichuk: a brighter green lane along the doors.
  'K3/319':{period:0,pieces:[strip([1.1,2.5],0,0,0x4c7c62)]},
  // Irwon: white tiles in grey frames.
  'K3/348':{period:5.6,pieces:[strip([1.2,1.7],0,5.6,0x838281),strip([1.7,5.7],0,.6,0x838281)]},
  // Garak Market: black bars out of step.
  'K3/350':{period:4.8,pieces:[strip([1.2,3.4],0,.3,0x45464a),strip([2.6,5],2.4,2.7,0x45464a)]},
  'K3/351':{period:9.4,pieces:[strip([1.1,5.7],0,.6,0x434449)]},
  // Ichon: dark granite panels between pale bars, as long as five slabs.
  'K4/430':{period:3.2,pieces:[strip([1.7,4.1],0,2.6,0x85847f)]},
  'K4/431':{period:4.8,pieces:chequer(0x9d9684)},
  // Miasageori: small dark stones out of step.
  'K4/416':{period:.8,pieces:[0,.4].flatMap(a=>[1.4,2.2,3,3.8].map(u=>strip([u+a,u+a+.2],a,a+.2,0x6f6a66)))},
  // Chongshin University: pale green stones among the grey ones.
  'K4/432':{period:6.4,pieces:[strip([1.2,2],0,.4,0xa3bba8),strip([2.4,2.8],0,1.2,0xa3bba8),strip([1.6,2.4],2.4,2.8,0xa3bba8),strip([3.2,3.6],2,3.2,0xa3bba8),strip([2.4,3.2],4,4.4,0xa3bba8),strip([1.2,1.6],4.4,5.6,0xa3bba8)]},
  // Mia: a dark band beside the yellow studs that steps inwards and breaks off.
  'K4/415':{period:6.4,pieces:[strip([1.15,1.5],0,2.4,0x55565a),strip([1.35,1.7],2.4,2.8,0x55565a),strip([1.55,1.9],2.8,5.2,0x55565a)]},
  'K4/434':{period:3.2,pieces:[strip([1.6,2.4],0,1.2,0x8b8a88),strip([2.8,3.6],1.6,2.8,0x8b8a88)]},
  // Seoul Racecourse Park: orange granite among beige slabs.
  'K4/436':{period:4.8,pieces:chequer(0xb8936f)},
  // Seoul Grand Park: pale rings side by side along the columns (#30032).
  'K4/437':{period:3.1,pieces:[],rings:{u:4.2,r:1.5,w:.34,color:0xcbbba9}},
  'K4/435':{period:4.8,pieces:chequer(0x8f8e84)},
  'K4/442':{period:4.8,pieces:[strip([2.8,3],0,4.8,0x7d7e80),strip([1.1,2.8],0,.2,0x7d7e80),strip([3,5.7],0,.2,0x7d7e80)]},
  'K4/425':{period:0,pieces:[strip([2.3,2.7],0,0,0x7d7d7c)]},
  // Sangnoksu and Gojan: green tiles with nested octagons.
  'K4/448':{period:0,pieces:[],tiles:0x9faa97},
  'K4/451':{period:0,pieces:[],tiles:0xa9ada0},
  // Ansan: the same tiles down the middle of one half, plain slabs elsewhere.
  // Which half they lie in is an estimate.
  'K4/453':{period:0,pieces:[],tiles:0xaab09f,inset:2.1,reach:[-96,8]},
  // Baengma: dark slabs behind the yellow studs, some three and a half metres
  // long (353). Their spacing along the track is an estimate.
  'Kc/K324':{period:9,pieces:[strip([1.45,2.05],0,3.6,0x55565a)]},
  'KcS/K324':{period:9,pieces:[strip([1.45,2.05],0,3.6,0x55565a)]},
  // Yadang: short dark bars across the middle of the walkway (18935).
  'Kc/K328':{period:1.8,pieces:[strip([2.4,4.7],0,.2,0x4c4e55)]},
  'KcS/K328':{period:1.8,pieces:[strip([2.4,4.7],0,.2,0x4c4e55)]},
  // Daeseong-ri: dark bars across the middle of the walkway, every other one
  // set back (26757, 27834).
  ...Object.fromEntries(['Kf/P131','KfG/P131'].map(key=>[key,{period:3.6,pieces:[strip([2.1,3.7],0,.6,0x6b6c70),strip([2.7,3.7],1.8,2.4,0x6b6c70)]}])),
  // Wondeok and Yongmun: dark slabs beside the middle of the walkway and a
  // metal cover across the platform (29782, 20481). Gangmae has the cover
  // alone (25245, 39447). Spacing and position are estimates.
  'Kc/K136':{period:7.2,pieces:[strip([1.8,3.6],0,.6,0x66676b)],joint:[-14.6,.09]},
  'Kc/K137':{period:7.2,pieces:[strip([1.5,2.7],0,.6,0x66676b),strip([2.4,3.6],3.6,4.2,0x66676b)],joint:[-14.6,.22]},
  ...Object.fromEntries(['Kc/K319','KcS/K319'].map(key=>[key,{period:0,pieces:[],joint:[-14.6,.28]}] as const)),
  // Seoul Station: a dark line along pale slabs, as renewed by 2018.
  'K4/426':{period:0,pieces:[strip([2.3,2.55],0,0,0x434547)]},
  // Dongdaemun History & Culture Park: pink granite lanes.
  'K4/422':{period:0,pieces:[strip([1.5,2.1],0,0,0xb3988a),strip([3.6,4.2],0,0,0xb3988a)]},
  // Chungmuro: dark bars across the platform. Their spacing is an estimate.
  'K4/423':{period:9.4,pieces:[strip([1.5,4.4],0,.6,0x6b6a66)]}
}
export const floorPattern=(route:string,id:string)=>patterns[stationKey(route,id)]

/** Lay the pattern between a and z. `wall` is the closed side of a side
 * platform, which has only one edge to measure from. */
export function layFloor(b:Batch,p:Pattern,a:number,z:number,left:number,right:number,f:number,origin:number,light:(d:number)=>number,wall=0){
  const h=f+.004,lay=(l:number,r:number,from:number,to:number,color:number)=>
    b.sweep('paving',from,to,[[l,h,1.16],[r,h,1.16]],color,1.6,1.55,undefined,light,false,undefined,origin)
  const place=({u:[l,far],color}:Piece,from:number,to:number)=>{
    // Leave the middle clear where the platform tapers, and stop at a wall.
    const r=wall?Math.min(far,right-left-.12):far
    if(r-l<.1||r>(right-left)/2&&!wall)return
    if(wall>=0)lay(left+l,left+r,from,to,color)
    if(wall<=0)lay(right-r,right-l,from,to,color)
  }
  if(p.joint){
    const at=origin+p.joint[0],half=p.joint[1]/2
    if(at-half>a&&at+half<z)b.quad('steel',b.coord(at-half,left+.4,h+.003),b.coord(at+half,left+.4,h+.003),b.coord(at+half,right-.4,h+.003),b.coord(at-half,right-.4,h+.003),0xa9acad)
  }
  if(p.tiles!==undefined){
    const {inset=1.08,reach}=p,pitch=floorPitch.octagon
    const l=left+(wall>=0?inset:.12),r=right-(wall<=0?inset:.12)
    if(reach){a=Math.max(a,origin+reach[0]);z=Math.min(z,origin+reach[1])}
    if(z-a<.1||r-l<.4)return
    b.sweep('floor-octagon',a,z,[[l,h,1.1],[(l+r)/2,h,1.1],[r,h,1.1]],p.tiles,pitch,1.55,undefined,light,false,undefined,Math.round(origin/pitch)*pitch)
    return
  }
  if(!p.period){for(const s of p.pieces)place(s,a,z);return}
  for(let k=Math.floor((a-origin)/p.period);origin+k*p.period<z;k++){
    const base=origin+k*p.period
    if(p.rings){
      const {u,r,w,color}=p.rings,n=14
      for(const x of [...wall>=0?[left+u]:[],...wall<=0?[right-u]:[]])for(let i=0;i<n;i++){
        const s=2*Math.PI*i/n,e=2*Math.PI*(i+1)/n,d=base+r+Math.cos((s+e)/2)*r
        if(d<a||d>z)continue
        const at=(t:number,q:number)=>b.coord(base+r+Math.cos(t)*q,x+Math.sin(t)*q,h)
        b.quad('paving',at(s,r),at(e,r),at(e,r-w),at(s,r-w),color,1.6)
      }
    }
    // Pieces are cut at the ends of a section, so neighbours never overlap.
    for(const s of p.pieces){
      const from=Math.max(a,base+s.a),to=Math.min(z,base+s.z)
      if(to-from>.05)place(s,from,to)
    }
  }
}
