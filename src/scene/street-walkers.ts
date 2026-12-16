import * as T from 'three'
import {random,type Batch} from './geometry.ts'
import type {Surfaces} from './materials.ts'
import type {SeoulLand} from './seoul-land.ts'

type Side={
  at:(t:number,q:number,y:number)=>T.Vector3
  footpath?:boolean,edge:number,sign:number,side:number,from:number,to:number,width:number,yaw:number
  lampAt:number,crossingAt:number,blocked:(d:number,r:number)=>boolean
  clear:(p:T.Vector3,gap:number)=>boolean
}
type Walker={
  a:T.Vector3,b:T.Vector3,yaw:number,length:number,phase:number,speed:number,rank:number
  height:number,coat:number,pants:number,hair:number,skin:number,bag:number,style:number
}
type Population={
  tiles:Map<T.Group,Walker[]>
  mesh?:T.InstancedMesh
}
const populations=new WeakMap<Surfaces,Population>()
const coats=[0x232d3b,0x434752,0xc3a586,0xe8dfd1,0x6f887d,0x698ca9,0xb8604e,0x232834,0x34363c,
  0x803e50,0xd5a450,0x365f62,0xa49bb1,0xefece5]
const pants=[0x253344,0x25354e,0x181d29,0x607592,0x544944,0x3c3a3b,0xaca08b,0x47544b]
const bags=[0x25252c,0x764934,0x354859,0x817450]
const skins=[0xe6b38f,0xd39976,0xf0c4a8,0xc68b68]
const hair=[0x211c1a,0x311e18,0x1c1b1e,0x49403e,0x241e1d]
const maxWalkers=96

// KST clock seconds, with a steady seed per sidewalk. Off-peak traffic
// is a subset of the same people so an hour change does not reset gait.
export function walkingDensity(clock:number){
  const h=((clock/3600)%24+24)%24
  const rush=Math.max(0,1-Math.abs(h-8.25)/1.8,1-Math.abs(h-18.25)/2.1)
  const active=Math.max(0,Math.min(1,(h-5)/2,(24-h)/2))
  return .08+active*.5+rush*.42
}

// Only the paved part of a sidewalk is eligible. Split at poles, bus
// shelters, corner landings, rail approaches and neighbouring roads.
export function streetWalkers(batch:Batch,land:SeoulLand,row:number[],s:Side){
  const {at,edge,sign,side,from,to,width,yaw,lampAt,crossingAt}=s
  if(row[5]||row[8]||side<1.6||to-from<9||!batch.course.line.code.startsWith('K'))return
  const rng=random(Math.round(row[0]*3917+row[1]*16753+row[2]*617+sign*84673))
  // A wide or named commercial street attracts more foot traffic.
  const central=Math.hypot(row[0],row[1]-4400)<14800
  const activity=s.footpath?.87:Math.min(.99,.15+(central?.28:0)+(width>=10?.29:0)+(row[22]?.13:0))
  if(rng()>activity)return
  // Keep the 0.85 m tree pits and the tactile strip at 1.61 m free.
  const offset=s.footpath?(rng()-.5)*.4:edge+sign*(side>2?2.02+rng()*.13:.9)
  const range:T.Vector3[]=[]
  const flush=()=>{
    if(range.length>=5){
      const a=range[0],b=range[range.length-1]
      const length=Math.hypot(a.x-b.x,a.z-b.z)
      if(length>=5&&Math.abs(a.y-b.y)<length*.1){
        let pop=populations.get(batch.kit)
        if(!pop){pop={tiles:new Map()};populations.set(batch.kit,pop)}
        let list=pop.tiles.get(batch.group)
        if(!list){
          list=[]
          pop.tiles.set(batch.group,list)
          const owner=pop
          batch.group.addEventListener('removed',()=>owner.tiles.delete(batch.group))
        }
        const pick=(colors:number[])=>colors[Math.floor(rng()*colors.length)]
        list.push({a,b,length,yaw,phase:rng()*2,speed:1.04+rng()*.48,rank:rng(),
          height:.91+.16*rng(),coat:pick(coats),pants:pick(pants),skin:pick(skins),hair:pick(hair),
          // Split the existing style roll into independent choices without
          // advancing the sidewalk seed for subsequent walkers.
          bag:pick(bags),style:Math.floor(rng()*128)})
      }
    }
    range.length=0
  }
  for(let t=from+1.65;t<to-1.5;t+=1.3){
    if(Math.abs(t-lampAt)<1.5||Math.abs(t-crossingAt)<3.12||s.blocked(t,1.32)){
      flush();continue
    }
    const p=at(t,offset,s.footpath?.115:.149)
    if(!s.clear(p,.51)||land.water(p.x,p.z)||land.ground(p.x,p.z)>p.y+.015)flush()
    else range.push(p)
  }
  flush()
}

export function disposeStreetWalkers(kit:Surfaces){
  const pool=populations.get(kit)
  if(!pool)return
  if(pool.mesh){
    pool.mesh.removeFromParent()
    pool.mesh.geometry.dispose()
    pool.mesh.dispose()
  }
  pool.tiles.clear()
  populations.delete(kit)
}

