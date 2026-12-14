import * as T from 'three'
import {unzip} from '../city.ts'
import type {Course} from '../course.ts'
import type {Clearance} from './clearance.ts'
import type {Surfaces} from './materials.ts'
import type {SeoulLand} from './seoul-land.ts'
import {Batch} from './geometry.ts'

// See scripts/seoul/powerlines.py. Only type 0 poles are inferred from roads.
type Support=[x:number,z:number,heading:number,kind:number,height:number,circuits:number]
type Span=[a:number,b:number]
type Cell={supports:number[],spans:Span[]}
type Data={nodes:Support[],grids:Map<number,Cell>[]}
const key=(i:number,j:number)=>i*8192+j
let loading:Promise<Data>|undefined
async function read():Promise<Data>{
  const [nodes,spans]:[Support[],Span[]]=JSON.parse(new TextDecoder().decode(await unzip('/data/seoul-power.bin')))
  const grids=[new Map<number,Cell>(),new Map<number,Cell>()]
  const cell=(x:number,z:number,kind:number)=>{
    const grid=grids[kind>=2?1:0],k=key(Math.floor(x/250),Math.floor(z/250))
    let block=grid.get(k)
    if(!block){block={supports:[],spans:[]};grid.set(k,block)}
    return block
  }
  nodes.forEach(([x,z,,kind],i)=>cell(x,z,kind).supports.push(i))
  for(const pair of spans){
    const [x,z,,kind]=nodes[pair[0]],[u,v,,other]=nodes[pair[1]]
    cell((x+u)/2,(z+v)/2,Math.max(kind,other)).spans.push(pair)
  }
  return {nodes,grids}
}

const steel=0x777975,edge=0x858880,concrete=0xaaa69b,cap=0xb6bab9,insulator=0x655745
const tapered=new T.CylinderGeometry(.112,.198,1,9)
const cylinder=new T.CylinderGeometry(1,1,1,10)
const matrix=new T.Matrix4()
const circle=(b:Batch,point:T.Vector3,r:number,height:number,color:number,shape=cylinder)=>{
  matrix.makeScale(r,height,r).setPosition(point)
  b.add(shape,'base',matrix,color)
}
type Point=(q:number,h:number,s?:number)=>T.Vector3
function local(p:Support,land:SeoulLand):Point{
  const [x,z,heading,,height]=p
  const y=land.ground(x,z),dx=Math.cos(heading*.001),dz=Math.sin(heading*.001)
  return (q,h,s=0)=>new T.Vector3(x+dx*s-dz*q,y+h*height*.1,z+dz*s+dx*q)
}

// Crossarm profile and bracing reference
// https://www.thebell.co.kr/front/newsview.asp?code=0401&key=202509170918408480107778
// https://www.youtube.com/watch?v=7Wf_mAEagv8&t=408s
function levels(p:Support){
  const four=p[5]>=4
  return four?[.49,.577,.664,.751,.838,.925]:[.566,.728,.89]
}
function width(p:Support,j:number){
  return p[4]*.1*(j%2?.171:.147)
}
function lattice(batch:Batch,p:Support,at:Point){
  const h=p[4]*.1,sides=[-1,1]
  const rod=(a:T.Vector3,b:T.Vector3,r:number,c=steel)=>batch.rod('base',a,b,r*.5,c,r)
  const r=(y:number)=>h*(.025+.089*Math.max(0,1-y/.65))
  const corner=(u:number,v:number,y:number)=>at(r(y)*u,y,r(y)*v)
  const bands=[0,.145,.28,.395,.49,.57,.65,.731,.814,.891,.954,1]
  for(let i=1;i<bands.length;i++){
    const y=bands[i-1],z=bands[i]
    for(const s of sides)for(const t of sides){
      const a=corner(s,t,y),b=corner(s,t,z)
      rod(a,b,.176,edge)
      if(i===1)circle(batch,a,.56,2.8,concrete)
      // Each corner owns the two diagonal members that rise toward
      // its neighbours. Top ties are shared by the adjacent panels.
      for(const [u,v] of [[s,-t],[-s,t]]){
        rod(a,corner(u,v,z),.085)
        if(s+t>u+v)rod(b,corner(u,v,z),.102)
      }
    }
  }
  for(const [j,y] of levels(p).entries())for(const s of sides){
    const q=s*width(p,j),d=p[5]>=4?.039:.062
    const tip=at(q,y)
    for(const t of sides){
      rod(corner(s,t,y),tip,.124,edge)
      rod(corner(s,t,y+d),tip,.101)
    }
    const mid=at((q+r(y)*s)*.5,y)
    rod(at(q*.77,y+d*.3),mid,.091)
    rod(mid,at(s*r(y),y+d),.078)
    const drop=h*d*.84
    circle(batch,at(q,y-d*.42),.118,drop,insulator)
    for(let i=0;i<4;i++)circle(batch,at(q,y-(i+.5)*d*.21),.159,.13,0x889d90)
  }
  for(const s of sides){
    rod(at(s*r(1),1),at(s*h*.079,1),.109)
    rod(at(s*r(.927),.927),at(s*h*.079,1),.098)
  }
}

