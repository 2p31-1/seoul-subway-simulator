// 지하 승강장 마감: 모든 노선·역·승강장 쪽의 선택과 안전문 색, 타일 재질.
// Rust 쪽은 scene/platform_finish.rs의 시험이다.
import * as T from 'three'
import {doorFinish,finishKeys as names,finishPitch,lintel,platformFinish,secondPhase} from '../../../../src/scene/platform-finish.ts'
import {network,surfaces} from '../../fixture.mjs'
import rows from '../../../../native/metal/src/port/data/platform-finish.json' with {type:'json'}

const fields=['wall','posts','clad','radius','round','guide','wood','cabinet','floor','inlay','seats','seatsBack','ledge','doors','row','through','capital','slab','stools','ceiling','vending','hoops','bandHeight','collar','plinth']
export default {
  values:async()=>{
    const keys=new Map(),add=(r,id)=>keys.set(r+' '+id,[r,id])
    for(const [code,line] of Object.entries(await network()))for(const s of line.stops)add(code,s.code)
    // 노선도에 없는 이름으로 적힌 행과 범위의 경계도 묻는다.
    for(const {route,ids} of rows)for(const id of ids)add(route,id)
    for(const [r,list] of [['K5',['553','554','P549','P555']],['K5M',['530','P555']],['K6',['647','648']],['K7',['708','709','750','751']],['K8',['809','810','827','828']],['G',['G09']]])
      for(const id of list)add(r,id)
    const input=[...keys.values()]
    return {input,output:input.map(([r,id])=>[secondPhase(r,id),...[-1,1].map(side=>{const f=platformFinish(r,id,side);return f?fields.map(k=>f[k]??(k==='bandHeight'?2.36:null)):null}),(d=>d?[d.head,d.frame,d.glass,d.rim??null,!!d.plain]:null)(doorFinish(r,id)),lintel(r,id)??null])}
  },
  materials:async()=>{
    const kit=await surfaces()
    const group=new T.Group(),box=new T.BoxGeometry()
    for(const n of names)group.add(new T.Mesh(box,kit.material(n)))
    return {input:[...names],output:[group,Object.values(finishPitch)]}
  }
}
