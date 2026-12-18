// Rolling stock cases. Real consists from makeTrain and makeIntercity stand
// on a plain floor, each in one fixed running state. Three cars are enough:
// the lead car with its saloon, one coach and the reversed rear car.
// The origin is the rail head under the lead car's centre, -z is forward.
import * as T from 'three'
import db from '../../../public/data/seoul.json'
import {Course} from '../../../src/course.ts'
import {Simulation} from '../../../src/simulation.ts'
import {departure,routes,seoulNetwork} from '../../../src/seoul/network.ts'
import {getTrainSpec,makeTrain,type TrainSpec} from '../../../src/train/index.ts'
import {cabPosition} from '../../../src/train/cab.ts'
import {SaloonMonitor} from '../../../src/train/cctv.ts'
import {openEnd} from '../../../src/train/automated.ts'
import {makeIntercity,type IntercityKind} from '../../../src/train/intercity.ts'
import type {Surfaces} from '../../../src/scene/materials.ts'
import type {Case,Light,Point,Shot} from './page.ts'

let network:ReturnType<typeof seoulNetwork>|undefined
// A consist holds two large canvases, so only the latest one is kept.
let release=()=>{}
function floor(kit:Surfaces,length:number){
  const mesh=new T.Mesh(new T.PlaneGeometry(40,length+60).rotateX(-Math.PI/2),kit.material('base'))
  mesh.position.set(0,-.2,length/2)
  mesh.receiveShadow=true
  return mesh
}
function shade(root:T.Object3D){
  root.traverse(o=>{if(o instanceof T.Mesh){o.castShadow=!o.material.transparent;o.receiveShadow=true}})
}

type State={left:number,right:number,speed:number,notch:number,headlight:boolean,foglight:boolean}
type Options={route:string,vehicle?:string,state?:Partial<State>,light?:Light[],pick?:string[],cctv?:boolean,steps?:Partial<State>[]}
function views(f:TrainSpec):Shot[]{
  const L=f.length/2,w=f.width/2,y=f.floor,door=f.doors.at(-1)!,cab=cabPosition(f).toArray() as Point
  const end=(Math.min(f.count,3)-1)*f.length+L,drive=!openEnd(f.code)
  return [
    {id:'front',eye:[3.6,2.3,-L-4.6],at:[0,1.9,-L+.6],fov:42},
    {id:'side',eye:[4.6,2.2,-L*.3],at:[w,1.9,L*.05],fov:50},
    {id:'doors',eye:[-4.2,2.1,f.doors[0]+.4],at:[-w,1.9,f.doors[0]],fov:48},
    {id:'graze',eye:[w+.9,2.4,-L+1],at:[w,2.1,L],fov:45},
    {id:'roof',eye:[3.4,6.6,-L-1],at:[0,3.6,2],fov:50},
    {id:'bogie',eye:[3,.75,-L*.4],at:[.6,.5,-L*.68],fov:45},
    {id:'rear',eye:[-3.2,2.2,end+5],at:[0,1.8,end],fov:40},
    {id:'cab',eye:cab,at:[cab[0],cab[1]-.3,cab[2]-1],fov:65},
    ...drive?[{id:'desk',eye:[cab[0],cab[1]+.1,cab[2]+.1] as Point,at:[cab[0]+.1,cab[1]-.8,cab[2]-.8] as Point,fov:50}]:[],
    {id:'monitor',eye:cab,at:[cab[0]+(f.code==='K1'?.844:-.838),y+.93,-L+.8],fov:24},
    {id:'saloon',eye:[-.038,y+1.48,door+.055],at:[-.3,y+1.3,door-3],fov:65},
    {id:'bench',eye:[.35,y+1.35,door-.6],at:[-w,y+.62,door-2],fov:60},
    {id:'ceiling',eye:[0,y+1.2,0],at:[.5,y+2.1,-2.2],fov:65}
  ]
}
/** The doors on the left stand half open, so their path is visible in the
 * colour pass and in the shadow on the floor. */
