// Browser half of materials.mjs. Each case is a small scene made of the
// shipped web materials. The real WebGLRenderer draws it into linear
// half-float targets, and the scene host's packer writes the same scene as
// a .scn bundle for the Metal renderer. The film pass is left out.
import * as T from 'three'
import {Surfaces} from '../../../src/scene/materials.ts'
import {HostRenderer} from '../../../native/metal/js/host/renderer.js'

export type Point=[number,number,number]
export type Light='day'|'tunnel'|'night'
export type Shot={id:string,eye:Point,at:Point,fov?:number,far?:number}
export type Stage={light:Light,root:T.Object3D,scene:T.Scene,kit:Surfaces}
export type Case={
  id:string
  /** Keep the object near the origin. */
  build(kit:Surfaces):T.Object3D|Promise<T.Object3D>
  shots:Shot[]
  /** Lighting rigs to draw. The default is daylight only. */
  light?:Light[]
  /** Runs before each rig is drawn. Change uniforms, fog or lights here. */
  prepare?(stage:Stage):void
  /** Extra passes into the case's own targets, such as the cab's CCTV. They
   * are drawn after the first shot, which also fills the shadow maps. */
  passes?(renderer:T.WebGLRenderer,stage:Stage):void
  /** Later moments of the same scene. Each is saved as a partial bundle that
   * the Metal renderer applies on top of the one before. */
  steps?:((stage:Stage)=>void)[]
}

export const size={width:720,height:480}
// A Blob stays out of the developer tools protocol, which fails on bundles
// of several hundred megabytes.
const post=async(name:string,body:BlobPart)=>{
  const r=await fetch('/put?'+encodeURIComponent(name),{method:'POST',body:new Blob([body])})
  if(!r.ok)throw Error('저장 실패 '+name)
}

/** The lights of world.ts, with the values it settles on in each setting. */
function rig(scene:T.Scene,light:Light,shot:Shot){
  const at=new T.Vector3(...shot.at),eye=new T.Vector3(...shot.eye)
  const ahead=at.clone().sub(eye).setY(0).normalize(),day=light==='day',tunnel=light==='tunnel'
  const ambient=new T.HemisphereLight(0xe1edff,0x887568,tunnel?.091:day?1.71:.21)
  const direct=new T.DirectionalLight(tunnel?0xf2f8ff:day?0xfff2d8:0x8ea6c8,tunnel?.05:day?2.3:.2)
  const radius=tunnel?16:38,scale=tunnel?1:2.7
  direct.castShadow=true
  direct.shadow.mapSize.set(2048,2048)
  Object.assign(direct.shadow.camera,{top:radius,bottom:-radius,left:-radius,right:radius,near:1,far:tunnel?64:166})
  direct.shadow.camera.updateProjectionMatrix()
  direct.shadow.bias=tunnel?-.00027:-.00009;direct.shadow.normalBias=.014;direct.shadow.radius=tunnel?4.2:2.4
  direct.position.set(at.x-12*scale,at.y+22*scale,at.z-12*scale)
  direct.target.position.copy(at)
  const lamp=new T.SpotLight(0xfff4dd,tunnel?132:day?8:124,147,.38,.64,1.23)
  lamp.castShadow=true
  lamp.shadow.mapSize.set(1024,1024)
  lamp.shadow.bias=-.00026;lamp.shadow.normalBias=.021;lamp.shadow.radius=2.1
  lamp.position.copy(eye).addScaledVector(ahead,-3).y+=.8
  lamp.target.position.copy(at)
  const fill=new T.SpotLight(0xe5ebff,tunnel?63:day?4:51,78,.72,.86,1.48)
  fill.position.copy(eye).addScaledVector(ahead,-2).y-=.3
  fill.target.position.copy(at)
  const dots=[0,1,2,3].map(i=>{
    const dot=new T.PointLight(0xbbd5ff,tunnel?3.1:0,12,1.75)
    dot.position.copy(at).addScaledVector(ahead,(i-1)*7.5)
    dot.position.x+=i%2?1.94:-1.94;dot.position.y+=2.55
    return dot
  })
  const bounce=new T.PointLight(0xd4edff,.92,9,1.96)
  bounce.position.copy(eye).y+=1.2
  const lights=new T.Group()
  lights.add(ambient,direct,direct.target,lamp,lamp.target,fill,fill.target,bounce,...dots)
  scene.add(lights)
  scene.fog=new T.FogExp2(tunnel?0x070c12:day?0xb9cbd6:0x0c1420,tunnel?.0175:day?.00104:.00104)
  scene.background=new T.Color(tunnel?0x070c12:day?0xb9cbd6:0x0c1420)
  scene.environmentIntensity=tunnel?.065:day?.405:.1
  return lights
}

/** Some materials start loading their photographs only when first used. */
function settled(){
  return new Promise<void>((done,fail)=>{
    const id=setInterval(()=>{if(!pending.size){clearInterval(id);clearTimeout(limit);done()}},20)
    const limit=setTimeout(()=>{clearInterval(id);fail(Error('로딩이 끝나지 않음 '+[...pending]))},30000)
  })
}
const pending=new Map<string,number>()
{
  const manager=T.DefaultLoadingManager,start=manager.itemStart.bind(manager),end=manager.itemEnd.bind(manager)
  manager.itemStart=url=>{pending.set(url,(pending.get(url)??0)+1);start(url)}
  manager.itemEnd=url=>{const n=(pending.get(url)??1)-1;if(n)pending.set(url,n);else pending.delete(url);end(url)}
}

