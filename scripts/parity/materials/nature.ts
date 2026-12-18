// Trees, distant hills, open water, clouds and precipitation. The textured
// ground tile needs its real 4 km cell and is covered by draws.mjs instead.
import * as T from 'three'
import {Course} from '../../../src/course.ts'
import {departure} from '../../../src/seoul/network.ts'
import {FarLand} from '../../../src/scene/far-land.ts'
import {Batch,random} from '../../../src/scene/geometry.ts'
import {Rivers} from '../../../src/scene/rivers.ts'
import {loadSeoulTrees,tree} from '../../../src/scene/seoul-facades.ts'
import {WeatherEffects} from '../../../src/scene/weather.ts'
import type {Surfaces} from '../../../src/scene/materials.ts'
import type {Case} from './page.ts'

let line:Promise<Course>|undefined
const course=()=>line??=fetch('./data/seoul.json').then(r=>r.json()).then(data=>{
  const {plan,tracks}=departure(data as never,'K3',0,1)
  return new Course(plan.line,plan.dir,tracks)
})
function ground(kit:Surfaces,z:number){
  const slab=new T.InstancedMesh(new T.BoxGeometry(60,.2,60).translate(0,-.1,z),kit.material('base'),1)
  slab.setMatrixAt(0,new T.Matrix4());slab.setColorAt(0,new T.Color(0x66705a));slab.receiveShadow=true
  return slab
}
type Parts<V extends string>=Record<V,T.Mesh<T.BufferGeometry,T.ShaderMaterial>>

/** Clouds and falling drops around a still observer by the track. */
function sky(id:string,kind:'cloudy'|'rain'|'snow'|'fog'):Case{
  const colour={cloudy:0xc3cfd8,rain:0xa9b6c1,snow:0xd8dfe3,fog:0xc6cacc}[kind]
  return {id,light:['day'],shots:[{id:'ahead',eye:[0,2.4,4],at:[0,4,-18],fov:58},{id:'up',eye:[3,5,0],at:[-6,14,-9],fov:70}],
    async build(kit){
      const {sky,field}=new WeatherEffects(new T.Scene(),kit) as unknown as Parts<'sky'|'field'>
      const root=new T.Group(),u=sky.material.uniforms,f=field.material.uniforms
      sky.visible=true
      u.horizon.value.setHex(colour);u.seconds.value=37
      u.cover.value=kind==='cloudy'?.89:1;u.textureStrength.value=kind==='fog'?.16:kind==='cloudy'?1:.65
      root.add(sky,ground(kit,-20))
      if(kind==='rain'||kind==='snow'){
        const snow=kind==='snow'
        field.visible=true
        ;(field.geometry as T.InstancedBufferGeometry).instanceCount=snow?14500:18000
        f.dropColor.value.setHex(snow?0xecf4ff:0xa6bdcf).multiplyScalar(1.4)
        f.snow.value=snow?1:0;f.speed.value=14;f.roofY.value=3.9
        f.track.value.set(0,0,0,-1);f.opening.value.set(-40,40);f.platform.value.set(12,30,6)
        f.halfCoach.value.set(10.28,1.714);f.carCount.value=2
        f.coaches.value[0].set(4,-9,0,-1);f.coaches.value[1].set(4,-29,0,-1)
        root.add(field)
      }
      return root
    }}
}

export const cases:Case[]=[{
  id:'canopy',light:['day','night'],
  shots:[{id:'near',eye:[3,2.2,9],at:[0,2.8,-2],fov:50},{id:'far',eye:[40,16,90],at:[0,3,-8],fov:24}],
  async build(kit:Surfaces){
    await loadSeoulTrees(kit)
    const b=new Batch(await course(),kit,'Trees'),rng=random(4127),root=new T.Group()
    for(let i=0;i<46;i++)tree(b,(rng()-.5)*30,0,-rng()*26,2+rng()*8,rng,undefined,i%3===0)
    b.finish()
    root.add(b.group,ground(kit,-10))
    return root
  }
},{
  id:'far-land',light:['day','night'],
  shots:[{id:'ridge',eye:[0,160,900],at:[0,120,-4000],fov:40,far:12000}],
  build(){
    const far=new FarLand(new T.Scene(),{} as never,{} as never,{},{},new Map()) as unknown as {material:T.Material,lights:{value:number}}
    const g=new T.PlaneGeometry(24000,16000,96,64).rotateX(-Math.PI/2).translate(0,0,-7000)
    const p=g.attributes.position,colours=new Float32Array(p.count*3),rng=random(911)
    for(let i=0;i<p.count;i++){
      const x=p.getX(i),z=p.getZ(i)
      p.setY(i,90+170*Math.sin(x*.0011+z*.0004)+120*Math.sin(z*.0017-x*.0006))
      colours.set(rng()<.3?[.115,.11,.09]:[.02+.03*rng(),.045+.03*rng(),.016],i*3)
    }
    g.setAttribute('color',new T.BufferAttribute(colours,3));g.computeVertexNormals()
    const mesh=new T.Mesh(g,far.material)
    mesh.userData.lights=far.lights
    return mesh
  },
  prepare({light,root}){root.userData.lights.value=light==='night'?.012:0}
},{
  id:'water',light:['day','night'],
  shots:[{id:'low',eye:[0,3,0],at:[30,0,-60],fov:55},{id:'high',eye:[0,60,0],at:[120,0,-300],fov:45,far:4000}],
  async build(kit){
    const {material}=new Rivers(await course(),kit,new T.Scene()) as unknown as {material:T.ShaderMaterial}
    material.uniforms.phase.value=41
    return new T.Mesh(new T.PlaneGeometry(3600,3600).rotateX(-Math.PI/2),material)
  },
  prepare({light,root}){((root as T.Mesh).material as T.ShaderMaterial).uniforms.tint.value.set(light==='day'?0xe0efff:0x223043)}
},sky('cloudy','cloudy'),sky('fog-sky','fog'),sky('rain','rain'),sky('snow','snow')]
