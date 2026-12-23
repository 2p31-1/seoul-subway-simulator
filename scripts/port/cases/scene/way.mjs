// 모든 계통·방향의 선로 칸(60 m). 노반, 레일, 자갈, 분기기, 벽, 풀과 다른 모듈이 같은 칸에 넣는 것까지 들어간다.
// 칸마다 그리기 하나하나의 배열을 지문으로 줄인다. PORT_ALL=1이면 표본이 아니라 전 구간을, PORT_ROUTE=K3이면 그 계통만 비교한다.
// PORT_CELL=14를 함께 주면 그 칸의 배열을 그대로 실어 어느 값이 다른지 보여 준다.
import * as T from 'three'
import {flatten,trackSection,gapAt,sidingAt,isTube,outerAxis,gateOfTunnel} from '../../../../src/scene/way.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {railDecks} from '../../../../src/scene/rail-ground.ts'
import {turnoutEnd,platformEnd} from '../../../../src/scene/turnout.ts'
import {spans} from '../../../../src/scene/bridges.ts'
import {routes} from '../../../../src/seoul/network.ts'
import {Course} from '../../../../src/course.ts'
import {courseInput,surfaces,trip} from '../../fixture.mjs'
import {draws,geometry} from '../../encode.mjs'
// 1호선처럼 긴 노선은 PORT_PART=1/4로 칸을 나눠야 Node의 기본 메모리에 들어간다.
const {PORT_ALL:all,PORT_ROUTE:only,PORT_CELL:single,PORT_PART:part='1/1'}=process.env,[nth,parts]=part.split('/')
// FNV-1a. 32비트씩 먹인다. Rust 쪽은 way.rs의 시험에 있다.
const print=a=>{
  const bits=a instanceof Float32Array?new Uint32Array(a.buffer,a.byteOffset,a.length):a
  let h=0x811c9dc5
  for(let i=0;i<bits.length;i++)h=Math.imul(h^bits[i],0x01000193)
  return [a.length,h>>>0]
}
const seal=v=>{
  if(v===null||typeof v!=='object')return v
  if(ArrayBuffer.isView(v))return print(v)
  if(Array.isArray(v))return v.map(seal)
  if(v.isSphere||v.isMatrix4||v.isColor)return v
  return Object.fromEntries(Object.entries(v).map(([k,x])=>[k,seal(x)]))
}
// 지형이 있을 때의 풀과 둑. 실제 지형 대신 같은 식을 양쪽에서 쓴다.
const land={ground:(x,z)=>8+6*Math.sin(x*.01)*Math.cos(z*.013),plantingClear:(x,z,w)=>Math.abs(x*7.3+z*3.1)%5>w*.5,
  railPierClear:(x,z)=>(Math.abs(Math.floor(x/9))+Math.abs(Math.floor(z/7)))%3!==0}
