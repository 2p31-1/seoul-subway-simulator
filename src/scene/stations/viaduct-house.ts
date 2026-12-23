import type {Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import {vergeLand} from '../verge.ts'
import type {Labels} from './house-parts.ts'
import {viaductFront,viaductFronts} from './viaduct-fronts.ts'

// Galmae and Namchuncheon stand under and around their own viaduct. Their
// storeys follow the street photographs in docs/seoul-station-survey.md;
// bay widths, depths and the side that carries the name are estimates.
const codes=['P123','P139']
export const viaductHouse=(line:string,code:string)=>line.startsWith('Kf')&&codes.includes(code)||viaductFront(line,code)

export function viaductStorey(b:Batch,st:Platform,lo:number,hi:number,a:number,z:number,f:number,labels:Labels){
  const c=b.course,land=vergeLand.get(c),nam=st.stop.code==='P139'
  const depth=(d:number,x:number)=>{
    const p=c.frame(d),q=x*c.layoutSign(d)
    return Math.min(-4,(land?.ground?.(p.x-p.dz*q,p.z+p.dx*q)??p.y-8.2)-p.y)
  }
  if(viaductFront(c.line.code,st.stop.code)){viaductFronts(b,st,lo,hi,a,z,f,labels,depth);return}
  const front=c.dir*c.layoutSign(st.d)
  for(const s of [-1,1]){
    const x=s<0?lo:hi,o=x+s*.34
    const band=(from:number,to:number,color:number,u=o)=>b.sweep('base',a,z,[[u,from],[u,to]],color,2.4,8)
    if(nam){
      // Grey cladding, open at the platform windows, over two open storeys.
      band(-2.7,f+.38,0xb1ada7)
      band(f+2.62,6.5,0xb1ada7)
      for(const y of [f+.38,f+2.62])b.sweep('base',a,z,[[x,y],[o,y]],0x9a9792,2,8)
      for(const y of [-1.5,-.3,3.9,5])b.sweep('paint',a,z,[[o+s*.012,y],[o+s*.012,y+.05]],0x8a8681,2,8)
      b.sweep('base',a,z,[[o+s*.3,-2.78],[o+s*.3,-2.56],[o,-2.5]],0xc3c0ba,2,8)
      b.sweep('base',a,z,[[o,-2.7],[o-s*5,-2.7]],0x8f8c87,2,8)
      b.sweep('base',a,z,[[o-s*5,-2.7],[o-s*5,-9.6]],0x75736f,2.4,8)
      b.sweep('base',a,z,[[o,-5.9],[o,-5],[o-s*5,-5]],0xaaa7a1,2,8)
      const n=Math.round((z-a)/8.4),step=(z-a)/n
      for(let i=0;i<=n;i++){
        const d=a+i*step,y=depth(d,o)-.3
        b.box('base',d,o-s*.45,(y-2.7)/2,.95,-2.7-y,.95,0xb1ada7)
        if(i===n)continue
        // Louvres under the eaves and railings on the middle floor.
        b.box('paint',d+step/2,o+s*.02,5.95,.04,.62,step-1.3,0x85827d)
        for(const y of [-4.5,-4])b.box('steel',d+step/2,o-s*.2,y,.05,.05,step-1,0xb4b8ba)
      }
    }else{
      // White ribbed shell swelling out below the platform windows.
      b.sweep('paint',a,z,[[x,f+1.16],[x+s*.5,f+.5],[x+s*.72,-.4],[x+s*.6,-1.35],[x+s*.2,-1.7]],0xdfe1df,1.2,8)
      for(let d=a+1.5;d<z;d+=3)b.rod('paint',b.coord(d,x+s*.52,f+.5),b.coord(d,x+s*.74,-.4),.03,0xb9bdbb,.05)
      const u=x+s*.24
      b.sweep('base',a,z,[[u,-1.7],[u,-10.4]],0xcfc5b8,2.4,8)
      for(const y of [-3,-4.4,-5.8,-7.2])b.sweep('base',a,z,[[u+s*.012,y],[u+s*.012,y+.05]],0xa99f93,2,8)
      for(let d=a+9;d<z-6;d+=15)if(Math.abs(d-st.d)>14)b.box('glass',d,u+s*.03,-4.1,.05,1.2,3.4,0x2f4250)
    }
    if(s!==front)continue
    const at=st.d,base=depth(at,o)
    // Dark glazed entrance under a flat canopy.
    const face=nam?o-s*4.95:x+s*.27
    b.box('glass',at,face,base+1.55,.08,3.1,nam?7.4:16,0x26343c)
    for(let i=-3;i<=3;i++)b.box('steel',at+i*(nam?1.2:2.6),face+s*.06,base+1.55,.07,3.1,.08,0xc6cbcd)
    if(!nam)b.box('base',at,face+s*1.7,base+3.35,3.5,.32,19,0xdedbd4)
    if(!labels.exterior)continue
    if(nam)b.face(labels.exterior,at,o+s*.05,5.05,6.8,1.36,s*HALF)
    else{
      const u=x-s*.5
      b.box('steel',at,u-s*.09,8.4,.1,1.9,8.2,0x9aa3a8)
      for(const k of [-3,0,3])b.box('steel',at+k,u-s*.2,7,.1,2.4,.1,0x8d9498)
      b.face(labels.exterior,at,u-s*.03,8.4,7.6,1.52,s*HALF)
    }
  }
}
