// 완성된 역 하나의 모든 그리기와 출구, 문을 연 뒤의 문짝 위치.
// Rust 쪽은 scene/station.rs의 시험이다. 역 하나를 통째로 만들어 open-station과 platform-access도 함께 본다.
import * as T from 'three'
import {Station} from '../../../../src/scene/station.ts'
import {platformExits} from '../../../../src/scene/platform-access.ts'
import {loadSeoulTrees} from '../../../../src/scene/seoul-facades.ts'
import {trip,surfaces,network} from '../../fixture.mjs'
// 노선, 출발역, 방향, 만들 역의 번호(역 코드).
const places=[
  ['K2',0,1,'237','당산'],['K2',0,-1,'237','당산'],['K2',0,-1,'211','성수'],['K2',0,-1,'212','건대입구'],['K2',0,1,'214','강변'],
  ['K4',-1,-1,'443','금정'],['K1S',0,1,'P149','금정'],['K1S',-1,-1,'P149','금정'],['Kg',0,1,'D09','양재시민의숲'],
  ['Km',0,1,'G102','마산: 세 자리 의자'],['Ke',0,1,'A07','검암'],['Ke',-1,-1,'A08','운서'],['K2S',0,1,'211-2','신답: 승강장 정원'],
  ['K2',0,1,'222','강남: 광고 기둥과 천장 마감'],['K2',0,1,'211','성수: 녹색 지붕'],['K2',0,1,'212','건대입구: 지하 통로 둘'],
  ['K2',0,-1,'209','한양대'],['K2',0,1,'216','잠실'],['K2',0,1,'213','구의: 녹색 지붕'],['K3',0,1,'335','옥수'],['K3',-1,-1,'335','옥수'],
  ['K4',0,1,'409','불암산'],['K4',0,1,'443','금정'],['K4',0,1,'448','상록수'],['K4',0,1,'449','한대앞'],['K4',0,1,'451','고잔'],['K5',0,1,'530','공덕'],
  ['K6',0,1,'622','월드컵경기장'],['K7',0,1,'728','자양'],['K7',-1,-1,'709','장암'],['K7',0,1,'710','도봉산'],['K8',0,1,'821','남위례'],
  ['K9',0,1,'901','개화'],['K9',0,1,'907','가양'],['K9',0,1,'902','김포공항'],['K9',-1,-1,'902','김포공항'],['K9',0,1,'917','노량진'],['K9',-1,-1,'901','개화'],['K9',0,1,'913','당산: 8량 안전문'],['K9',0,1,'934','송파나루: 6량'],['K9X',0,1,'912','급행이 지나는 선유도'],['K9',0,1,'920','동작'],
  ['K9X',0,1,'907','급행이 서는 가양'],['K9X',0,1,'920','급행이 서는 동작'],['K1',0,1,'133','서울역'],['K1',0,1,'136','노량진'],['K1',0,1,'139','영등포'],
  ['K1',0,1,'140','신도림'],['K1',0,1,'141','구로'],['K1',-1,-1,'141','구로'],['K1',0,1,'142','구일'],['K1',0,1,'144','오류동'],['K1',0,1,'161','인천'],
  ['K1',-1,-1,'161','인천'],['K1S',0,1,'135','용산'],['K1S',0,1,'141','구로'],['K1G',0,1,'P144-1','광명'],['Kc',0,1,'K110','용산'],['Kc',0,1,'K115','응봉'],
  ['Kc',0,1,'K112','서빙고'],['Kc',-1,-1,'K112','서빙고'],['Kd',0,1,'K222','복정'],['Ke',0,1,'A05','김포공항'],['Ke',-1,-1,'A05','김포공항'],
  ['Ke',0,1,'A10','공항화물청사'],['Kh',0,1,'K411','이매'],['Kh',0,1,'K412','삼동'],['Kh',0,1,'K420','여주'],['Kh',-1,-1,'K420','여주'],
  ['K5',0,1,'510','방화: 강철 기둥'],['K5',0,1,'533','광화문: 판 기둥'],['K5',0,1,'515','발산: 판 벽'],['K5',0,1,'540','왕십리: 상대식 역명판'],['K5',0,1,'524','기둥 없는 영등포시장'],
  ['K6',0,1,'611','역촌: 순환선 역명판'],['K6',0,1,'631','한강진'],['K6',0,1,'640','고려대'],['K7',0,1,'713','노원: 섬식 역명판'],['K7',0,1,'734','고속터미널'],
  ['K8',0,1,'814','잠실: 회색 안전문'],['K8',0,1,'818','문정: 세로 타일'],['K2',0,1,'220','선릉: 판 기둥'],['K2',0,1,'228','서울대입구'],['K3',0,1,'317','원흥: 판 벽과 기둥'],['K3',0,1,'340','교대'],
  ['K4',0,1,'413','쌍문: 세로 타일'],['K4',0,1,'424','명동'],['Kd',0,1,'K216','한티: 모든 기둥'],['Ka',0,1,'I116','작전: 타일 기둥'],['Kb',0,1,'I221','기둥 마감'],
  ['Kb',0,1,'I201','검단오류: 타원 지붕'],['Kb',-1,-1,'I201','검단오류'],['Kb',0,1,'I202','왕길'],['Kb',0,1,'I207','검암: 드러난 보'],['Kb',-1,-1,'I207','검암'],
  ['Kb',-1,-1,'I208','검바위'],['Kb',0,1,'I226','인천대공원: 접힌 유리벽'],['Kb',-1,-1,'I226','인천대공원'],
  ['Kn',0,1,undefined,'둘째 역'],['Ki',0,1,undefined,'둘째 역'],['Kd',0,1,'K272','인천']]
const cases={}
// STATION=K2:222,K3:335 은 고른 역만, STATION=all:K2 는 그 노선의 양방향 모든 역을 본다.
// 한 번에 다 들면 메모리가 모자라므로 STATION=all:K2#0, #1, …로 열두 역씩 나눈다.
const only=process.env.STATION
const trips=new Map()
const build=(route,from,dir,pick)=>async()=>{
  const key=[route,from,dir].join()
  if(!trips.has(key))trips.set(key,await trip(route,from,dir))
  const {course,input}=trips.get(key),kit=await surfaces(),scene=new T.Scene(),net=await network()
  await loadSeoulTrees(kit)
  const st=pick(course.stations)
  if(!st)throw Error('역 없음 '+route+': '+course.stations.map(s=>s.stop.code+s.stop.name).join(' '))
  const station=new Station(course,kit,st,net,scene)
  const exits=platformExits(course,st)
  station.update(.63,12.5)
  return {input:{...input,net:Object.values(net),index:st.index,open:.63,elapsed:12.5},output:{exits,model:station.group}}
}
if(only?.startsWith('all:')){
  const [names,part]=only.slice(4).split('#'),list=[]
  for(const route of names.split(','))for(const [from,dir] of [[0,1],[-1,-1]]){
    const {course}=await trip(route,from,dir)
    course.stations.forEach(({stop,index},i)=>list.push([`${route} ${dir} ${index} ${stop.code} ${stop.name}`,build(route,from,dir,all=>all[i])]))
  }
  Object.assign(cases,Object.fromEntries(part===undefined?list:list.slice(part*12,part*12+12)))
}else for(const [route,from,dir,code,name] of places)if(!only||only.split(',').includes(route+':'+(code??'')))
  cases[route+' '+(dir>0?'':'역방향 ')+(code??'')+' '+name]=build(route,from,dir,all=>code?all.find(s=>s.stop.code===code):all[1])
export default cases
