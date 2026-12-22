// The cameras of RailWorld without its scene. The methods and the camera
// equations are the web class's own; only the objects they would draw are
// replaced by plain transforms. Used while the native scenery is displayed.
import {Object3D,PerspectiveCamera,Vector2,Vector3} from 'three'
import {RailWorld as WebWorld} from '../../../../src/scene/world.ts'
import {Flight} from '../../../../src/scene/flight.ts'
import {Solids} from '../../../../src/scene/solids.ts'
import {Dispatch} from '../../../../src/seoul/dispatch.ts'
import {cabPosition} from '../../../../src/train/cab.ts'
import {native,report} from './page.js'

const web=WebWorld.prototype
export class CameraWorld extends Object{
  constructor(canvas,sim,net,mode){
    super()
    const f=sim.course.line.train
    const ground=native.ground?(x,z)=>native.ground(x,z):()=>NaN
    Object.assign(this,{canvas,sim,net,mode,course:sim.course,
      camera:new PerspectiveCamera(65,16/9,.035,13000),
      signal:new AbortController(),onDrag(){},
      gaze:new Vector2(),gazeTarget:new Vector2(),
      car:0,sitting:false,aimSide:1,rot:{x:0,y:0},desk:false,fov:0,eyeDistance:0,
      point:new Vector3(),focus:new Vector3(),offset:0,seat:0,contacts:[],
      // Track pressed into the ground by a derailment. No track is drawn here.
      gaps:[],stale:[],track:new Map(),
      // A crash is worked out as on the web, but its parts are not drawn.
      scene:{add(){}},kit:{has:()=>true,material(){},set(){},keep:x=>x},
      city:{ground},
      flight:new Flight(sim.course,{ground,open:()=>false,solids:new Solids(),ready:()=>true,stamp:()=>0,shells:()=>[]}),
      train:{length:f.length,width:f.width,height:f.height,floor:f.floor,doors:f.doors,
        cars:Array.from({length:f.count},()=>new Object3D()),
        cab:cabPosition(f),passenger:new Vector3(-.038,f.floor+1.48,f.doors.at(-1)+.055),
        update(){},setPower(){},setInteriorCar(){},refreshLanguage(){}}
    })
    this.contacts=this.train.cars.map(()=>new Object3D())
    web.attach.call(this)
    this.resize()
  }
  async open(){
    if(/^K[2-8]/.test(this.course.line.code)){
      this.dispatch=new Dispatch(this.sim,this.net)
      await this.dispatch.load(this.sim).catch(report)
    }
    this.loaded=true
    this.switchTo(this.mode)
    this.render()
  }
  resize(){
    this.camera.aspect=innerWidth/innerHeight
    this.camera.updateProjectionMatrix()
  }
  render(){
    if(!this.loaded)return
    if(this.flying)this.flight.update(this.mode,this.sim.position)
    this.locate()
  }
  updateSettings(){this.resize()}
  refreshLanguage(){}
  // Other trains exist only in the scene.
  checkContact(){}
  dispose(){this.loaded=false;this.signal.abort()}
}
// Inherit everything else, including the private helpers and accessors.
for(const name of Object.getOwnPropertyNames(web))if(!Object.hasOwn(CameraWorld.prototype,name)){
  Object.defineProperty(CameraWorld.prototype,name,Object.getOwnPropertyDescriptor(web,name))
}
