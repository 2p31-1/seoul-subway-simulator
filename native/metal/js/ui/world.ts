import type {Simulation} from '../../../../src/simulation.ts'
import type {CameraType} from '../../../../src/game.ts'
import {host} from './host.ts'

const flying=new Set<CameraType>(['drone','free','glide'])

/** The scene seen from the page. The native renderer owns the cameras, so
 * this class keeps only what the HUD prints and forwards every request. */
export class RailWorld {
  mode:CameraType
  car=0
  sitting=false
  glide={speed:26,height:60,boost:1,boosting:false}
  onDrag=()=>{}
  listenerCar=0
  audibility=1
  traffic=undefined
  private sim:Simulation
  constructor(_canvas:HTMLCanvasElement,sim:Simulation,_net:unknown,mode:CameraType){
    this.sim=sim;this.mode=mode
  }
  async open(){host.camera('view',this.mode)}
  get flying(){return flying.has(this.mode)}
  get audioMode(){return this.flying?'exterior':this.mode}
  switchTo(mode:CameraType){
    this.mode=mode;this.sitting=false
    host.camera('view',mode)
  }
  passengerChoice(car:number,sitting:boolean){
    this.car=Math.min(this.sim.course.line.train.count-1,Math.max(0,car))
    this.sitting=sitting
    host.camera('seat',this.car,sitting?1:0)
  }
  focusDispatch(){host.camera('dispatch')}
  reset(){host.camera('reset')}
  zoom(step:number){host.camera('zoom',step)}
  turnHead(x:number,y:number){host.camera('turn',x,y)}
  moveCab(step:number){host.camera('seat-slide',step)}
  walk(x:number,z:number){host.camera('walk',x,z)}
  followMouse(x:number,y:number){host.camera('follow',x,y)}
  releaseMouse(){host.camera('release')}
  trackMouse(){}
  moveFlight(dt:number,held:(key:string)=>boolean){
    const keys=['forward','back','left','right','up','down','fast'].filter(held)
    if(keys.length)host.camera('fly',dt,keys.join(' '))
  }
  updateSettings(){host.settings()}
  crash(){}
  restore(){}
  render(){}
  resize(){}
  checkContact(){}
  refreshLanguage(){}
  dispose(){}
}
