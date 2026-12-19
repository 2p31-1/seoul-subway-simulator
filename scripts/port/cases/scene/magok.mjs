// magok.ts: 마곡대교와 방화대교 원경.
import {banghwaDeck,magokBridge} from '../../../../src/scene/magok.ts'
import {Batch,random} from '../../../../src/scene/geometry.ts'
import {material} from '../../encode.mjs'
import {course,kit,station} from './west.mjs'
const list={}
for(const dir of [1,-1])list['Ke'+dir]=()=>{
  const {c,input}=course('Ke',dir),at=c.stations.find(s=>s.stop.name==='마곡나루').d+(dir>0?1:-1)*1500,start=at-950,end=at+950
  const output=magokBridge(new Batch(c,kit,''),start,end).group
  return {input:{...input,start,end},output:[output,['paint','cement','strip','steel'].map(k=>material(kit.material('Banghwa '+k)))]}
}
list.deck=()=>{
  const r=random(63),rows=Array.from({length:3000},()=>{
    const s=(r()-.5)*900,q=(r()-.5)*110,h=Math.atan2(132,-129),x=-13417+s*Math.sin(h)+q*Math.cos(h),z=-2426+s*Math.cos(h)-q*Math.sin(h)
    return [x,z,x+(r()-.5)*90,z+(r()-.5)*90,6+r()*9,Number(r()>.1),0,0,Number(r()>.1)]
  })
  return {input:{rows},output:rows.map(v=>{const d=banghwaDeck(v);return d?[d.y,d.end,Number(d.truss)]:null})}
}
export default list
