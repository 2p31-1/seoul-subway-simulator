// fields.ts: 토지 이용 마스크, 작물 번호, 두렁을 기록한다.
import {cropIndex,embankments,fieldCos,fieldSin,landMask} from '../../../../src/scene/fields.ts'
import {cells,cover,grounds,tiles} from './flora.mjs'

export default {
  axis:()=>[fieldCos,fieldSin],
  crops(){
    const out=[]
    for(let u=-160;u<160;u++)for(let v=-110;v<110;v++)out.push(cropIndex(u,v))
    return Float64Array.from(out)
  },
  masks(keys=[...tiles,'200,200']){
    return keys.map(k=>{
      const [i,j]=k.split(',').map(Number),map=landMask(cover,i,j)
      return {input:[i,j],output:map.image.data}
    })
  },
  bunds(keys=tiles){
    const rows=[]
    grounds.forEach((ground,g)=>{
      for(const [i,j] of cells(keys)){
        const out=[]
        embankments(cover,i,j,ground,(...row)=>{for(const v of row)out.push(v)})
        if(out.length)rows.push({input:[g,i,j],output:Float64Array.from(out)})
      }
    })
    return rows
  }
}
