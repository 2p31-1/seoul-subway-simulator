// korean-stalls.ts·park-bikes.ts: 시장 좌판과 따릉이 대여소.
import {Vector3} from 'three'
import {koreanStalls} from '../../../../src/scene/korean-stalls.ts'
import {bikeRack} from '../../../../src/scene/park-bikes.ts'
import {batch,finished,land,ops} from './city-kit.mjs'

const places=[[-2860,5829],[7720,-5485],[-30530,10007],[-30427,9907]].map(([x,z])=>[Math.floor(x/250),Math.floor(z/250)])
places.push([places[0][0]-1,places[0][1]],[0,0])
const racks=[[7830.4,9.7,4020.2,.6],[-31.2,4,88.9,-2.2],[3500.1,12.25,3051.7,1.57]]
const flat={...land,ground:(x,z)=>20+.0021*x-.0013*z}
export default {
  stalls:()=>({input:places,output:places.map(([i,j])=>{const b=batch();koreanStalls(b,flat,i,j);b.finish();return finished(b)})}),
  racks:()=>({input:racks,output:racks.map(([x,y,z,yaw])=>{const b=batch();bikeRack(b,new Vector3(x,y,z),yaw);return b.finish().group})}),
  drawings:()=>{
    const seen=new Map()
    for(const [i,j] of places){
      const b=batch();koreanStalls(b,flat,i,j);b.finish()
      for(const o of b.group.children)if(/시장|Market/.test(o.material.name))seen.set(o.material.name,ops(o.material.map))
    }
    return {input:{places,ops:[...seen]},output:[...seen].map(()=>'same')}
  }
}
