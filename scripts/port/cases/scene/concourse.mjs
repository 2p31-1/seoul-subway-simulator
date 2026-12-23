// 지하 대합실: 계단 안벽, 대합실 전체, 출구 목록, 땅에 묻히는지와 출구 계단으로 나오는 자리.
import * as T from 'three'
import {Station} from '../../../../src/scene/station.ts'
import {exitNumbers,stationHall} from '../../../../src/scene/concourse.ts'
import {Passages} from '../../../../src/scene/passages.ts'
import {entrances} from '../../../../src/scene/subway-entrances.ts'
import {loadSeoulTrees} from '../../../../src/scene/seoul-facades.ts'
import {trip,surfaces,network} from '../../fixture.mjs'
// 노선, 출발역, 방향, 역, 선로에서 잰 땅 높이
const places=[['K3',0,1,'340',22],['K3',-1,-1,'325',19],['K3',0,1,'327',15],['K3',0,1,'333',26],['K4',0,1,'413',18],['K4',-1,-1,'424',24],['K4',0,1,'426',21],['K4',0,1,'428',9],
  ['K2',0,1,'220',17],['K2',0,1,'225',16],['K2',-1,-1,'203',14],['K5',0,1,'533',24],['K5',-1,-1,'540',20],['K5',0,1,'510',13],['K6',0,1,'640',21],['K6',0,1,'631',30],['K1',0,1,'133',12]]
// HALLS=all 은 여섯 노선 전부, HALLS=K9:904,Km:G107 은 고른 역의 양방향만 본다.
const only=process.env.HALLS,all=only==='all'
const build=(route,from,dir,code,rise)=>async()=>{
  const {course,input}=await trip(route,from,dir),kit=await surfaces(),scene=new T.Scene(),net=await network()
  await loadSeoulTrees(kit)
  const st=course.stations.find(s=>s.stop.code===code)
  if(!st)throw Error('역 없음 '+route+' '+code)
  const ground=course.frame(st.d).y+rise,given={...input,net:Object.values(net),index:st.index,ground}
  const station=new Station(course,kit,st,net,scene),hall=stationHall(st)
  // 고른 역에 대합실이 없으면 빈 값끼리 같다고 넘어가지 않게 멈춘다.
  if(!hall&&only&&!all)throw Error('대합실 없음 '+route+' '+code)
  if(!hall)return {input:given,output:null}
  const buried=station.visit(true,()=>ground),ways=new Passages(course,()=>({ground:()=>ground}))
  // 대합실이 보이는 동안 숨기는 것은 앱이 따로 한다. 여기서는 모양만 견준다.
  if(station.shaft)station.shaft.group.visible=true
  const put=({x,y,z,yaw,d,way=[]})=>[x,y,z,yaw,d,...way.flatMap(p=>[p.x,p.y,p.z])]
  return {input:given,output:{buried,climb:hall.climb??0,exits:exitNumbers(course,st),shaft:station.shaft.group,hall:station.upstairs?.group??null,
    ways:[undefined,...entrances.filter(e=>e.station===st.stop.name).slice(0,6)].map(e=>put(ways.inside(st,e)))}}
}
const list=only&&!all?only.split(',').flatMap(p=>{
  const [route,code]=p.split(':')
  return [[0,1],[-1,-1]].map(([from,dir])=>[`${route} ${dir} ${code}`,build(route,from,dir,code,24)])
}):places.map(([route,from,dir,code,rise])=>[`${route} ${dir} ${code}`,build(route,from,dir,code,rise)])
if(all)for(const route of ['K1','K2','K3','K4','K5','K6'])for(const [from,dir] of [[0,1],[-1,-1]]){
  const {course}=await trip(route,from,dir)
  for(const {stop} of course.stations)list.push([`all ${route} ${dir} ${stop.code}`,build(route,from,dir,stop.code,24)])
}
export default Object.fromEntries(list)
