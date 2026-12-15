import * as T from 'three'
import type {Course} from '../course.ts'
import {unzip} from '../city.ts'
import type {Cover} from '../seoul/cover.ts'
import type {LightMode} from './materials.ts'
import {hanShore,riverBed,tidalShore} from './riverside.ts'
import {skylineFog} from './seoul-landmarks.ts'

type Hills=Map<string,Uint16Array>
type Ground={ground(x:number,z:number):number}
type Raster=Record<string,number[]>
const id=(i:number,j:number)=>i+','+j
const size=4096,radius=12400
let loaded:Promise<Hills>|undefined

// 33 x 33 samples, including the shared east and south edges. The apron
// contains only tiles that were absent from the detailed route grid.
export function decodeHills(bytes:ArrayBuffer){
  const hills:Hills=new Map(),stride=4+33*33*2
  if(!bytes.byteLength||bytes.byteLength%stride)throw new Error('Invalid Seoul hills grid')
  const data=new DataView(bytes)
  for(let offset=0;offset<bytes.byteLength;offset+=stride){
    const key=id(data.getInt16(offset,true),data.getInt16(offset+2,true))
    hills.set(key,new Uint16Array(bytes,offset+4,33*33))
  }
  return hills
}

// Linear colours from the median of Seoul's Sentinel-2 texels for each
// WorldCover class, with the same exposure as the near satellite material.
const colours=[
  [.148,.145,.101],[.015,.034,.040],[.009,.022,.008],[.041,.061,.024],[.062,.081,.036]
]

function tileGeometry(i:number,j:number,course:Course,land:Ground,raster:Raster,cover:Cover,hills:Hills){
  const key=id(i,j),detail=raster[key],coarse=hills.get(key),classes=cover[key]
  const ox=i*size,oz=j*size
  const vertices:number[]=[],coloursRGB:number[]=[],triangles:number[]=[]
  const indices=new Uint16Array(129*129)
  const tidal=course.line.code==='Ke'&&ox< -33450&&ox+size> -35700&&oz<3100&&oz+size>1340
  const bank=tidal||ox<18500&&ox+size> -16500&&oz<7500&&oz+size> -7000
  const west=raster[id(i-1,j)],east=raster[id(i+1,j)],north=raster[id(i,j-1)],south=raster[id(i,j+1)]
  const point=(u:number,v:number)=>{
    const index=v*129+u
    if(indices[index])return indices[index]-1
    const x=ox+u*32,z=oz+v*32
    const border=!u||!v||u===128||v===128
    const shared=border&&(detail||!u&&west||!v&&north||u===128&&east||v===128&&south)
    let h:number,k:number
    if(detail){
      const offset=(v>>1)*65+(u>>1)
      h=detail[offset]
      // All samples between 128 m nodes are on an edge or on a bank.
      if((u&1)||(v&1)||shared)h=land.ground(x,z)
      else if(bank)h=riverBed(course,x,z,h)
      k=classes?.[Math.min(v*2,255)*256+Math.min(u*2,255)]??0
    }else{
      const col=Math.min(u>>2,31),row=Math.min(v>>2,31),a=row*33+col
      const sample=coarse![a],right=coarse![a+1],lower=coarse![a+33],corner=coarse![a+34]
      const f=u/4-col,g=v/4-row
      const top=(1-f)*(sample&8191)+f*(right&8191)
      const bottom=(1-f)*(lower&8191)+f*(corner&8191)
      h=shared?land.ground(x,z):top*(1-g)+bottom*g-1024
      if(!shared&&bank)h=riverBed(course,x,z,h)
      k=coarse![(v>>2)*33+(u>>2)]>>13
    }
    // The eastern or southern neighbour owns the colour on a shared edge,
    // even when one of the two meshes uses the lower-resolution grid.
    if(u===128||v===128){
      const owner=id(i+(u>>7),j+(v>>7)),a=u%128,b=v%128
      if(cover[owner])k=cover[owner][b*512+a*2]
      else if(hills.has(owner))k=hills.get(owner)![(b>>2)*33+(a>>2)]>>13
    }
    const [r,g,b]=colours[k]??colours[0]
    const shade=.82+.36*((Math.imul(x,15731)^Math.imul(z,789221))>>>10&255)/255
    coloursRGB.push(r*shade,g*shade,b*shade)
    vertices.push(u*32,h,v*32)
    indices[index]=vertices.length/3
    return indices[index]-1
  }
  const quad=(u:number,v:number,step:number)=>{
    const a=point(u,v),b=point(u+step,v),c=point(u,v+step),d=point(u+step,v+step)
    triangles.push(a,c,b,c,d,b)
  }
  // Keep the real 32 m edges of the detailed tiles and the mapped banks.
  // Cells between these and the 128 m interior fan out only on the
  // adjoining side. The two meshes then share every edge vertex.
  const fine=new Int8Array(32*32)
  const shore=tidal?tidalShore:hanShore
  if(bank)for(let v=0;v<32;v++)for(let u=0;u<32;u++){
    const d=shore(ox+u*128+64,oz+v*128+64)
    // Only the Han has a continuous distant water mesh. Keep the rendered
    // tidal bed beyond the detailed airport bridge scene.
    fine[v*32+u]=!tidal&&d< -128?-1:d<=128?1:0
  }
  for(let v=0;v<128;v+=4)for(let u=0;u<128;u+=4){
    const a=v*8+u/4
    if(fine[a]<0)continue // safely inside the separate water mesh
    if(fine[a]){
      for(let s=0;s<4;s++)for(let t=0;t<4;t++)quad(u+s,v+t,1)
      continue
    }
    const left=!u||fine[a-1]===1,down=v===124||fine[a+32]===1
    const right=u===124||fine[a+1]===1,up=!v||fine[a-32]===1
    if(!left&&!down&&!right&&!up){quad(u,v,4);continue}
    const centre=point(u+2,v+2)
    const side=(x:number,z:number,dx:number,dz:number,split:boolean)=>{
      const step=split?1:4
      for(let m=0;m<4;m+=step)triangles.push(centre,point(x+m*dx,z+m*dz),point(x+(m+step)*dx,z+(m+step)*dz))
    }
    side(u,v,0,1,left);side(u,v+4,1,0,down)
    side(u+4,v+4,0,-1,right);side(u+4,v,-1,0,up)
  }
  const geometry=new T.BufferGeometry()
  geometry.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
  geometry.setAttribute('color',new T.Float32BufferAttribute(coloursRGB,3))
  geometry.setIndex(triangles)
  geometry.computeVertexNormals()
  return geometry
}

