// Track, tunnel and bridge materials. The long pieces come from the shipped
// track builder at real places, moved to the origin.
import * as T from 'three'
import {Course} from '../../../src/course.ts'
import {departure} from '../../../src/seoul/network.ts'
import {Batch} from '../../../src/scene/geometry.ts'
import {bufferSite} from '../../../src/scene/buffer-stop.ts'
import {span,supportAt} from '../../../src/scene/catenary.ts'
import {trackSection} from '../../../src/scene/way.ts'
import type {Surfaces} from '../../../src/scene/materials.ts'
import {WeatherEffects} from '../../../src/scene/weather.ts'
import type {Case,Light,Point,Shot,Stage} from './page.ts'

let data:Promise<never>|undefined
const courses=new Map<string,Course>()
async function course(route:string){
  let c=courses.get(route)
  if(!c){
    const {plan,tracks}=departure(await (data??=fetch('./data/seoul.json').then(r=>r.json())) as never,route,0,1)
    courses.set(route,c=new Course(plan.line,plan.dir,tracks))
  }
  return c
}
/** One or more 60 m cells of real track. The origin is the railhead at
 * `offset` metres past the station (or the returned distance), and the line runs towards -Z. */
function section(id:string,route:string,station:string,offset:number|((c:Course)=>number),shots:Shot[],light:Light[]=['day'],reach=60):Case{
  return {id,shots,light,async build(kit){
    const c=await course(route),st=c.stations.find(s=>s.stop.name===station)
    if(!st)throw Error('역 없음 '+route+' '+station)
    const d=typeof offset==='number'?st.d+offset:offset(c),p=c.frame(d),root=new T.Group(),place=new T.Group()
    for(let a=d-12;a<d+reach-1;a+=60)place.add(trackSection(c,kit,a,Math.min(a+60,d+reach)).group)
    place.position.set(-p.x,-p.y,-p.z)
    root.add(place)
    root.rotation.y=-p.yaw
    root.updateMatrixWorld(true)
    return root
  }}
}
/** The same at its true map coordinates, tens of kilometres from the origin.
 * Rounding in the light matrices only shows up there. */
function inPlace(...args:Parameters<typeof section>):Case{
  const c=section(...args),local=c.shots.map(s=>({...s})),build=c.build
  return {...c,async build(kit){
    const root=await build(kit),track=root.children[0]
    const turn=root.rotation.y
    root.rotation.y=0
    const shift=track.position.clone().negate()
    track.position.set(0,0,0);root.updateMatrixWorld(true)
    const place=(v:Point)=>new T.Vector3(...v).applyAxisAngle(new T.Vector3(0,1,0),-turn).add(shift).toArray() as Point
    local.forEach((s,i)=>Object.assign(c.shots[i],{eye:place(s.eye),at:place(s.at)}))
    return root
  }}
}
const cab:Shot={id:'cab',eye:[0,2.4,4],at:[.4,.2,-18],fov:58}
const close:Shot={id:'close',eye:[1.6,1.1,2.2],at:[.2,-.15,-.6],fov:42}
const low:Shot={id:'low',eye:[-2.1,.5,3],at:[.6,-.1,-5],fov:50}
const wall=(side:number):Shot=>({id:side<0?'left':'right',eye:[side*.4,1.9,2],at:[side*3.6,1.3,-3],fov:52})
const beside=(x:number,y=6):Shot=>({id:'beside',eye:[x,y,14],at:[0,-1,-14],fov:55})

