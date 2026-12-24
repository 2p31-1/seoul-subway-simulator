// 역별 관찰 자료를 읽은 값. 노선 코드와 역 번호, 방향마다 두 표를 모두 묻는다.
// Rust 쪽은 scene/platform_details.rs의 시험이다.
import {platformDetails,forestBay} from '../../../../src/scene/platform-details.ts'
import {stationSurvey} from '../../../../src/scene/station-survey.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {network,trip,surfaces} from '../../fixture.mjs'
import details from '../../../../native/metal/src/port/data/platform-details.json' with {type:'json'}
import survey from '../../../../native/metal/src/port/data/station-survey.json' with {type:'json'}

const n=v=>v===undefined?null:v
const common=['round','lights','postColor','base','band','tile','floor','beam','ceiling']
const fields={detail:[...common,'exitPostColor','bench','baseHeight','benchSeatCount','forest','guide'],survey:[...common,'fascia','brace','louver','mesh']}
export default {
  values:async()=>{
    const keys=new Map(),add=(r,id)=>keys.set(r+' '+id,[r,id])
    for(const [code,line] of Object.entries(await network()))for(const s of line.stops)add(code,s.code)
    // 노선도에 없는 이름으로 적힌 행도 묻는다.
    for(const r of [...details,...survey])add(r.route,r.id)
    const input=[...keys.values()]
    return {input,output:input.map(([r,id])=>[...[-1,0,1].map(dir=>fields.detail.map(k=>n(platformDetails(r,id,dir)[k]))),fields.survey.map(k=>n(stationSurvey(r,id)[k]))])}
  },
  forest:async()=>{
    const {course,input}=await trip('Kg'),kit=await surfaces(),b=new Batch(course,kit)
    for(const [d,x,s,flip] of [[900,-2.1,-1,1],[1311.7,6.43,1,-1]])forestBay(b,d,x,s,1.13,flip)
    return {input,output:b.finish().group}
  }
}
