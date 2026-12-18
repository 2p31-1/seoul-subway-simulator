// woodland.ts: 자료에 있는 모든 나무의 자리, 크기, 이어지는 난수를 기록한다.
import {woodland} from '../../../../src/scene/woodland.ts'
import {cover,points} from './flora.mjs'

export default {
  trees(){
    const rows=[]
    for(const key of Object.keys(points).sort()){
      const [i,j]=key.split(',').map(Number),out=[]
      woodland(points,cover,i,j,(x,z,h,w,seed)=>out.push(x,z,h,w,seed(),seed()))
      rows.push({input:[i,j],output:Float64Array.from(out)})
    }
    return rows
  }
}
