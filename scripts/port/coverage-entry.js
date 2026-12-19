// 장면 전체 대신 선로 칸과 역만 만들어 묶는다. 도시와 열차가 없어 장면 전체보다 훨씬 빠르다.
import '../../native/metal/js/host/entry.js'
import * as T from 'three'
import {HostRenderer} from '../../native/metal/js/host/renderer.js'
import {drain} from '../../native/metal/js/host/pace.js'
import {Surfaces} from '../../src/scene/materials.ts'
import {Course} from '../../src/course.ts'
import {trackSection} from '../../src/scene/way.ts'
import {Station} from '../../src/scene/station.ts'
import {departure,seoulNetwork} from '../../src/seoul/network.ts'
import {loadHanWater} from '../../src/scene/riverside.ts'
import {loadSeoulTrees} from '../../src/scene/seoul-facades.ts'
let database,net
/** part는 track(60 m 칸들) 또는 station(역 하나). 돌려주는 것은 .scn 바이트다. */
globalThis.part=async({route,from,dir,cells,station,part})=>{
  let seed=20261219
  Math.random=()=>((seed=Math.imul(seed,1664525)+1013904223|0)>>>0)/4294967296
  database??=await (await fetch('./data/seoul.json')).json()
  net??=seoulNetwork(database)
  await loadHanWater()
  const {plan,tracks}=departure(database,route,from,dir,undefined,'312025')
  const course=new Course(plan.line,plan.dir,tracks),kit=new Surfaces(),scene=new T.Scene(),renderer=new HostRenderer()
  await kit.load(()=>{})
  // 도시가 싣는 나무 재질. 갱구와 선로변이 이것이 있는지에 따라 나무를 심는다.
  await loadSeoulTrees(kit)
  // 묶을 때 여러 프레임에 나눠 짓는 함수로 바뀐다(pace-build.mjs). 여기서는 한 번에 끝낸다.
  if(part==='track')for(const [a,z] of cells)scene.add(drain(trackSection(course,kit,a,z)).group)
  else new Station(course,kit,course.stations[station],net,scene)
  // 거리에 따라 하나만 보이는 물체는 Rust처럼 모든 단계를 적는다.
  scene.traverse(o=>{if(o.isLOD){o.autoUpdate=false;for(const level of o.levels)level.object.visible=true}})
  // 처음 쓴 사진은 다음 차례에 들어온다.
  await new Promise(r=>setTimeout(r,0))
  const camera=new T.PerspectiveCamera()
  renderer.render(scene,camera)
  return renderer.packer.take()
}
