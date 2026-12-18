// 완성된 역 하나의 모든 그리기와 출구, 문을 연 뒤의 문짝 위치.
// Rust 쪽은 scene/station.rs의 시험이다. 역 하나를 통째로 만들어 open-station과 platform-access도 함께 본다.
import * as T from 'three'
import {Station} from '../../../../src/scene/station.ts'
import {platformExits} from '../../../../src/scene/platform-access.ts'
import {trip,surfaces,network} from '../../fixture.mjs'
// 노선, 출발역, 방향, 만들 역의 번호(역 코드).
const places=[
  ['K2',0,1,'222','강남: 광고 기둥과 천장 마감'],['K2',0,1,'211','성수: 녹색 지붕'],['K2',0,1,'212','건대입구: 지하 통로 둘'],
  ['K2',0,-1,'209','한양대'],['K2',0,1,'216','잠실: 일반 지하역'],['K2',0,1,'213','구의: 녹색 지붕'],['K3',0,1,'335','옥수'],
  ['K4',0,1,'409','불암산'],['K4',0,1,'443','고가역'],['K4',0,1,'K251','고잔 부근'],['K5',0,1,'530','5호선 섬식'],['K7',0,1,'728','자양'],
  ['K7',-1,-1,'709','장암'],['K7',0,1,'710','도봉산'],['K8',0,1,'821','남위례'],['K9',0,1,'901','개화'],['K9',0,1,'907','가양'],['K9',0,1,'902','김포공항'],
  ['K9',0,1,'917','노들'],['K1',0,1,'133','서울역'],['K1',0,1,'136','노량진'],['K1',0,1,'139','영등포'],['K1',0,1,'140','신도림'],['K1',0,1,'141','구로'],
  ['K1',0,1,'142','구일'],['K1',0,1,'144','오류동'],['K1',0,1,'161','인천'],['K1S',0,1,'135','용산'],['K1G',0,1,'P144-1','광명'],
  ['Kc',0,1,'K110','용산(경의중앙)'],['Kc',0,1,'K115','응봉'],['Kc',0,1,'K112','서빙고'],['Kd',0,1,'K222','복정'],['Ke',0,1,'A05','김포공항'],['Ke',0,1,'A10','공항화물청사'],
  ['Kh',0,1,'K411','이매'],['Kh',0,1,'K412','삼동'],['Kh',0,1,'K420','여주'],['Kn',0,1,undefined,'첫 역'],['Ki',0,1,undefined,'첫 역']]
const cases={}
for(const [route,from,dir,code,name] of places)cases[route+' '+(dir>0?'':'역방향 ')+(code??'')+' '+name]=async()=>{
  const {course,input}=await trip(route,from,dir),kit=await surfaces(),scene=new T.Scene()
  const st=code?course.stations.find(s=>s.stop.code===code):course.stations[1]
  if(!st)throw Error('역 없음 '+route+' '+code+': '+course.stations.map(s=>s.stop.code+s.stop.name).join(' '))
  const station=new Station(course,kit,st,await network(),scene)
  const exits=platformExits(course,st)
  const closed=station.slideA.group.children.length+station.slideB.group.children.length
  station.update(.63,12.5)
  return {input:{...input,index:st.index,open:.63,elapsed:12.5},output:{exits,closed,model:station.group}}
}
export default cases