/** A shared low-detail ground surface for clear-weather views. Hand off
 * whole tiles to SeoulLand when its textured terrain is loaded. */
export class FarLand{
  private scene:T.Scene
  private course:Course
  private ground:Ground
  private raster:Raster
  private cover:Cover
  private near:ReadonlyMap<string,unknown>
  private hills:Hills=new Map()
  private material=new T.MeshLambertMaterial({vertexColors:true})
  private lights={value:0}
  private tiles=new Map<string,T.Mesh>()
  private last=''
  constructor(scene:T.Scene,course:Course,ground:Ground,raster:Raster,cover:Cover,near:ReadonlyMap<string,unknown>){
    this.scene=scene;this.course=course;this.ground=ground;this.raster=raster;this.cover=cover;this.near=near
    this.material.customProgramCacheKey=()=> 'seoul-distant-terrain'
    this.material.onBeforeCompile=shader=>{
      shader.uniforms.townLight=this.lights
      shader.fragmentShader='uniform float townLight;\n'+shader.fragmentShader
        .replace('#include <emissivemap_fragment>',`
          #include <emissivemap_fragment>
          totalEmissiveRadiance+=smoothstep(.078,.14,vColor.r)*townLight*vec3(1.,.75,.47);
        `)
        .replace('#include <fog_fragment>',skylineFog+`
          #if defined(USE_FOG) && defined(FOG_EXP2)
            // At the horizon the sky panorama is darker than exp2 fog.
            // Keep ridgelines below it in luminance, even at the far clip.
            gl_FragColor.rgb*=1.-.15*smoothstep(6200.,11500.,vFogDepth);
          #endif
        `)
    }
  }
  async load(){
    this.hills=await (loaded??=unzip('./data/seoul-hills.bin').then(decodeHills))
  }
  update(x:number,z:number,mode:LightMode,visible:boolean){
    this.lights.value=mode==='night'?.012:mode==='dusk'?.006:0
    const token=visible?id(Math.floor(x/250),Math.floor(z/250)):'off'
    if(this.last===token)return
    this.last=token
    // A short tunnel should not force reconstruction of the entire horizon
    // at its exit. Retain at most the last visible neighbourhood.
    if(!visible){
      for(const mesh of this.tiles.values())mesh.visible=false
      return
    }
    const keep=new Set<string>()
    for(let i=Math.floor((x-radius)/size);i<=Math.floor((x+radius)/size);i++)
      for(let j=Math.floor((z-radius)/size);j<=Math.floor((z+radius)/size);j++){
        const key=id(i,j)
        if(this.near.has(key)||!this.raster[key]&&!this.hills.has(key))continue
        const dx=Math.max(0,Math.abs((i+.5)*size-x)-size/2)
        const dz=Math.max(0,Math.abs((j+.5)*size-z)-size/2)
        if(dx*dx+dz*dz>radius*radius)continue
        keep.add(key)
        const old=this.tiles.get(key)
        if(old){old.visible=true;continue}
        const mesh=new T.Mesh(tileGeometry(i,j,this.course,this.ground,this.raster,this.cover,this.hills),this.material)
        mesh.name='Far land '+key
        mesh.position.set(i*size,0,j*size)
        this.tiles.set(key,mesh)
        this.scene.add(mesh)
      }
    for(const [key,mesh] of this.tiles)if(!keep.has(key)){
      mesh.removeFromParent();mesh.geometry.dispose();this.tiles.delete(key)
    }
  }
  dispose(){
    for(const mesh of this.tiles.values()){mesh.removeFromParent();mesh.geometry.dispose()}
    this.tiles.clear()
    this.material.dispose()
  }
}
