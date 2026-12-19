// 장면 모듈의 대조 사례가 함께 쓰는 노선과 재질.
import {departure,seoulNetwork} from '../../src/seoul/network.ts'
import {Course} from '../../src/course.ts'
import {Surfaces} from '../../src/scene/materials.ts'
let database,net
export const data=async()=>database??=await (await fetch('./data/seoul.json')).json()
export const network=async()=>net??=seoulNetwork(await data())
/** 실제 운행처럼 역마다 환승 노선(stop.transfers)을 채운 노선망. */
export async function transfers(){
  const db=await data(),all=await network()
  for(const [code,line] of Object.entries(all)){
    const own=departure(db,code,0,1,undefined,'312025').plan.line.stops
    for(const s of line.stops)s.transfers=own.find(o=>o.name===s.name)?.transfers??[]
  }
  return all
}
/** 계통, 출발역 번호 또는 이름, 방향(1·-1)으로 만든 노선. */
export async function trip(route,from=0,dir=1,vehicle='312025'){
  const all=await network(),stops=all[route].stops
  const at=typeof from==='string'?stops.findIndex(s=>s.name===from||s.code===from):from<0?stops.length+from:from
  if(!stops[at])throw Error('역 없음 '+route+' '+from)
  const {plan,tracks}=departure(await data(),route,at,dir,undefined,vehicle)
  const course=new Course(plan.line,plan.dir,tracks)
  return {plan,tracks,course,input:courseInput(course)}
}
/** Rust의 oracle::course가 읽는 값. 함수와 나머지 방향은 빼고 원본 그대로 싣는다. */
export const courseInput=c=>({line:c.line,dir:c.dir,track:c.track})
/** load까지 마친 재질표. 그림은 크기만 읽는다. */
export async function surfaces(){
  const kit=new Surfaces()
  await kit.load(()=>{})
  return kit
}
