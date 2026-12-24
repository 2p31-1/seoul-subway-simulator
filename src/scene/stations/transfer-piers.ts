import * as T from 'three'
import type {Batch} from '../geometry.ts'

// Bulgwang: a row of broad panelled piers with round corners stands before the
// wall at the end towards Yeonsinnae, where passengers change to Line 6. A dark
// glazed strip runs over their heads. Read from the photographs linked in
// docs/seoul-line34-platforms.md. Sizes and places are estimates.
type Row={
  /** End of the platforms: 1 towards the last stop of the line, -1 the first. */
  toward:1|-1
  /** Middle of the outermost pier from the platform end, spacing and number. */
  inset:number,pitch:number,count:number
  color:number}
const rows:Readonly<Record<string,Row>>={
  'K3/322':{toward:-1,inset:9.5,pitch:4.3,count:4,color:0xd4dcb6}
}
export const pierRow=(station:string):Row|undefined=>rows[station]
export const pier={length:1.35,depth:.86,gap:.42}

/** Upright prism of 1 m around the origin with round corners. */
function rounded(l:number,w:number,r:number){
  const s=new T.Shape(),x=w/2,z=l/2
  s.moveTo(-x+r,-z)
  for(const [u,v,t] of [[x-r,-z+r,-.5],[x-r,z-r,0],[-x+r,z-r,.5],[-x+r,-z+r,1]] as const)
    for(let i=0;i<=3;i++){const a=Math.PI*(t+i/6);s.lineTo(u+r*Math.cos(a),v+r*Math.sin(a))}
  const g=new T.ExtrudeGeometry(s,{depth:1,bevelEnabled:false,steps:1,curveSegments:1})
  g.rotateX(-Math.PI/2);g.translate(0,-.5,0)
  return g
}
const shape=rounded(pier.length,pier.depth,.2)

/** `s` points from the wall to the tracks and `end` is the platform end. */
export function transferPiers(b:Batch,row:Row,end:number,sense:number,wall:number,s:number,f:number,top:number){
  const x=wall+s*(pier.gap+pier.depth/2),front=wall+s*(pier.gap+pier.depth)
  const at=(i:number)=>end-sense*(row.inset+i*row.pitch)
  for(let i=0;i<row.count;i++){
    const d=at(i),tall=top-f
    b.place(shape,'paint',d,x,(f+top)/2,1,tall,1,row.color)
    b.place(shape,'paint',d,x,f+.06,1.012,.12,1.012,0x1f2220)
    // Joints between the panels.
    for(const h of [1.02,1.94])b.place(shape,'paint',d,x,f+h,1.004,.014,1.004,0x6d7362)
    for(const o of [-.22,.22])b.box('paint',d+o,front+s*.002,f+tall/2,.004,tall,.012,0x8a917c)
  }
  const [u,v]=[at(-.45),at(row.count-.55)].sort((p,q)=>p-q)
  b.sweep('paint',u,v,[[front+s*.03,top-.52],[front+s*.03,top-.45],[front-s*.05,top-.45],[front-s*.05,top-.52]],0x2c2f2e)
  b.sweep('glass',u,v,[[front,top-.45],[front,top]],0x4b5450)
  for(let d=u;d<=v;d+=1.4)b.box('paint',d,front,top-.23,.07,.46,.06,0x2c2f2e)
}
