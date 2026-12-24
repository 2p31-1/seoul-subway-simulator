import type {Batch} from '../geometry.ts'

/** Glass that holds smoke back, hung across the ceiling before the stairs: a
 * steel rail along the top and the foot, and uprights between them (photographs
 * 369, 564, 4551, 4629 and 20187). Depth and spacing are estimates. */
export function smokeGlass(b:Batch,d:number,at:(u:number)=>number,from:number,to:number,roof:number,deep=.58){
  const span=to-from,parts=Math.max(2,Math.round(span/1.5)),x=at((from+to)/2),steel=0xb3b7b9
  b.box('glass',d,x,roof-deep/2,span,deep-.04,.012,0xc6d2d1)
  b.box('steel',d,x,roof-.025,span,.05,.05,steel)
  b.box('steel',d,x,roof-deep,span,.05,.05,steel)
  for(let i=0;i<=parts;i++)b.box('steel',d,at(from+.02+(span-.04)*i/parts),roof-deep/2,.04,deep-.05,.04,steel)
}
