import type {Batch,Shade} from '../geometry.ts'

// A straight member across the line from (u,y) to (v,h). Batch.rod turns its
// section with the compass direction of the line, while this keeps the depth
// upright and the thickness along the track on every heading.
export function crossBeam(b:Batch,key:string,d:number,u:number,y:number,v:number,h:number,thick:number,deep:number,color:Shade){
  const run=v-u,rise=h-y
  if(Math.abs(run)<1e-6&&Math.abs(rise)<1e-6)return
  // Keep the angle within a quarter turn so that the box is never upside down.
  const slope=run<0?Math.atan2(-rise,-run):Math.atan2(rise,run)
  b.box(key,d,(u+v)/2,(y+h)/2,Math.hypot(run,rise),deep,thick,color,0,0,slope)
}
