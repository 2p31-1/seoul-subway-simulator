// Streets, buildings, vehicles and the distant skyline. The scenes come from
// the shipped Skyline at real places, without the track and the train.
import * as T from 'three'
import {Course} from '../../../src/course.ts'
import {departure} from '../../../src/seoul/network.ts'
import {Skyline} from '../../../src/scene/cityscape.ts'
import {fleetMaterial,roadBody,type RoadVehicle} from '../../../src/scene/road-models.ts'
import {streetLighting} from '../../../src/scene/street-finish.ts'
import type {Weather} from '../../../src/seoul/environment.ts'
import type {LightMode} from '../../../src/scene/materials.ts'
import type {Case,Light,Shot} from './page.ts'

let data:Promise<never>|undefined
async function course(route:string){
  const {plan,tracks}=departure(await (data??=fetch('./data/seoul.json').then(r=>r.json())) as never,route,0,1)
  return new Course(plan.line,plan.dir,tracks)
}
/** The origin is the railhead at `offset` metres past the station. The line
 * runs towards -Z and +X is on its right. Traffic has run for 20 seconds. */
function place(id:string,route:string,station:string,offset:number,shots:Shot[],light:Light[]=['day','night'],look:{weather?:Weather,dusk?:boolean}={}):Case{
  let city:Skyline|undefined,d=0
  return {id,shots,light,async build(kit){
    const c=await course(route),st=c.stations.find(s=>s.stop.name===station)
    if(!st)throw Error('역 없음 '+route+' '+station)
    d=st.d+offset
    const p=c.frame(d),inner=new T.Scene(),root=new T.Group()
    city=new Skyline(inner,kit,c)
    await city.load()
    city.update(d,'day',20)
    inner.position.set(-p.x,-p.y,-p.z)
    root.add(inner);root.rotation.y=-p.yaw
    root.updateMatrixWorld(true)
    return root
  },prepare({light,root,kit}){
    const mode:LightMode=look.dusk?'dusk':light==='day'?'day':'night'
    city!.update(d,mode,20)
    streetLighting(kit,mode,look.weather)
    root.updateMatrixWorld(true)
  }}
}
const fleet:RoadVehicle[]=['sedan','suv','taxi','kia','truck','van','blue','green']
const paint=[0xeceeea,0x772624,0xf17522,0x283339,0x224984,0x414b58,0xffffff,0xc7cbcd]
const vehicles:Case={id:'vehicles',light:['day','night'],
  shots:[{id:'front',eye:[-9,3.4,13],at:[1,.6,0],fov:48},{id:'rear',eye:[-14,3.2,-9],at:[-3,.6,0],fov:52},
    {id:'plate',eye:[-6.5,1.3,5.6],at:[-6.6,.6,2],fov:40},{id:'bus',eye:[6,2.6,12],at:[8.8,1.6,0],fov:42}],
  build(kit){
    const root=new T.Group(),material=fleetMaterial(kit),matrix=new T.Matrix4()
    fleet.forEach((kind,i)=>{
      const mesh=new T.InstancedMesh(roadBody(kind,false,kind==='blue'?'143':undefined),material,2)
      for(const n of [0,1]){
        mesh.setMatrixAt(n,matrix.makeRotationY(n*Math.PI).setPosition((i-3.5)*2.9,0,n*-15))
        mesh.setColorAt(n,new T.Color(paint[(i+n*3)%paint.length]))
      }
      mesh.castShadow=mesh.receiveShadow=true
      root.add(mesh)
    })
    const ground=new T.Mesh(new T.PlaneGeometry(60,60).rotateX(-Math.PI/2),kit.material('base'))
    ground.receiveShadow=true
    root.add(ground)
    return root
  }}

const street:Shot={id:'street',eye:[9,-9,0],at:[9,-8.6,-14],fov:55}
export const cases:Case[]=[
  vehicles,
  place('seongsu','K2','성수',-250,[street,
    {id:'road',eye:[6,-11,-4],at:[7,-13.6,-14],fov:50},
    {id:'roofs',eye:[40,42,30],at:[0,-8,-70],fov:50},
    {id:'facade',eye:[16,4,-20],at:[40,4,-60],fov:40}]),
  place('seongsu-dusk','K2','성수',-250,[street],['night'],{dusk:true}),
  place('noryangjin','K1S','노량진',-240,[
    {id:'bus-lane',eye:[-75,-1,0],at:[-75,-2.4,-14],fov:60},
    {id:'block',eye:[-75,30,30],at:[-110,4,-60],fov:50}]),
  place('skyline','K1S','용산',1400,[
    {id:'yeouido',eye:[70,20,0],at:[164,10,-34],fov:60,far:14000},
    {id:'tower',eye:[70,20,0],at:[164,21,-60],fov:16,far:14000},
    {id:'east',eye:[-70,30,0],at:[-170,24,0],fov:60,far:14000}]),
  place('yongsan-flyover','K1S','용산',827,[
    {id:'deck',eye:[-46,38,50],at:[0,2,-30],fov:50}],['day']),
  // Last: wet roads stay on the shared street materials.
  place('rain','K1S','노량진',-240,[{id:'bus-lane',eye:[-75,-1,0],at:[-75,-2.4,-14],fov:60}],['day','night'],{weather:'rain'})
]
