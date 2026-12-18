// 신호등 배치와 고정 시설.
import {fixtures,signalLayout,signalKey,countdown} from '../../../../src/scene/street-signals.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'
export const sites=[]
let n=0
for(const control of [undefined,'signal','junction','uncontrolled'])for(const [forward,back] of [[1,1],[2,2],[3,0],[4,3],[5,0],[1,0]])for(const turns of [0,1,9,64]){
  const a=.37*n++
  sites.push({x:100+n*31.3,y:12+n*.17,z:-40*n+.5,dx:Math.cos(a),dz:Math.sin(a),width:(forward+back)*3.25+.62,forward,back,divided:n%3===0,
    control,turns,grade:(n%5-2)*.013,axis:n%2,visible:{visible:true}})
}
export const plain=s=>({...s,visible:undefined,control:s.control??null})
export default {
  layout:()=>({input:sites.map(plain),output:sites.map(s=>({key:signalKey(s).split(',').map(Number),countdown:countdown(s),
    layout:signalLayout(s).map(a=>({...a,heads:Float64Array.from(a.heads)}))}))}),
  fixtures:async()=>{
    const {course,input}=await trip('K5'),b=new Batch(course,await surfaces(),'시험')
    for(const s of [...sites,...sites.slice(0,9)])fixtures(b,{...s})
    return {input:{...input,sites:[...sites,...sites.slice(0,9)].map(plain)},output:b.finish().group}
  }}
