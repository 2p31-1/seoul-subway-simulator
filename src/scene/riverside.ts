import * as T from 'three'
import {unzip} from '../city.ts'
import type {Course} from '../course.ts'
import {Batch,random,tint} from './geometry.ts'
import type {Surfaces} from './materials.ts'
import {smoothstep} from '../lines.ts'
import type {Cover} from '../seoul/cover.ts'
import {ttukseomGround,ttukseomPark} from './ttukseom.ts'
import {oksuPath} from './oksu-bank.ts'
import {inIrisGarden} from './stations/iris-garden-map.ts'
import {gyeongan,gyeonganBed,gyeonganCover,gyeonganHalf} from './gyeongan.ts'

type XY=[number,number]
type Channel={banks:XY[][][],surface:XY[][][]}
type WaterMap={han:Channel,jangam:Channel,tidal:Channel}
type Segment={x:number,z:number,u:number,v:number}
const layer=(x:number,z:number)=>Math.floor(x/128)*65536+Math.floor(z/128)
export const hanLevel=5.7
// Approximate stage along Jungnangcheon, from Jangam to the Han at Seoul
// Forest. The DEM mostly samples the embankments. Follow its lowest cells in
// the channel and reach the pool of the Han at the confluence.
const stages:XY[]=[[-11776,22.427],[-10752,20.4],[-8448,16.2],[-5632,13.2],[-3000,12.4],[0,10.8],[900,7.4],[1400,hanLevel]]
export function streamLevel(z:number){
  if(z<=stages[0][0])return 29-(z+14304)*.0026
  for(let i=1;i<stages.length;i++){
    const [a,h]=stages[i-1],[b,y]=stages[i]
    if(z<b)return h+(y-h)*(z-a)/(b-a)
  }
  return hanLevel
}

function paintCell(tiles:Cover,out:Cover,shore:Cover,k:string,id:number,wet:boolean){
  if(tiles[k]===out[k])out[k]=tiles[k].slice()
  if(tiles[k]===shore[k])shore[k]=tiles[k].slice()
  out[k][id]=wet?1:0
  // A real water mesh covers the channel. Leave the shader background
  // as riverbank soil instead of a second blue surface.
  shore[k][id]=0
}

function clearLand(tiles:Cover,out:Cover,shore:Cover,
    rect:[number,number,number,number],type:number,inside:(x:number,z:number)=>boolean){
  const [west,north,east,south]=rect
  for(let z=north;z<=south;z+=16)for(let x=west;x<=east;x+=16){
    const u=Math.floor(x/4096),v=Math.floor(z/4096),k=u+','+v
    const id=(z-v*4096-8)*16+(x-u*4096-8)/16
    if(out[k]?.[id]===type&&inside(x,z))paintCell(tiles,out,shore,k,id,false)
  }
}

