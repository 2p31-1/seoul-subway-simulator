import {Mesh,MeshBasicMaterial,PerspectiveCamera,PlaneGeometry,Vector3,WebGLRenderTarget,type Group,type Scene,type WebGLRenderer} from 'three'

/** Short-range saloon feed. The monitor is on the lead-car transform.
 * The second camera looks aft from just inside the passenger bulkhead. */
export class SaloonMonitor {
  private target=new WebGLRenderTarget(256,160)
  private camera=new PerspectiveCamera(70,1.6,.06,18)
  private display=new Mesh(new PlaneGeometry(.399,.249),new MeshBasicMaterial({map:this.target.texture,toneMapped:false}))
  private last=-Infinity
  constructor(lead:Group,eye:Vector3,floor:number,length:number){
    this.camera.position.set(.67,floor+2.046,-length/2+2.385)
    this.camera.rotation.set(-.25,Math.PI+.22,0,'YXZ')
    this.display.position.set(eye.x+.844,floor+.932,-length/2+.797)
    this.display.rotation.set(-.195,-.482,0,'YXZ')
    lead.add(this.camera,this.display)
  }
  update(renderer:WebGLRenderer,scene:Scene,now:number,low:boolean){
    if(now-this.last<(low?850:245))return
    this.last=now
    const previous=renderer.getRenderTarget(),auto=renderer.shadowMap.autoUpdate
    this.display.visible=false
    try{
      renderer.shadowMap.autoUpdate=false
      renderer.setRenderTarget(this.target)
      renderer.clear()
      renderer.render(scene,this.camera)
    }finally{
      renderer.setRenderTarget(previous)
      renderer.shadowMap.autoUpdate=auto
      this.display.visible=true
    }
  }
  dispose(){
    this.camera.removeFromParent()
    this.display.removeFromParent()
    this.target.dispose()
    this.display.geometry.dispose()
    this.display.material.dispose()
  }
}