const body=new T.Object3D(),piece=new T.Object3D(),world=new T.Matrix4(),tint=new T.Color()
function draw(mesh:T.InstancedMesh,w:Walker,time:number,eye:T.Vector3){
  const walk=w.length/w.speed,turn=.64,half=walk+turn
  const t=(time+w.phase*half)%(half*2),back=t>=half,part=t%half
  const progress=Math.min(1,part/walk),dir=back?-1:1
  const f=back?1-progress:progress
  const turning=Math.max(0,(part-walk)/turn)
  const step=Math.PI*progress*Math.round(w.length/.61)
  const pace=Math.min(1,progress*walk*4,(1-progress)*walk*4)
  const swing=Math.sin(step)*pace,weight=Math.cos(step)*pace
  body.position.lerpVectors(w.a,w.b,f)
  const far=body.position.distanceToSquared(eye)>65**2
  body.rotation.set(0,w.yaw+(back?Math.PI:0)+Math.PI*turning,0)
  body.scale.setScalar(w.height)
  body.updateMatrix()
  const add=(x:number,y:number,z:number,a:number,b:number,c:number,color:number,pitch=0)=>{
    piece.position.set(x,y,z);piece.scale.set(a,b,c)
    piece.rotation.set(pitch,0,0)
    piece.updateMatrix()
    world.multiplyMatrices(body.matrix,piece.matrix)
    mesh.setMatrixAt(mesh.count,world)
    mesh.setColorAt(mesh.count++,tint.setHex(color))
  }
  const lift=.023*weight*weight
  const hip=.879+lift
  const head=w.style&7,outerwear=(w.style>>3)&3,backpack=w.style&32
  const puffer=outerwear===1
  add(0,hip+.245,.014,puffer?.525:.467,.732,puffer?.381:.309,w.coat,.048)
  // Long coats cover the hips; reuse that slot to stay within 20 instances.
  if(!far&&outerwear!==0)add(0,hip-.018,0,.405,.223,.293,w.pants)
  add(0,hip+.655,.032,.199,.236,.202,w.skin)
  if(head===0){
    add(0,hip+.738,.014,.242,.164,.249,w.coat)
    if(!far)add(0,hip+.711,.134,.208,.031,.155,w.coat,.08)
  }else{
    add(0,hip+.723,.006,.218,.162,.232,w.hair)
    if(!far&&head<=2)add(0,hip+.582,-.069,.237,.286,.111,w.hair)
  }
  if(!far&&backpack)add(0,hip+.263,puffer?-.19:-.154,.336,.439,.175,w.bag)
  if(outerwear===0)add(0,hip-.071,0,.459,.448,.346,w.coat)
  for(const s of [-1,1]){
    const side=s*.106,stride=s*swing
    // At railway viewing distances keep the silhouette and gait, and
    // spend the extra knee, shoe, wrist and bag instances only up close.
    if(far){
      add(side,hip-.392,.151*stride,.181,.917,.172,w.pants,-.38*stride)
      add(s*.21,hip+.204,-.087*stride,.147,.596,.15,w.coat,.33*stride)
      continue
    }
    const raised=Math.max(0,-s*weight)
    const thigh=.39*stride+.27*raised,shin=thigh-.57*raised-.045
    const knee=.407*Math.sin(thigh),ky=hip-.407*Math.cos(thigh)
    const foot=knee+.405*Math.sin(shin)
    const toe=.055+raised*.095+foot*dir*(w.b.y-w.a.y)/w.length
    add(side,(hip+ky)*.5,knee*.5,.184,.503,.191,w.pants,-thigh)
    add(side,(ky+toe)*.5,(foot+knee)*.5,.143,Math.hypot(foot-knee,ky-toe)+.087,.158,w.pants,-Math.atan2(foot-knee,ky-toe))
    add(side,toe,foot+.056,.147,.117,.254,w.style&64?0xe3dfd4:0x292628)
    if(backpack)add(s*.152,hip+.34,puffer?.147:.126,.046,.395,.065,w.bag,.15)
    const arm=-.36*stride-.13,elbow=.287*Math.sin(arm)
    const wrist=elbow+.254*Math.sin(arm+.51)
    const sy=hip+.441,ey=sy-.287*Math.cos(arm),wy=ey-.254*Math.cos(arm+.51)
    add(.215*s,(sy+ey)*.5,elbow*.5,.144,.367,.161,w.coat,-arm)
    add(.232*s,(ey+wy)*.5,(elbow+wrist)*.5,.117,.313,.122,w.coat,-arm-.51)
    add(.231*s,wy-.018,wrist,.094,.138,.101,w.skin)
  }
}

export function updateStreetWalkers(kit:Surfaces,scene:T.Scene,eye:T.Vector3,elapsed:number,clock:number,enabled:boolean,low:boolean){
  const pop=populations.get(kit)
  if(!pop)return
  if(!enabled){
    if(pop.mesh)pop.mesh.visible=false
    return
  }
  const limit=low?28:maxWalkers,radius=low?89:166
  const density=walkingDensity(clock)
  const nearby:Walker[]=[]
  for(const [group,list] of pop.tiles){
    if(!group.visible||!group.parent)continue
    for(const w of list){
      if(w.rank>density||w.a.distanceToSquared(eye)>(radius+w.length)**2)continue
      nearby.push(w)
    }
  }
  if(!nearby.length){
    if(pop.mesh)pop.mesh.visible=false
    return
  }
  if(!pop.mesh){
    const geo=new T.SphereGeometry(.5,7,5)
    const mesh=pop.mesh=new T.InstancedMesh(geo,kit.material('base'),maxWalkers*20)
    mesh.name='Seoul sidewalk walkers'
    mesh.frustumCulled=false
    mesh.receiveShadow=true
    mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
    scene.add(mesh)
  }
  if(nearby.length>limit)nearby.sort((a,b)=>a.a.distanceToSquared(eye)-b.a.distanceToSquared(eye))
  const mesh=pop.mesh
  mesh.visible=true
  mesh.count=0
  for(let i=0;i<Math.min(limit,nearby.length);i++)draw(mesh,nearby[i],elapsed,eye)
  mesh.instanceMatrix.needsUpdate=true
  mesh.instanceColor!.needsUpdate=true
}