class Banks{
  readonly data:Channel
  private rows=new Map<number,Segment[]>()
  private scans=new Map<number,number[]>()
  private grid=new Map<number,Segment[]>()
  constructor(data:Channel){
    this.data=data
    for(const polygon of data.banks)for(const ring of polygon){
      let [x,z]=ring.at(-1)!
      for(const [u,v] of ring){
        const segment={x,z,u,v}
        const left=Math.floor(Math.min(x,u)/128),right=Math.floor(Math.max(x,u)/128)
        const top=Math.floor(Math.min(z,v)/128),bottom=Math.floor(Math.max(z,v)/128)
        for(let j=top;j<=bottom;j++){
          if(!this.rows.has(j))this.rows.set(j,[])
          this.rows.get(j)!.push(segment)
        }
        // A narrow neighbour search at the terrain vertices. A land point
        // outside these buckets does not need its bank distance measured.
        // The Ttukseom terrace extends up to 298 m from the water.
        const r=Math.max(x,u)>6650&&Math.min(x,u)<8800&&Math.max(z,v)>3300&&Math.min(z,v)<4660?3:1
        for(let i=left-r;i<=right+r;i++)for(let j=top-r;j<=bottom+r;j++){
          const id=i*65536+j
          if(!this.grid.has(id))this.grid.set(id,[])
          this.grid.get(id)!.push(segment)
        }
        x=u;z=v
      }
    }
  }
  private scan(b:number){
    const old=this.scans.get(b)
    if(old)return old
    const hits:number[]=[]
    for(const {x,z,u,v} of this.rows.get(Math.floor(b/128))??[]){
      if((z>b)!==(v>b))hits.push(x+(u-x)*(b-z)/(v-z))
    }
    hits.sort((a,b)=>a-b)
    this.scans.set(b,hits)
    return hits
  }
  // An even number of intersections puts a point back on dry land, also
  // inside islands and across separate arms of the river.
  wet(a:number,b:number){
    // Terrain and cover grids share rows. Avoid caching arbitrary positions.
    if(b%8===0){
      const hits=this.scan(b)
      for(let i=0;i<hits.length;i++)if(a<hits[i])return i%2===1
      return false
    }
    let inside=false
    for(const {x,z,u,v} of this.rows.get(Math.floor(b/128))??[]){
      if((z>b)!==(v>b)&&a<x+(u-x)*(b-z)/(v-z))inside=!inside
    }
    return inside
  }
  shore(a:number,b:number){
    let best=Infinity
    const park=a>=7000&&a<=8450&&b>=3620&&b<=4340
    for(const {x,z,u,v} of this.grid.get(layer(a,b))??[]){
      const dx=u-x,dz=v-z
      const t=Math.max(0,Math.min(1,((a-x)*dx+(b-z)*dz)/(dx*dx+dz*dz||1)))
      best=Math.min(best,(a-x-dx*t)**2+(b-z-dz*t)**2)
    }
    if(!park&&best>128*128)best=Infinity
    return (this.wet(a,b)?-1:1)*Math.sqrt(best)
  }
  paint(tiles:Cover,out:Cover,shore:Cover,margin:number,clearIslands=false){
    // Replace water-class omissions under bridges and keep the 16 m atlas
    // from tinting the dry shore blue. Never mutate another course's cover.
    for(const row of this.rows.keys())for(let z=row*128+8;z<(row+1)*128;z+=16){
      const hits=this.scan(z)
      for(let i=0;i<hits.length;i+=2){
        const a=hits[i]-margin,b=hits[i+1]+margin
        // The two tidal islands also contain inland WorldCover water
        // pixels that would otherwise leave isolated blue pools on dry land.
        const left=clearIslands&&i?hits[i-1]:a-24
        for(let x=Math.floor(left/16)*16+8;x<=b+24;x+=16){
          const u=Math.floor(x/4096),v=Math.floor(z/4096),k=u+','+v
          if(!tiles[k])continue
          const id=(z-v*4096-8)*16+(x-u*4096-8)/16
          const wet=x>=a&&x<b
          if(!wet&&(tiles[k][id]!==1||this.wet(x,z)))continue
          paintCell(tiles,out,shore,k,id,wet)
        }
      }
    }
  }
}