/** A single unit of one material, lit from the side. */
function piece(id:string,build:(b:Batch)=>void,shots:Shot[],light:Light[]=['day','tunnel','night']):Case{
  return {id,shots,light,async build(kit:Surfaces){
    const c=await course('K3'),b=new Batch(c,kit,id),root=new T.Group()
    build(b);b.finish()
    const p=c.frame(1200)
    b.group.position.set(-p.x,-p.y,-p.z)
    root.add(b.group);root.rotation.y=-p.yaw
    root.updateMatrixWorld(true)
    return root
  }}
}
/** 40 m before the line first goes underground after the open bridge. */
function portal(c:Course){
  const near=c.stations.find(s=>s.stop.name==='자양')!.d
  return c.track.zones.find(([d,under])=>under===1&&d>near)![0]-40
}
/** A mast with its number plate, on the single track north of Yeoncheon. */
function mast(c:Course){
  const st=c.stations.find(s=>s.stop.name==='연천')!
  return supportAt(Math.round((st.d+2880)/span))
}
const eye:Point=[4.2,2.6,5.4]
export const cases:Case[]=[
  piece('pier',b=>{
    b.box('column',1200,0,1,2.4,9,2,0xbdb6aa)
    b.pole('column',1204,3,1,.9,9,0xbdb6aa)
  },[{id:'near',eye,at:[0,1.6,0]},{id:'foot',eye:[2.6,-1.4,3.4],at:[0,-2.6,0]},{id:'far',eye:[26,8,34],at:[1,1,0],fov:24}]),
  piece('steel',b=>['base','steel','rubber','paint','chrome','sleeper'].forEach((key,i)=>
    b.box(key,1200,(i-2.5)*1.1,.5,.8,.8,.8,0xb8b4aa)),[{id:'row',eye:[1.5,2.6,5.6],at:[0,.4,0]},{id:'near',eye:[-1.2,1.3,2],at:[-1.6,.5,0]}]),
  section('ballast','K3','옥수',-200,[cab,close,low],['day','night']),
  section('slab','K5','광화문',320,[cab,close,low],['tunnel']),
  section('shield','K9','석촌',233,[cab,low],['tunnel']),
  section('gyeongin','K1','동암',-400,[cab,beside(16,9)],['day'],90),
  section('viaduct','K2','뚝섬',220,[cab,beside(19,-3)],['day','night'],90),
  section('dongho','K3','옥수',417,[cab,beside(24,9)],['day'],90),
  section('cheongdam','K7','자양',440,[cab,beside(22,2)],['day'],90),
  section('rural','K1','연천',2800,[cab,close],['day']),
  section('cast-wall','K1','연천',1393,[cab,wall(-1),wall(1)],['day','night']),
  section('absorber','Kf','갈매',588,[cab,wall(1)],['day','night']),
  section('glass-wall','K1','전곡',906,[cab,wall(1)],['day']),
  section('tyre','Kj','발곡',200,[cab,close],['day']),
  section('side-rail','Kn','서원',-200,[cab,close],['tunnel']),
  section('linear-motor','Kk','둔전',300,[cab,close],['day']),
  section('buffer','Kd','인천',c=>bufferSite(c)!.face-20,[cab,{id:'end',eye:[-1.5,2,-11],at:[0,.8,-20],fov:50}],['tunnel']),
  section('portal','K7','청담',portal,[cab],['day'],90),
  section('turnout','K2','성수',400,[cab,low],['day'],90),
  section('mast','K1','연천',mast,[{id:'foot',eye:[-.9,.6,4.5],at:[-1.84,-.2,0],fov:30},
    {id:'plate',eye:[-1.5,2.5,2.4],at:[-1.84,2.2,0],fov:26},{id:'track',eye:[0,2.4,21.8],at:[-1.84,.6,0],fov:22}],['day','night']),
  inPlace('mast-in-place','K1','연천',mast,[{id:'foot',eye:[-.9,.6,4.5],at:[-1.84,-.2,0],fov:30},
    {id:'track',eye:[0,2.4,21.8],at:[-1.84,.6,0],fov:22}],['night']),
  // Last: the weather patch stays on the shared track materials.
  {...section('rain','K3','옥수',-200,[cab,close],['day']),prepare:weather(1,0)},
  {...section('snow','K3','옥수',-200,[cab,close],['day']),prepare:weather(0,1)}
]
let effects:WeatherEffects|undefined
/** Wet or snow-covered track in the open, without falling drops. */
function weather(wet:number,snow:number){
  return ({kit}:Stage)=>{
    effects??=new WeatherEffects(new T.Scene(),kit)
    const w=effects as unknown as {surface(m:T.Material,weight:number):void,groundCover:{value:T.Vector2},
      field:T.Mesh<T.BufferGeometry,T.ShaderMaterial>}
    w.surface(kit.material('track-ballast',true),.81)
    w.surface(kit.material('sleeper'),.66)
    w.groundCover.value.set(wet,snow)
    const u=w.field.material.uniforms
    u.track.value.set(0,0,0,-1);u.platform.value.set(900,901,1)
    for(const k of ['deck','carriageway'])u[k].value.set(900,901,0,1)
  }
}
