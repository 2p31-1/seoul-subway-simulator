// guro-yard.ts: 신도림에서 구로까지 선로 묶음.
import {guroLayout,guroLimits,guroMappedYard,guroPlayer,guroStation,guroYard} from '../../../../src/scene/guro-yard.ts'
import {chunks,course,drawn,scatter} from './west.mjs'
const list={}
for(const [key,type] of [['K1','일반'],['K1','급행'],['K1D','일반·급행선'],['K1S','서울 급행'],['K1G','일반']])for(const dir of [1,-1])list[key+type+dir]=()=>{
  const {c,input}=course(key,dir,type),o=guroStation(c),limits=guroLimits(c),spans=[],ds=[],points=scatter(17,-8000,6400,2400)
  // 웹과 같이 분기 지점에서 칸을 나눈다.
  const edges=[...new Set([...chunks(o-1800*dir,o+200*dir,120).flat(),...limits])].sort((a,b)=>a-b)
  for(let i=1;i<edges.length;i++)spans.push([edges[i-1],edges[i]])
  for(let t=-1760;t<160;t+=13.7)ds.push(o+t*dir)
  return {input:{...input,spans:spans.filter((_,i)=>key==='K1'||i%5===0),ds,points},output:[guroPlayer(c),o,limits,ds.map(d=>{const l=guroLayout(c,d);return l?[...l.positions,l.t,l.gap]:null}),
    points.map(p=>guroMappedYard(c,...p)),spans.filter((_,i)=>key==='K1'||i%5===0).map(([a,z])=>{let on;const g=drawn(c,b=>{on=guroYard(b,a,z,false)});return [on,g]})]}
}
export default list