let han:Banks|undefined,jangam:Banks|undefined,tidal:Banks|undefined,hanLoading:Promise<void>|undefined
let covers=new WeakMap<Cover,Cover>()
const shoulders=new WeakMap<Cover,Cover>()
export function shoreCover(tiles:Cover){return shoulders.get(tiles)??tiles}
export function setHanWater(bytes:ArrayBuffer){
  const data:WaterMap=JSON.parse(new TextDecoder().decode(bytes))
  han=new Banks(data.han)
  jangam=new Banks(data.jangam)
  tidal=new Banks(data.tidal)
  covers=new WeakMap()
}
export function loadHanWater(){
  if(han)return Promise.resolve()
  return hanLoading??=unzip('./data/seoul-han-water.bin').then(setHanWater)
}
export function hanShore(x:number,z:number){return han?.shore(x,z)??Infinity}
export function hanWater(x:number,z:number){return han?.wet(x,z)??false}
export function tidalShore(x:number,z:number){
  if(x< -35700||x> -33450||z<1340||z>3100)return Infinity
  return tidal?.shore(x,z)??Infinity
}
// Only these two OSM islands have woodland confirmed below the normal
// 6 m canopy cutoff. Leave a buffer for the interpolated terrain edge.
function island(x:number,z:number){
  return x>=-35580&&x<=-34360&&z>=1890&&z<=2360
}
export function tidalGrove(x:number,z:number,radius:number){
  return !!tidal&&island(x,z)&&tidal.shore(x,z)>radius+8
}
// Camera floor includes the small under-bank apron of the surface mesh.
export function riverSurface(x:number,z:number){
  if(hanShore(x,z)<=14)return hanLevel
  if(jangam&&jangam.shore(x,z)<=13)return streamLevel(z)
  if(tidalShore(x,z)<0)return 0
  const stream=gyeongan(x,z)
  if(stream&&stream.away<gyeonganHalf+10)return stream.stage
  return -Infinity
}
const everline=new WeakMap<Cover,Cover>()
export function riverCover(c:Course,tiles:Cover):Cover{
  if(c.line.code==='Kk'){
    let out=everline.get(tiles)
    if(!out){
      const {wet,ground}=gyeonganCover(tiles,tiles)
      out=wet;shoulders.set(out,ground);everline.set(tiles,out)
    }
    return out
  }
  if(!han||!jangam)return tiles
  let out=covers.get(tiles)
  if(!out){
    out={...tiles}
    const shore={...tiles}
    han.paint(tiles,out,shore,0)
    jangam.paint(tiles,out,shore,14)
    tidal?.paint(tiles,out,shore,0,true)
    // WorldCover mistakes some riverside lawns for paddies. Prevent field
    // ridges across the steps and paths without disturbing the water mask.
    clearLand(tiles,out,shore,[7144,3640,8360,4266],3,ttukseomPark)
    clearLand(tiles,out,shore,[4104,1688,5144,2496],3,oksuPath)
    // The Iris Garden at Dobongsan is a park with its own walks and trees.
    for(const type of [2,3,4])clearLand(tiles,out,shore,[6056,-13848,6296,-13544],type,inIrisGarden)
    // The slanting north bank of Nodeulseom leaves isolated water pixels
    // beyond the 24 m scanline margin. Keep the mapped channel intact.
    clearLand(tiles,out,shore,[-2040,5208,-1368,5544],1,(x,z)=>!hanWater(x,z))
    shoulders.set(out,shore)
    covers.set(tiles,out)
  }
  return out
}

// Bring both banks to the same stage as the rendered surface, tapering
// to the original 32 m terrain mesh outside the immediate channel.
export function riverBed(c:Course,x:number,z:number,h:number){
  if(c.line.code==='Kk')return gyeonganBed(x,z,h)
  if(x< -33000&&c.line.code==='Ke'){
    // The 64 m DEM samples Yeongjong Bridge as intermittent land. Only
    // lower its mapped tidal channel. The eastern island crosses the deck.
    // Fade back into the existing mudflats at the edge of the OSM window.
    const edge=Math.min(x+35700,-33450-x,z-1340,3100-z)
    if(edge<=0)return h
    const d=tidalShore(x,z)
    if(d>0&&island(x,z))return Math.max(h*smoothstep(0,48,d),Math.min(7,.085*d))
    if(d>=64)return h
    const y=Math.max(-4,.085*d)
    return h+(y-h)*smoothstep(0,96,edge)*(1-smoothstep(20,64,d))
  }
  let d=hanShore(x,z),stream=false
  if(x>5800&&x<9200&&z> -16450&&z<2500){
    // Both channels overlap at the confluence. The deeper one shapes the bed.
    const u=jangam?.shore(x,z)??Infinity
    if(u<d){d=u;stream=true}
  }
  if(d>=64)return stream?h:ttukseomGround(x,z,h,d)
  const stage=stream?streamLevel(z):hanLevel
  const bed=stage+Math.max(stream?-2.2:-12,.1*(d-(stream?6:0)))
  const y=bed+(h-bed)*smoothstep(32,64,d)
  return !stream&&d>8?ttukseomGround(x,z,y,d):y
}