// Tapered concrete poles, contrasting identification bands, neutral and
// telecom bundles and pole-mounted cans, from the street-side references
// https://kidd.co.kr/news/188159 and https://unsplash.com/photos/Vmm26ZxgQas
function distribution(batch:Batch,p:Support,at:Point){
  const h=p[4]*.1
  const rod=(a:T.Vector3,b:T.Vector3,w:number,color=steel)=>batch.rod('base',a,b,w*.5,color,w)
  const type=Math.abs(Math.round(p[0]*67+p[1]*123))
  circle(batch,at(0,.46),1,h*1.08,concrete,tapered)
  for(const [y,r] of [[.97,.14],[.78,.157],[.61,.166],[.51,.171]])circle(batch,at(0,y),r,.087,steel)
  if(type%3){
    circle(batch,at(0,.128),.191,.86,0x252727)
    for(const y of [.103,.128,.153])circle(batch,at(0,y),.194,.144,0xf3b523)
  }
  rod(at(-1.15,.96),at(1.15,.96),.109)
  for(const s of [-1,1]){
    rod(at(s*.86,.96),at(0,.885),.065)
    rod(at(0,.58),at(s*.38,.58),.068)
  }
  for(const q of [-1,-.25,1]){
    circle(batch,at(q,.975),.067,.32,insulator)
    circle(batch,at(q,.984),.086,.077,cap)
  }
  if(type%5===1){
    for(const s of [-1,1]){
      const q=.485*s
      circle(batch,at(q,.749),.277,.798,cap)
      for(const y of [.718,.752,.781])circle(batch,at(q,y),.295,.058,steel)
      circle(batch,at(q,.797),.056,.26,insulator)
      rod(at(0,.74),at(q,.74),.182)
      const loop=[at(q,.806),at(q*1.57,.813),at(q*1.86,.783),at(q*2,.704),at(q*1.32,.656),at(0,.647)]
      for(let j=1;j<loop.length;j++)rod(loop[j-1],loop[j],.029,0x292927)
    }
  }
}