function cells(c){
  const cut=new Set(),at=d=>{const k=Math.floor(d/60);if((k+1)*60>-100&&k*60<c.length+100)cut.add(k)}
  if(single)return [+single]
  for(const d of [-30,30,c.length-30,c.length+30])at(d)
  c.track.zones.forEach(([d,u],i)=>{if(i&&u!==c.track.zones[i-1][1])at(d)})
  const some=(list,n)=>{const step=all?1:Math.max(1,Math.ceil(list.length/n));return list.filter((_,i)=>i%step===0)}
  for(const s of some(c.stations.filter(s=>s.siding),3))for(const k of [-1,1]){at(turnoutEnd(c,s,k));at(platformEnd(c,s,k)+k*70)}
  for(const s of some(c.stations,4)){at(s.d);at(s.d+s.half+90)}
  for(const p of some([...railDecks(c),...spans(c)],5)){at(p.a);at((p.a+(p.z??p.b))/2)}
  for(const r of c.track.sections??[])r.single?.forEach(at)
  // 용인경전철 삼가의 차량기지 삼각선은 이 칸 하나에 모두 들어간다.
  const samga=c.line.code==='Kk'&&c.stations.find(s=>s.stop.code==='Y116')
  if(samga)at(samga.d-236*c.dir)
  const han=c.track.han
  if(han)for(const d of [han.north,han.south,(han.north+han.south)/2,...[-600,-300,-200,0].map(v=>han.yongsan+c.dir*v),han.noryangjin-c.dir*130,han.noryangjin+c.dir*300])at(d)
  for(let d=all?-60:700,step=all?60:c.length/6;d<c.length;d+=step)at(d)
  return [...cut].sort((a,b)=>a-b).filter((_,i)=>Math.floor(i/2)%parts===nth-1)
}
// 역 사이 지하 칸 넷. 서울 계통이 아닌 터널에는 50 m마다 km 표지가 있다.
const tunnels=c=>{
  const list=[]
  for(let k=10;list.length<4&&k*60<c.length-60;k+=7){
    const d=k*60+30,s=c.nearest(d)
    if(c.tunnel(d-60)&&c.tunnel(d)&&c.tunnel(d+60)&&Math.abs(d-s.d)>s.half+90)list.push(k)
  }
  return list
}
// 나무 재질은 도시를 불러올 때 생긴다. 여기서는 이름만 같은 재질을 둔다.
let kit
const open=async()=>{
  const k=await surfaces()
  k.set('Seoul foliage',new T.MeshStandardMaterial());return k
}
const run=(route,dir,from,code)=>async()=>{
  kit??=await open()
  let {course:c,input}=await trip(route,from,dir)
  if(code){c=new Course({...c.line,code},c.dir,{[code]:[c.track,c.track]});input=courseInput(c)}
  const probe=[],list=code?tunnels(c):cells(c),output=[]
  for(let d=-100;d<c.length+100;d+=c.length/400)probe.push(gapAt(c,d),sidingAt(c,d),outerAxis(c,d,-1),outerAxis(c,d,1),+isTube(c,d))
  // 자갈의 사진은 처음 쓸 때 불러온다. 그림이 들어온 뒤의 재질 값을 적도록 자갈이 나오는 칸까지 먼저 지어 본다.
  for(const k of list){
    if(kit.has('track-ballast'))break
    trackSection(c,kit,k*60,k*60+60).dispose()
  }
  await new Promise(r=>setTimeout(r,0))
  const build=k=>{
    // 인스턴스가 하나도 없는 메시는 이식 코드가 만들지 않는다.
    const b=trackSection(c,kit,k*60,(k+1)*60),list=draws(b.group).filter(m=>m.instances?.length!==0)
    b.dispose();return single?list:list.map(seal)
  }
  for(const k of list)output.push(build(k))
  vergeLand.set(c,land)
  for(const k of list)if(single||k%2===0)output.push(build(k))
  // 탈선한 열차가 울타리를 무너뜨린 칸.
  for(const k of list)if(single||k%3===0){flatten(c,[-1,1].map(side=>({side,a:k*60+(side>0?13.3:-5),z:k*60+31.7})));output.push(build(k))}
  flatten(c,[])
  const gate=new Batch(c,kit);gateOfTunnel(gate,c.length/2)
  // 성수 서쪽과 동쪽에서는 본선과 지선의 네 선로를 함께 그린다.
  const roads=[]
  if(route==='K2'||route==='K2S')for(const key of ['K2','K2S'])for(const d of [1,-1])roads.push(courseInput((await trip(key,0,d)).course))
  return {input:{...input,cells:list,roads},output:{probe,cells:output,gate:draws(gate.finish().group).map(seal)}}
}
const picked=Object.keys(routes).filter(r=>!only||only===r)
// 2호선은 기점에 따라 선형이 달라지므로 중간에서 떠나는 편도 본다.
const signs=picked.includes('K5')?[['km 표지',run('K5',1,0,'G')]]:[]
export default Object.fromEntries([...signs,...picked.flatMap(r=>[1,-1].flatMap(d=>[[r+(d>0?'+':'-'),run(r,d,d>0?0:-1)],...r==='K2'?[['K2 중간'+(d>0?'+':'-'),run(r,d,14)]]:[]]))])