export function seoulWater(stream:boolean,material:T.ShaderMaterial){
  const channel=stream?jangam:han
  if(!channel)throw new Error('Missing Seoul river data')
  const point=([x,z]:XY)=>new T.Vector2(x,-z)
  const shapes=channel.data.surface.map(([ring,...holes])=>{
    const shape=new T.Shape(ring.map(point))
    shape.holes=holes.map(r=>new T.Path(r.map(point)))
    return shape
  })
  const geometry=new T.ShapeGeometry(shapes).rotateX(-Math.PI/2)
  const water=new T.Mesh(geometry,material)
  water.name=stream?'Jungnangcheon':'Han River'
  if(stream){
    const p=geometry.attributes.position
    for(let i=0;i<p.count;i++)p.setY(i,streamLevel(p.getZ(i)))
  }else water.position.y=hanLevel
  return water
}

type RiversideData={
  banks:XY[][]
  roads:[string,string,number,XY[]][]
  buildings:[number,number,number,number,number,number][]
}
let decoded:Promise<RiversideData>|undefined
export function riverData(){
  return decoded??=unzip('/data/riverside.bin').then(buffer=>JSON.parse(new TextDecoder().decode(buffer)))
}
export function arakawa(c:Course,d:number){
  return c.line.code==='T'&&Math.abs(c.frame(d).x-8800)<590
}

// Approximate pool levels from the local 64 m DEM median for WorldCover
// water cells within 1.28 km of the Gapyeong and Yangsu crossings.
export function waterLevel(c:Course,a:number,b:number){
  const code=c.line.code
  const tidal=code==='Ke'&&c.frame((a+b)/2).x<-25000
  const pool=tidal?0:code.startsWith('Kf')?54:code==='Kc'?28:code.startsWith('K')?hanLevel:1.4
  return Math.min(pool,Math.min(c.frame(a).y,c.frame(b).y)-2.85)
}

