// farmland.ts: 비닐하우스·채소 이랑·접지 그림자의 그리기 목록과 전곡 주택 터를 기록한다.
import {farmStructures,jeongokLots,soilShade} from '../../../../src/scene/farmland.ts'
import {Batch,random} from '../../../../src/scene/geometry.ts'
import {surfaces,trip} from '../../fixture.mjs'
import {material} from '../../encode.mjs'
import {cells,cover,floor,grounds,pair,roads} from './flora.mjs'

const route=await trip('K1'),kit=await surfaces()
export default {
  structures:()=>({input:{route:route.input,cells},output:grounds.map(ground=>{
    const b=new Batch(route.course,kit,'farm')
    for(const [i,j] of cells)farmStructures(b,{ground,onTrack:()=>false},cover,i,j,{floor})
    return b.finish().group
  })}),
  shades(){
    const b=new Batch(route.course,kit,'shades'),rng=random(5)
    for(let i=0;i<900;i++){
      const ground=grounds[i%3],x=(rng()-.5)*90000,z=(rng()-.5)*90000
      soilShade(b,{ground},x,ground(x,z),z,3+rng()*9)
    }
    return {input:route.input,output:{draws:b.finish().group,material:material(kit.material('Grove shade'))}}
  },
  lots(){
    // 주택 터 주변의 도로만 싣는다.
    const near=Object.entries(roads).filter(([k])=>{const [i,j]=pair(k);return i>=26&&i<=37&&j>=-213&&j<=-202})
    return {input:near.map(([k,rows])=>({cell:pair(k),rows:rows.map(r=>r.slice(0,5))})),
      output:[{},roads].map(map=>jeongokLots(cover,map))}
  }
}
