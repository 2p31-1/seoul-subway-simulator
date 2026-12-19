import * as T from 'three'
import {Rivers,hanInView} from '../../../../src/scene/rivers.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {trip} from '../../fixture.mjs'
async function rivers(route){
  const {course,input}=await trip(route),scene=new T.Scene(),r=new Rivers(course,{},scene)
  // 교량은 다른 모듈이므로 만들지 않는다.
  r.events=[]
  await r.load()
  return {course,input,r}
}
const planes=route=>async()=>{
  const {course,input,r}=await rivers(route),at=[]
  for(let d=0;d<course.length;d+=700)at.push(d)
  const visible=at.map(d=>{r.update(d,0,'day');return r.meshes.map(m=>m.visible&&!!m.parent)})
  for(const m of r.meshes)m.updateMatrixWorld(true)
  return {input:{...input,at:Float64Array.from(at)},output:{planes:r.meshes.map(m=>({geometry:m.geometry,world:m.matrixWorld})),visible}}
}
const mirror=route=>async()=>{
  const {course,input,r}=await rivers(route),rng=random(11),views=[],output=[]
  const renderer={shadowMap:{autoUpdate:true},getRenderTarget:()=>null,setRenderTarget(){},render:(s,view)=>{renderer.view=view}}
  const water=course.track.water??[]
  for(let i=0;i<400;i++){
    // 절반은 교량 근처, 나머지는 노선 전체에서 본다.
    const span=water[Math.floor(rng()*water.length)]
    const d=i%2&&span?span[0]-400+rng()*(span[1]-span[0]+800):rng()*course.length
    const p=course.frame(d),camera=new T.PerspectiveCamera(30+rng()*70,.5+rng()*2,.1,12000)
    camera.position.set(p.x+rng()*40-20,p.y+rng()*30-3,p.z+rng()*40-20)
    camera.rotation.set((rng()-.6)*.8,rng()*6.28,(rng()-.5)*.2,'YXZ')
    r.mirroredAt=-1e9;renderer.view=undefined
    r.reflect(renderer,camera,d,'day')
    const view=renderer.view
    views.push({d,position:camera.position.clone(),quaternion:camera.quaternion.clone(),fov:camera.fov,aspect:camera.aspect})
    output.push({inView:hanInView(camera),strength:r.material.uniforms.reflection.value,
      mirror:view?{projection:view.projectionMatrix.clone(),combined:r.material.uniforms.mirrorVP.value.clone()}:null})
  }
  return {input:{...input,views},output}
}
export default Object.fromEntries(['K2','K7','Kc','Ke','Kf','K1'].flatMap(k=>[['planes '+k,planes(k)],['mirror '+k,mirror(k)]]))
