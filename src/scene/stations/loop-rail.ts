import type {Batch} from '../geometry.ts'
import type {Platform} from '../../course.ts'

/** Loops of the Gyeonggang Line without screen doors, for the platform in the
 * direction of travel (near) and the other one. Gonjiam has a railing on both
 * outer edges. The second platform there is assumed to match the photographed
 * one. Bubal has it on the Pangyo platform only, the Chungju trains use the
 * other loop. nuttari.net gonjiam and bubal, Commons 부발역 승강장. */
export function railedLoop(code:string,st:Platform,dir:number,near:boolean){
  return code==='Kh'&&(st.stop.code==='K415'||st.stop.code==='K418'&&near===(dir<0))
}

/** Stainless railing panels with a chained gap between them and a guiding line
 * behind. s points from the edge into the platform. Lengths are estimated from
 * photographs of Gonjiam. */
export function loopRail(b:Batch,a:number,z:number,edge:number,s:number,floor:number){
  const x=edge+s*.32,count=Math.max(1,Math.round((z-a-.6)/5.2)),pitch=(z-a-.6)/count,half=pitch/2-.4
  const steel=0xb9bcbc
  for(let i=0;i<count;i++){
    const d=a+.3+(i+.5)*pitch
    for(const y of [.16,1.2])b.box('steel',d,x,floor+y,.045,.045,half*2,steel)
    for(const o of [-1,1])b.box('steel',d+o*half,x,floor+.6,.055,1.2,.055,steel)
    const bars=Math.round(half*2/.15)
    for(let k=1;k<bars;k++)b.box('steel',d-half+k*half*2/bars,x,floor+.68,.02,1,.02,steel)
    if(i<count-1)for(const [p,q,u,v] of [[0,.4,1.02,.86],[.4,.8,.86,1.02]])
      b.rod('steel',b.coord(d+half+p,x,floor+u),b.coord(d+half+q,x,floor+v),.012,0x6f7476)
  }
  b.sweep('bumps',a,z,[[edge+s*.72,floor+.014],[edge+s*1.02,floor+.014]],0xe0c4e6,.304,2)
}
