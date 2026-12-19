// 객차 노선도. 모든 계통의 긴 띠와 작은 노선도.
import {transfers} from '../fixture.mjs'
import {stripMap,systemMap} from '../../../src/train/carriage-map.ts'

export default async({draw,give})=>{
  const net=await transfers(),lines=[]
  for(const [code,l] of Object.entries(net))lines.push({code,color:l.color,
    stops:l.stops.map(({name,en,code,d,x,y,transfers})=>({name,en,code,d,x,y,transfers}))})
  give('network',lines)
  for(const [code,{stops}] of Object.entries(net))for(const back of [false,true])for(const part of [false,true]){
    const to=part?Math.ceil(stops.length*.6):stops.length,calls=stops.slice(0,to);if(back)calls.reverse()
    for(const known of part?[true,false]:[true]){
      const v={code,from:0,to,back,network:known},id=[code,back,part,known].join('.')
      draw('strip.'+id,2048,396,p=>stripMap(p,code,calls,known?net:undefined),v)
      // 작은 노선도는 편성이 달라도 같으므로 계통마다 한 번씩만 본다.
      if(!back&&!part||!known&&!back)for(const wide of [false,true])
        draw('system.'+id+'.'+wide,640,320,p=>systemMap(p,code,calls,known?net:undefined,wide),{...v,wide})
    }
  }
}