/** Give the packer the pixels of canvases drawn before it looked at them. */
function readable(root:T.Object3D){
  const seen=new Set<unknown>()
  const visit=(v:unknown)=>{
    if(!(v instanceof T.Texture)||seen.has(v))return
    seen.add(v)
    const canvas=v.source.data as HTMLCanvasElement&{recorder?:unknown}
    if(canvas instanceof HTMLCanvasElement)canvas.recorder={real:canvas.getContext('2d'),ops:[],cleared:true}
  }
  root.traverse(o=>{
    for(const m of [(o as T.Mesh).material].flat())if(m){
      for(const v of Object.values(m))visit(v)
      for(const u of Object.values((m as T.ShaderMaterial).uniforms??{}))visit(u?.value)
    }
  })
}

/** Sends the calls a pass makes to the real renderer and to the packer. */
function tee(renderer:T.WebGLRenderer,host:HostRenderer){
  const real=renderer.shadowMap,copy=host.shadowMap
  return {
    getRenderTarget:()=>renderer.getRenderTarget(),
    setRenderTarget(t:T.WebGLRenderTarget|null){renderer.setRenderTarget(t);host.setRenderTarget(t)},
    clear(){renderer.clear();host.clear()},
    render(scene:T.Scene,camera:T.Camera){renderer.render(scene,camera);host.render(scene,camera)},
    shadowMap:{get autoUpdate(){return real.autoUpdate},set autoUpdate(v:boolean){real.autoUpdate=copy.autoUpdate=v}}
  } as unknown as T.WebGLRenderer
}

function upright(renderer:T.WebGLRenderer,target:T.WebGLRenderTarget){
  const {width,height}=size,raw=new Uint16Array(width*height*4),rows=new Uint16Array(raw.length),stride=width*4
  renderer.readRenderTargetPixels(target,0,0,width,height,raw)
  for(let y=0;y<height;y++)rows.set(raw.subarray((height-1-y)*stride,(height-y)*stride),y*stride)
  return rows.buffer
}

export async function run(lanes:Record<string,Case[]>,terms:string[]){
  await document.fonts.ready
  const kit=new Surfaces()
  await kit.load(()=>{})
  const renderer=new T.WebGLRenderer({antialias:false,alpha:false,stencil:false})
  renderer.shadowMap.enabled=true;renderer.shadowMap.type=T.PCFShadowMap
  renderer.toneMapping=T.NoToneMapping
  const filter=new T.PMREMGenerator(renderer)
  const maps={sky:kit.sky,stationEnv:kit.stationEnv}
  const env={sky:filter.fromEquirectangular(maps.sky),stationEnv:filter.fromEquirectangular(maps.stationEnv)}
  const file={sky:'kloofendal_38d_partly_cloudy_puresky',stationEnv:'dresden_station_night'}
  const done=[],failed:string[]=[]
  for(const [lane,cases] of Object.entries(lanes))for(const c of cases){
    if(terms.length&&!terms.some(t=>t===lane||lane+'/'+c.id===t||t.endsWith('*')&&(lane+'/'+c.id).startsWith(t.slice(0,-1))))continue
    try{
      const root=await c.build(kit)
      await settled()
      for(const light of c.light??['day']){
        const scene=new T.Scene(),base=[lane,c.id,light].join('-')
        scene.add(root)
        const lights=rig(scene,light,c.shots[0]),source=light==='day'?'sky':'stationEnv'
        scene.environment=env[source].texture
        c.prepare?.({light,root,scene,kit})
        readable(root)
        const host=new HostRenderer(),packer=host.packer
        host.setSize(size.width,size.height)
        const [w,h]=[maps[source].image.width,maps[source].image.height]
        packer.probeOf.set(env[source].texture,{kind:'equirect',map:{source:{data:{path:'materials/'+file[source]+'.hdr',width:w,height:h}}}})
        for(let step=0;step<=(c.steps?.length??0);step++){
          const name=base+(step?'-'+step:'')
          if(step)c.steps![step-1]({light,root,scene,kit})
          // Disposing a target before take() would put it on the removal list.
          const shots=[],used:T.WebGLRenderTarget[]=[]
          for(const shot of c.shots){
            const camera=new T.PerspectiveCamera(shot.fov??45,size.width/size.height,.1,shot.far??2000)
            camera.position.set(...shot.eye);camera.lookAt(...shot.at)
            const target=new T.WebGLRenderTarget(size.width,size.height,{type:T.HalfFloatType})
            target.texture.name=shot.id
            renderer.setRenderTarget(target)
            renderer.render(scene,camera)
            await post(name+'.'+shots.length+'.web.f16',upright(renderer,target))
            host.setRenderTarget(target)
            host.render(scene,camera)
            shots.push({id:shot.id,target:target.texture.id})
            used.push(target)
            // Passes into 8-bit targets are not counted among the saved shots.
            if(shots.length===1)c.passes?.(tee(renderer,host),{light,root,scene,kit})
          }
          packer.frame={exposure:1,daylight:light==='tunnel'?0:1,high:true,size:[size.width,size.height],mode:'free',light:light==='tunnel'?'night':light,
            weather:'clear',quality:'high',elapsed:0,clock:0}
          await post(name+'.scn',packer.take())
          for(const target of used)target.dispose()
          done.push({name,lane,id:c.id,light,shots})
        }
        scene.remove(lights,root)
        lights.traverse(o=>{if(o instanceof T.Light)o.dispose()})
      }
    }catch(e){failed.push(lane+'/'+c.id+': '+((e as Error)?.stack??e))}
  }
  const gl=renderer.getContext(),info=gl.getExtension('WEBGL_debug_renderer_info')
  return {done,failed,size,gpu:info?gl.getParameter(info.UNMASKED_RENDERER_WEBGL):''}
}
