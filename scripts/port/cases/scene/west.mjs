// 서부 역 사례가 함께 쓰는 입력: 노선, 재질표, 결과 묶음.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {MeshBasicMaterial} from 'three'
import {Course} from '../../../../src/course.ts'
import {departure} from '../../../../src/seoul/network.ts'
import {Batch,random} from '../../../../src/scene/geometry.ts'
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
  let start=dir>0?0:db[key==='K9X'?'K9':key].stops.length-1,booking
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
// Rust의 KIT과 같이 처음부터 둔다. 있고 없음에 따라 나무와 차가 생긴다.
for(const key of ['Seoul foliage','Seoul road vehicles'])kit.set(key,new MeshBasicMaterial())
/** 한 묶음에 그린 뒤 그룹을 돌려준다. */
export function drawn(c,draw){const b=new Batch(c,kit,'');draw(b);return b.finish().group}
export const station=(c,code)=>c.stations.find(s=>s.stop.code===code)
/** 안내 표지는 이름만 같은 재질로 대신한다. Rust의 Signs::stand_in과 같은 목록이어야 한다. */
const names=['name','opposite','exterior','liftName','warning','caution','store','mall','towerAd','gangnamGuide','pole','farPole','platform','farPlatform',
  'exit','farExit','waiting','daiso','office','yongsanTransfer','map','led','stop','indicator','car','operator','header','farHeader']
const nine=['LocalName','ExpressName','FarLocalName','FarExpressName','LocalHeader','ExpressHeader','FarLocalHeader','FarExpressHeader',
  'LocalPlatform','ExpressPlatform','FarLocalPlatform','FarExpressPlatform','LocalBand','ExpressBand'].map(n=>'nine'+n)
export const labels={ads:[0,1,2,3].map(i=>'sign-ad'+i),wayfinding:[0,1,2,3].map(i=>'sign-wayfinding'+i)}
for(const n of [...names,...nine])labels[n]='sign-'+n
for(const key of [...labels.ads,...labels.wayfinding,...[...names,...nine].map(n=>labels[n])])kit.set(key,new MeshBasicMaterial())
labels.nameFor=other=>other?labels.opposite:labels.name
/** 긴 의자는 자리만 확인한다. */
export const bench=b=>(d,x,s)=>b.box('base',d,x,s,1,2,3,0x123456)
/** lo부터 hi까지(노선 거리) 60 m 칸. */
export function chunks(lo,hi,step=60){
  const out=[]
  for(let a=Math.min(lo,hi),z=Math.max(lo,hi);a<z;a+=step)out.push([a,Math.min(z,a+step)])
  return out
}
/** 평면 좌표를 묻는 판정에 넣을 점. */
export function scatter(seed,x,z,w,n=4000){const r=random(seed);return Array.from({length:n},()=>[x+(r()-.5)*w,z+(r()-.5)*w])}
