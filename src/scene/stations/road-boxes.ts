import type {Course} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {suspension} from '../catenary.ts'
import {bankSurface} from '../rail-ground.ts'
import {gapAt} from '../way.ts'

// 경강선이 도로와 다른 선로 밑을 지나는 짧은 콘크리트 상자. 앞뒤 끝은
// OpenStreetMap 터널 길 584256467, 584251566, 589046419, 547410966에서 읽었다.
// 안쪽 폭과 높이, 벽 두께는 운전실 영상 y1SC3C0GhiI 2247초, 2430초,
// 2814초, 2841초의 어림이다.
type Site=[station:string,from:number,to:number,pillars?:true]
const sites:Site[]=[['K417',3200,3252],['K418',1279,1318,true],['K419',899,924],['K419',1602,1648]]
const inner=3.3,thick=1.1,soffit=7,roof=8
// 도로가 올라오는 둑. 앞면은 날개벽 바깥에서 비탈로 내려온다. 크기는 추정이다.
const wing=6.2,shoulder=14,toe=30,foot=-3

export const roadBoxes=(c:Course)=>c.line.code!=='Kh'?[]:sites.map(([code,from,to,pillars])=>{
  const st=c.stations.find(s=>s.stop.code===code)!
  const p=st.d+c.dir*from,q=st.d+c.dir*to
  return {a:Math.min(p,q),z:Math.max(p,q),pillars}
})

/** Inside a box the wires hang from its ceiling and no mast stands. */
export function boxSupport(b:Batch,d:number,live:number[]){
  if(!roadBoxes(b.course).some(p=>d>p.a-2&&d<p.z+2))return false
  const mid=(live[0]+live.at(-1)!)/2
  for(const x of live)suspension(b,d,x,x<mid?-1:1,soffit)
  return true
}

export function roadBox(b:Batch,a:number,z:number){
  const c=b.course,pale=0xd4dce0
  for(const {a:p,z:q,pillars} of roadBoxes(c)){
    const u=Math.max(a,p),v=Math.min(z,q)
    if(v-u<.05)continue
    const edge=(side:number)=>(d:number)=>(side<0?0:gapAt(c,d))+side*inner
    const centre=(d:number)=>gapAt(c,d)/2,half=(d:number)=>gapAt(c,d)/2+inner+thick
    b.sweep('cement',u,v,[[-1,soffit],[1,soffit]],0xb8c0c5,2.5,2.5,centre,undefined,false,half)
    b.sweep('cement',u,v,[[1,roof],[-1,roof]],pale,2.5,2.5,centre,undefined,false,half)
    for(const side of [-1,1]){
      const x=edge(side)
      if(pillars){
        // Open bays between square piers, on a low sill.
        const n=Math.round((q-p)/5.6),pitch=(q-p)/n
        b.sweep('cement',u,v,[[0,-.7],[0,.35],[side*thick,.35],[side*thick,-.7]],pale,2.5,2.5,x)
        for(let i=0;i<=n;i++){
          const d=Math.min(q-.5,Math.max(p+.5,p+i*pitch))
          if(d>=a&&d<z)b.box('cement',d,x(d)+side*thick/2,(soffit+.35)/2,thick,soffit-.35,1,pale)
        }
      }else{
        b.sweep('cement',u,v,[[0,-.7],[0,soffit]],pale,2.5,2.5,x)
        const bank:[number,number][]=[[thick,roof],[shoulder,roof],[toe,foot]]
        const points=bank.map(([m,y])=>[side*m,y] as [number,number])
        b.sweep(bankSurface(b),u,v,side>0?points:points.reverse(),0xffffff,23,2.5,x)
      }
    }
    for(const [d,out] of [[p,-1],[q,1]]){
      if(d<a||d>=z)continue
      const w=2*half(d),x=centre(d)
      // Beam over the mouth with a parapet, and stone wings holding the bank.
      b.box('cement',d-out*.3,x,(soffit+roof)/2+.2,w+.3,roof-soffit+.4,.62,pale)
      b.box('cement',d-out*.2,x,roof+.75,w+13,.9,.3,pale)
      if(pillars)continue
      for(const side of [-1,1]){
        const x0=edge(side)(d)
        b.box('cement',d-out*.3,x0+side*thick/2,(soffit-.7)/2,thick,soffit+.7,.6,pale)
        b.box('cement',d-out*.2,x0+side*(thick+wing/2),(roof-.9)/2,wing,roof+1,.4,0xabb3b9)
        const at=(far:number,m:number,y:number)=>b.coord(d+out*far,x0+side*m,y)
        const near=thick+wing,slope=[at(0,near,roof),at(0,shoulder,roof),at(12,shoulder,foot),at(12,near+3,foot)] as const
        const fall=[at(0,shoulder,roof),at(0,toe,foot),at(8,toe-6,foot),at(12,shoulder,foot)] as const
        const cheek=[at(0,near,roof),at(12,near+3,foot),at(12,near+3,foot-.5),at(0,near,foot-.5)] as const
        for(const [q0,q1,q2,q3] of [slope,fall,cheek]){
          if(side*out*c.layoutSign(d)>0)b.quad(bankSurface(b),q0,q1,q2,q3,0xd8dccd)
          else b.quad(bankSurface(b),q3,q2,q1,q0,0xd8dccd)
        }
      }
    }
  }
}
