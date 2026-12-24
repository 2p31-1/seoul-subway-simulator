import type {Course} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {suspension} from '../catenary.ts'
import {bankSurface} from '../rail-ground.ts'
import {gapAt} from '../way.ts'

// 경강선이 도로와 다른 선로 밑을 지나는 짧은 콘크리트 상자. 앞뒤 끝은
// OpenStreetMap 터널 길 584256467, 584251566, 589046419, 547410966에서 읽었다.
// 안쪽 폭과 높이, 벽 두께는 운전실 영상 y1SC3C0GhiI 2247초, 2430초,
// 2814초, 2841초의 어림이다. 'frame'은 2916초에 밑을 지나는 농로 육교로, 자리도
// 굴을 나온 시각(2903초)과 고가 끝(2957초) 사이에서 나눈 추정이다. 2590초, 2611초,
// 2824초, 1673초, 1752초에도 같은 틀이 있다. 'mapped'는 상판이 지도의 도로로 이미
// 그려지는 곳이라 다리와 옆벽만 세운다. skew는 선로에 직각인 선에서 벗어난 기울기다.
type Kind='pillars'|'frame'|'mapped'
type Site=[station:string,from:number,to:number,kind?:Kind,skew?:number]
const sites:Site[]=[['K417',3200,3252],['K418',1279,1318,'pillars'],['K419',899,924],['K419',1602,1648],['K419',3545,3552,'frame'],
  ['K415',6638.5,6645.5,'mapped',-.5],['K416',143.5,150.5,'mapped',.23],['K418',5588.5,5595.5,'mapped',-.03],
  ['K418',6130.5,6137.5,'frame'],['K419',1151.5,1158.5,'frame',.3]]
const inner=3.3,thick=1.1,soffit=7,roof=8
// 도로가 올라오는 둑. 앞면은 날개벽 바깥에서 비탈로 내려온다. 크기는 추정이다.
const wing=6.2,shoulder=14,toe=30,foot=-3

export const roadBoxes=(c:Course)=>c.line.code!=='Kh'?[]:sites.map(([code,from,to,kind,skew=0])=>{
  const st=c.stations.find(s=>s.stop.code===code)!
  const p=st.d+c.dir*from,q=st.d+c.dir*to
  return {a:Math.min(p,q),z:Math.max(p,q),kind,skew}
})

/** Inside a box the wires hang from its ceiling and no mast stands. */
export function boxSupport(b:Batch,d:number,live:number[]){
  if(!roadBoxes(b.course).some(p=>p.kind!=='mapped'&&d>p.a-2&&d<p.z+2))return false
  const mid=(live[0]+live.at(-1)!)/2
  for(const x of live)suspension(b,d,x,x<mid?-1:1,soffit)
  return true
}

/** Farm road on a concrete frame: haunched corners, solid walls running into
 * the slopes of the cutting and a pole fence above the wires. */
function frameBridge(b:Batch,a:number,z:number,p:number,q:number,skew:number,mapped:boolean){
  const c=b.course,m=(p+q)/2,w=(q-p)/2
  if(m<a||m>=z)return
  const g=gapAt(c,m),pale=0xd4dce0,shade=0xc3cbd0,reach=13,lo=-inner,hi=g+inner
  const under=mapped?6.75:soffit,top=mapped?7.1:roof+.7
  const hand=c.layoutSign(m)
  type P=[v:number,x:number,y:number]
  const at=([v,x,y]:P)=>b.coord(m+v+(x-g/2)*skew,x,y)
  // The visible face looks along n, given as distance, offset and height.
  const face=(n:P,color:number,...e:[P,P,P,P])=>{
    const [r,s,t]=e,u=[0,1,2].map(i=>s[i]-r[i]),k=[0,1,2].map(i=>t[i]-r[i])
    const turn=(u[1]*k[2]-u[2]*k[1])*n[0]+(u[2]*k[0]-u[0]*k[2])*n[1]+(u[0]*k[1]-u[1]*k[0])*n[2]
    const o=(turn*hand<0?e:[...e].reverse()).map(at)
    b.quad('cement',o[0],o[1],o[2],o[3],color,2.5)
  }
  for(const out of [-1,1]){
    const v=out*w,n:P=[out,0,0]
    face(n,shade,[v,lo-reach,-.9],[v,lo,-.9],[v,lo,top],[v,lo-reach,top])
    face(n,shade,[v,hi,-.9],[v,hi+reach,-.9],[v,hi+reach,top],[v,hi,top])
    face(n,pale,[v,lo,under],[v,hi,under],[v,hi,top],[v,lo,top])
    for(const [x,s] of [[lo,1],[hi,-1]])face(n,pale,[v,x,under-.8],[v,x+s*.01,under-.8],[v,x+s*1.3,under],[v,x,under])
    if(mapped)continue
    face([-out,0,0],pale,[v-out*.3,lo-reach,roof],[v-out*.3,hi+reach,roof],[v-out*.3,hi+reach,top],[v-out*.3,lo-reach,top])
    face([0,0,1],pale,[v,lo-reach,top],[v,hi+reach,top],[v-out*.3,hi+reach,top],[v-out*.3,lo-reach,top])
    for(let i=0;i<=11;i++){
      const x=g/2+(i/11-.5)*(hi-lo+1)
      b.pole('steel',m+v-out*.15+(x-g/2)*skew,x,top+.9,.045,1.8,0xd2d6d6)
    }
  }
  for(const [x,s] of [[lo,1],[hi,-1]]){
    face([0,s,0],pale,[-w,x,-.9],[w,x,-.9],[w,x,under-.8],[-w,x,under-.8])
    face([0,s,-1],pale,[-w,x,under-.8],[w,x,under-.8],[w,x+s*1.3,under],[-w,x+s*1.3,under])
  }
  face([0,0,-1],0x9fa8ae,[-w,lo+1.3,under],[w,lo+1.3,under],[w,hi-1.3,under],[-w,hi-1.3,under])
  if(!mapped)face([0,0,1],pale,[-w,lo-reach,roof],[w,lo-reach,roof],[w,hi+reach,roof],[-w,hi+reach,roof])
}

export function roadBox(b:Batch,a:number,z:number){
  const c=b.course,pale=0xd4dce0
  for(const {a:p,z:q,kind,skew} of roadBoxes(c)){
    if(kind==='frame'||kind==='mapped'){frameBridge(b,a,z,p,q,skew,kind==='mapped');continue}
    const pillars=kind==='pillars'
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