// Projected centres from OSM. Road gradients, piers and cable spacing are
// approximations. Never use these heights in the train or track model.
function deckHeight(x:number,z:number,main:boolean){
  if(main)return 11.5+15*(1-smoothstep(60,586,Math.abs(z-1618)))
  return 8+11.3*Math.min(smoothstep(8110,8550,x),1-smoothstep(8840,9500,x))
}
function flyovers(b:Batch,roads:RiversideData['roads']){
  const rng=random(771)
  const v=(x:number,h:number,z:number)=>new T.Vector3(x,h,z)
  for(const [name,kind,lanes,points] of roads){
    const kiyosuna=name==='清砂大橋通り',main=kind==='motorway'&&name.includes('中央環状')
    const ramp=kind==='motorway_link'
    if(!kiyosuna&&!main&&name!=='葛西橋通り'&&!ramp)continue
    const width=kiyosuna?12.8:main?21:ramp?5:3.4*lanes+2
    for(let j=1;j<points.length;j++){
      const [ax,az]=points[j-1],[bx,bz]=points[j]
      const length=Math.hypot(bx-ax,bz-az)
      if(length<.2)continue
      const dx=(bx-ax)/length,dz=(bz-az)/length,steps=Math.ceil(length/29)
      const point=(t:number,off:number,dy:number)=>{
        const x=ax+dx*t-dz*off,z=az+dz*t+dx*off
        const y=main?deckHeight(x,z,true):kiyosuna?deckHeight(x,z,false):ramp?9:9.6
        return v(x,y+dy,z)
      }
      for(let i=0;i<steps;i++){
        const a=i*length/steps,e=(i+1)*length/steps
        const pos=point(a,0,0)
        if(pos.z<40||pos.z>3250||pos.x<7570||pos.x>10070)continue
        if(ramp&&Math.abs(pos.z-(pos.x-8800)*.102-1604)<42)continue
        const slab=(offset:number,h:number,w:number,thick:number,color:number,mat='base')=>{
          // A box's local Y follows the beam. World Y is fixed for a
          // horizontal cross-section, including on the graded approaches.
          const p=point(a-.04,offset,h),q=point(e+.04,offset,h)
          const obj=new T.Object3D()
          obj.position.addVectors(p,q).multiplyScalar(.5)
          obj.rotation.set(Math.atan2(q.y-p.y,e-a),Math.atan2(-dx,-dz),0,'YXZ')
          obj.scale.set(w,thick,p.distanceTo(q))
          obj.updateMatrix();b.add(deck,mat,obj.matrix,color)
        }
        slab(0,-1.18,width-.76,2.1,main?0x7f8284:0x969895)
        slab(0,-.1,width,.26,0x4d4e51)
        const yaw=Math.atan2(-dx,-dz)
        for(const side of [-1,1]){
          const edge=side*(width/2-.2)
          slab(edge,-.57,.56,1.36,0xdddcd4,'paint')
          slab(edge,.31,.24,.72,0xbfc0bb)
          if(main){
            slab(edge,1.48,.18,1.62,0x87979d)
            for(const h of [.66,1.21,1.76,2.29])slab(edge,h,.23,.077,0x434e55)
          }else slab(edge,1.08,.14,.09,0xbcbebb,'steel')
          for(let t=a;t<e;t+=(kiyosuna?3.1:6.2)){
            const p=point(t,edge,main?1.12:.75)
            b.block('steel',p.x,p.y,p.z,.093,main?2.41:.68,.118,0x656a68,yaw)
            if(kiyosuna||main)b.block('steel',p.x,p.y-1.84,p.z,.63,1.46,.077,0x868782,yaw)
          }
        }
        if(!main&&!kiyosuna)continue
        const rail=(pos.x-8800)*.102+1604
        if((main&&(Math.abs(pos.z-rail)>45)&&i%2===0)||
           (kiyosuna&&pos.x>8922&&i%2===1)){
          b.block('base',pos.x,(pos.y-2.7)*.5,pos.z,width*.57,pos.y-1.25,2.8,0x98968f,yaw)
          b.block('base',pos.x,pos.y-2.46,pos.z,width*.89,1.44,3.9,0xa9a8a3,yaw)
        }
        if(kiyosuna){
          const off=(j%2===0?-1:1)*(width/2-1.12)
          const foot=point(a,off,0),cap=point(a,off,7.5)
          b.rod('steel',foot,cap,.073,0xbabdc1)
          b.rod('steel',cap,point(a,off*.65,7.5),.076,0xbabdc1)
          b.rod('strip',point(a,off*.72,7.44),point(a,off*.59,7.44),.074,0xd8d5b5)
          if(i%3===0){
            const q=point(a+5,0,1.04)
            b.block('paint',q.x,q.y,q.z,2.41,2.15,6.1,rng()>.4?0xd7d6cb:0x43536b,yaw)
          }
        }
      }
    }
  }
  // Two asymmetrical masts on the median of the parallel cable-stayed span.
  for(const [x,H] of [[8501,55],[8751,43]]){
    const point=(t:number,h:number)=>v(t,h,1583.68+(t-8369.39)*.102)
    const road=deckHeight(x,0,false)
    b.rod('paint',point(x,road),point(x,road+H),1.89,0xe8e9e4,4)
    const z=point(x,0).z
    b.block('base',x,(road-2)/2,z,4.6,road-1,18.4,0xb3b4ae,-1.672)
    b.block('base',x,1.23,z,10.74,1.27,28.4,0x848583,-1.672)
    for(const side of [-1,1])for(let k=0;k<10;k++){
      const to=x+side*(24+k*10.7)
      const p=point(x,road+H*(.39+k*.06)),q=point(to,deckHeight(to,0,false)+.55)
      b.rod('steel',p,q,.108,0x5d6972)
      b.rod('paint',p,p.clone().lerp(q,.035),.173,0xe2e0da)
      b.rod('steel',q,q.clone().lerp(p,.037),.21,0x565a60)
    }
  }
}
const deck=new T.BoxGeometry()

