// WebGLRenderer와 PMREMGenerator 대역. 그리기 호출을 Packer에 기록한다.
import * as T from 'three'
import {Packer} from './pack.js'
export class HostRenderer{
  constructor(){
    this.packer=new Packer(this)
    this.coordinateSystem=T.WebGLCoordinateSystem
    this.xr={enabled:false,isPresenting:false}
    this.info={autoReset:true,reset(){},render:{calls:0,triangles:0,frame:0},memory:{},programs:[]}
    this.shadowMap={enabled:true,autoUpdate:true,needsUpdate:false,type:T.PCFShadowMap}
    this.capabilities={maxSamples:4,maxTextureSize:16384,isWebGL2:true,getMaxAnisotropy:()=>16}
    this.extensions={has:()=>true,get:()=>({})}
    this.domElement={width:0,height:0,style:{}}
    this.toneMapping=T.NoToneMapping;this.outputColorSpace=T.SRGBColorSpace
    this.autoClear=true;this.size=[0,0];this.target=null;this.face=0;this.level=0
  }
  setSize(w,h){this.size=[w,h];this.domElement.width=w;this.domElement.height=h}
  getSize(v){return v.set(...this.size)} getDrawingBufferSize(v){return v.set(...this.size)}
  setPixelRatio(){} getPixelRatio(){return 1}
  setRenderTarget(target,face=0,level=0){this.target=target;this.face=face;this.level=level}
  getRenderTarget(){return this.target} getActiveCubeFace(){return this.face} getActiveMipmapLevel(){return this.level}
  getContext(){return {getExtension:()=>null,getParameter:()=>'' ,isContextLost:()=>false}}
  dispose(){this.packer.release();this.disposed?.()}
  initTexture(){} clear(){} clearDepth(){} forceContextLoss(){} setAnimationLoop(){}
  async compileAsync(){} compile(){}
  render(scene,camera){this.packer.pass(scene,camera)}
}
export class HostPMREM{
  // Packer는 resync에서 바뀌므로 쥐고 있지 않는다.
  constructor(renderer){this.renderer=renderer}
  get packer(){return this.renderer.packer}
  make(record){
    const texture=new T.Texture()
    texture.isPMREMTexture=true;texture.mipmaps=[]
    this.packer.probeOf.set(texture,record)
    return {texture,width:256,height:256,dispose:()=>this.packer.dropProbe(texture)}
  }
  fromEquirectangular(map){return this.make({kind:'equirect',map})}
  fromCubemap(map){return this.make({kind:'cube',map})}
  compileEquirectangularShader(){} compileCubemapShader(){} dispose(){}
}
