// 38개 계통 양방향의 대표 위치와 시각·날씨·시점 조합을 정한다.
//   node scripts/port/coverage-inputs.mjs        scripts/port/coverage-inputs.json을 다시 쓴다
// 노선 자료가 같으면 항상 같은 목록이 나온다. 손으로 더한 입력은 coverage-extra.json에 둔다.
import fs from 'node:fs'
import {fileURLToPath} from 'node:url'
const root=fileURLToPath(new URL('../../',import.meta.url)),here=name=>fileURLToPath(new URL(name,import.meta.url))
const times=['12:00','18:50','22:30','07:10','15:30'],weathers=['clear','rain','cloudy','snow','fog'],dates=['2026-03-20','2026-07-15','2026-10-25','2026-01-12']
const moving=['cab','front','exterior','window','drone','passenger','free','glide'],stopped=['cab','exterior','passenger','window','free','drone','front']

export function loadInputs(){
  const list=JSON.parse(fs.readFileSync(here('coverage-inputs.json'))),extra=here('coverage-extra.json')
  if(fs.existsSync(extra))list.push(...JSON.parse(fs.readFileSync(extra)))
  const ids=new Set()
  for(const p of list){if(ids.has(p.id))throw Error('같은 이름의 입력 '+p.id);ids.add(p.id)}
  return list
}
/** 웹 코드는 자료를 fetch로 읽는다. 파일로 답한다. */
export const fetchFiles=()=>{globalThis.fetch=async f=>new Response(fs.readFileSync(root+'public/'+String(f).replace(/^\.\//,'')))}
/** 모듈별 대조 사례(cases/*.mjs)에서 기준 입력과 같은 노선과 위치를 쓴다.
 * 출발역을 고르는 규칙은 장면 실행기(js/host/index.js)와 같다. d는 열차 가운데의 거리다. */
export async function place(id){
  const p=loadInputs().find(p=>p.id===id)
  if(!p)throw Error('없는 입력 '+id)
  const {trip,network}=await import('./fixture.mjs'),{boardable}=await import('../../src/seoul/network.ts')
  const stops=(await network())[p.route].stops,last=p.route==='K2'?stops.length-1:stops.length,wrap=i=>p.route==='K2'?(i+last)%last:i
  // 손으로 더한 입력은 역 이름을 쓰기도 한다. 고르는 규칙은 js/host/index.js의 resolve와 같다.
  const at=stops.findIndex(s=>(s.name===p.station||s.code===p.station)&&boardable(p.route,s.name))
  if(at<0)throw Error(`${id}: 역 없음 ${p.route} ${p.station}`)
  let from=at
  if(p.offset<-1.25||p.route==='K2'||at===(p.dir===1?stops.length-1:0))do from=wrap(from-p.dir);while(!boardable(p.route,stops[from].name))
  const {plan,course,input}=await trip(p.route,from,p.dir)
  const start=course.stations.find(s=>s.stop.code===stops[from].code).d,marker=course.stations.find(s=>s.stop.code===stops[at].code&&s.d>=start-.1)??course.stations.find(s=>s.stop.name===stops[at].name)
  return {...p,from,plan,course,input,d:Math.min(course.length,Math.max(0,marker.d+p.offset))}
}
async function generate(){
  const {seoulNetwork,departure,boardable}=await import('../../src/seoul/network.ts')
  const {Course}=await import('../../src/course.ts')
  const {riverSurface,loadHanWater}=await import('../../src/scene/riverside.ts')
  fetchFiles()
  await loadHanWater()
  const db=JSON.parse(fs.readFileSync(root+'public/data/seoul.json')),net=seoulNetwork(db),out=[]
  let turn=0
  for(const route of Object.keys(net))for(const dir of [1,-1]){
    const stops=net[route].stops,{plan,tracks}=departure(db,route,dir===1?0:stops.length-1,dir,undefined,'312025')
    const c=new Course(plan.line,plan.dir,tracks),end=c.stations.at(-1).d
    // 마지막 정거장 앞까지, 타고 내릴 수 있는 역을 기준으로 위치를 적는다.
    const base=c.stations.filter(s=>boardable(route,s.stop.name)),open=d=>base.findLast(s=>s.d<=d+.01)
    const clear=d=>c.stations.every(s=>Math.abs(s.d-d)>s.half+40)
    const cells=[];for(let d=base[0].d+20;d<end-20;d+=20){
      const f=c.frame(d);cells.push({d,kind:c.tunnel(d)?'tunnel':riverSurface(f.x,f.z)>-1e6?'bridge':'surface',clear:clear(d)})
    }
    // 같은 종류가 가장 길게 이어진 곳의 가운데
    const longest=kind=>{
      let best=null,start=-1
      for(let i=0;i<=cells.length;i++){
        const ok=cells[i]?.kind===kind&&cells[i].clear
        if(ok&&start<0)start=i
        if(!ok&&start>=0){if(!best||i-start>best[1]-best[0])best=[start,i];start=-1}
      }
      return best&&cells[best[0]+best[1]>>1].d
    }
    const portal=cells.findIndex((x,i)=>i&&x.clear&&(x.kind==='tunnel')!==(cells[i-1].kind==='tunnel'))
    const inner=base.slice(1,-1),middle=inner.filter(s=>c.tunnel(s.d)),outdoor=inner.filter(s=>!c.tunnel(s.d))
    const pick=(list,share)=>list[Math.floor(list.length*share)]
    const places=[['start',base[0].d],['hall',pick(middle,dir===1?.35:.65)?.d],['platform',pick(outdoor,dir===1?.5:.25)?.d],
      ['tunnel',longest('tunnel')],['bridge',longest('bridge')],['surface',longest('surface')],['portal',portal>0?cells[portal].d:undefined]]
    for(const [place,d] of places){
      if(d===undefined||d===null)continue
      const s=open(d),offset=+(d-s.d).toFixed(2),still=Math.abs(offset)<1.25,i=turn++
      if(c.stations.filter(x=>x.stop.name===s.stop.name).length>1&&!s.stop.code)throw Error('역 구분 불가 '+route+s.stop.name)
      out.push({id:`${route}${dir===1?'a':'b'}-${place}`,route,dir,station:s.stop.code,name:s.stop.name,offset:still?0:offset,place,
        view:(still?stopped:moving)[i%(still?stopped:moving).length],time:times[i%5],weather:weathers[(i+Math.floor(i/5))%5],date:dates[Math.floor(i/3)%4],
        speed:still?0:50,notch:still?0:2,doors:still&&i%2===0})
    }
  }
  return out
}
if(process.argv[1]===fileURLToPath(import.meta.url)){
  const list=await generate()
  fs.writeFileSync(here('coverage-inputs.json'),'[\n'+list.map(p=>JSON.stringify(p)).join(',\n')+'\n]\n')
  const count=k=>Object.entries(Object.groupBy(list,p=>p[k])).map(([v,l])=>v+' '+l.length).join(', ')
  console.log(list.length+'개\n'+['place','view','time','weather','date'].map(count).join('\n'))
}
