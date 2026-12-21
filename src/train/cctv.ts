import {fascia,mountPlane} from './metro-desk.ts'
import {Mesh,MeshBasicMaterial,PerspectiveCamera,PlaneGeometry,Vector3,WebGLRenderTarget,type Group,type Scene,type WebGLRenderer} from 'three'

/** Short-range saloon feed. The monitor is on the lead-car transform.
 * The second camera looks aft from just inside the passenger bulkhead. */
export class SaloonMonitor {
  private target=new WebGLRenderTarget(256,160)
  private camera=new PerspectiveCamera(70,1.6,.06,18)
  private display=new Mesh(new PlaneGeometry(.399,.249),new MeshBasicMaterial({map:this.target.texture,toneMapped:false}))
  private last=-Infinity
  private tile=0
  private grid=false
  private floor=0
  private length=0
  constructor(lead:Group,eye:Vector3,floor:number,length:number,grid=false){
    this.camera.position.set(.67,floor+2.046,-length/2+2.385)
    this.camera.rotation.set(-.25,Math.PI+.22,0,'YXZ')
    this.display.position.set(eye.x+.844,floor+.932,-length/2+.797)
    this.display.rotation.set(-.195,-.482,0,'YXZ')
    if(grid){
      this.grid=true;this.floor=floor;this.length=length
      this.display.position.set(0,0,0);this.display.rotation.set(0,0,0)
      mountPlane(this.display.geometry,fascia(eye.x,floor,-length/2,'cctv',.025),.368,.23)
      this.target.setSize(336,210)
      this.target.scissorTest=true
    }
    lead.add(this.camera,this.display)
  }
  update(renderer:WebGLRenderer,scene:Scene,now:number,low:boolean){
    if(now-this.last<(low?850:245))return
    this.last=now
    const previous=renderer.getRenderTarget(),auto=renderer.shadowMap.autoUpdate
    this.display.visible=false
    try{
      renderer.shadowMap.autoUpdate=false
      // Stagger the four live channels after the initial refresh. Scissored
      // writes preserve the other three images between updates.
      const updates=this.grid&&this.tile===0?4:1
      for(let j=0;j<updates;j++){
        if(this.grid){
          const index=this.tile++%4,s=index%2?1:-1,far=index>=2
          this.camera.position.set(s*.77,this.floor+2.036,(far?1:-1)*(this.length/2-2.62))
          this.camera.rotation.set(-.247,(far?0:Math.PI)+(far?1:-1)*s*.231,0,'YXZ')
          this.target.viewport.set(index%2*168+1,(far?105:0)+1,166,103)
          this.target.scissor.copy(this.target.viewport)
        }
        renderer.setRenderTarget(this.target)
        renderer.clear()
        renderer.render(scene,this.camera)
      }
    }finally{
      renderer.setRenderTarget(previous)
      renderer.shadowMap.autoUpdate=auto
      this.display.visible=true
    }
  }
  setPower(mains:number){this.display.material.color.setScalar(mains)}
  dispose(){
    this.camera.removeFromParent()
    this.display.removeFromParent()
    this.target.dispose()
    this.display.geometry.dispose()
    this.display.material.dispose()
  }
}
