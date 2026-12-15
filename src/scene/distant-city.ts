import {mirrorLayer} from './seoul-facades.ts'
import * as T from 'three'
import type {SeoulBlock} from './seoul-facades.ts'
import type {LightMode} from './materials.ts'
import {skylineFog} from './seoul-landmarks.ts'

// The street and station meshes take over inside the existing 176 m and
// 250 m neighbourhoods. Index only mapped high rises for distant views.
const span=1408
const cell=(x:number,z:number)=>x*65536+z
export function towerVisible(distance:number,h:number,low:boolean){
  return distance<11800&&h>=Math.max(22,(distance-1800)*(low?.0072:.0053)+22)
}
type Tower={row:SeoulBlock,background:boolean}
export class DistantCity{
  private tiles=new Map<number,Tower[]>()
  private blocks?:T.InstancedMesh<T.BoxGeometry,T.MeshBasicMaterial>
  private scene:T.Scene
  private ground:(x:number,z:number)=>number
  private material=new T.MeshBasicMaterial()
  private geometry=new T.BoxGeometry()
  private previous=''
  private night={value:0}
  constructor(scene:T.Scene,ground:(x:number,z:number)=>number){
    this.scene=scene
    this.ground=ground
    this.material.customProgramCacheKey=()=> 'distant-seoul'
    this.material.onBeforeCompile=shader=>{
      shader.uniforms.evening=this.night
      shader.vertexShader='varying vec3 wall;\n'+shader.vertexShader.replace('#include <begin_vertex>',`
        #include <begin_vertex>
        float height=instanceMatrix[1].y;
        float width=length(abs(normal.x)>.5 ? instanceMatrix[2].xyz:instanceMatrix[0].xyz);
        wall=vec3(uv*vec2(width,height)/3.2+fract(instanceMatrix[3].xz*.011)*32.,normal.y);
      `)
      shader.fragmentShader='uniform float evening; varying vec3 wall;\n'+shader.fragmentShader
        .replace('#include <color_fragment>',`
          #include <color_fragment>
          float row=fract(wall.y);
          float fade=1.-smoothstep(.22,1.25,fwidth(wall.y));
          vec2 flatId=floor(wall.xy);
          float occupancy=fract(52.982*fract(dot(flatId,vec2(.06711,.00584))));
          float panes=step(.23,row)*step(.18,fract(wall.x))*step(.58,occupancy);
          // At subpixel scale group the lights into suites, preserving
          // variation between floors instead of a solid luminous slab.
          vec2 suite=floor(wall.xy/vec2(4.,3.));
          float cluster=fract(52.982*fract(dot(suite,vec2(.06711,.00584))));
          float lit=mix(.018+.29*step(.70,cluster),panes,fade)*(1.-abs(wall.z));
          diffuseColor.rgb*=mix(1.,.029,evening)*mix(1.,.76,step(.2,row)*fade);
          diffuseColor.rgb+=evening*lit*vec3(.35,.32,.27);
        `).replace('#include <fog_fragment>',skylineFog)
    }
  }
  add(row:SeoulBlock,background=false){
    const [x,z,w,l,,height]=row
    if(height<22||w<1||l<1)return
    const id=cell(Math.floor(x/span),Math.floor(z/span))
    let bucket=this.tiles.get(id)
    if(!bucket)this.tiles.set(id,bucket=[])
    bucket.push({row,background})
  }
  update(cx:number,cz:number,mode:LightMode,visible:boolean,low:boolean,
         detailed:(x:number,z:number,h:number,background:boolean)=>boolean){
    if(this.blocks)this.blocks.visible=visible
    if(!visible)return
    this.night.value=mode==='day'?0:mode==='night'?1:.48
    const id=cx+','+cz+low
    if(id===this.previous)return
    this.previous=id
    const a=Math.floor(cx/span),b=Math.floor(cz/span),towers:SeoulBlock[]=[]
    for(let i=a-9;i<=a+9;i++)for(let j=b-9;j<=b+9;j++){
      const tile=this.tiles.get(cell(i,j))
      if(!tile)continue
      for(const {row,background} of tile){
        const [x,z,,,,h]=row
        if(!towerVisible(Math.hypot(cx-x,cz-z),h,low)||detailed(x,z,h,background))continue
        towers.push(row)
      }
    }
    if(!this.blocks||towers.length>this.blocks.instanceMatrix.count){
      this.blocks?.removeFromParent();this.blocks?.dispose()
      const capacity=Math.max(256,Math.ceil(towers.length*1.25))
      this.blocks=new T.InstancedMesh(this.geometry,this.material,capacity)
      this.blocks.name='Seoul distant buildings'
      this.blocks.layers.enable(mirrorLayer)
      this.blocks.frustumCulled=false
      this.scene.add(this.blocks)
    }
    const mesh=this.blocks,matrix=new T.Matrix4(),color=new T.Color()
    mesh.count=towers.length
    for(const [i,row] of towers.entries()){
      const [x,z,w,l,yaw,h,use]=row
      const top=this.ground(x,z)+h
      // Sink the base into the coarser terrain while keeping the roof at
      // the same elevation as its detailed counterpart.
      const depth=h+Math.max(14,Math.min(55,top-h-2))
      matrix.makeRotationY(-yaw*.001)
      matrix.scale(new T.Vector3(w,depth,l)).setPosition(x,top-depth*.5,z)
      mesh.setMatrixAt(i,matrix)
      const seed=(Math.imul(x,13829)^Math.imul(z,9743))>>>0
      color.setHex(use===2||h>100?0x788997:0xb4b3ad)
      color.multiplyScalar(.61+(seed%54)*.01)
      mesh.setColorAt(i,color)
    }
    mesh.instanceMatrix.needsUpdate=true
    if(mesh.instanceColor)mesh.instanceColor.needsUpdate=true
  }
  dispose(){
    this.blocks?.removeFromParent();this.blocks?.dispose()
    this.geometry.dispose();this.material.dispose();this.tiles.clear()
  }
}