// Adapt the real river outline to the scene axes. The trees and verge widths
// are visual estimates, with the canals and running tracks kept clear.
export class Riverside{
  readonly root=new T.Group()
  private land:Batch
  private surfaces:T.Mesh[]=[]
  private trees:T.MeshBasicMaterial[]=[]
  private greenery:T.InstancedMesh[]=[]
  private foliage:T.Texture
  private cards:T.PlaneGeometry[]=[]
  constructor(c:Course,kit:Surfaces,water:T.ShaderMaterial,data:RiversideData,atlas:T.Texture){
    this.foliage=atlas
    atlas.colorSpace=T.SRGBColorSpace;atlas.anisotropy=4
    this.root.name='Arakawa / Nakagawa'
    this.root.visible=false
    const rng=random(30746),b=this.land=new Batch(c,kit,'Levee and grade-separated roads')
    // Low-lying terrain is below the water plane. Keep the west cutting
    // clear of the terrain fill below street level.
    b.block('base',8820,-2.3,1600,1140,6.1,3880,0x374333)
    const leaves:T.Matrix4[][]=[[],[],[],[]]
    const temp=new T.Object3D()
    for(const ring of data.banks){
      const shape=new T.Shape(ring.map(([x,z])=>new T.Vector2(x,-z)))
      const plane=new T.Mesh(new T.ShapeGeometry(shape),water)
      plane.rotation.x=-Math.PI/2;plane.position.y=1.4
      this.surfaces.push(plane);this.root.add(plane)
      for(let j=0;j<ring.length;j++){
        const [ax,az]=ring[j],[bx,bz]=ring[(j+1)%ring.length]
        const length=Math.hypot(ax-bx,az-bz),cx=.5*(ax+bx),cz=.5*(az+bz)
        if(length<.7||cx<7850||cx>9700||cz<-331||cz>3620)continue
        const dx=(bx-ax)/length,dz=(bz-az)/length,yaw=Math.atan2(-dx,-dz)
        const edge=(off:number,h:number,w:number,l:number,color:number)=>{
          b.block('base',cx-dz*off,h,cz+dx*off,w,l,length+.84,color,yaw)
        }
        edge(1.5,1.07,3.3,2.05,0x696c62)
        edge(4,1.7,5.8,1.2,0x8e9082)
        edge(17,1.8,23,1.37,0x676d44)
        edge(32,2,20,3.8,0x535f34)
        edge(36.4,3.6,4.65,.88,0x8e8d7d)
        for(let u=4;u<length;u+=5+rng()*8){
          const off=24+rng()*14
          const x=ax+dx*u-dz*off,z=az+dz*u+dx*off
          const middle=x>8890&&x<9025
          const clearance=Math.abs(z-1604-(x-8800)*.102)
          if(clearance<56||rng()<(middle?.84:.26))continue
          const h=middle?3+rng()*4:5.4+7.2*rng()
          const width=h*(.82+.57*rng())
          const type=Math.floor(rng()*4)
          for(const k of [0,1]){
            temp.position.set(x,2.53+h*.474,z)
            temp.rotation.set(0,Math.atan2(dz,-dx)+k*1.53+(rng()-.5)*.37,0)
            temp.scale.set(k?width*.8:width,h*(1-k*.074),1)
            temp.updateMatrix();leaves[type].push(temp.matrix.clone())
          }
        }
      }
    }
    const fallback=0xe8ebd4
    for(const [n,group] of leaves.entries()){
      const geometry=new T.PlaneGeometry(1,1)
      const uv=geometry.getAttribute('uv')
      const split=n<2?.51:.552, left=n%2?split:0, right=n%2?1:split
      for(let j=0;j<uv.count;j++)uv.setXY(j,left+(right-left)*uv.getX(j),n<2?.48+uv.getY(j)*.52:uv.getY(j)*.478)
      const mat=new T.MeshBasicMaterial({map:atlas,color:fallback,side:T.DoubleSide,alphaTest:.415})
      this.cards.push(geometry);this.trees.push(mat)
      const mesh=new T.InstancedMesh(geometry,mat,group.length)
      for(const [j,m] of group.entries()){
        mesh.setMatrixAt(j,m)
        mesh.setColorAt(j,tint(0xffffff,.52+.43*rng()))
      }
      this.root.add(mesh);this.greenery.push(mesh)
    }
    flyovers(b,data.roads)
    this.root.add(b.finish().group)
    b.group.traverse(o=>{o.castShadow=false;o.receiveShadow=false})
  }
  update(x:number,sun:number){
    this.root.visible=Math.abs(x-8800)<1900
    if(this.root.visible)for(const mat of this.trees)mat.color.setScalar(sun)
  }
  dispose(){
    this.root.removeFromParent()
    this.land.dispose()
    for(const m of this.surfaces)m.geometry.dispose()
    for(const m of [...this.cards,...this.greenery,...this.trees])m.dispose()
    this.foliage.dispose()
    this.root.clear()
  }
}
