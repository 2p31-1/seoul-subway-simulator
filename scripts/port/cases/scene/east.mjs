// 동부 역 모듈의 지형 함수. Rust 쪽은 scene/oksu_bank.rs의 시험이다.
import * as T from 'three'
import * as bank from '../../../../src/scene/oksu-bank.ts'
import {oksuCut,oksuMapped} from '../../../../src/scene/oksu-station.ts'
import * as hanyang from '../../../../src/scene/hanyang-seoul.ts'
import {ttukseomGround,ttukseomPark,ttukseomPaved} from '../../../../src/scene/ttukseom.ts'
import {trip} from '../../fixture.mjs'
const grid=(x0,x1,z0,z1,n=90)=>{
  const out=[]
  for(let i=0;i<=n;i++)for(let j=0;j<=n;j++)out.push(x0+(x1-x0)*i/n+.013*j,z0+(z1-z0)*j/n-.017*i)
  return Float64Array.from(out)
}
const each=(points,f)=>{const out=[];for(let i=0;i<points.length;i+=2)out.push(...f(points[i],points[i+1],i/2));return Float64Array.from(out)}
const flag=v=>v?1:0
const cases={}
for(const code of ['K3','Kc','K7'])for(const [name,area] of Object.entries({all:[2200,5400,1500,4500],station:[3200,4120,2300,3500],yongbi:[4400,5050,2300,2860]})){
  cases['bank '+code+' '+name]=async()=>{
    const {course:c,input}=await trip(code),points=grid(...area)
    return {input:{...input,points},output:each(points,(x,z,i)=>{
      const y=7+i%37
      return [bank.oksuGround(c,x,z,y),bank.oksuRailLevel(c,x,z,y-6),flag(bank.oksuPath(x,z)),bank.ttukseomLinkLevel(c,x),oksuCut(c,x,z,y),flag(oksuMapped(c,x,z))]
    })}
  }
}
cases.axis=()=>{
  const t=Float64Array.from({length:4000},(_,i)=>-1300+i*1.21)
  return {input:{t},output:{knots:Float64Array.from(bank.oksuKnots),axis:t.map(bank.oksuAxis),width:t.map(bank.oksuWidth),offset:t.map(v=>bank.oksuOffset(3000+v,2900-v*.37))}}
}
cases.hanyang=()=>{
  const points=grid(5700,5950,880,1300)
  return {input:{points},output:each(points,(x,z,i)=>[flag(hanyang.onHanyangHill(x,z)),hanyang.campusOffset(x,z),hanyang.hillLevel(x,z,9+i%31)])}
}
cases.refine=()=>{
  const g=new T.PlaneGeometry(8192,8192,256,256).rotateX(-Math.PI/2)
  hanyang.refineHanyang(g)
  return {input:null,output:g}
}
cases.ttukseom=()=>{
  const points=grid(6950,8500,3580,4380,140)
  return {input:{points},output:each(points,(x,z,i)=>{
    const shore=i%11===0?Infinity:i*.71%320
    return [ttukseomGround(x,z,5+i%29,shore),flag(ttukseomPark(x,z)),flag(ttukseomPaved(x,z))]
  })}
}
export default cases
