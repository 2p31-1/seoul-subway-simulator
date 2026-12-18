// fields.ts: 토지 이용 마스크, 작물 번호, 두렁을 기록한다.
import {cropIndex,embankments,fieldCos,fieldSin,landMask} from '../../../../src/scene/fields.ts'
import {texture} from '../../encode.mjs'
import {cells,cover,grounds,pair,tiles} from './flora.mjs'

export default {
  axis:()=>({output:[fieldCos,fieldSin]}),
  crops(){
    const out=[]
    for(let u=-160;u<160;u++)for(let v=-110;v<110;v++)out.push(cropIndex(u,v))
    return {output:Float64Array.from(out)}
  },
  masks(){
    const input=[...tiles,'200,200'].map(pair)
    return {input,output:input.map(([i,j])=>texture(landMask(cover,i,j)))}
  },
  bunds(){
    return {input:cells,output:grounds.map(ground=>cells.map(([i,j])=>{
      const out=[]
      embankments(cover,i,j,ground,(...row)=>{for(const v of row)out.push(v)})
      return Float64Array.from(out)
    }))}
  }
}