export function powerSag(distance:number,high:boolean){
  return Math.min(high?12.5:1.25,distance*(high?.027:.016))
}
function cables(batch:Batch,a:Support,b:Support,start:Point,end:Point){
  const length=Math.hypot(a[0]-b[0],a[1]-b[1])
  const high=a[3]>=2&&b[3]>=2
  const count=high?Math.max(6,Math.ceil(length/37)):4
  const sag=powerSag(length,high)
  const flip=Math.cos((a[2]-b[2])*.001)<0?-1:1
  const wire=(first:T.Vector3,last:T.Vector3,w:number,dip:number)=>{
    const current=new T.Vector3(),previous=first.clone()
    for(let i=1;i<=count;i++){
      const t=i/count
      current.lerpVectors(first,last,t)
      current.y-=4*t*(1-t)*sag*dip
      batch.rod('base',previous,current,w*.5,0x343637,w)
      previous.copy(current)
    }
  }
  if(!high){
    for(const q of [-1,-.25,1])wire(start(q,.992),end(q*flip,.992),.029,1)
    for(const s of [-1,1])wire(start(s*.32,.578),end(s*.32*flip,.578),s===1?.068:.041,s===1?1.23:.81)
    wire(start(0,.652),end(0,.652),.043,.87)
    return
  }
  for(const s of [-1,1]){
    const levelsA=levels(a),levelsB=levels(b)
    for(let j=0;j<Math.min(levelsA.length,levelsB.length);j++){
      const p=start(s*width(a,j),levelsA[j]-(a[5]>=4?.039:.062)*.84)
      const q=end(s*flip*width(b,j),levelsB[j]-(b[5]>=4?.039:.062)*.84)
      wire(p,q,.071,1)
    }
    wire(start(s*a[4]*.0079,1),end(s*flip*b[4]*.0079,1),.047,.77)
  }
}

export class PowerLines{
  private scene:T.Scene
  private c:Course
  private kit:Surfaces
  private land:SeoulLand
  private clearance:Clearance
  private data?:Data
  private last=''
  private tiles=new Map<number,Batch>()
  constructor(scene:T.Scene,c:Course,kit:Surfaces,land:SeoulLand,clearance:Clearance){
    this.scene=scene;this.c=c;this.kit=kit;this.land=land;this.clearance=clearance
  }
  async load(){this.data=await (loading??=read())}
  private valid(p:Support){
    const [x,z,,kind,h]=p
    if(kind<2&&this.land.water(x,z))return false
    const width=kind<2?3.2:h*.023
    return this.clearance.floor(x,z,width,width,0)===-Infinity&&!this.land.onTrack(x,z,width,width,0)
  }
  private build(nodes:Support[],block:Cell,high:boolean){
    const b=new Batch(this.c,this.kit,high?'Transmission towers':'Street distribution lines')
    for(const i of block.supports){
      const p=nodes[i]
      if(!this.valid(p))continue
      const at=local(p,this.land)
      if(high)lattice(b,p,at)
      else distribution(b,p,at)
    }
    for(const [i,j] of block.spans){
      const a=nodes[i],d=nodes[j]
      if(!this.valid(a)||!this.valid(d))continue
      const dx=d[0]-a[0],dz=d[1]-a[1]
      if(!high&&this.clearance.floor(a[0]+dx*.5,a[1]+dz*.5,3.1,Math.hypot(dx,dz),-Math.atan2(dx,dz))!==-Infinity)continue
      cables(b,a,d,local(a,this.land),local(d,this.land))
    }
    this.scene.add(b.finish().group)
    b.group.traverse(o=>{o.castShadow=false;o.receiveShadow=false})
    return b
  }
  update(x:number,z:number,active:boolean){
    if(!this.data)return
    const u=Math.floor(x/250),v=Math.floor(z/250),token=key(u,v)+String(active)
    if(this.last===token)return
    this.last=token
    for(const b of this.tiles.values())b.group.visible=active
    if(!active)return
    const keep=new Set<number>()
    for(const [index,grid] of this.data.grids.entries()){
      const radius=index?6:1
      for(let i=u-radius;i<=u+radius;i++)for(let j=v-radius;j<=v+radius;j++){
        const k=key(i,j),tile=grid.get(k)
        if(!tile)continue
        const id=k*2+index
        keep.add(id)
        if(!this.tiles.has(id))this.tiles.set(id,this.build(this.data.nodes,tile,index===1))
      }
    }
    for(const [id,b] of this.tiles)if(!keep.has(id)){b.dispose();this.tiles.delete(id)}
  }
  dispose(){
    for(const b of this.tiles.values())b.dispose()
    this.tiles.clear()
  }
}
