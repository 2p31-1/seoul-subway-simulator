// 광운대–상봉 선로 옆 관목·소나무·배전실과 의정부경전철 흥선 숲.
// 구간 대조(way.mjs)에는 땅이 없어 심을 자리를 가리는 갈래가 돌지 않는다. Rust 쪽은 scene/heungseon_wood.rs의 시험이다.
import * as T from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {gwangunVerge} from '../../../../src/scene/gwangun-verge.ts'
import {heungseonWood} from '../../../../src/scene/heungseon-wood.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {surfaces,trip} from '../../fixture.mjs'
// 기운 땅에 건물, 길, 심을 수 없는 자리를 섞는다.
const land={
  ground:(x,z)=>14+x*.0002+.6*Math.sin(x*.021+z*.013),
  plantingClear:(x,z,w)=>Math.abs(Math.sin(x*.03+z*.05))*20>w*.4,
  roofAt:(x,z)=>Math.sin(x*.011-z*.017)>.8?20:-Infinity,
  street:(x,z)=>Math.sin(x*.05+z*.02)>.9
}
const cases={}
for(const [route,start,end] of [['KfG',0,2700],['Kj',0,12000]])for(const dir of [1,-1])for(const grounded of [true,false])
  cases[route+(dir>0?'+':'-')+(grounded?' 땅':'')]=async()=>{
    const {course:c,input}=await trip(route,dir>0?0:-1,dir),kit=await surfaces()
    kit.set('Seoul foliage',new T.MeshStandardMaterial())
    if(grounded)vergeLand.set(c,land)
    const cells=[]
    for(let a=Math.floor(start/60)*60;a<Math.min(end,c.length);a+=60)cells.push([a,Math.min(a+60,c.length)])
    // 진행 방향에 따라 같은 곳이 노선의 다른 끝에 온다.
    const spans=dir>0||route==='Kj'?cells:cells.map(([a,z])=>[c.length-z,c.length-a]).filter(([a])=>a>=0)
    return {input:{...input,grounded,spans},output:spans.map(([a,z])=>{const b=new Batch(c,kit,'시험');gwangunVerge(b,a,z);heungseonWood(b,a,z);return b.finish().group})}
  }
export default cases
