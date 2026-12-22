import {type Batch,HALF} from '../geometry.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import type {Form} from './platform-form.ts'

// An island split by a wall down its middle, so each platform faces one row
// of doors. Dimensions are estimates from photographs of Singeumho, see
// docs/seoul-platform-form.md.
export const wallHalf=.9
export type Neighbour={name:string,en:string}
type Hall={a:number,z:number,d:number,x:number,f:number,stairs:number}

/** Lit boards with both neighbours, painted with the other station signs.
 * The next stop is on the right on either face: trains keep right, so a
 * passenger facing this wall sees them leave that way. */
export function centreBoards(kit:Surfaces,code:string,here:Neighbour,back:Neighbour|undefined,next:Neighbour|undefined,sheets:(()=>string)[]){
  return ([[back,next],[next,back]] as const).map(([left,right])=>{
    const key='Centre wall '+code+' '+(right?.name??'')
    sheets.push(()=>{
      if(!kit.has(key))kit.sign(key,canvasMap(512,288,(c,w,h)=>{
        c.fillStyle='#3b2f9b';c.fillRect(0,0,w,h)
        c.strokeStyle='#d6d5d0';c.lineWidth=8;c.strokeRect(4,4,w-8,h-8)
        c.textAlign='center';c.textBaseline='middle'
        const text=(s:string,x:number,y:number,size:number,width:number,color='#f4f2fb')=>{
          c.fillStyle=color;c.font='700 '+size+'px Seoul,"Malgun Gothic",sans-serif';c.fillText(s,x,y,width)
        }
        text(here.name,256,82,62,250);text(code,398,56,26,70);text(here.en,256,136,30,260)
        if(left){text(left.name,120,212,34,190,'#8f87cc');text(left.en,120,244,19,190,'#8f87cc')}
        if(right){
          text(right.name,392,212,38,190);text(right.en,392,246,21,190)
          c.fillStyle='#f3c93c';c.beginPath();c.moveTo(396,86);c.lineTo(420,100);c.lineTo(396,114);c.fill()
        }
      }))
      return key
    })
    return key
  })
}

/** Wall with a stone base, metal panels and name boards on both faces. */
export function centreWall(b:Batch,form:Form,h:Hall,map:string,boards:readonly string[]){
  const {a,z,f,x}=h,top=f+form.height+.04,rail=f+form.dadoHeight,joint=0x66686c
  const colour=form.core!,stone=form.dado??0xaaa598
  // The wall stops short of the stairs, which climb between the two halves.
  const spans=[[a,h.stairs-4.2],[h.stairs+9.5,z]] as const
  for(const [u,v] of spans){
    if(v-u<4)continue
    for(const s of [-1,1]){
      const face=x+s*wallHalf
      b.sweep('granite',u,v,[[face,f,.5],[face,f+.3,.85],[face,rail]],stone,1.2)
      b.sweep('steel',u,v,[[face,rail-.09,.8],[face+s*.03,rail-.08],[face+s*.03,rail,1.1],[face,rail+.012]],0xa9abac)
      b.sweep('base',u,v,[[face,rail,.95],[face,f+2.3,1.05],[face,top,.85]],colour,1,3.2)
      for(const y of [f+1.72,f+2.52])b.sweep('base',u,v,[[face+s*.006,y],[face+s*.006,y+.012]],joint,1,6.4)
      for(let d=h.d-Math.floor((h.d-u)/2.35)*2.35;d<v;d+=2.35)
        if(d>u)b.sweep('base',d-.007,d+.007,[[face+s*.006,rail+.01],[face+s*.006,top]],joint)
    }
    // Ends of each half: stone below, the same metal above.
    for(const d of [u+.05,v-.05]){
      b.box('granite',d,x,(f+rail)/2,wallHalf*2-.004,rail-f,.1,stone)
      b.box('base',d,x,(rail+top)/2,wallHalf*2-.004,top-rail,.1,colour)
    }
  }
  for(const key of boards)b.ownSign(key)
  const clear=(d:number,m:number)=>spans.some(([u,v])=>d>u+m&&d<v-m)
  for(const s of [-1,1]){
    const face=x+s*wallHalf,key=boards[s<0?0:1]
    for(let n=-4;n<=4;n++){
      const d=h.d+n*18.8+4.7
      if(clear(d,1)){b.box('steel',d,face+s*.02,f+2.12,.05,.86,1.46,0xc9c9c6);b.face(key,d,face+s*.048,f+2.12,1.4,.79,s*HALF)}
      const e=d+9.4
      if(n%2===0&&clear(e,2.4)){b.box('steel',e,face+s*.03,f+1.86,.06,.9,3.4,0xb4b8ba);b.face(map,e,face+s*.063,f+1.86,3.32,.83,s*HALF)}
    }
  }
}
