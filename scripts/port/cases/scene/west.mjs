// 서부 역 사례가 함께 쓰는 입력: 노선, 재질표, 결과 묶음.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {Course} from '../../../../src/course.ts'
import {departure} from '../../../../src/seoul/network.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {Surfaces} from '../../../../src/scene/materials.ts'
const data=new URL('../../../../public/data/',import.meta.url)
const db=JSON.parse(fs.readFileSync(new URL('seoul.json',data)))
const runs=new Map()
const timetable=key=>{
  const file=key.slice(0,2)+'-0.bin'
  if(!runs.has(file))runs.set(file,JSON.parse(gunzipSync(fs.readFileSync(new URL('service/'+file,data)))))
  return runs.get(file)
}
/** type을 주면 시각표에서 그 종별의 첫 열차로 연다. pick으로 더 고를 수 있다. */
export function course(key,dir,type,pick=()=>true){
  let start=dir>0?0:db[key].stops.length-1,booking
  if(type){
    const run=timetable(key).find(r=>r[1]===type&&r[2]===key&&r[3]===dir&&pick(r))
    if(!run)throw Error('열차 없음: '+key+' '+type+' '+dir)
    start=run[4][0][0];booking={run,at:0,runs:[],day:0}
  }
  const {plan,tracks}=departure(db,key,start,dir,booking)
  const c=new Course(plan.line,dir,tracks)
  const {runs:_,...service}=c.track.service??{}
  return {c,input:{line:plan.line,track:{...c.track,service:c.track.service?service:null},dir}}
}
export const kit=new Surfaces()
await kit.load(()=>{})
/** 한 묶음에 그린 뒤 그룹을 돌려준다. */
export function drawn(c,draw){const b=new Batch(c,kit,'');draw(b);return b.finish().group}
export const station=(c,code)=>c.stations.find(s=>s.stop.code===code)
