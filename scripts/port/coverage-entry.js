// 장면 전체 대신 선로 칸과 역만 만들어 묶는다. 도시와 열차가 없어 장면 전체보다 훨씬 빠르다.
import '../../native/metal/js/host/entry.js'
import * as T from 'three'
import {HostRenderer} from '../../native/metal/js/host/renderer.js'
import {Surfaces} from '../../src/scene/materials.ts'
import {Course} from '../../src/course.ts'
import {trackSection} from '../../src/scene/way.ts'
import {Station} from '../../src/scene/station.ts'
import {departure,seoulNetwork} from '../../src/seoul/network.ts'
import {loadHanWater} from '../../src/scene/riverside.ts'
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
  if(part==='track')for(const [a,z] of cells)scene.add(trackSection(course,kit,a,z).group)
  else new Station(course,kit,course.stations[station],net,scene)
  const camera=new T.PerspectiveCamera()
  renderer.render(scene,camera)
  return renderer.packer.take()
}
