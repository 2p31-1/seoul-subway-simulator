import type {Batch} from '../geometry.ts'

/** Square tile joints over a flat wall, two triangles each. */
export function tiles(b:Batch,at:(u:number,y:number)=>ReturnType<Batch['coord']>,
  u0:number,u1:number,y0:number,y1:number,size=.25,color=0x8d716b){
  const joint=(a:number,c:number,d:number,e:number)=>b.quad('base',at(a,c),at(d,c),at(d,e),at(a,e),color)
  for(let i=1;i<(u1-u0)/size;i++)joint(u0+i*size-.005,y0,u0+i*size+.005,y1)
  for(let i=1;i<(y1-y0)/size;i++)joint(u0,y0+i*size-.005,u1,y0+i*size+.005)
}
