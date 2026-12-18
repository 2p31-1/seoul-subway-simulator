// 성수역 서쪽 합류부와 동쪽 유치선의 선로 자리. 네 노선을 함께 실어 Rust가 같은 자료로 만든다.
import {trip,courseInput,data} from '../../fixture.mjs'
import {seongsuRows,eastYard,seongsuCell,yardCell,west,seongsuProfile} from '../../../../src/seoul/seongsu.ts'
const cases={}
for(const [name,route,from,dir] of [['loop out','K2','시청',1],['loop back','K2','시청',-1],['from Seongsu out','K2','성수',1],['from Seongsu back','K2','성수',-1],
  ['branch out','K2S','성수',1],['branch back','K2S','신설동',-1]])cases[name]=async()=>{
  const {course:c,input}=await trip(route,from,dir)
  const roads=[]
  for(const key of ['K2','K2S'])for(const d of [1,-1])roads.push(courseInput((await trip(key,0,d)).course))
  const spans=[]
  for(let a=-480;a<c.length+400;a+=60)spans.push(+!!seongsuCell(c,a,a+60),+!!yardCell(c,a,a+60),west(c,c.stations[1].d,a))
  return {input:{...input,roads},output:{west:seongsuRows(c),yard:eastYard(c),spans:Float64Array.from(spans)}}
}
cases.profile=()=>{
  const labels=[['201'],['210'],['211'],['212'],['213']].map(([code])=>({code})),stops=[0,900,2000,2900,4100].map(d=>({d}))
  const input=[],output=[]
  for(const list of [labels,labels.toReversed(),labels.slice(2)])for(const dir of [1,-1])for(const branch of [false,true]){
    const profile=stops.slice(0,list.length).map(s=>[s.d,20+s.d*.01,60])
    input.push([list.map(l=>l.code),stops.slice(0,list.length).map(s=>s.d),profile.map(p=>[...p]),dir,branch])
    seongsuProfile(profile,stops,list,dir,branch)
    output.push(profile)
  }
  return {input,output}
}
export default cases