const running:State={left:.5,right:0,speed:38,notch:3,headlight:true,foglight:false}
function consist(id:string,{route,vehicle,state,light,pick,cctv,steps}:Options):Case{
  const code=route==='KeX'?'Ke':route,spec=getTrainSpec(route,vehicle),all=views(spec)
  let monitor:SaloonMonitor|undefined,create=()=>monitor,now=0
  let drive=(_:Partial<State>)=>{}
  return {id,light,shots:pick?all.filter(s=>pick.includes(s.id)):all,async build(kit){
    release()
    network??=seoulNetwork(db as never)
    const {plan,tracks}=departure(db as never,code,0,1,undefined,vehicle)
    const course=new Course(plan.line,1,tracks),sim=new Simulation(course,plan,'drive')
    const calls=sim.calls.map(s=>s.stop),names=network[code].stops.map(s=>s.name)
    const train=makeTrain(route,sim.destination,spec.number,course.line.stops,{vehicle:spec.number,network,calls,clock:()=>9*3600})
    const n=train.cars.length,root=new T.Group(),s={...running,...state}
    const keep=[...new Set([0,1,n-1])].filter(i=>i<n)
    keep.forEach((car,i)=>{train.cars[car].position.z=i*train.length;root.add(train.cars[car])})
    shade(root)
    root.add(floor(kit,keep.length*train.length))
    const display={stations:names,position:.4,dir:1 as const,others:[{number:'3102',position:3,dir:1 as const},{number:'3097',position:5.5,dir:-1 as const}],
      calls:[],itinerary:calls.map(c=>c.name),number:spec.number,now:9*3600,ato:false}
    // Two steps leave the straps swinging and the lamp flicker in a known phase.
    let time=10
    drive=state=>{
      Object.assign(s,state);time+=.12
      train.setLamps(s.headlight,s.foglight)
      train.update(s.speed,s.notch,s.left,s.right,time,calls[1].name,false,80,-1,700,display)
    }
    train.update(s.speed-.5,s.notch,s.left,s.right,time,calls[1].name,false,80,-1,700,display)
    drive({})
    // The first refresh draws every channel, later ones a single channel.
    create=()=>monitor=new SaloonMonitor(train.cars[0],train.cab,train.floor,train.length,spec.code!=='K1')
    release=()=>{monitor?.dispose();train.dispose();release=()=>{}}
    root.updateMatrixWorld(true)
    return root
  },prepare(){monitor?.dispose();monitor=undefined},
  passes:cctv?(renderer,{scene})=>(monitor??create())!.update(renderer,scene,now+=300,false):undefined,
  steps:steps?.map(state=>()=>drive(state))}
}
const outside=['front','side','rear'],common=[...outside,'doors','cab','saloon']
const id=(route:string)=>route.toLowerCase()

/** Main-line stock around the capital: power car, coaches, reversed half. */
function express(kind:IntercityKind):Case{
  return {id:kind,light:['day','night'],shots:[
    {id:'front',eye:[4.2,2.6,-17],at:[0,1.8,-8],fov:42},
    {id:'side',eye:[7,2.8,4],at:[1.2,2,12],fov:50},
    {id:'bogie',eye:[3.4,.8,-3],at:[.8,.6,-8],fov:45},
    {id:'rear',eye:[-4.2,2.6,57],at:[0,1.8,46],fov:42}
  ],build(kit){
    release()
    const train=makeIntercity(kind),n=train.cars.length,root=new T.Group()
    let at=-train.lengths[0]/2
    for(const i of [0,1,n-1]){
      train.cars[i].position.z=at+train.lengths[i]/2
      at+=train.lengths[i]
      root.add(train.cars[i])
    }
    root.add(floor(kit,at))
    release=()=>{train.dispose();release=()=>{}}
    root.updateMatrixWorld(true)
    return root
  }}
}

const full:Light[]=['day','tunnel','night']
export const cases:Case[]=[
  consist('k3',{route:'K3',light:full}),
  consist('k3-run',{route:'K3',cctv:true,pick:['cab','desk','monitor','doors','saloon'],
    steps:[{left:.8,speed:42,notch:5},{left:1,right:.3,speed:20,notch:-6},{left:0,right:0,speed:0,notch:-8,headlight:false,foglight:true}]}),
  consist('k3-cctv',{route:'K3',cctv:true,light:['day','tunnel'],pick:['cab','monitor']}),
  consist('k1-cctv',{route:'K1',vehicle:'312025',cctv:true,light:['day','tunnel'],pick:['cab','monitor']}),
  consist('k5',{route:'K5',light:full}),
  consist('k9',{route:'K9',light:full}),
  consist('k3-fog',{route:'K3',state:{left:0,right:.7,headlight:false,foglight:true,notch:-7,speed:0},light:['night'],pick:['front','rear','desk','cab']}),
  ...['312025','311047','5111','312014'].map(v=>consist('k1-'+v,{route:'K1',vehicle:v,light:['day','tunnel'],pick:[...common,'desk']})),
  ...[...Object.keys(routes),'KeX'].filter(r=>!['K1','K3','K5','K9'].includes(r))
    .filter((r,i,a)=>a.findIndex(q=>JSON.stringify(getTrainSpec(q))===JSON.stringify(getTrainSpec(r)))===i)
    .map(r=>consist(id(r),{route:r,light:['day','tunnel'],pick:common})),
  ...(['ktx','sancheon','eum','cheongryong','mugunghwa','itx'] as const).map(express)
]
