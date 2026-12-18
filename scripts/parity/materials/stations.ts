// Station and passenger cases for the material comparison. Every case uses
// the shipped Surfaces, Station and commuter models, moved to the origin:
// +x is right of the track, y is above the rail head, -z is the running direction.
import * as T from 'three'
import db from '../../../public/data/seoul.json'
import {Course} from '../../../src/course.ts'
import {Simulation} from '../../../src/simulation.ts'
import {departure,seoulNetwork} from '../../../src/seoul/network.ts'
import {commuter} from '../../../src/scene/passengers.ts'
import {Station} from '../../../src/scene/station.ts'
import {stopDisplay,stopGuideState} from '../../../src/scene/stop-guide.ts'
import {canvasMap,type Surfaces} from '../../../src/scene/materials.ts'
import type {Case} from './page.ts'

type Vec=[number,number,number]
const box=new T.BoxGeometry(),tube=new T.CylinderGeometry(.5,.5,1,10,1),pillar=new T.CylinderGeometry(.5,.5,1,28,1),plane=new T.PlaneGeometry()
type Part={shape?:T.BufferGeometry,at:Vec,size:Vec,turn?:Vec,color?:number}
function instanced(kit:Surfaces,key:string,parts:Part[]){
  const group=new T.Group(),byShape=new Map<T.BufferGeometry,Part[]>()
  for(const p of parts){
    const shape=p.shape??box
    byShape.set(shape,[...byShape.get(shape)??[],p])
  }
  const dummy=new T.Object3D(),material=kit.material(key)
  for(const [shape,list] of byShape){
    const mesh=new T.InstancedMesh(shape,material,list.length)
    mesh.receiveShadow=material instanceof T.MeshStandardMaterial
    mesh.castShadow=mesh.receiveShadow&&!material.transparent
    for(const [i,p] of list.entries()){
      dummy.position.set(...p.at);dummy.scale.set(...p.size);dummy.rotation.set(...p.turn??[0,0,0]);dummy.updateMatrix()
      mesh.setMatrixAt(i,dummy.matrix);mesh.setColorAt(i,new T.Color(p.color??0xffffff))
    }
    mesh.computeBoundingSphere();group.add(mesh)
  }
  return group
}
/** A wall and floor with metre UVs and vertex light above and below 1. */
function swept(kit:Surfaces,key:string,x:number,tile:number){
  const g=new T.BufferGeometry(),p:number[]=[],uv:number[]=[],c:number[]=[],index:number[]=[]
  // Depth, height and vertex light from the top of the wall to the floor edge.
  const order=[[0,2.4,1],[0,1.2,1.25],[0,0,.8],[1.6,0,.5]]
  let length=0
  for(const [j,[out,y,light]] of order.entries()){
    if(j)length+=Math.hypot(out-order[j-1][0],y-order[j-1][1])
    for(const w of [0,1.5]){
      p.push(x+w,y,out);uv.push(length/tile,w/tile);c.push(light,light*.97,light*.9)
    }
    if(j){const i=j*2;index.push(i-2,i,i-1,i-1,i,i+1)}
  }
  g.setAttribute('position',new T.Float32BufferAttribute(p,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
  g.setAttribute('color',new T.Float32BufferAttribute(c,3))
  g.setIndex(index);g.computeVertexNormals()
  const mesh=new T.Mesh(g,kit.material(key,true))
  mesh.receiveShadow=true
  return mesh
}
const moulded=['base','steel','rubber','paint','chrome','column']
const light=['day','tunnel','night'] as const

let network:ReturnType<typeof seoulNetwork>|undefined
/** One shipped station with its platform track at the origin. */
function station(kit:Surfaces,route:string,name:string,options:{dir?:1|-1,open?:number,guide?:number}={}){
  const {dir=1,open=0,guide=3}=options
  network??=seoulNetwork(db as never)
  const {plan,tracks}=departure(db as never,route,0,dir)
  const course=new Course(plan.line,dir,tracks),st=course.stations.find(s=>s.stop.name===name)!
  const scene=new T.Scene(),model=new Station(course,kit,st,network,scene)
  model.update(open,10,st.d-guide)
  const sim=new Simulation(course,plan,'drive')
  sim.environmentStart=Date.parse('2026-03-20T12:00:00+09:00')
  model.labels.updateBoard?.(sim)
  const f=course.frame(st.d),root=new T.Group(),turn=new T.Group()
  turn.rotation.y=-f.yaw
  const shift=new T.Group();shift.position.set(-f.x,-f.y,-f.z)
  shift.add(...scene.children);turn.add(shift);root.add(turn)
  return root
}
/** Platform views. side is the platform, seen from the track's right. */
const platform=(side:1|-1,edge=1.65):Case['shots']=>[
  {id:'along',eye:[side*(edge+1.3),2.75,31],at:[side*(edge+1.2),2.3,0],fov:62},
  {id:'doors',eye:[side*(edge+1.5),2.7,6],at:[side*edge,2.1,0],fov:60},
  {id:'track',eye:[0,2.6,42],at:[side*.6,2.2,0],fov:62}
]
const stop=(id:string,route:string,name:string,side:1|-1,options:Parameters<typeof station>[3]={},shots=platform(side)):Case=>
  ({id,build:kit=>station(kit,route,name,options),shots,light:['tunnel']})
const outside=(c:Case):Case=>({...c,light:['day','night']})

export const cases:Case[]=[
  {id:'moulded',light:[...light],build(kit){
    const root=new T.Group()
    for(const [row,key] of moulded.entries()){
      const z=-row*1.5
      root.add(instanced(kit,key,[
        {at:[-2.4,.5,z],size:[.6,1,.6],color:0xe3e6e7},
        {at:[-1.5,.8,z],size:[.09,1.6,.09],color:0xc4c8c8},
        {at:[-.8,.31,z],size:[.95,.62,.2],turn:[0,.5,0],color:0x2f65b0},
        {at:[.3,.05,z],size:[1.1,.1,.9],color:0xaaa49c},
        {shape:tube,at:[1.15,.7,z],size:[.11,1.4,.11],color:0xdddddd},
        {shape:pillar,at:[1.75,.75,z],size:[.6,1.5,.6],color:0xf3f3ec},
        {at:[2.6,.6,z],size:[.4,.4,.8],turn:[.5,.4,.8],color:0x963d2b}
      ]))
    }
    root.add(new T.Mesh(new T.PlaneGeometry(9,12).rotateX(-Math.PI/2).translate(0,-.001,-4),kit.material('cement')))
    return root
  },shots:[
    {id:'front',eye:[0,2.4,4.2],at:[0,.5,-2.5],fov:60},
    {id:'back',eye:[2.4,3.4,-11],at:[0,.4,-4],fov:52},
    {id:'close',eye:[-1.2,1.05,1.1],at:[-1.2,.5,0],fov:40},
    {id:'graze',eye:[-3.6,.35,.9],at:[1.5,.3,-2],fov:45}
  ]},
  {id:'swept',light:[...light],build(kit){
    const root=new T.Group()
    for(const [i,key] of [...moulded,'granite','tile','porcelain','cement','bed','liner','grime','bumps','ribs'].entries())
      root.add(swept(kit,key,(i%8)*1.6-6.4,{granite:2.12,tile:1.27,bumps:.304,ribs:.29}[key]??1).translateZ(i<8?0:4))
    return root
  },shots:[
    {id:'front',eye:[0,5,10.6],at:[0,.9,1.5],fov:60},
    {id:'left',eye:[-5.6,1.5,2.6],at:[-4.8,.8,0],fov:62},
    {id:'right',eye:[4.6,1.4,2.5],at:[4,.8,0],fov:62},
    {id:'floor',eye:[0,1.3,6.6],at:[-2,0,4.4],fov:55}
  ]},
  // Values above 1, the two blending modes and draw order without depth writes.
  {id:'lamps',light:['day','tunnel'],build(kit){
    const root=new T.Group()
    for(const [i,key] of ['light','dim','gloom','red','lamp','strip','ad0','ad3'].entries())
      root.add(instanced(kit,key,[{shape:key.startsWith('ad')?plane:box,at:[(i-3.5)*.9,1.5,0],size:[.7,.7,.2],color:i%2?0xffffff:0xa9bdc9}]))
    root.add(instanced(kit,'granite',[{shape:plane,at:[0,0,1],size:[9,5,1],turn:[-Math.PI/2,0,0]}]))
    root.add(instanced(kit,'shadow',[-2,0,2].map((x):Part=>({shape:plane,at:[x,.024,1],size:[2,1.7,1],turn:[-Math.PI/2,0,0]}))))
    root.add(instanced(kit,'reflection',[-1,1.4].map((x):Part=>({shape:plane,at:[x,.03,1],size:[1.2,4,1],turn:[-Math.PI/2,0,0],color:0xe2ebff}))))
    root.add(instanced(kit,'glass',[
      {at:[-1.4,1.2,.7],size:[2.4,1.7,.03],color:0xabc9c6},
      {at:[-.6,1,1.2],size:[1.4,1.7,.03],turn:[0,.4,0],color:0x8ebed6},
      {shape:plane,at:[1.7,1.1,.9],size:[2,1.6,1],turn:[0,-.5,0],color:0xffffff}
    ]))
    return root
  },shots:[
    {id:'front',eye:[0,1.7,5.2],at:[0,.9,0],fov:62},
    {id:'side',eye:[4.4,1.3,3],at:[-.6,.7,.4],fov:55},
    {id:'behind',eye:[-2,1.6,-2.6],at:[0,.8,1],fov:60}
  ]},
  // Cutout and opaque signs, both faces, and the canvases that change while running.
  {id:'signs',light:['day'],build(kit){
    const root=new T.Group()
    for(const [i,cut] of [false,true].entries()){
      const key='case-sign-'+i
      kit.sign(key,canvasMap(640,200,(p,w,h)=>{
        if(!cut){p.fillStyle='#f4f6f0';p.fillRect(0,0,w,h)}
        p.fillStyle='#1b3f8b';p.beginPath();p.roundRect(16,16,150,168,40);p.fill()
        p.fillStyle=cut?'#d8232a':'#181a1c';p.textAlign='left';p.textBaseline='middle'
        p.font='700 88px "Apple SD Gothic Neo",sans-serif';p.fillText('동작 920',190,104,430)
      }),.97)
      const m=kit.material(key);m.side=T.FrontSide;if(cut)m.alphaTest=.48
      root.add(instanced(kit,key,[
        {shape:plane,at:[-.8,1.6-i*.6,0],size:[1.5,.47,1]},
        {shape:plane,at:[.8,1.6-i*.6,0],size:[1.5,.47,1],turn:[0,.9,0]},
        {shape:plane,at:[2.3,1.6-i*.6,0],size:[1.5,.47,1],turn:[0,Math.PI,0]}
      ]))
    }
    kit.sign('case-guide',canvasMap(320,248,(p,w,h)=>stopDisplay(p,w,h,stopGuideState(.2,0,10,true))),1)
    root.add(instanced(kit,'case-guide',[{shape:plane,at:[-1.1,.45,.2],size:[.545,.421,1]}]))
    root.add(instanced(kit,'steel',[{at:[-1.2,1.2,-.3],size:[3.8,2.4,.1],color:0x8d979b}]))
    return root
  },shots:[
    {id:'front',eye:[0,1.2,3.4],at:[0,1.1,0],fov:55},
    {id:'close',eye:[-.9,1.25,.9],at:[-.8,1.2,0],fov:55},
    {id:'far',eye:[7,1.6,16],at:[0,1.2,0],fov:20},
    {id:'behind',eye:[1.6,1.3,-2.4],at:[1.2,1.2,0],fov:60}
  ]},
  // Eight walkers in step, mid-stride and half seated; ten seated riders.
  {id:'people',light:[...light],build(){
    const root=new T.Group(),material=new T.MeshStandardMaterial({vertexColors:true,roughness:.88})
    const turn=new T.Quaternion(),up=new T.Vector3(0,1,0)
    for(let id=0;id<10;id++){
      const chair=commuter(id,true)
      const seated=new T.InstancedMesh(chair,material,1)
      seated.setMatrixAt(0,new T.Matrix4().compose(new T.Vector3((id-4.5)*.7,0,-2),turn.setFromAxisAngle(up,.3*(id%3-1)),new T.Vector3(.98,1,1)))
      seated.receiveShadow=true;seated.computeBoundingSphere();root.add(seated)
      if(id>=8)continue
      const mesh=new T.InstancedMesh(commuter(id,false,chair),material,64)
      mesh.morphTargetInfluences=[0,0,0,0];mesh.setMorphAt(0,mesh);mesh.count=0;mesh.receiveShadow=true
      for(const [k,[stride,lift,sit]] of [[0,0,0],[1,-.7,0],[-.8,.9,0],[0,0,.5]].entries()){
        mesh.morphTargetInfluences=[stride,Math.max(0,-lift),Math.max(0,lift),sit]
        mesh.setMorphAt(mesh.count,mesh)
        mesh.setMatrixAt(mesh.count++,new T.Matrix4().compose(new T.Vector3((id-3.5)*.85,0,k*1.5),
          turn.setFromAxisAngle(up,id*.8+k),new T.Vector3(.98,.93+id*.015,1)))
      }
      mesh.instanceMatrix.needsUpdate=true;mesh.morphTexture!.needsUpdate=true;mesh.computeBoundingSphere()
      root.add(mesh)
    }
    const floor=new T.Mesh(new T.PlaneGeometry(10,10).rotateX(-Math.PI/2),new T.MeshStandardMaterial({color:0x8d8d8a,roughness:.8}))
    floor.receiveShadow=true;root.add(floor)
    return root
  },shots:[
    {id:'front',eye:[0,2.1,8],at:[0,.8,1],fov:52},
    {id:'face',eye:[-1.2,1.6,6],at:[-1.2,1.35,4.5],fov:45},
    {id:'stride',eye:[-5,1,2.6],at:[0,.7,1.6],fov:45},
    {id:'seated',eye:[.9,1.5,-.5],at:[0,.6,-2.2],fov:75}
  ]},
  stop('gangnam','K2','강남',1),
  stop('sicheong-open','K2','시청',-1,{open:1},platform(-1,1.91)),
  stop('yeouido-k9','K9','여의도',1,{open:.5}),
  stop('dongjak-express','K9X','동작',1),
  stop('gimpo-airport','K9','김포공항',1),
  stop('gayang','K9','가양',-1),
  stop('yeouido-k5','K5','여의도',1),
  stop('airport-t1','Ke','인천공항1터미널',1),
  stop('suseo','KoS','수서',1),
  stop('ui','Kl','북한산우이',1,{},[
    {id:'along',eye:[2.7,2.5,17],at:[2.6,2.1,0],fov:62},
    {id:'doors',eye:[4.4,2.5,4],at:[1.4,1.9,-.5],fov:60}
  ]),
  outside(stop('oksu','K3','옥수',1)),
  outside(stop('sindorim','K1','신도림',1)),
  outside(stop('seongsu','K2','성수',1)),
  outside(stop('namwirye','K8','남위례',1)),
  outside(stop('deokjeong','K1','덕정',-1))
]
